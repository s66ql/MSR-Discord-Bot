//! Phase 3 offline experiment: natural-language game complaint candidates.
//! This module is not connected to Discord. Keep raw text transient and do not
//! activate a wider Gateway scope until the owner and Discord policy review it.
use std::collections::{BTreeMap, HashMap, HashSet};

pub const MAX_COMPLAINTS: usize = 512;
const MAX_TEXT: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Topic {
    Performance, Steering, Crashes, Spawn, Progress, Economy, Controls,
    RaceBalance, Cheating, Content, Multiplayer, NeedsReview,
}
impl Topic {
    pub fn label(self) -> &'static str {
        match self {
            Self::Performance => "Performance / FPS / lag",
            Self::Steering => "Steering / handling",
            Self::Crashes => "Crashes / disconnects",
            Self::Spawn => "Spawn / respawn",
            Self::Progress => "Lost progression / saved data",
            Self::Economy => "Prices / rewards / economy",
            Self::Controls => "Controls / interface",
            Self::RaceBalance => "Race balance / fairness",
            Self::Cheating => "Suspected cheating",
            Self::Content => "Game content / updates",
            Self::Multiplayer => "Multiplayer / matchmaking",
            Self::NeedsReview => "Unclear or mixed game complaint",
        }
    }
}

fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty()).map(str::to_owned).collect()
}
fn any(w: &[String], patterns: &[&str]) -> bool {
    patterns.iter().any(|pattern| {
        let parts: Vec<_> = pattern.split_whitespace().collect();
        !parts.is_empty() && w.windows(parts.len()).any(|window|
            window.iter().zip(parts.iter()).all(|(a,b)| a.as_str() == *b))
    })
}

/// Conservative candidate detection in an explicitly authorized gameplay context.
/// No marker required. Abstain on ordinary chat, resolved/quoted messages,
/// unrelated hardware/app discussion, positive feedback and unsupported language.
/// A label is an engineering triage candidate, not a verified bug or allegation.
pub fn classify_complaint(input: &str) -> Option<Topic> {
    let input = input.trim();
    if input.is_empty() || input.chars().take(MAX_TEXT + 1).count() > MAX_TEXT
        || input.starts_with('>') || input.starts_with('\x60') ||
        input.contains("http://") || input.contains("https://") {
        return None;
    }
    let w = tokens(input);
    if w.is_empty() { return None; }

    // No collection of positive, resolved, quoted or contradictory chatter.
    // Conservative abstention can miss a real complaint in a mixed message.
    if any(&w, &["no lag", "not lagging", "no bug", "no bugs", "not broken",
        "not crashing", "no crash", "works now", "working now", "fixed now",
        "already fixed", "lag fixed", "dah fix", "dah okay", "dah ok",
        "dah boleh", "tak lag", "tidak lag", "udah lancar", "sudah lancar",
        "sudah normal", "udah normal", "sudah bisa", "bukan bug",
        "just kidding", "just joking", "gurau je", "cuma bercanda",
        "someone said", "dia kata", "katanya", "he said", "she said"]) {
        return None;
    }

    let game = any(&w, &["msr","game","gameplay","roblox","race","racing",
        "races","track","tracks","moped","bike","motor","motorbike","motorcycle",
        "motosikal","spawn","respawn","respawning","lobby","matchmaking",
        "in game","dalam game","di game","perlumbaan","balapan","litar","sirkuit"]);
    let off_topic = any(&w, &["discord","wifi","wi fi","router","youtube",
        "netflix","spotify","browser","my pc","my laptop","my phone",
        "internet connection","line rumah"]);
    if off_topic && !game { return None; }

    let negative = any(&w, &["bug","broken","stuck","not working","doesn t work",
        "does not work","can t","cannot","won t","unplayable","failed","error",
        "freezes","freezing","crashes","crashing","crash","disconnects","disconnect",
        "disconnected","laggy","lagging","lag gila","lag teruk","lag banget",
        "fps drop","fps drops","fps turun","fps jatuh","frame drops","low fps",
        "too low","too high","too expensive","overpriced","ridiculous","unfair",
        "unbalanced","overpowered","pay to win","p2w","cheaters everywhere",
        "hackers everywhere","lost","missing","disappeared","reset","boring","sucks",
        "terrible","awful","bad","hate","annoying","slow","no reward","no payout",
        "tak boleh","takleh","x boleh","xleh","tak jalan","x jalan","tak berfungsi",
        "tak dapat","tak masuk","tak keluar","tak respon","tak muncul","rosak","sangkut",
        "tersekat","teruk","terkeluar","terputus","hilang","mahal gila","terlalu mahal",
        "tak adil","tak fair","bosan","sampah","hancur",
        "nggak bisa","gak bisa","ga bisa","tidak bisa","gabisa","nggak jalan",
        "gak jalan","nggak berfungsi","macet","ngelag banget","lag parah",
        "patah patah","gagal","keluar sendiri","force close","mahal banget",
        "nggak adil","gak adil","tidak adil","ke reset","tiba tiba keluar",
        "menyebalkan","jelek banget","parah banget","duit hilang","uang hilang"]);
    if !negative { return None; }

    // Strong game-specific phrases can qualify even when 'game' is implicit.
    let strong = any(&w, &["fps drop","fps drops","fps turun","fps jatuh","frame drops",
        "low fps","lag gila","lag teruk","lag banget","lag parah","ngelag banget",
        "pay to win","p2w","cheaters everywhere","hackers everywhere"]);
    if !game && !strong { return None; }

    let perf = any(&w, &["fps","lag","laggy","lagging","frame drops","framerate",
        "frame rate","stutter","stuttering","freezing","freezes","ngelag","patah patah","ping"]);
    let steering = any(&w, &["steer","steering","handling","turn","turning","belok","membelok"]);
    let crash = any(&w, &["crash","crashes","crashing","disconnect","disconnects","disconnected",
        "force close","terkeluar","terputus","keluar sendiri","tiba tiba keluar"]);
    let spawn = any(&w, &["spawn","respawn","respawning","spawned"]);
    let progress = any(&w, &["progress","saved","save","saving","inventory","garage",
        "data","kemajuan","inventori","simpanan"]);
    let economy = any(&w, &["price","prices","expensive","overpriced","money","cash","coin",
        "coins","reward","rewards","payout","duit","wang","uang","harga","mahal",
        "ganjaran","hadiah","bayaran","koin","pay to win","p2w"]);
    let controls = any(&w, &["control","controls","button","buttons","touch","ui","hud",
        "layout","butang","tombol","kawalan"]);
    let cheating = any(&w, &["cheater","cheaters","cheating","hacker","hackers","speed hack",
        "speedhacks","cheat","curang"]);
    let balance = any(&w, &["unfair","unbalanced","overpowered","too strong",
        "tak adil","tak fair","nggak adil","tidak adil","gak adil","pay to win","p2w"]);
    let content = any(&w, &["update","updates","content","boring","bosan","map","maps","track","tracks"]);
    let multi = any(&w, &["server","servers","matchmaking","lobby","lobbies","multiplayer"]);

    let mut topics = Vec::new();
    if perf { topics.push(Topic::Performance); }
    if steering { topics.push(Topic::Steering); }
    if crash { topics.push(Topic::Crashes); }
    if spawn && topics.is_empty() { topics.push(Topic::Spawn); }
    if progress { topics.push(Topic::Progress); }
    if economy && !progress && !balance { topics.push(Topic::Economy); }
    if controls && !steering { topics.push(Topic::Controls); }
    if cheating { topics.push(Topic::Cheating); }
    if balance && !cheating { topics.push(Topic::RaceBalance); }
    if content && topics.is_empty() { topics.push(Topic::Content); }
    if multi && topics.is_empty() { topics.push(Topic::Multiplayer); }
    Some(if topics.len() == 1 { topics[0] } else { Topic::NeedsReview })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome { Ignored, NonComplaint, Accepted(Topic), Updated(Topic), Withdrawn, Duplicate, Capacity, Deleted(usize) }

/// Private synthetic multi-channel state only. Both explicit channel IDs and
/// consenting tester IDs must be present. Unknown channels, DMs, other guilds,
/// bots and non-testers are rejected before classification. No raw content kept.
pub struct Pilot {
    guild: u64,
    channels: HashSet<u64>,
    testers: HashSet<u64>,
    report: u64,
    entries: HashMap<(u64,u64), Topic>,
    removed: HashSet<(u64,u64)>,
    frozen: bool,
}
impl Pilot {
    pub fn new(guild: u64, channels: &[u64], testers: &[u64], report: u64) -> Option<Self> {
        if guild == 0 || report == 0 || channels.is_empty() || testers.is_empty()
            || channels.contains(&0) || testers.contains(&0) || channels.contains(&report)
            || channels.len() > 32 || testers.len() > 16 { return None; }
        Some(Self { guild, channels: channels.iter().copied().collect(),
            testers: testers.iter().copied().collect(), report, entries: HashMap::new(),
            removed: HashSet::new(), frozen: false })
    }
    fn scope(&self, guild: Option<u64>, channel: u64) -> bool {
        !self.frozen && guild == Some(self.guild) && channel != self.report && self.channels.contains(&channel)
    }
    pub fn create(&mut self, guild: Option<u64>, channel: u64, author: u64,
        is_bot: bool, id: u64, text: &str) -> Outcome {
        let key = (channel,id);
        if !self.scope(guild,channel) || is_bot || !self.testers.contains(&author)
            || id == 0 || self.removed.contains(&key) { return Outcome::Ignored; }
        if self.entries.contains_key(&key) { return Outcome::Duplicate; }
        let Some(topic) = classify_complaint(text) else { return Outcome::NonComplaint; };
        if self.entries.len() + self.removed.len() >= MAX_COMPLAINTS { return Outcome::Capacity; }
        self.entries.insert(key,topic); Outcome::Accepted(topic)
    }
    pub fn update(&mut self, guild: Option<u64>, channel: u64, id: u64,
        text: Option<&str>) -> Outcome {
        // A scoped, previously accepted message key suffices when a partial event omits guild_id.
        if self.frozen || guild.is_some_and(|g| g != self.guild) || !self.channels.contains(&channel) { return Outcome::Ignored; }
        let key = (channel,id);
        let Some(old) = self.entries.get(&key).copied() else { return Outcome::Ignored; };
        let Some(text) = text else { return Outcome::Ignored; };
        match classify_complaint(text) {
            Some(topic) if topic != old => { self.entries.insert(key,topic); Outcome::Updated(topic) },
            Some(_) => Outcome::Duplicate,
            None => { self.entries.remove(&key); self.removed.insert(key); Outcome::Withdrawn },
        }
    }
    pub fn delete(&mut self, guild: Option<u64>, channel: u64,
        ids: impl IntoIterator<Item=u64>) -> Outcome {
        if self.frozen || guild.is_some_and(|g| g != self.guild) || !self.channels.contains(&channel) { return Outcome::Ignored; }
        let mut n = 0;
        for id in ids {
            let key = (channel,id);
            if self.entries.remove(&key).is_some() { self.removed.insert(key); n += 1; }
        }
        if n == 0 { Outcome::Ignored } else { Outcome::Deleted(n) }
    }
    pub fn freeze(&mut self) -> BTreeMap<Topic,usize> {
        self.frozen = true; self.summary()
    }
    pub fn summary(&self) -> BTreeMap<Topic,usize> {
        let mut out = BTreeMap::new();
        for topic in self.entries.values() { *out.entry(*topic).or_insert(0) += 1; }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn detects_natural_complaints() {
        use Topic::*;
        let cases = [
            ("My moped can't turn left after respawn", Steering),
            ("lepas respawn motor takleh belok kiri", Steering),
            ("abis respawn motor nggak bisa belok kanan", Steering),
            ("FPS drops every time I join a race", Performance),
            ("lag gila", Performance),
            ("game ni lag teruk", Performance),
            ("FPS turun banget waktu balapan", Performance),
            ("the game crashes whenever a race starts", Crashes),
            ("game selalu terkeluar lepas join lobby", Crashes),
            ("game force close tiap balapan", Crashes),
            ("my bike spawn is broken", Spawn),
            ("motor tak muncul lepas spawn", Spawn),
            ("motor nggak bisa muncul habis respawn", Spawn),
            ("my garage progress reset in MSR", Progress),
            ("data garage hilang dalam game", Progress),
            ("inventori motor hilang di game", Progress),
            ("race rewards are too low", Economy),
            ("harga motor mahal gila", Economy),
            ("harga motor mahal banget", Economy),
            ("the touch buttons are broken in game", Controls),
            ("butang kawalan game tak respon", Controls),
            ("tombol motor nggak jalan", Controls),
            ("the race is unfair", RaceBalance),
            ("race ni tak adil", RaceBalance),
            ("balapan nggak adil", RaceBalance),
            ("cheaters everywhere in the race", Cheating),
            ("this game is boring", Content),
            ("map game ni bosan", Content),
            ("update game jelek banget", Content),
            ("MSR matchmaking is broken", Multiplayer),
            ("lobby game tak masuk", Multiplayer),
            ("lobby game nggak jalan", Multiplayer),
            ("game ni sampah", NeedsReview),
            ("game crashes and FPS drops", NeedsReview),
        ];
        for (msg,expected) in cases {
            assert_eq!(classify_complaint(msg), Some(expected), "synthetic fixture: {msg}");
        }
    }
    #[test] fn ignores_chat_suggestions_praise_and_resolved_or_unrelated() {
        let cases = [
            "", "hello guys", "jom race", "nice motor bro", "good game",
            "best game ever", "I love this bike", "tambah motor baru please",
            "can we get new skins", "what is the race reward", "where is spawn",
            "fps berapa bro", "my WiFi is laggy", "Discord lag gila",
            "my laptop FPS drops", "the game has no lag now",
            "game lag fixed", "motor dah boleh belok kiri",
            "game dah okay", "game sudah normal", "game udah lancar",
            "MSR bukan bug", "game crashes just kidding",
            "dia kata game sampah", "> game sucks", "https://example.com game sucks",
            "moped is not broken", "the race was fun", "aku nak makan",
            "new update is out",
        ];
        for msg in cases { assert_eq!(classify_complaint(msg),None,"synthetic fixture: {msg}"); }
        assert_eq!(classify_complaint(&"x".repeat(MAX_TEXT+1)),None);
    }
    fn pilot() -> Pilot { Pilot::new(1,&[2,3],&[10],4).unwrap() }
    #[test] fn explicit_multi_channel_scope_no_normal_chat() {
        let mut p = pilot();
        assert_eq!(p.create(Some(1),2,10,false,5,"game crashes"),Outcome::Accepted(Topic::Crashes));
        assert_eq!(p.create(Some(1),3,10,false,6,"FPS drops"),Outcome::Accepted(Topic::Performance));
        for (g,c,a,b) in [(None,2,10,false),(Some(9),2,10,false),
            (Some(1),4,10,false),(Some(1),5,10,false),(Some(1),2,9,false),(Some(1),2,10,true)] {
            assert_eq!(p.create(g,c,a,b,100,"game crashes"),Outcome::Ignored);
        }
        assert_eq!(p.create(Some(1),2,10,false,7,"hi"),Outcome::NonComplaint);
        assert_eq!(p.summary().values().sum::<usize>(),2);
    }
    #[test] fn edits_deletes_dedup_freeze_and_cross_channel_isolation() {
        let mut p = pilot();
        p.create(Some(1),2,10,false,5,"game crashes");
        assert_eq!(p.create(Some(1),2,10,false,5,"game crashes"),Outcome::Duplicate);
        assert_eq!(p.update(Some(1),3,5,Some("FPS drops")),Outcome::Ignored);
        assert_eq!(p.update(None,2,5,Some("FPS drops")),Outcome::Updated(Topic::Performance));
        assert_eq!(p.update(Some(1),2,5,Some("game works now")),Outcome::Withdrawn);
        assert_eq!(p.create(Some(1),2,10,false,5,"game crashes"),Outcome::Ignored);
        p.create(Some(1),3,10,false,6,"game crashes");
        assert_eq!(p.delete(Some(1),2,[6]),Outcome::Ignored);
        assert_eq!(p.delete(None,3,[6]),Outcome::Deleted(1));
        let s=p.freeze();
        assert!(s.is_empty());
        assert_eq!(p.create(Some(1),2,10,false,8,"game crashes"),Outcome::Ignored);
    }
    #[test] fn bounded_state_and_fail_closed_configuration() {
        assert!(Pilot::new(0,&[2],&[10],4).is_none());
        assert!(Pilot::new(1,&[],&[10],4).is_none());
        assert!(Pilot::new(1,&[2],&[],4).is_none());
        assert!(Pilot::new(1,&[2,4],&[10],4).is_none());
        let mut p=pilot();
        for id in 1..=MAX_COMPLAINTS as u64 { p.create(Some(1),2,10,false,id,"game crashes"); }
        p.delete(Some(1),2,[1]);
        assert_eq!(p.create(Some(1),3,10,false,9999,"game crashes"),Outcome::Capacity);
        assert_eq!(p.entries.len()+p.removed.len(),MAX_COMPLAINTS);
    }
}
