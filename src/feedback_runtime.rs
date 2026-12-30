//! Phase 2 private pilot: only a marked submission from the configured consenting
//! tester, and at most one aggregate digest in a distinct private text channel.
use crate::Config;
use msr_discord_prototype::feedback::{Event, FeedbackState};
use serenity::all::{Channel, ChannelId, ChannelType, Context, CreateAllowedMentions, CreateMessage,
    EventHandler, GatewayIntents, GuildId, Message, MessageId, MessageUpdateEvent, PermissionOverwriteType,
    Permissions, Ready, RoleId};
use serenity::{async_trait, http::Http, Client};
use std::{env, sync::{Arc, Mutex, atomic::{AtomicBool,Ordering}}, time::Duration};

struct Handler {
    state: Arc<Mutex<FeedbackState>>,
    ready: Arc<AtomicBool>,
}
impl Handler {
    fn record(&self, operation:impl FnOnce(&mut FeedbackState)->Event) {
        // No intake before Gateway readiness; frozen state rejects late callbacks.
        if !self.ready.load(Ordering::Acquire) {return;}
        let Ok(mut state)=self.state.lock() else {return;};
        let event=operation(&mut state);
        if event!=Event::Ignored {
            let s=state.summary();
            println!("{} | bugs={} suggestions={} review={} total={}",event.log(),s.bugs,s.suggestions,s.review,s.total());
        }
    }
}
#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self,_:Context,_:Ready) {
        self.ready.store(true,Ordering::Release);
        println!("feedback_gateway_ready");
    }
    async fn message(&self,_:Context,m:Message) {
        self.record(|state|state.create(m.guild_id.map(|x|x.get()),m.channel_id.get(),m.author.id.get(),m.author.bot,m.id.get(),&m.content));
    }
    async fn message_update(&self,_:Context,_:Option<Message>,_:Option<Message>,event:MessageUpdateEvent) {
        self.record(|state|state.update(event.guild_id.map(|id|id.get()),event.channel_id.get(),event.id.get(),event.content.as_deref()));
    }
    async fn message_delete(&self,_:Context,channel:ChannelId,id:MessageId,guild:Option<GuildId>) {
        self.record(|state|state.delete(guild.map(|x|x.get()),channel.get(),[id.get()]));
    }
    async fn message_delete_bulk(&self,_:Context,channel:ChannelId,ids:Vec<MessageId>,guild:Option<GuildId>) {
        self.record(|state|state.delete(guild.map(|x|x.get()),channel.get(),ids.into_iter().map(|x|x.get())));
    }
}

fn report_id(intake:u64)->Result<u64,&'static str> {
    env::var("MSR_REPORT_CHANNEL_ID").ok().and_then(|v|v.parse::<u64>().ok())
        .filter(|v|*v>0 && *v!=intake).ok_or("report channel must be a distinct positive numeric ID")
}

/// A useful fail-closed guard, not a complete ACL audit. The owner must
/// still confirm all individual and role overwrites and staff privacy.
fn private_text(channel:&Channel,guild:u64,id:u64)->bool {
    match channel {
        Channel::Guild(g) => g.id.get()==id && g.guild_id.get()==guild && g.kind==ChannelType::Text &&
            g.permission_overwrites.iter().any(|p|
                p.kind==PermissionOverwriteType::Role(RoleId::new(guild)) &&
                p.deny.contains(Permissions::VIEW_CHANNEL) && !p.allow.contains(Permissions::VIEW_CHANNEL)),
        _=>false,
    }
}
async fn verify(http:&Http,guild:u64,id:u64)->bool {
    match tokio::time::timeout(Duration::from_secs(12),ChannelId::new(id).to_channel(http)).await {
        Ok(Ok(channel))=>private_text(&channel,guild,id), _=>false,
    }
}

pub async fn run() -> i32 {
    let config=match Config::load_for("feedback-test") {
        Ok(c)=>c, Err(e)=>{eprintln!("feedback_configuration_error: {e}");return 2;}
    };
    if !config.content_intent {eprintln!("feedback_configuration_error: feedback-test requires intent on");return 2;}
    let report=match report_id(config.scope.channel){Ok(id)=>id,Err(e)=>{eprintln!("feedback_configuration_error: {e}");return 2;}};
    let scope=config.scope;
    let state=Arc::new(Mutex::new(FeedbackState::new(scope)));
    let ready=Arc::new(AtomicBool::new(false));
    let mut client=match Client::builder(&config.token,GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT)
        .event_handler(Handler{state:state.clone(),ready:ready.clone()}).await {
            Ok(c)=>c,Err(_)=>{eprintln!("feedback_client_initialization_failed");return 3;}
        };
    let http=client.http.clone();
    if !verify(&http,scope.guild,scope.channel).await || !verify(&http,scope.guild,report).await {
        eprintln!("feedback_private_channel_check_failed");return 5;
    }
    println!("feedback_private_channels_verified");
    println!("feedback_test_start session_seconds={}",config.session_seconds);
    let manager=client.shard_manager.clone();
    let (code,expired)=tokio::select! {
        result=client.start()=> {
            if result.is_err(){eprintln!("feedback_gateway_failed");(4,false)}
            else {println!("feedback_gateway_ended_early");(4,false)}
        },
        _=tokio::time::sleep(Duration::from_secs(config.session_seconds))=>{println!("feedback_session_expired");(0,true)},
        _=tokio::signal::ctrl_c()=>{println!("feedback_test_stopped");(0,false)}
    };
    // Prevent even late callbacks from altering the report snapshot.
    let had_ready=ready.swap(false,Ordering::AcqRel);
    let summary=match state.lock(){Ok(mut s)=>s.freeze(),Err(_)=>{eprintln!("feedback_state_unavailable");manager.shutdown_all().await;return 6;}};
    manager.shutdown_all().await;
    // Only normal completion, after actual Gateway readiness, may post a digest.
    if !expired || !had_ready {println!("feedback_report_skipped_incomplete_session");return if expired {4}else{code};}
    // Check output channel identity/privacy again in case it changed during the run.
    if !verify(&http,scope.guild,report).await {eprintln!("feedback_report_target_changed_or_unavailable");return 6;}
    let digest=summary.digest(config.session_seconds);
    if digest.chars().count()>1900 {eprintln!("feedback_report_size_guard");return 6;}
    let builder=CreateMessage::new().content(digest).allowed_mentions(CreateAllowedMentions::new()
        .all_users(false).all_roles(false).everyone(false).replied_user(false));
    match tokio::time::timeout(Duration::from_secs(15),ChannelId::new(report).send_message(&*http,builder)).await {
        Ok(Ok(_))=>println!("feedback_report_sent | bugs={} suggestions={} review={} total={}",summary.bugs,summary.suggestions,summary.review,summary.total()),
        _=>{eprintln!("feedback_report_send_failed (check permissions; no retry)");return 6;}
    }
    println!("feedback_test_end");
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn channel(id:&str,guild:&str,kind:u8,overwrites:serde_json::Value)->Channel {
        serde_json::from_value(json!({"id":id,"guild_id":guild,"type":kind,"name":"test",
            "position":0,"permission_overwrites":overwrites,"nsfw":false})).unwrap()
    }
    #[test] fn requires_exact_private_guild_text_channel() {
        let deny=json!([{"id":"100","type":0,"allow":"0","deny":"1024"}]);
        let good=channel("200","100",0,deny.clone());
        assert!(private_text(&good,100,200));
        assert!(!private_text(&good,999,200));assert!(!private_text(&good,100,999));
        let public=channel("200","100",0,json!([]));assert!(!private_text(&public,100,200));
        let wrong_role=channel("200","100",0,json!([{"id":"999","type":0,"allow":"0","deny":"1024"}]));
        assert!(!private_text(&wrong_role,100,200));
        let inconsistent=channel("200","100",0,json!([{"id":"100","type":0,"allow":"1024","deny":"1024"}]));
        assert!(!private_text(&inconsistent,100,200));
    }
}
