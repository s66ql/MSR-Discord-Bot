//! Opt-in, local, bounded feedback analysis. No text, author history or model API.
//! The labels are engineering heuristics, not verified diagnoses.
use crate::Scope;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const MAX_FEEDBACK: usize = 512;
const MAX_BODY_CHARS: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind { Bug, Suggestion, Review }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Topic {
    LeftAfterRespawn, RightAfterRespawn, Steering, Performance, CrashDisconnect,
    Spawn, ProgressLoss, Economy, Controls, Bikes, Map, Multiplayer, Unclear,
}
impl Topic {
    pub fn label(self) -> &'static str {
        match self {
            Self::LeftAfterRespawn => "Left steering after respawn",
            Self::RightAfterRespawn => "Right steering after respawn",
            Self::Steering => "Steering / handling",
            Self::Performance => "Performance / FPS / lag",
            Self::CrashDisconnect => "Crashes / disconnects",
            Self::Spawn => "Spawn / respawn",
            Self::ProgressLoss => "Progress / saved data",
            Self::Economy => "Rewards / economy",
            Self::Controls => "Controls / interface",
            Self::Bikes => "Bikes / customization",
            Self::Map => "Maps / tracks",
            Self::Multiplayer => "Multiplayer / races",
            Self::Unclear => "Needs staff review",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Label { pub kind: Kind, pub topic: Topic }
const REVIEW: Label = Label { kind: Kind::Review, topic: Topic::Unclear };

fn tokens(input: &str) -> Vec<String> {
    input.to_lowercase().split(|c: char| !c.is_alphanumeric())
        .filter(|x| !x.is_empty()).map(str::to_owned).collect()
}
fn has(words: &[String], pattern: &str) -> bool {
    let p: Vec<_> = pattern.split_whitespace().collect();
    !p.is_empty() && words.windows(p.len()).any(|w| w.iter().zip(&p).all(|(a,b)| a.as_str() == *b))
}
fn any(words: &[String], patterns: &[&str]) -> bool {
    patterns.iter().any(|p| has(words, p))
}

/// Only a clearly marked, author's own submission is eligible.
/// Ordinary chat, commands, empty input and overlong input are not analyzed.
pub fn classify(input: &str) -> Option<Label> {
    // Discord messages are bounded, but enforce our own processing limit.
    if input.chars().take(MAX_BODY_CHARS+40).count() >= MAX_BODY_CHARS+40 { return None; }
    let (prefix, body) = input.split_once(':')?;
    let explicit = match prefix.trim().to_ascii_lowercase().as_str() {
        "bug" | "lapor bug" | "laporan bug" => Some(Kind::Bug),
        "suggestion" | "cadangan" | "saran" | "usulan" => Some(Kind::Suggestion),
        "feedback" | "maklum balas" | "masukan" => None,
        _ => return None,
    };
    let body = body.trim();
    if body.is_empty() || body.chars().count() > MAX_BODY_CHARS { return None; }
    let w = tokens(body);
    if w.is_empty() { return None; }

    // Conservative guards for corrections, uncertainty, mixed intent and negation.
    if any(&w, &["fixed", "works now", "working now", "no longer", "not broken",
        "no lag", "no crash", "not lagging", "dah okay", "dah ok", "dah boleh",
        "sudah bisa", "sudah normal", "udah normal", "sudah lancar", "tak lag",
        "tidak lag", "jangan tambah", "don t add", "do not add", "not sure",
        "maybe", "mungkin", "bukan bug"]) { return Some(REVIEW); }

    let buggy = any(&w, &["bug","broken","stuck","stops working","not working","doesn t work",
        "does not work","can t","cannot","won t","unable","fails","failed","error","crash",
        "crashes","disconnect","disconnected","freeze","freezes","freezing","lag","laggy",
        "stutter","fps drop","frame drops","lost","missing","disappeared","reset",
        "tak boleh","tak jalan","tak berfungsi","tak dapat","tak masuk","tak dapat belok",
        "hilang","rosak","sangkut","tersekat","tersangkut","terkeluar","terputus",
        "patah","tersekat","tak respon","tak muncul","tak dapat","nggak bisa","gak bisa",
        "ga bisa","tidak bisa","tidak berfungsi","nggak jalan","gak jalan","nggak berfungsi",
        "macet","ngelag","patah patah","hilang","bengong","gagal","ke reset","keluar sendiri",
        "fps jatuh","fps turun","ketinggalan","terlambat","tidak muncul","tidak dapat","drop","unresponsive","unplayable","tiba tiba keluar"]);
    let propose = any(&w, &["please add","could you add","can we get","would like","i wish",
        "please let","should add","want to","let us","add","suggest","request","customizable",
        "reposition","moveable","movable","boleh tambah","tolong tambah","harap tambah",
        "nak tambah","nak boleh","boleh tak","cadangkan","tambah","minta tambah",
        "bisa tambah","bisa nggak","tolong tambahkan","tambahkan","pengen","ingin","usul"]);
    let kind = match (explicit, buggy, propose) {
        (_, true, true) => return Some(REVIEW),
        (Some(Kind::Bug), _, true) | (Some(Kind::Suggestion), true, _) => return Some(REVIEW),
        (Some(k), _, _) => k,
        (None, true, false) => Kind::Bug,
        (None, false, true) => Kind::Suggestion,
        _ => return Some(REVIEW),
    };

    let left=any(&w,&["left","kiri"]);
    let right=any(&w,&["right","kanan"]);
    let steer=any(&w,&["steer","steering","turn","turning","handling","belok","membelok","bengkok","cornering"]);
    let spawn=any(&w,&["respawn","spawn","respawning","spawned","lahir semula","muncul lagi","hidup semula","hidup lagi"]);
    let performance=any(&w,&["lag","laggy","fps","stutter","freeze","freezes","freezing","frame drops",
        "low fps","ngelag","patah patah","lagging","ketinggalan","tersangkut","frame rate","framerate","ping"]);
    let crash=any(&w,&["crash","crashes","disconnect","disconnected","disconnection","dc","force close",
        "terkeluar","terputus","keluar sendiri","tiba tiba keluar"]);
    let progress=any(&w,&["save","saved","saving","progress","data","inventory","garage","kemajuan","simpanan",
        "tersimpan","inventori"]);
    let economy=any(&w,&["money","cash","coins","reward","rewards","payout","price","prices","uang","duit","wang",
        "hadiah","ganjaran","bayaran","koin","harga"]);
    let controls=any(&w,&["controls","control","buttons","button","touch","ui","hud","mobile layout","layout","butang","tombol",
        "antara muka","antarmuka","kawalan"]);
    let bikes=any(&w,&["bike","bikes","moped","mopeds","motor","motorcycle","motorcycles","engine","paint","decals","livery",
        "customization","skin","skins","motorbike","motosikal","warna","enjin","mesin","cat"]);
    let map=any(&w,&["map","maps","track","tracks","road","roads","circuit","circuits","route","jalan raya","peta",
        "litar","lintasan","sirkuit","laluan"]);
    let multiplayer=any(&w,&["multiplayer","matchmaking","race","races","lobby","lobbies","server","servers",
        "perlumbaan","balapan","bilik"]);
    // Bike, buttons, respawning and race can be context rather than competing
    // primary topics. Directional steering requires both symptom and trigger.
    let mut candidates=Vec::with_capacity(8);
    if steer && left && right { return Some(REVIEW); }
    if steer && spawn && left { candidates.push(Topic::LeftAfterRespawn); }
    else if steer && spawn && right { candidates.push(Topic::RightAfterRespawn); }
    else if steer { candidates.push(Topic::Steering); }
    else if spawn && !performance && !crash && !progress && !economy && !controls { candidates.push(Topic::Spawn); }
    if performance { candidates.push(Topic::Performance); }
    if crash { candidates.push(Topic::CrashDisconnect); }
    if progress && kind==Kind::Bug { candidates.push(Topic::ProgressLoss); }
    if economy && !(progress && kind==Kind::Bug) { candidates.push(Topic::Economy); }
    if controls && !steer { candidates.push(Topic::Controls); }
    if bikes && (candidates.is_empty() || (kind==Kind::Suggestion && !controls && !map && !multiplayer && !economy)) {
        candidates.push(Topic::Bikes);
    }
    if map && (!performance || kind==Kind::Suggestion) { candidates.push(Topic::Map); }
    if multiplayer && candidates.is_empty() { candidates.push(Topic::Multiplayer); }
    if candidates.len()!=1 { return Some(REVIEW); }
    Some(Label {kind,topic:candidates[0]})
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Ignored, MissingContent, Unmarked, Duplicate, Accepted(Label), Updated(Label),
    Withdrawn, Partial, Unchanged, Deleted(usize), Capacity,
}
impl Event {
    // Log labels/counts only, never input, IDs, or inferred personal attributes.
    pub fn log(self) -> String {
        match self {
            Self::Accepted(l) => format!("feedback_create kind={:?} topic={:?}",l.kind,l.topic),
            Self::Updated(l) => format!("feedback_update kind={:?} topic={:?}",l.kind,l.topic),
            Self::Deleted(n) => format!("feedback_delete tracked_removed={n}"),
            Self::Ignored => "ignored".into(), Self::MissingContent => "feedback_missing_content".into(),
            Self::Unmarked => "feedback_unmarked_discarded".into(), Self::Duplicate => "feedback_duplicate".into(),
            Self::Withdrawn => "feedback_withdrawn".into(), Self::Partial => "feedback_partial_preserved".into(),
            Self::Unchanged => "feedback_unchanged".into(), Self::Capacity => "feedback_capacity_reached".into(),
        }
    }
}

pub struct FeedbackState {
    scope: Scope,
    entries: HashMap<u64, Label>,
    removed: HashSet<u64>,
    capacity_hit: bool,
    frozen: bool,
}
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FeedbackSummary {
    pub bugs: usize, pub suggestions: usize, pub review: usize,
    pub groups: BTreeMap<Label,usize>, pub capacity_hit: bool,
}
impl FeedbackSummary {
    pub fn total(&self)->usize { self.bugs+self.suggestions+self.review }
    pub fn digest(&self, planned_seconds: u64) -> String {
        let mut report=format!("**MSR feedback — private test digest**\nSession limit: {} seconds. Reports: {} | Bug candidates: {} | Suggestions: {} | Needs review: {}\n",
            planned_seconds,self.total(),self.bugs,self.suggestions,self.review);
        let mut groups:Vec<_>=self.groups.iter().collect();
        groups.sort_by(|(a,na),(b,nb)| nb.cmp(na).then(a.cmp(b)));
        for (label,n) in groups {
            let kind=match label.kind {Kind::Bug=>"Bug",Kind::Suggestion=>"Suggestion",Kind::Review=>"Review"};
            report.push_str(&format!("- {} — {}: {}\n",kind,label.topic.label(),n));
        }
        if self.capacity_hit { report.push_str("Capacity reached; some submissions omitted.\n"); }
        report.push_str("Counts are submissions, not unique players or verified defects. Local rules; staff review required. Only this session's explicitly marked submissions; no message text or user IDs.");
        report
    }
}
impl FeedbackState {
    pub fn new(scope:Scope)->Self {Self{scope,entries:HashMap::new(),removed:HashSet::new(),capacity_hit:false,frozen:false}}
    fn accepts(&self,guild:Option<u64>,channel:u64,author:u64,bot:bool)->bool {
        !self.frozen && guild==Some(self.scope.guild) && channel==self.scope.channel && author==self.scope.author && !bot
    }
    fn known_scope(&self,guild:Option<u64>,channel:u64)->bool {
        !self.frozen && channel==self.scope.channel && guild.is_none_or(|g|g==self.scope.guild)
    }
    pub fn create(&mut self,guild:Option<u64>,channel:u64,author:u64,bot:bool,id:u64,text:&str)->Event {
        if !self.accepts(guild,channel,author,bot) || self.removed.contains(&id) {return Event::Ignored;}
        if self.entries.contains_key(&id) {return Event::Duplicate;}
        if text.is_empty() {return Event::MissingContent;}
        let Some(label)=classify(text) else {return Event::Unmarked;};
        if self.entries.len()+self.removed.len()>=MAX_FEEDBACK {self.capacity_hit=true; return Event::Capacity;}
        self.entries.insert(id,label); Event::Accepted(label)
    }
    pub fn update(&mut self,guild:Option<u64>,channel:u64,id:u64,text:Option<&str>)->Event {
        if !self.known_scope(guild,channel) {return Event::Ignored;}
        let Some(old)=self.entries.get_mut(&id) else {return Event::Ignored;};
        let Some(text)=text else {return Event::Partial;};
        let Some(label)=classify(text) else {self.entries.remove(&id); self.removed.insert(id); return Event::Withdrawn;};
        if *old==label {return Event::Unchanged;}
        *old=label; Event::Updated(label)
    }
    pub fn delete(&mut self,guild:Option<u64>,channel:u64,ids:impl IntoIterator<Item=u64>)->Event {
        if !self.known_scope(guild,channel) {return Event::Ignored;}
        let mut n=0;
        for id in ids {if self.entries.remove(&id).is_some(){self.removed.insert(id);n+=1;}}
        if n==0 {Event::Ignored} else {Event::Deleted(n)}
    }
    pub fn summary(&self)->FeedbackSummary {
        let mut s=FeedbackSummary{capacity_hit:self.capacity_hit,..Default::default()};
        for l in self.entries.values() {
            match l.kind {Kind::Bug=>s.bugs+=1,Kind::Suggestion=>s.suggestions+=1,Kind::Review=>s.review+=1}
            *s.groups.entry(*l).or_insert(0)+=1;
        }
        s
    }
    pub fn freeze(&mut self)->FeedbackSummary { self.frozen=true; self.summary() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state()->FeedbackState {FeedbackState::new(Scope{guild:1,channel:2,author:3})}
    fn add(s:&mut FeedbackState,id:u64,text:&str)->Event {s.create(Some(1),2,3,false,id,text)}
    const LEFT:&str="bug: tak boleh belok kiri lepas respawn";
    const RIGHT:&str="bug: right steering is broken after respawn";
    const UI:&str="suggestion: allow moving touch buttons";
    #[test] fn scope_rejects_dm_other_guild_channel_author_and_bot() {
        let mut s=state();
        for (g,c,a,b) in [(None,2,3,false),(Some(9),2,3,false),(Some(1),9,3,false),(Some(1),2,9,false),(Some(1),2,3,true)] {
            assert_eq!(s.create(g,c,a,b,10,LEFT),Event::Ignored);
        }
        assert_eq!(s.summary().total(),0);
    }
    #[test] fn no_unmarked_or_empty_or_overlong_intake() {
        let mut s=state();
        assert_eq!(add(&mut s,1,"I can't turn left"),Event::Unmarked);
        assert_eq!(add(&mut s,2,""),Event::MissingContent);
        assert_eq!(add(&mut s,3,"bug:   "),Event::Unmarked);
        assert_eq!(add(&mut s,4,&format!("bug: {}", "x".repeat(1001))),Event::Unmarked);
        assert_eq!(s.summary().total(),0);
    }
    #[test] fn exact_dispatch_deduplication_but_separate_reports_count() {
        let mut s=state(); assert!(matches!(add(&mut s,10,LEFT),Event::Accepted(_)));
        assert_eq!(add(&mut s,10,LEFT),Event::Duplicate);
        add(&mut s,11,LEFT); assert_eq!(s.summary().bugs,2);
    }
    #[test] fn update_delete_and_bulk_delete() {
        let mut s=state();add(&mut s,10,LEFT);add(&mut s,11,LEFT);add(&mut s,12,UI);
        assert_eq!(s.update(None,2,10,Some(RIGHT)),Event::Updated(Label{kind:Kind::Bug,topic:Topic::RightAfterRespawn}));
        assert_eq!(s.summary().groups.get(&Label{kind:Kind::Bug,topic:Topic::LeftAfterRespawn}),Some(&1));
        assert_eq!(s.delete(Some(1),2,[10]),Event::Deleted(1));
        assert_eq!(s.delete(None,2,[11,12,99]),Event::Deleted(2));
        assert_eq!(s.summary().total(),0);
        assert_eq!(add(&mut s,10,RIGHT),Event::Ignored);
    }
    #[test] fn mark_removed_is_withdrawal_and_unknown_update_ignored() {
        let mut s=state();add(&mut s,10,LEFT);
        assert_eq!(s.update(None,2,10,Some("not an opt-in anymore")),Event::Withdrawn);
        assert_eq!(s.update(None,2,99,Some(RIGHT)),Event::Ignored);
        assert_eq!(s.summary().total(),0);
    }
    #[test] fn partial_update_preserves_and_foreign_update_denied() {
        let mut s=state();add(&mut s,10,LEFT);
        assert_eq!(s.update(None,2,10,None),Event::Partial);
        assert_eq!(s.update(Some(9),2,10,Some(RIGHT)),Event::Ignored);
        assert_eq!(s.delete(Some(1),99,[10]),Event::Ignored);
        assert_eq!(s.summary().bugs,1);
    }
    #[test] fn bounded_capacity_keeps_tombstones_and_labels_limit() {
        let mut s=state(); for id in 1..=MAX_FEEDBACK as u64 {add(&mut s,id,LEFT);}
        s.delete(None,2,[1]);assert_eq!(add(&mut s,9999,LEFT),Event::Capacity);
        assert_eq!(s.entries.len()+s.removed.len(),MAX_FEEDBACK);
        assert!(s.summary().capacity_hit);
    }
    #[test] fn freeze_blocks_mutation_and_digest_is_aggregate_only() {
        let mut s=state();add(&mut s,10,"bug: crash after opening secret123 @everyone");add(&mut s,11,UI);
        let sum=s.freeze();
        assert_eq!(add(&mut s,12,RIGHT),Event::Ignored);
        assert_eq!(s.delete(None,2,[10]),Event::Ignored);
        let d=sum.digest(120);
        assert!(d.contains("Reports: 2"));assert!(!d.contains("secret123"));assert!(!d.contains("@everyone"));
        assert!(d.len()<2000);
    }
    #[test] fn digest_size_bound_every_topic_and_kind() {
        let mut s=FeedbackSummary::default();
        let topics=[Topic::LeftAfterRespawn,Topic::RightAfterRespawn,Topic::Steering,Topic::Performance,
            Topic::CrashDisconnect,Topic::Spawn,Topic::ProgressLoss,Topic::Economy,Topic::Controls,Topic::Bikes,Topic::Map,Topic::Multiplayer,Topic::Unclear];
        for k in [Kind::Bug,Kind::Suggestion,Kind::Review] {for t in topics {s.groups.insert(Label{kind:k,topic:t},512);}}
        assert!(s.digest(3600).chars().count()<2000);
    }
    #[test] fn no_arbitrary_text_in_event_log() {
        let mut s=state();let e=add(&mut s,10,"bug: fps drop SECRET @everyone");
        assert!(!e.log().contains("SECRET"));
        assert!(!e.log().contains("@everyone"));
    }
}
