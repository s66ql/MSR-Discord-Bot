mod feedback_runtime;
mod complaint_runtime;
mod live_runtime;
use msr_discord_prototype::{Outcome, Scope, State, Summary, Fixture};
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
    fn load() -> Result<Self, &'static str> { Self::load_for("private-test") }
    fn load_for(mode:&str) -> Result<Self, &'static str> {
        if env::var("MSR_MODE").as_deref() != Ok(mode) {
            return Err("MSR_MODE not selected for this test");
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

// One-shot runtime smoke test; no token, Discord connection or real data.
fn offline_smoke() {
    let mut state = State::new(Scope { guild: 1, channel: 2, author: 3 });
    let fixtures = [
        ("MSR-TEST: Left turn stops working after I respawn.", Fixture::LeftEn),
        ("MSR-TEST: Lepas respawn, motor tak boleh belok kiri.", Fixture::LeftMs),
        ("MSR-TEST: Habis respawn, tombol belok kiri nggak jalan.", Fixture::LeftId),
        ("MSR-TEST: Right turn stops working after I respawn.", Fixture::RightEn),
        ("MSR-TEST: Please let me move the touch controls.", Fixture::MoveControls),
    ];
    println!("offline_smoke_start (synthetic; no Discord connection)");
    for (i, (message, expected)) in fixtures.iter().enumerate() {
        let outcome = state.create(Some(1), 2, 3, false, 10 + i as u64, message);
        assert_eq!(outcome, Outcome::Created(*expected));
        let s = state.summary();
        println!("{} | left={} right={} controls={}", outcome.label(), s.left, s.right, s.controls);
    }
    assert_eq!(state.summary(), Summary { left: 3, right: 1, controls: 1 });
    assert_eq!(state.update(Some(1), 2, 10, Some(fixtures[3].0)), Outcome::Updated(Fixture::RightEn));
    assert_eq!(state.summary(), Summary { left: 2, right: 2, controls: 1 });
    assert_eq!(state.delete(Some(1), 2, [10]), Outcome::Deleted(1));
    assert_eq!(state.summary(), Summary { left: 2, right: 1, controls: 1 });
    assert_eq!(state.create(Some(1), 9, 3, false, 99, fixtures[0].0), Outcome::Ignored);
    assert_eq!(state.create(Some(1), 2, 3, false, 99, ""), Outcome::ContentMissing);
    assert_eq!(state.create(Some(1), 2, 3, false, 99, "invented nonfixture"), Outcome::NonFixture);
    println!("offline_smoke_pass left=2 right=1 controls=1; exits without network");
}

fn feedback_smoke() {
    use msr_discord_prototype::feedback::{FeedbackState,Event,Kind};
    let mut s=FeedbackState::new(Scope {guild:1,channel:2,author:3});
    for (i,text) in [
        "feedback: cannot turn left after respawn",
        "bug: lepas spawn motor tak boleh belok kiri",
        "masukan: habis respawn motor tidak bisa belok kanan",
        "feedback: fps drop and game stutter",
        "cadangan: tambah kawalan yang boleh ubah",
        "feedback: maybe it was fixed"
    ].into_iter().enumerate() {
        assert!(matches!(s.create(Some(1),2,3,false,1+i as u64,text),Event::Accepted(_)));
    }
    let sum=s.summary();
    assert_eq!((sum.bugs,sum.suggestions,sum.review),(4,1,1));
    assert!(matches!(s.update(Some(1),2,1,Some("bug: right steering broken after respawn")),Event::Updated(l) if l.kind==Kind::Bug));
    assert_eq!(s.delete(Some(1),2,[1]),Event::Deleted(1));
    let sum=s.freeze();
    assert_eq!((sum.bugs,sum.suggestions,sum.review),(3,1,1));
    assert!(sum.digest(180).contains("Reports: 5"));
    println!("feedback_smoke_pass bugs=3 suggestions=1 review=1 total=5 (no network)");
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    if env::var("MSR_MODE").as_deref() == Ok("complaint-live") {
        let code=live_runtime::run().await;
        if code!=0 {std::process::exit(code);}
        return;
    }
    if env::var("MSR_MODE").as_deref() == Ok("complaint-live-smoke") {
        live_runtime::smoke();
        return;
    }
    if env::var("MSR_MODE").as_deref() == Ok("complaint-pilot") {
        let code=complaint_runtime::run().await;
        if code!=0 {std::process::exit(code);}
        return;
    }
    if env::var("MSR_MODE").as_deref() == Ok("complaint-smoke") {
        use msr_discord_prototype::complaints::{Pilot,Outcome,Topic};
        let mut s=Pilot::new(1,&[2,3],&[10],4).expect("synthetic scope");
        assert_eq!(s.create(Some(1),2,10,false,1,"game ni lag teruk"),Outcome::Accepted(Topic::Performance));
        assert_eq!(s.create(Some(1),3,10,false,2,"motor takleh belok kiri"),Outcome::Accepted(Topic::Steering));
        assert_eq!(s.create(Some(1),3,10,false,3,"jom race bro"),Outcome::NonComplaint);
        assert_eq!(s.create(Some(1),4,10,false,4,"game crashes"),Outcome::Ignored);
        assert_eq!(s.freeze().values().sum::<usize>(),2);
        println!("complaint_smoke_pass total=2 channels=2 (synthetic; no network)");
        return;
    }
    if env::var("MSR_MODE").as_deref() == Ok("offline-smoke") {
        offline_smoke();
        return;
    }
    if env::var("MSR_MODE").as_deref() == Ok("feedback-test") {
        let code=feedback_runtime::run().await;
        if code!=0 {std::process::exit(code);}
        return;
    }
    if env::var("MSR_MODE").as_deref() == Ok("feedback-smoke") {
        feedback_smoke();
        return;
    }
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
