//! Actual, owner-approved feedback-channel complaint summarization.
//! No history reads, raw message storage, user profiles, external AI, or broad ingestion.
use msr_discord_prototype::complaints::{classify_complaint, Topic};
use serenity::{all::{ChannelId, ChannelType, Context, CreateAllowedMentions, CreateMessage,
    EventHandler, GatewayIntents, Guild, GuildId, Message, MessageId, MessageUpdateEvent, ExecuteWebhook, Webhook, WebhookType,
    PermissionOverwriteType, Permissions, Ready, RoleId}, async_trait, http::Http, Client};
use std::{collections::{BTreeMap, HashMap, HashSet}, env, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};
use tokio::{sync::Notify, time::{Instant, MissedTickBehavior}};

const MAX_TRACKED: usize = 16_384;
const AUDIT_SECONDS: u64 = 300;
const MIN_REPORT_COUNT: usize = 5;
#[derive(Clone, Debug)]
struct Scope { guild: u64, channels: HashSet<u64>, report_guild: u64, report: u64, webhook_only: bool }
impl Scope {
    fn new(guild: u64, channels: Vec<u64>, report_guild: u64, report: u64) -> Option<Self> {
        let n=channels.len();
        let channels:HashSet<_>=channels.into_iter().collect();
        if guild==0 || report_guild==0 || report==0 || n==0 || n>32 || channels.len()!=n
            || channels.contains(&0) || channels.contains(&report) {return None;}
        Some(Self {guild,channels,report_guild,report,webhook_only:false})
    }
    fn guilds(&self)->HashSet<u64> {if self.webhook_only {HashSet::from([self.guild])} else {HashSet::from([self.guild,self.report_guild])}}
    fn guilds_match(&self, ids:impl IntoIterator<Item=u64>)->bool {
        let ids:Vec<_>=ids.into_iter().collect();
        let expected=self.guilds();
        ids.len()==expected.len() && ids.into_iter().collect::<HashSet<_>>()==expected
    }
    fn accepts(&self, guild: Option<u64>, channel:u64) -> bool {
        guild==Some(self.guild) && self.channels.contains(&channel) && channel!=self.report
    }
}
struct Config { token:String, scope:Scope, report_seconds:u64, max_hours:u64, webhook_url:Option<String> }
fn valid_webhook_url(url:&str)->bool {
    let Some(tail)=url.strip_prefix("https://discord.com/api/webhooks/") else{return false;};
    let Some((id,token))=tail.split_once('/') else{return false;};
    positive(id).is_some() && token.len()>=40 && token.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_')
}
fn positive(v:&str)->Option<u64> {v.parse().ok().filter(|n|*n>0)}
fn id_list(v:&str)->Option<Vec<u64>> {v.split(',').map(|v|positive(v.trim())).collect()}
fn bounded(v:Result<String,env::VarError>, default:u64, min:u64,max:u64)->Option<u64>{
    match v {Err(env::VarError::NotPresent)=>Some(default),Ok(s)=>s.parse().ok().filter(|n| (min..=max).contains(n)),_=>None}
}
impl Config {
    fn load()->Result<Self,&'static str> {
        if env::var("MSR_MODE").as_deref()!=Ok("complaint-live")
            || env::var("MSR_CONTENT_INTENT").as_deref()!=Ok("on")
            || env::var("MSR_COMPLAINT_LIVE_GATE").as_deref()!=Ok("owner-approved-policy-published") {
            return Err("explicit live mode, content intent and owner-approved published-policy gate required");
        }
        Self::load_scope()
    }
    fn load_scope()->Result<Self,&'static str> {
        let token=env::var("DISCORD_BOT_TOKEN").map_err(|_|"missing dedicated bot token")?;
        if token.is_empty() || token.chars().any(char::is_whitespace) {return Err("invalid bot token format");}
        let get_id=|k:&str|env::var(k).ok().and_then(|s|positive(&s)).ok_or("missing or invalid Discord scope ID");
        let channels=env::var("MSR_COMPLAINT_CHANNEL_IDS").ok().and_then(|s|id_list(&s)).ok_or("invalid approved channel list")?;
        let mut scope=Scope::new(get_id("MSR_COMPLAINT_GUILD_ID")?,channels,get_id("MSR_COMPLAINT_REPORT_GUILD_ID")?,get_id("MSR_COMPLAINT_REPORT_CHANNEL_ID")?)
            .ok_or("distinct approved channels and report required")?;
        let report_seconds=bounded(env::var("MSR_LIVE_REPORT_SECONDS"),86400,300,86400).ok_or("report interval must be 300–86400 seconds")?;
        // 24-hour cap by default protects a free trial. 0 means continuous, only
        // after the operator explicitly checks hosting limits. Other values 1–168h.
        let max_hours=bounded(env::var("MSR_LIVE_MAX_HOURS"),24,0,168).ok_or("max hours must be 0–168")?;
        let webhook_url=match env::var("MSR_REPORT_TRANSPORT").as_deref() {
            Ok("webhook")=>{
                let url=env::var("MSR_REPORT_WEBHOOK_URL").map_err(|_|"missing report webhook credential")?;
                if !valid_webhook_url(&url) || scope.guild==scope.report_guild {return Err("invalid cross-server webhook configuration");}
                scope.webhook_only=true;Some(url)
            },
            Err(env::VarError::NotPresent)=>None,
            _=>return Err("invalid report transport"),
        };
        Ok(Self {token,scope,report_seconds,max_hours,webhook_url})
    }
}
#[derive(Default, Debug, PartialEq, Eq)]
struct Summary { counts:BTreeMap<Topic,usize>, overflow:bool }
impl Summary {
    fn total(&self)->usize {self.counts.values().sum()}
}
struct Window {
    scope:Scope,
    // Only accepted message keys and fixed categories inside the current
    // reporting window. Never raw text or author IDs. Tombstones deduplicate
    // replayed events until rollover. No disk or external database.
    entries:HashMap<(u64,u64),Topic>,
    removed:HashSet<(u64,u64)>,
    overflow:bool,
}
impl Window {
    fn new(scope:Scope)->Self {Self{scope,entries:HashMap::new(),removed:HashSet::new(),overflow:false}}
    fn create(&mut self,guild:Option<u64>,channel:u64,is_bot_or_webhook:bool,id:u64,text:&str) {
        if !self.scope.accepts(guild,channel) || is_bot_or_webhook || id==0 {return;}
        let key=(channel,id);
        if self.entries.contains_key(&key) || self.removed.contains(&key) {return;}
        if let Some(topic)=classify_complaint(text) {
            if self.entries.len()+self.removed.len()>=MAX_TRACKED {self.overflow=true;return;}
            self.entries.insert(key,topic);
        }
    }
    fn known_scope(&self,guild:Option<u64>,channel:u64)->bool {
        guild.is_none_or(|g|g==self.scope.guild) && self.scope.channels.contains(&channel)
    }
    fn update(&mut self,guild:Option<u64>,channel:u64,id:u64,text:Option<&str>) {
        if !self.known_scope(guild,channel) {return;}
        let key=(channel,id);
        if !self.entries.contains_key(&key) {return;}
        let Some(text)=text else{return;};
        if let Some(topic)=classify_complaint(text) {self.entries.insert(key,topic);}
        else {self.entries.remove(&key);self.removed.insert(key);}
    }
    fn delete(&mut self,guild:Option<u64>,channel:u64,ids:impl IntoIterator<Item=u64>) {
        if !self.known_scope(guild,channel) {return;}
        for id in ids {let key=(channel,id);if self.entries.remove(&key).is_some(){self.removed.insert(key);}}
    }
    fn rollover(&mut self)->Summary {
        let mut s=Summary{counts:BTreeMap::new(),overflow:self.overflow};
        for (_,topic) in self.entries.drain() {*s.counts.entry(topic).or_insert(0)+=1;}
        self.removed.clear();self.overflow=false;s
    }
}
fn digest(s:&Summary,seconds:u64,channels:usize,final_report:bool)->String {
    let caption=if final_report {"Session-end"} else {"Scheduled"};
    let mut out=format!("**MSR Feedback Analyst — {} complaint report**\nWindow: {} minutes | Approved channels: {}\n",caption,seconds/60,channels);
    let total=s.total();
    if total==0 {out.push_str("No complaint candidates detected in this window.\n");}
    else if total<MIN_REPORT_COUNT {out.push_str("Fewer than 5 complaint candidates; counts suppressed to protect privacy.\n");}
    else {
        out.push_str(&format!("**Complaint candidates: {}**\n",total));
        let mut items:Vec<_>=s.counts.iter().filter(|(_,count)|**count>=MIN_REPORT_COUNT).collect();
        items.sort_by(|(a,ac),(b,bc)|bc.cmp(ac).then(a.cmp(b)));
        for (topic,count) in items {out.push_str(&format!("- {}: {}\n",topic.label(),count));}
        if s.counts.values().any(|count|*count<MIN_REPORT_COUNT) {out.push_str("Small category counts are suppressed.\n");}
    }
    if s.overflow {out.push_str("Capacity reached: counts are incomplete.\n");}
    out.push_str("Counts are messages, not unique players or verified defects. Automated multilingual keyword triage may miss or misclassify complaints. No raw messages, names or user IDs.");
    out
}
struct Handler {scope:Scope,state:Arc<Mutex<Window>>,gateway_ready:Arc<AtomicBool>,scope_ok:Arc<AtomicBool>,ready_evt:Arc<Notify>,mismatch:Arc<Notify>}
impl Handler {
    fn record(&self,op:impl FnOnce(&mut Window)) {
        if self.gateway_ready.load(Ordering::Acquire) && self.scope_ok.load(Ordering::Acquire) {
            if let Ok(mut s)=self.state.lock(){op(&mut s);}
        }
    }
}
#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self,_:Context,r:Ready) {
        if !self.scope.guilds_match(r.guilds.iter().map(|g|g.id.get())) {
            self.gateway_ready.store(false,Ordering::Release);self.mismatch.notify_one();return;
        }
        self.gateway_ready.store(true,Ordering::Release);self.ready_evt.notify_one();
        println!("complaint_live_gateway_ready");
    }
    async fn guild_create(&self,_:Context,g:Guild,_:Option<bool>) {
        if !self.scope.guilds().contains(&g.id.get()) {
            self.scope_ok.store(false,Ordering::Release);self.gateway_ready.store(false,Ordering::Release);self.mismatch.notify_one();
        }
    }
    async fn message(&self,_:Context,m:Message) {
        self.record(|s|s.create(m.guild_id.map(|g|g.get()),m.channel_id.get(),m.author.bot||m.webhook_id.is_some(),m.id.get(),&m.content));
    }
    async fn message_update(&self,_:Context,_:Option<Message>,_:Option<Message>,e:MessageUpdateEvent) {
        self.record(|s|s.update(e.guild_id.map(|g|g.get()),e.channel_id.get(),e.id.get(),e.content.as_deref()));
    }
    async fn message_delete(&self,_:Context,c:ChannelId,id:MessageId,g:Option<GuildId>) {
        self.record(|s|s.delete(g.map(|g|g.get()),c.get(),[id.get()]));
    }
    async fn message_delete_bulk(&self,_:Context,c:ChannelId,ids:Vec<MessageId>,g:Option<GuildId>) {
        self.record(|s|s.delete(g.map(|g|g.get()),c.get(),ids.into_iter().map(|x|x.get())));
    }
}
// Metadata/own bot membership only. No message history or member list requests.
// Effective ACLs matter, including inherited @everyone roles and channel overrides.
fn forbidden_management()->Permissions {
    Permissions::ADMINISTRATOR | Permissions::MANAGE_GUILD | Permissions::MANAGE_CHANNELS
        | Permissions::MANAGE_ROLES | Permissions::MANAGE_MESSAGES | Permissions::MANAGE_WEBHOOKS
        | Permissions::KICK_MEMBERS | Permissions::BAN_MEMBERS | Permissions::MODERATE_MEMBERS
}
fn intake_forbidden()->Permissions {
    forbidden_management() | Permissions::READ_MESSAGE_HISTORY | Permissions::SEND_MESSAGES
        | Permissions::SEND_MESSAGES_IN_THREADS | Permissions::CREATE_PUBLIC_THREADS | Permissions::CREATE_PRIVATE_THREADS
}
fn report_forbidden()->Permissions {intake_forbidden() & !Permissions::SEND_MESSAGES}
fn channel_ok(scope:&Scope,guild:u64,id:u64,kind:ChannelType,perms:Permissions,private:bool)->bool {
    if guild==scope.guild && scope.channels.contains(&id) {
        return kind==ChannelType::Text && perms.contains(Permissions::VIEW_CHANNEL)
            && !perms.intersects(intake_forbidden());
    }
    if guild==scope.report_guild && id==scope.report {
        return kind==ChannelType::Text && private
            && perms.contains(Permissions::VIEW_CHANNEL|Permissions::SEND_MESSAGES)
            && !perms.intersects(report_forbidden());
    }
    // Categories expose only metadata, not message streams; non-approved actual channels cannot be visible.
    kind==ChannelType::Category || !perms.contains(Permissions::VIEW_CHANNEL)
}
fn expected_identity_matches(expected:Option<&str>,actual:u64)->bool {
    expected.and_then(positive)==Some(actual)
}
async fn audit(http:&Http,scope:&Scope)->Result<(),&'static str> {
    let me=http.get_current_user().await.map_err(|_|"bot_identity_unavailable")?;
    if !me.bot {return Err("not_a_bot");}
    // Bind the deployment token to the intended application without logging identities or credentials.
    let expected=env::var("MSR_EXPECTED_BOT_ID").ok();
    if !expected_identity_matches(expected.as_deref(),me.id.get()) {return Err("expected_bot_identity_mismatch_or_missing");}
    let mut seen=HashSet::new();
    let mut report_seen=false;
    for gid in scope.guilds() {
        let guild_id=GuildId::new(gid);
        let guild=guild_id.to_partial_guild(http).await.map_err(|_|if gid==scope.guild {"source_guild_unavailable"} else {"report_guild_unavailable"})?;
        let bot=guild_id.member(http,me.id).await.map_err(|_|if gid==scope.guild {"source_bot_membership_unavailable"} else {"report_bot_membership_unavailable"})?;
        let excess=guild.member_permissions(&bot)&forbidden_management();
        if !excess.is_empty() {
            eprintln!("permission_audit management_bits={:#x} assigned_role_count={} report_guild={}",excess.bits(),bot.roles.len(),gid==scope.report_guild);
            return Err(if gid==scope.guild {"overbroad_source_guild_permissions"} else {"overbroad_report_guild_permissions"});
        }
        let channels=guild_id.channels(http).await.map_err(|_|"channel_acl_list_unavailable")?;
        let mut rejected=0usize;
        for c in channels.values() {
            let id=c.id.get();
            let perms=guild.user_permissions_in(c,&bot);
            let private=c.permission_overwrites.iter().any(|p|
                p.kind==PermissionOverwriteType::Role(RoleId::new(gid))
                && p.deny.contains(Permissions::VIEW_CHANNEL) && !p.allow.contains(Permissions::VIEW_CHANNEL));
            if !channel_ok(scope,gid,id,c.kind,perms,private) {
                // Private deployment diagnostics: channel metadata and permission bits only.
                // Never log messages, names, member identities or credentials.
                rejected+=1;
                if rejected<=100 {eprintln!("channel_acl_failed channel_id={} source_target={} report_target={} kind={:?} private={} effective_bits={:#x}",id,gid==scope.guild && scope.channels.contains(&id),gid==scope.report_guild && id==scope.report,c.kind,private,perms.bits());}
            }
            if gid==scope.guild && scope.channels.contains(&id) {seen.insert(id);}
            if gid==scope.report_guild && id==scope.report {report_seen=true;}
        }
        if rejected!=0 {
            eprintln!("channel_acl_failed_total={rejected} report_guild={}",gid==scope.report_guild);
            return Err(if gid==scope.guild {"source_channel_permissions_outside_approved_scope"} else {"report_channel_permissions_outside_approved_scope"});
        }
    }
    if seen!=scope.channels {return Err("approved_source_channel_missing");}
    if !scope.webhook_only && !report_seen {return Err("approved_report_channel_missing");}
    Ok(())
}
async fn audit_bounded(http:&Http,scope:&Scope)->Result<(),&'static str> {
    tokio::time::timeout(Duration::from_secs(30),audit(http,scope)).await.map_err(|_|"permission_audit_timeout")?
}
async fn approved_webhook(http:&Http,cfg:&Config)->Result<Option<Webhook>,&'static str> {
    let Some(url)=&cfg.webhook_url else{return Ok(None);};
    let w=tokio::time::timeout(Duration::from_secs(15),Webhook::from_url(http,url)).await
        .map_err(|_|"report_webhook_timeout")?.map_err(|_|"report_webhook_unavailable")?;
    if w.kind!=WebhookType::Incoming || w.guild_id.map(|g|g.get())!=Some(cfg.scope.report_guild)
        || w.channel_id.map(|c|c.get())!=Some(cfg.scope.report) {return Err("report_webhook_wrong_destination");}
    Ok(Some(w))
}
async fn check_scope(http:&Http,cfg:&Config,ok:&AtomicBool)->bool {
    ok.store(false,Ordering::Release);
    match audit_bounded(http,&cfg.scope).await {
        Ok(())=>match approved_webhook(http,cfg).await {Ok(_)=>{ok.store(true,Ordering::Release);true},Err(e)=>{eprintln!("complaint_live_permission_check_failed: {e}");false}},
        Err(e)=>{eprintln!("complaint_live_permission_check_failed: {e}");false}
    }
}
async fn post_report(http:&Http,cfg:&Config,state:&Mutex<Window>,ok:&AtomicBool,seconds:u64,final_report:bool)->bool {
    if !check_scope(http,cfg,ok).await{return false;}
    let s=match state.lock(){Ok(mut w)=>w.rollover(),Err(_)=>return false};
    let content=digest(&s,seconds,cfg.scope.channels.len(),final_report);
    if content.chars().count()>1900 {return false;}
    let mentions=CreateAllowedMentions::new().all_users(false).all_roles(false).everyone(false).replied_user(false);
    let delivered=match approved_webhook(http,cfg).await {
        Ok(Some(w))=>match tokio::time::timeout(Duration::from_secs(15),w.execute(http,true,ExecuteWebhook::new().content(content).allowed_mentions(mentions))).await {
            Ok(Ok(Some(m)))=>m.channel_id.get()==cfg.scope.report,
            _=>false,
        },
        Ok(None)=>tokio::time::timeout(Duration::from_secs(15),ChannelId::new(cfg.scope.report).send_message(http,CreateMessage::new().content(content).allowed_mentions(mentions))).await.is_ok_and(|r|r.is_ok()),
        Err(_)=>false,
    };
    if delivered {println!("complaint_live_report_sent final={}",final_report);}else{eprintln!("complaint_live_report_send_failed");}
    delivered
}
async fn service_loop(http:&Http,cfg:&Config,state:&Mutex<Window>,ready:&AtomicBool,scope_ok:&AtomicBool,ready_evt:&Notify)->i32 {
    if !ready.load(Ordering::Acquire) && tokio::time::timeout(Duration::from_secs(90),ready_evt.notified()).await.is_err() {
        eprintln!("complaint_live_gateway_ready_timeout");return 4;
    }
    if !ready.load(Ordering::Acquire){return 4;}
    let start=Instant::now();
    let mut window_start=start;
    let period=Duration::from_secs(cfg.report_seconds);
    let audit_period=Duration::from_secs(AUDIT_SECONDS);
    let mut reports=tokio::time::interval_at(start+period,period);
    let mut audits=tokio::time::interval_at(start+audit_period,audit_period);
    reports.set_missed_tick_behavior(MissedTickBehavior::Skip);
    audits.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let deadline=async {if cfg.max_hours==0 {std::future::pending::<()>().await}
        else {tokio::time::sleep_until(start+Duration::from_secs(cfg.max_hours*3600)).await}};
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            biased;
            _=&mut deadline=>{
                if !ready.load(Ordering::Acquire){return 4;}
                let seconds=window_start.elapsed().as_secs();
                if !post_report(http,cfg,state,scope_ok,seconds,true).await {return 6;}
                println!("complaint_live_session_cap_reached");return 0;
            },
            _=reports.tick()=>{
                if !ready.load(Ordering::Acquire){return 4;}
                let seconds=window_start.elapsed().as_secs();window_start=Instant::now();
                if !post_report(http,cfg,state,scope_ok,seconds,false).await{return 6;}
            },
            _=audits.tick()=>{
                if !check_scope(http,cfg,scope_ok).await{return 5;}
            }
        }
    }
}
pub async fn preflight()->i32 {
    // A real REST-only installation/ACL check, without opening the Gateway,
    // requesting message content/history, or sending a Discord message.
    if env::var("MSR_MODE").as_deref()!=Ok("complaint-live-preflight") || env::var("MSR_CONTENT_INTENT").as_deref()!=Ok("off") {
        eprintln!("complaint_live_preflight_requires_content_intent_off");return 2;
    }
    let cfg=match Config::load_scope(){Ok(c)=>c,Err(e)=>{eprintln!("complaint_live_preflight_configuration_error: {e}");return 2}};
    let http=Http::new(&cfg.token);
    match audit_bounded(&http,&cfg.scope).await {
        Ok(())=>match approved_webhook(&http,&cfg).await {Ok(_)=>{println!("complaint_live_preflight_pass guilds={} source_channels={}",cfg.scope.guilds().len(),cfg.scope.channels.len());0},Err(e)=>{eprintln!("complaint_live_preflight_failed: {e}");5}},
        Err(e)=>{eprintln!("complaint_live_preflight_failed: {e}");5}
    }
}
pub async fn run()->i32 {
    let cfg=match Config::load(){Ok(c)=>c,Err(e)=>{eprintln!("complaint_live_configuration_error: {e}");return 2}};
    let state=Arc::new(Mutex::new(Window::new(cfg.scope.clone())));
    let ready=Arc::new(AtomicBool::new(false));let ok=Arc::new(AtomicBool::new(false));
    let ready_evt=Arc::new(Notify::new());let mismatch=Arc::new(Notify::new());
    let mut client=match Client::builder(&cfg.token,GatewayIntents::GUILDS|GatewayIntents::GUILD_MESSAGES|GatewayIntents::MESSAGE_CONTENT)
        .event_handler(Handler{scope:cfg.scope.clone(),state:state.clone(),gateway_ready:ready.clone(),scope_ok:ok.clone(),ready_evt:ready_evt.clone(),mismatch:mismatch.clone()}).await{
            Ok(c)=>c,Err(_)=>{eprintln!("complaint_live_client_initialization_failed");return 3}
        };
    let http=client.http.clone();
    if !check_scope(&http,&cfg,&ok).await{return 5;}
    println!("complaint_live_scope_verified channels={} report_seconds={} max_hours={}",cfg.scope.channels.len(),cfg.report_seconds,cfg.max_hours);
    let manager=client.shard_manager.clone();
    let code=tokio::select! {
        biased;
        _=mismatch.notified()=>{eprintln!("complaint_live_unapproved_guild_scope");4},
        _=client.start()=>{eprintln!("complaint_live_gateway_ended");4},
        code=service_loop(&http,&cfg,&state,&ready,&ok,&ready_evt)=>code,
        _=tokio::signal::ctrl_c()=>{println!("complaint_live_stopped");0},
    };
    ok.store(false,Ordering::Release);ready.store(false,Ordering::Release);
    manager.shutdown_all().await;
    println!("complaint_live_end");code
}
pub fn smoke() {
    let mut w=Window::new(Scope::new(1,vec![2,3],9,4).unwrap());
    w.create(Some(1),2,false,11,"game ni lag teruk");
    w.create(Some(1),3,false,12,"motor takleh belok kiri");
    w.create(Some(1),2,false,13,"game force close tiap balapan");
    w.create(Some(1),2,false,14,"nice motor bro");
    w.create(Some(1),5,false,15,"game crashes");
    w.create(None,2,false,16,"game crashes");
    w.create(Some(1),2,true,17,"game crashes");
    w.update(Some(1),2,13,Some("game dah okay"));
    let s=w.rollover();assert_eq!(s.total(),2);
    assert_eq!(s.counts.get(&Topic::Performance),Some(&1));
    assert_eq!(s.counts.get(&Topic::Steering),Some(&1));
    assert_eq!(w.rollover().total(),0);
    println!("complaint_live_smoke_pass total=2 channels=2 (synthetic; no network)");
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scope()->Scope{Scope::new(1,vec![2,3],9,4).unwrap()}
    #[test] fn identity_binding_fails_closed() {
        assert!(expected_identity_matches(Some("123"),123));
        assert!(!expected_identity_matches(None,123));
        assert!(!expected_identity_matches(Some("456"),123));
        assert!(!expected_identity_matches(Some("malformed"),123));
        assert!(!expected_identity_matches(Some("0"),0));
    }
    #[test] fn webhook_scope_and_credential_validation() {
        let mut s=scope();s.webhook_only=true;
        assert!(s.guilds_match([1]));assert!(!s.guilds_match([1,9]));
        assert!(!s.accepts(Some(9),4));assert!(s.accepts(Some(1),2));
        let token="a".repeat(64);
        assert!(valid_webhook_url(&format!("https://discord.com/api/webhooks/123/{token}")));
        for prefix in ["http://discord.com/api/webhooks/123/","https://example.invalid/api/webhooks/123/","https://discord.com/api/webhooks/0/"] {
            assert!(!valid_webhook_url(&format!("{prefix}{token}")));
        }
        assert!(!valid_webhook_url(&format!("https://discord.com/api/webhooks/123/{token}?wait=true")));
        assert!(!valid_webhook_url("https://discord.com/api/webhooks/123/short"));
    }
    #[test] fn live_smoke() {smoke();}
    #[test] fn scope_validation() {
        for (g,c,r) in [(0,vec![2],4),(1,vec![],4),(1,vec![2,2],4),(1,vec![2,4],4),(1,vec![0],4),(1,vec![2],0)] {
            assert!(Scope::new(g,c,9,r).is_none());
        }
        assert!(!scope().accepts(None,2));assert!(!scope().accepts(Some(1),4));assert!(!scope().accepts(Some(2),2));
        assert!(Scope::new(1,vec![2],9,4).is_some());
        assert!(Scope::new(1,vec![2],1,4).is_some());
        assert!(Scope::new(1,vec![2],0,4).is_none());
        assert!(scope().guilds_match([9,1]));assert!(!scope().guilds_match([1]));
        assert!(!scope().guilds_match([1,9,7]));assert!(!scope().guilds_match([1,1]));
    }
    #[test] fn no_broad_or_write_permissions() {
        let v=Permissions::VIEW_CHANNEL;let s=Permissions::SEND_MESSAGES;
        assert!(channel_ok(&scope(),1,2,ChannelType::Text,v,false));
        assert!(!channel_ok(&scope(),1,2,ChannelType::Text,v|s,false));
        assert!(!channel_ok(&scope(),1,2,ChannelType::Text,v|Permissions::READ_MESSAGE_HISTORY,false));
        assert!(!channel_ok(&scope(),1,5,ChannelType::Text,v,false));
        assert!(channel_ok(&scope(),1,5,ChannelType::Text,Permissions::empty(),false));
        assert!(!channel_ok(&scope(),9,4,ChannelType::Text,v|s,false));
        assert!(channel_ok(&scope(),9,4,ChannelType::Text,v|s,true));
        assert!(!channel_ok(&scope(),9,4,ChannelType::Text,v|s|Permissions::ADMINISTRATOR,true));
        assert!(!channel_ok(&scope(),1,2,ChannelType::Voice,v,false));
        assert!(!channel_ok(&scope(),9,2,ChannelType::Text,v,false));
        assert!(!channel_ok(&scope(),1,4,ChannelType::Text,v|s,true));
        assert!(!channel_ok(&scope(),9,5,ChannelType::Text,v,false));
        assert!(channel_ok(&scope(),9,5,ChannelType::Text,Permissions::empty(),false));
    }
    #[test] fn corrections_delete_duplicate_and_window_reset() {
        let mut w=Window::new(scope());
        w.create(Some(1),2,false,10,"game crashes");w.create(Some(1),2,false,10,"game crashes");
        w.create(Some(1),3,false,11,"game ni lag teruk");
        w.update(None,2,10,Some("motor takleh belok kiri"));w.update(Some(2),3,11,Some("game crashes"));
        w.delete(Some(1),2,[10]);w.create(Some(1),2,false,10,"game crashes");
        assert_eq!(w.rollover().counts,BTreeMap::from([(Topic::Performance,1)]));
        assert_eq!(w.rollover().total(),0);
    }
    #[test] fn reporting_guild_never_intakes_and_small_counts_suppressed() {
        let mut w=Window::new(scope());
        w.create(Some(9),4,false,1,"game crashes");
        w.create(Some(9),2,false,2,"game crashes");
        w.create(Some(1),2,false,3,"game crashes");
        let summary=w.rollover();assert_eq!(summary.total(),1);
        let d=digest(&summary,86400,2,false);
        assert!(d.contains("counts suppressed"));assert!(!d.contains("Crashes / disconnects"));
        let s=Summary{counts:BTreeMap::from([(Topic::Performance,6),(Topic::Steering,1)]),overflow:false};
        let d=digest(&s,86400,2,false);assert!(d.contains("Small category counts"));
        assert!(!d.contains(Topic::Steering.label()));
    }
    #[test] fn bounded_capacity_and_aggregate_report() {
        let mut w=Window::new(scope());
        for id in 1..=MAX_TRACKED as u64 {w.create(Some(1),2,false,id,"game crashes");}
        w.create(Some(1),2,false,MAX_TRACKED as u64+1,"game crashes");
        let s=w.rollover();assert_eq!(s.total(),MAX_TRACKED);assert!(s.overflow);
        let d=digest(&s,86400,2,false);
        assert!(d.contains("1440 minutes"));assert!(d.contains("Capacity reached"));assert!(d.contains("Crashes / disconnects"));
        assert!(!d.contains("game crashes"));assert!(!d.contains("@everyone"));
        assert_eq!(w.rollover().total(),0);
    }
}
