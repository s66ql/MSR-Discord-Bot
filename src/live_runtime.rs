//! Actual, owner-approved feedback-channel complaint summarization.
//! No history reads, raw message storage, user profiles, external AI, or broad ingestion.
use msr_discord_prototype::complaints::{classify_complaint, Topic};
use serenity::{all::{ChannelId, ChannelType, Context, CreateAllowedMentions, CreateMessage,
    EventHandler, GatewayIntents, GuildId, Message, MessageId, MessageUpdateEvent,
    PermissionOverwriteType, Permissions, Ready, RoleId}, async_trait, http::Http, Client};
use std::{collections::{BTreeMap, HashMap, HashSet}, env, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};
use tokio::{sync::Notify, time::{Instant, MissedTickBehavior}};

const MAX_TRACKED: usize = 16_384;
const AUDIT_SECONDS: u64 = 300;
#[derive(Clone, Debug)]
struct Scope { guild: u64, channels: HashSet<u64>, report: u64 }
impl Scope {
    fn new(guild: u64, channels: Vec<u64>, report: u64) -> Option<Self> {
        let n=channels.len();
        let channels:HashSet<_>=channels.into_iter().collect();
        if guild==0 || report==0 || n==0 || n>32 || channels.len()!=n
            || channels.contains(&0) || channels.contains(&report) {return None;}
        Some(Self {guild,channels,report})
    }
    fn accepts(&self, guild: Option<u64>, channel:u64) -> bool {
        guild==Some(self.guild) && self.channels.contains(&channel) && channel!=self.report
    }
}
struct Config { token:String, scope:Scope, report_seconds:u64, max_hours:u64 }
fn positive(v:&str)->Option<u64> {v.parse().ok().filter(|n|*n>0)}
fn id_list(v:&str)->Option<Vec<u64>> {v.split(',').map(|v|positive(v.trim())).collect()}
fn bounded(v:Result<String,env::VarError>, default:u64, min:u64,max:u64)->Option<u64>{
    match v {Err(env::VarError::NotPresent)=>Some(default),Ok(s)=>s.parse().ok().filter(|n| (min..=max).contains(n)),_=>None}
}
impl Config {
    fn load()->Result<Self,&'static str> {
        if env::var("MSR_MODE").as_deref()!=Ok("complaint-live")
            || env::var("MSR_CONTENT_INTENT").as_deref()!=Ok("on")
            || env::var("MSR_COMPLAINT_LIVE_GATE").as_deref()!=Ok("owner-notice-posted") {
            return Err("explicit live mode, content intent and posted-notice gate required");
        }
        let token=env::var("DISCORD_BOT_TOKEN").map_err(|_|"missing dedicated bot token")?;
        if token.is_empty() || token.chars().any(char::is_whitespace) {return Err("invalid bot token format");}
        let get_id=|k:&str|env::var(k).ok().and_then(|s|positive(&s)).ok_or("missing or invalid Discord scope ID");
        let channels=env::var("MSR_COMPLAINT_CHANNEL_IDS").ok().and_then(|s|id_list(&s)).ok_or("invalid approved channel list")?;
        let scope=Scope::new(get_id("MSR_COMPLAINT_GUILD_ID")?,channels,get_id("MSR_COMPLAINT_REPORT_CHANNEL_ID")?)
            .ok_or("distinct approved channels and report required")?;
        let report_seconds=bounded(env::var("MSR_LIVE_REPORT_SECONDS"),86400,300,86400).ok_or("report interval must be 300–86400 seconds")?;
        // 24-hour cap by default protects a free trial. 0 means continuous, only
        // after the operator explicitly checks hosting limits. Other values 1–168h.
        let max_hours=bounded(env::var("MSR_LIVE_MAX_HOURS"),24,0,168).ok_or("max hours must be 0–168")?;
        Ok(Self {token,scope,report_seconds,max_hours})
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
    let mut out=format!("**MSR Feedback Analyst — {} complaint report**\nWindow: {} minutes | Approved channels: {}\n**Complaint candidates: {}**\n",caption,seconds/60,channels,s.total());
    let mut items:Vec<_>=s.counts.iter().collect();
    items.sort_by(|(a,ac),(b,bc)|bc.cmp(ac).then(a.cmp(b)));
    for (topic,count) in items {out.push_str(&format!("- {}: {}\n",topic.label(),count));}
    if s.total()==0 {out.push_str("No complaint candidates detected in this window.\n");}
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
        if r.guilds.len()!=1 || r.guilds[0].id.get()!=self.scope.guild {
            self.gateway_ready.store(false,Ordering::Release);self.mismatch.notify_one();return;
        }
        self.gateway_ready.store(true,Ordering::Release);self.ready_evt.notify_one();
        println!("complaint_live_gateway_ready");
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
fn channel_ok(scope:&Scope,id:u64,kind:ChannelType,perms:Permissions,private:bool)->bool {
    if scope.channels.contains(&id) {
        return kind==ChannelType::Text && perms.contains(Permissions::VIEW_CHANNEL)
            && !perms.intersects(intake_forbidden());
    }
    if id==scope.report {
        return kind==ChannelType::Text && private
            && perms.contains(Permissions::VIEW_CHANNEL|Permissions::SEND_MESSAGES)
            && !perms.intersects(report_forbidden());
    }
    // Categories expose only metadata, not message streams; non-approved actual channels cannot be visible.
    kind==ChannelType::Category || !perms.contains(Permissions::VIEW_CHANNEL)
}
async fn audit(http:&Http,scope:&Scope)->Result<(),&'static str> {
    let guild_id=GuildId::new(scope.guild);
    let me=http.get_current_user().await.map_err(|_|"bot_identity_unavailable")?;
    if !me.bot {return Err("not_a_bot");}
    let guild=guild_id.to_partial_guild(http).await.map_err(|_|"guild_unavailable")?;
    let bot=guild_id.member(http,me.id).await.map_err(|_|"bot_membership_unavailable")?;
    if guild.member_permissions(&bot).intersects(forbidden_management()) {return Err("overbroad_guild_permissions");}
    let channels=guild_id.channels(http).await.map_err(|_|"channel_acl_list_unavailable")?;
    let mut required=scope.channels.len()+1;
    for c in channels.values() {
        let id=c.id.get();
        let perms=guild.user_permissions_in(c,&bot);
        let private=c.permission_overwrites.iter().any(|p|
            p.kind==PermissionOverwriteType::Role(RoleId::new(scope.guild))
            && p.deny.contains(Permissions::VIEW_CHANNEL) && !p.allow.contains(Permissions::VIEW_CHANNEL));
        if !channel_ok(scope,id,c.kind,perms,private) {return Err("channel_permissions_outside_approved_scope");}
        if scope.channels.contains(&id)||id==scope.report {required-=1;}
    }
    if required!=0 {return Err("approved_channel_missing");}
    Ok(())
}
async fn audit_bounded(http:&Http,scope:&Scope)->Result<(),&'static str> {
    tokio::time::timeout(Duration::from_secs(30),audit(http,scope)).await.map_err(|_|"permission_audit_timeout")?
}
async fn check_scope(http:&Http,scope:&Scope,ok:&AtomicBool)->bool {
    ok.store(false,Ordering::Release);
    match audit_bounded(http,scope).await {
        Ok(())=>{ok.store(true,Ordering::Release);true},
        Err(e)=>{eprintln!("complaint_live_permission_check_failed: {e}");false}
    }
}
async fn post_report(http:&Http,cfg:&Config,state:&Mutex<Window>,ok:&AtomicBool,seconds:u64,final_report:bool)->bool {
    if !check_scope(http,&cfg.scope,ok).await{return false;}
    let s=match state.lock(){Ok(mut w)=>w.rollover(),Err(_)=>return false};
    let content=digest(&s,seconds,cfg.scope.channels.len(),final_report);
    if content.chars().count()>1900 {return false;}
    let message=CreateMessage::new().content(content).allowed_mentions(CreateAllowedMentions::new()
        .all_users(false).all_roles(false).everyone(false).replied_user(false));
    match tokio::time::timeout(Duration::from_secs(15),ChannelId::new(cfg.scope.report).send_message(http,message)).await {
        Ok(Ok(_))=>{println!("complaint_live_report_sent total={} final={}",s.total(),final_report);true},
        _=>{eprintln!("complaint_live_report_send_failed");false}
    }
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
                if !check_scope(http,&cfg.scope,scope_ok).await{return 5;}
            }
        }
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
    if !check_scope(&http,&cfg.scope,&ok).await{return 5;}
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
    let mut w=Window::new(Scope::new(1,vec![2,3],4).unwrap());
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
    fn scope()->Scope{Scope::new(1,vec![2,3],4).unwrap()}
    #[test] fn live_smoke() {smoke();}
    #[test] fn scope_validation() {
        for (g,c,r) in [(0,vec![2],4),(1,vec![],4),(1,vec![2,2],4),(1,vec![2,4],4),(1,vec![0],4),(1,vec![2],0)] {
            assert!(Scope::new(g,c,r).is_none());
        }
        assert!(!scope().accepts(None,2));assert!(!scope().accepts(Some(1),4));assert!(!scope().accepts(Some(2),2));
        assert!(Scope::new(1,vec![2],4).is_some());
    }
    #[test] fn no_broad_or_write_permissions() {
        let v=Permissions::VIEW_CHANNEL;let s=Permissions::SEND_MESSAGES;
        assert!(channel_ok(&scope(),2,ChannelType::Text,v,false));
        assert!(!channel_ok(&scope(),2,ChannelType::Text,v|s,false));
        assert!(!channel_ok(&scope(),2,ChannelType::Text,v|Permissions::READ_MESSAGE_HISTORY,false));
        assert!(!channel_ok(&scope(),5,ChannelType::Text,v,false));
        assert!(channel_ok(&scope(),5,ChannelType::Text,Permissions::empty(),false));
        assert!(!channel_ok(&scope(),4,ChannelType::Text,v|s,false));
        assert!(channel_ok(&scope(),4,ChannelType::Text,v|s,true));
        assert!(!channel_ok(&scope(),4,ChannelType::Text,v|s|Permissions::ADMINISTRATOR,true));
        assert!(!channel_ok(&scope(),2,ChannelType::Voice,v,false));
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
