//! Owner-approved, bounded synthetic pilot only. A selected feedback channel
//! can host consenting testers' demo messages; not production passive monitoring.
//! A dedicated single-guild bot must be configured.
use msr_discord_prototype::complaints::{Outcome, Pilot, Topic};
use serenity::{all::{Channel, ChannelId, ChannelType, Context, CreateAllowedMentions,
    CreateMessage, EventHandler, GatewayIntents, GuildId, Message, MessageId,
    MessageUpdateEvent, PermissionOverwriteType, Permissions, Ready, RoleId},
    async_trait, http::Http, Client};
use std::{collections::{BTreeMap, HashSet}, env, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};
use tokio::sync::Notify;

struct Config { token: String, guild: u64, channels: Vec<u64>, testers: Vec<u64>, report: u64, seconds: u64, feedback_demo: bool }

fn id(value: &str) -> Option<u64> { value.parse().ok().filter(|n| *n > 0) }
fn list(value: &str, limit: usize) -> Option<Vec<u64>> {
    let ids: Vec<u64> = value.split(',').map(|v| id(v.trim())).collect::<Option<_>>()?;
    if ids.is_empty() || ids.len() > limit || ids.iter().copied().collect::<HashSet<_>>().len() != ids.len() {return None;}
    Some(ids)
}
impl Config {
    fn load() -> Result<Self, &'static str> {
        if env::var("MSR_MODE").as_deref() != Ok("complaint-pilot")
            || env::var("MSR_COMPLAINT_PILOT_GATE").as_deref() != Ok("owner-notice-confirmed")
            || env::var("MSR_CONTENT_INTENT").as_deref() != Ok("on") {
            return Err("explicit pilot mode, approval gate and content intent required");
        }
        let get_id = |name: &str| env::var(name).ok().and_then(|v| id(&v))
            .ok_or("missing or invalid pilot ID");
        let token = env::var("DISCORD_BOT_TOKEN").map_err(|_| "missing dedicated bot token")?;
        if token.is_empty() || token.chars().any(char::is_whitespace) {return Err("invalid token format");}
        let guild = get_id("MSR_COMPLAINT_GUILD_ID")?;
        let report = get_id("MSR_COMPLAINT_REPORT_CHANNEL_ID")?;
        let channels = env::var("MSR_COMPLAINT_CHANNEL_IDS").ok()
            .and_then(|v| list(&v, 32)).ok_or("invalid pilot channel list")?;
        let feedback_demo = match env::var("MSR_COMPLAINT_DEMO_SCOPE").as_deref() {
            Ok("feedback-channel") => true,
            Ok("private-pilot") | Err(env::VarError::NotPresent) => false,
            _ => return Err("invalid demo scope"),
        };
        if channels.contains(&report) || (feedback_demo && channels.len() != 1) || (!feedback_demo && channels.len() < 2) {
            return Err("feedback demo requires exactly one intake; private pilot requires at least two; report must be separate");
        }
        let testers = env::var("MSR_COMPLAINT_TESTER_IDS").ok()
            .and_then(|v| list(&v,16)).ok_or("invalid consenting tester list")?;
        let seconds = env::var("MSR_COMPLAINT_SESSION_SECONDS").ok()
            .and_then(|v| v.parse().ok()).filter(|n| (60..=600).contains(n))
            .ok_or("pilot duration must be 60–600 seconds")?;
        Ok(Self { token, guild, channels, testers, report, seconds, feedback_demo })
    }
}
struct Handler { guild: u64, state: Arc<Mutex<Pilot>>, ready: Arc<AtomicBool>, mismatch: Arc<Notify> }
impl Handler {
    fn record(&self, op: impl FnOnce(&mut Pilot)->Outcome) {
        if !self.ready.load(Ordering::Acquire) {return;}
        let Ok(mut s) = self.state.lock() else {return;};
        let result = op(&mut s);
        match result {
            // No raw message content or IDs in logs, and no log on ignored events.
            Outcome::Accepted(t) | Outcome::Updated(t) => println!("complaint_event outcome={:?} topic={:?} total={}",result,t,s.summary().values().sum::<usize>()),
            Outcome::Withdrawn | Outcome::Deleted(_) | Outcome::Capacity => println!("complaint_event outcome={:?} total={}",result,s.summary().values().sum::<usize>()),
            Outcome::Ignored | Outcome::NonComplaint | Outcome::Duplicate => {}
        }
    }
}
#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, _: Context, r: Ready) {
        if r.guilds.len() != 1 || r.guilds[0].id.get() != self.guild {
            self.ready.store(false,Ordering::Release);
            self.mismatch.notify_one();
            return;
        }
        self.ready.store(true,Ordering::Release);
        println!("complaint_pilot_gateway_ready");
    }
    async fn message(&self, _: Context, m: Message) {
        self.record(|s|s.create(m.guild_id.map(|g|g.get()),m.channel_id.get(),m.author.id.get(),m.author.bot,m.id.get(),&m.content));
    }
    async fn message_update(&self, _: Context, _: Option<Message>, _: Option<Message>, e: MessageUpdateEvent) {
        self.record(|s|s.update(e.guild_id.map(|g|g.get()),e.channel_id.get(),e.id.get(),e.content.as_deref()));
    }
    async fn message_delete(&self, _: Context, c: ChannelId,id: MessageId,g: Option<GuildId>) {
        self.record(|s|s.delete(g.map(|g|g.get()),c.get(),[id.get()]));
    }
    async fn message_delete_bulk(&self,_: Context,c: ChannelId,ids: Vec<MessageId>,g: Option<GuildId>) {
        self.record(|s|s.delete(g.map(|g|g.get()),c.get(),ids.into_iter().map(|x|x.get())));
    }
}
fn private_text(channel: &Channel, guild: u64, channel_id: u64) -> bool {
    match channel {
        Channel::Guild(g) => g.id.get() == channel_id && g.guild_id.get() == guild && g.kind == ChannelType::Text
            && g.permission_overwrites.iter().any(|p|
                p.kind == PermissionOverwriteType::Role(RoleId::new(guild))
                && p.deny.contains(Permissions::VIEW_CHANNEL) && !p.allow.contains(Permissions::VIEW_CHANNEL)),
        _ => false,
    }
}
fn guild_text(channel: &Channel, guild: u64, channel_id: u64) -> bool {
    matches!(channel, Channel::Guild(g) if g.id.get() == channel_id && g.guild_id.get() == guild && g.kind == ChannelType::Text)
}
async fn verify(http: &Http, guild: u64, channels: &[u64], report: u64, feedback_demo: bool) -> bool {
    for channel_id in channels.iter().copied().chain([report]) {
        match tokio::time::timeout(Duration::from_secs(10), ChannelId::new(channel_id).to_channel(http)).await {
            Ok(Ok(channel)) if (feedback_demo && channel_id != report && guild_text(&channel,guild,channel_id))
                || private_text(&channel,guild,channel_id) => {},
            _ => return false,
        }
    }
    true
}
fn digest(counts: &BTreeMap<Topic,usize>, seconds: u64) -> String {
    let mut s = format!("**MSR natural-language complaint pilot — synthetic test**\n{} seconds; {} complaint candidates.\n",seconds,counts.values().sum::<usize>());
    for (topic,count) in counts {s.push_str(&format!("- {}: {}\n",topic.label(),count));}
    s.push_str("Fictional tester submissions only. Counts are not verified defects, allegations or unique players. No raw messages, names or IDs.");
    s
}
pub async fn run() -> i32 {
    let cfg = match Config::load() {Ok(c)=>c,Err(e)=>{eprintln!("complaint_pilot_configuration_error: {e}");return 2;}};
    let Some(pilot) = Pilot::new(cfg.guild,&cfg.channels,&cfg.testers,cfg.report) else {return 2;};
    let state = Arc::new(Mutex::new(pilot));
    let ready = Arc::new(AtomicBool::new(false));
    let mismatch = Arc::new(Notify::new());
    let mut client = match Client::builder(&cfg.token,GatewayIntents::GUILDS|GatewayIntents::GUILD_MESSAGES|GatewayIntents::MESSAGE_CONTENT)
        .event_handler(Handler {guild:cfg.guild,state:state.clone(),ready:ready.clone(),mismatch:mismatch.clone()}).await {
            Ok(c)=>c,Err(_)=>{eprintln!("complaint_pilot_client_initialization_failed");return 3;}
        };
    let http=client.http.clone();
    if !verify(&http,cfg.guild,&cfg.channels,cfg.report,cfg.feedback_demo).await {
        eprintln!("complaint_pilot_channel_scope_check_failed");return 5;
    }
    println!("complaint_pilot_channels_verified count={}",cfg.channels.len());
    let manager=client.shard_manager.clone();
    let expired=tokio::select! {
        _=client.start()=>{eprintln!("complaint_pilot_gateway_ended_early");false},
        _=mismatch.notified()=>{eprintln!("complaint_pilot_unapproved_guild_scope");false},
        _=tokio::time::sleep(Duration::from_secs(cfg.seconds))=>{println!("complaint_pilot_session_expired");true},
        _=tokio::signal::ctrl_c()=>{println!("complaint_pilot_stopped");false},
    };
    let was_ready=ready.swap(false,Ordering::AcqRel);
    let counts=match state.lock(){Ok(mut s)=>s.freeze(),Err(_)=>return 6};
    manager.shutdown_all().await;
    if !expired || !was_ready {println!("complaint_pilot_report_skipped");return 4;}
    if !verify(&http,cfg.guild,&cfg.channels,cfg.report,cfg.feedback_demo).await {
        eprintln!("complaint_pilot_channel_scope_changed");return 6;
    }
    let report=digest(&counts,cfg.seconds);
    if report.chars().count()>1900 {return 6;}
    let builder=CreateMessage::new().content(report).allowed_mentions(CreateAllowedMentions::new()
        .all_users(false).all_roles(false).everyone(false).replied_user(false));
    match tokio::time::timeout(Duration::from_secs(15),ChannelId::new(cfg.report).send_message(&*http,builder)).await {
        Ok(Ok(_))=>println!("complaint_pilot_report_sent total={}",counts.values().sum::<usize>()),
        _=>{eprintln!("complaint_pilot_report_send_failed");return 6;}
    }
    println!("complaint_pilot_end");
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test] fn config_id_lists_reject_empty_zero_duplicate_excess() {
        assert_eq!(list("2, 3",2),Some(vec![2,3]));
        for input in ["","0","2,2","2,3,4","2,","abc"] {assert!(list(input,2).is_none());}
    }
    #[test] fn privacy_guard_requires_matching_guild_and_explicit_deny() {
        let channel=|permission_overwrites| serde_json::from_value::<Channel>(json!({
            "id":"200","guild_id":"100","type":0,"name":"pilot","position":0,
            "permission_overwrites":permission_overwrites,"nsfw":false})).unwrap();
        let private=channel(json!([{"id":"100","type":0,"allow":"0","deny":"1024"}]));
        assert!(private_text(&private,100,200));
        assert!(!private_text(&private,99,200));
        let public=channel(json!([]));
        assert!(!private_text(&public,100,200));
        assert!(guild_text(&public,100,200));
        assert!(!guild_text(&public,99,200));
        assert!(!guild_text(&public,100,201));
    }
    #[test] fn digest_only_aggregate_and_fixed_labels() {
        let mut counts=BTreeMap::new();counts.insert(Topic::Performance,2);
        let d=digest(&counts,120);
        assert!(d.contains("2 complaint candidates"));
        assert!(d.contains("Performance / FPS / lag: 2"));
        assert!(!d.contains("@everyone"));
    }
}
