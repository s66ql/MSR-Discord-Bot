use msr_discord_prototype::{Outcome, Scope, State};
use serenity::all::{ChannelId, Context, EventHandler, GatewayIntents, GuildId, Message,
    MessageId, MessageUpdateEvent, Ready};
use serenity::{async_trait, Client};
use std::{env, sync::{Arc, Mutex}, time::Duration};

struct Config {
    token: String,
    scope: Scope,
    content_intent: bool,
    session_seconds: u64,
}
impl Config {
    fn load() -> Result<Self, &'static str> {
        if env::var("MSR_MODE").as_deref() != Ok("private-test") {
            return Err("MSR_MODE must be private-test");
        }
        fn id(k: &str) -> Result<u64, &'static str> {
            env::var(k).ok().and_then(|v| v.parse::<u64>().ok()).filter(|n| *n>0)
                .ok_or("test guild/channel/author IDs must be positive numeric values")
        }
        let token=env::var("DISCORD_BOT_TOKEN").map_err(|_| "missing bot token")?;
        if token.trim().is_empty() || token.chars().any(char::is_whitespace) {
            return Err("invalid token format");
        }
        let content_intent=match env::var("MSR_CONTENT_INTENT").as_deref() {
            Ok("on") => true,
            Ok("off") => false,
            _ => return Err("MSR_CONTENT_INTENT must be on or off"),
        };
        // This live experiment has a bounded session. Use an explicit redeploy
        // to start another; a normal successful finish should not restart.
        let session_seconds=env::var("MSR_SESSION_SECONDS").ok().and_then(|s|s.parse::<u64>().ok())
            .filter(|n| (60..=3600).contains(n)).ok_or("MSR_SESSION_SECONDS must be 60–3600")?;
        Ok(Self { token, scope: Scope { guild:id("MSR_TEST_GUILD_ID")?,
            channel:id("MSR_TEST_CHANNEL_ID")?, author:id("MSR_TEST_AUTHOR_ID")? },
            content_intent, session_seconds })
    }
}
struct Handler {
    state: Arc<Mutex<State>>,
}
impl Handler {
    fn record(&self, operation: impl FnOnce(&mut State)->Outcome) {
        let Ok(mut state)=self.state.lock() else { return; };
        let out=operation(&mut state);
        if out!=Outcome::Ignored {
            let counts=state.summary();
            println!("{} | left={} right={} controls={}",out.label(),counts.left,counts.right,counts.controls);
        }
    }
}

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, _: Context, _: Ready) {
        println!("gateway_ready");
    }
    async fn message(&self, _: Context, m: Message) {
        self.record(|state|state.create(m.guild_id.map(|x|x.get()),m.channel_id.get(),m.author.id.get(),
            m.author.bot,m.id.get(),&m.content));
    }
    async fn message_update(&self, _: Context, _: Option<Message>, _: Option<Message>, event: MessageUpdateEvent) {
        self.record(|state|state.update(event.guild_id.map(|id|id.get()),event.channel_id.get(),
            event.id.get(),event.content.as_deref()));
    }
    async fn message_delete(&self,_: Context,channel: ChannelId, id: MessageId,guild: Option<GuildId>) {
        self.record(|state|state.delete(guild.map(|x|x.get()),channel.get(),[id.get()]));
    }
    async fn message_delete_bulk(&self,_: Context,channel: ChannelId, ids: Vec<MessageId>,guild: Option<GuildId>) {
        self.record(|state|state.delete(guild.map(|x|x.get()),channel.get(),ids.into_iter().map(|x|x.get())));
    }
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    let config=match Config::load() {
        Ok(c)=>c, Err(e)=> { eprintln!("configuration_error: {e}"); std::process::exit(2); }
    };
    let mut intents=GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES;
    if config.content_intent { intents |= GatewayIntents::MESSAGE_CONTENT; }
    println!("private_test_start content_intent={} session_seconds={}",config.content_intent,config.session_seconds);
    let handler=Handler { state:Arc::new(Mutex::new(State::new(config.scope))) };
    let mut client=match Client::builder(&config.token,intents).event_handler(handler).await {
        Ok(c)=>c, Err(_)=>{ eprintln!("client_initialization_failed (check bot token and connectivity)");std::process::exit(3);}
    };
    let manager=client.shard_manager.clone();
    let result = tokio::select! {
        result=client.start()=> {
            if result.is_err() { eprintln!("gateway_failed (check intent approval, token and connectivity)"); 4 } else {0}
        },
        _=tokio::time::sleep(Duration::from_secs(config.session_seconds))=>{println!("test_session_expired");0},
        _=tokio::signal::ctrl_c()=>{println!("test_stopped");0},
    };
    manager.shutdown_all().await;
    println!("private_test_end");
    if result!=0 {std::process::exit(result);}
}

#[cfg(test)]
mod payload_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sdk_deserializes_partial_update_without_content() {
        let event: MessageUpdateEvent = serde_json::from_value(json!({"id":"101","channel_id":"202","guild_id":"303"})).unwrap();
        assert_eq!(event.id.get(),101);
        assert_eq!(event.channel_id.get(),202);
        assert_eq!(event.guild_id.map(|v|v.get()),Some(303));
        assert!(event.content.is_none());
    }

    #[test]
    fn sdk_deserializes_update_with_fixture() {
        let event: MessageUpdateEvent=serde_json::from_value(json!({
            "id":"101","channel_id":"202","content":"MSR-TEST: Left turn stops working after I respawn."
        })).unwrap();
        assert_eq!(event.content.as_deref(),Some("MSR-TEST: Left turn stops working after I respawn."));
        assert!(event.guild_id.is_none());
    }
}
