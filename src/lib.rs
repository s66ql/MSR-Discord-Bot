//! Only for a private, consented, synthetic Discord Gateway experiment.
use std::collections::{HashMap, HashSet};

pub const MAX_TRACKED: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixture {
    LeftEn,
    LeftMs,
    LeftId,
    RightEn,
    MoveControls,
}

impl Fixture {
    pub fn parse(content: &str) -> Option<Self> {
        Some(match content {
            "MSR-TEST: Left turn stops working after I respawn." => Self::LeftEn,
            "MSR-TEST: Lepas respawn, motor tak boleh belok kiri." => Self::LeftMs,
            "MSR-TEST: Habis respawn, tombol belok kiri nggak jalan." => Self::LeftId,
            "MSR-TEST: Right turn stops working after I respawn." => Self::RightEn,
            "MSR-TEST: Please let me move the touch controls." => Self::MoveControls,
            _ => return None,
        })
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::LeftEn => "LEFT_EN",
            Self::LeftMs => "LEFT_MS",
            Self::LeftId => "LEFT_ID",
            Self::RightEn => "RIGHT_EN",
            Self::MoveControls => "MOVE_CONTROLS",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scope {
    pub guild: u64,
    pub channel: u64,
    pub author: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Ignored,
    ContentMissing,
    NonFixture,
    Created(Fixture),
    Duplicate,
    Updated(Fixture),
    Erased,
    Partial,
    Unchanged,
    CapacityReached,
    Deleted(usize),
}

impl Outcome {
    /// Labels contain only constants; never return a source message, token or ID.
    pub fn label(self) -> String {
        match self {
            Self::Created(f) => format!("fixture_create label={}", f.label()),
            Self::Updated(f) => format!("fixture_update label={}", f.label()),
            Self::Deleted(n) => format!("fixture_delete tracked_removed={n}"),
            Self::Ignored => "ignored".into(),
            Self::ContentMissing => "content_missing_or_empty".into(),
            Self::NonFixture => "non_fixture_discarded".into(),
            Self::Duplicate => "duplicate".into(),
            Self::Erased => "fixture_changed_to_non_fixture_erased".into(),
            Self::Partial => "partial_update_preserved".into(),
            Self::Unchanged => "unchanged".into(),
            Self::CapacityReached => "test_capacity_reached_restart_to_clear".into(),
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub left: usize,
    pub right: usize,
    pub controls: usize,
}

pub struct State {
    scope: Scope,
    tracked: HashMap<u64, Fixture>,
    // Bounded, volatile IDs prevent known deleted fixtures from being revived.
    removed: HashSet<u64>,
}

impl State {
    pub fn new(scope: Scope) -> Self {
        Self { scope, tracked: HashMap::new(), removed: HashSet::new() }
    }

    fn scope_matches(&self, guild: Option<u64>, channel: u64) -> bool {
        guild == Some(self.scope.guild) && channel == self.scope.channel
    }

    pub fn create(&mut self, guild: Option<u64>, channel: u64, author: u64,
                  is_bot: bool, id: u64, content: &str) -> Outcome {
        if !self.scope_matches(guild, channel) || is_bot || author != self.scope.author
            || self.removed.contains(&id) {
            return Outcome::Ignored;
        }
        if self.tracked.contains_key(&id) { return Outcome::Duplicate; }
        if content.is_empty() { return Outcome::ContentMissing; }
        let Some(fixture) = Fixture::parse(content) else { return Outcome::NonFixture; };
        if self.tracked.len() + self.removed.len() >= MAX_TRACKED {
            return Outcome::CapacityReached;
        }
        self.tracked.insert(id, fixture);
        Outcome::Created(fixture)
    }

    pub fn update(&mut self, guild: Option<u64>, channel: u64, id: u64,
                  content: Option<&str>) -> Outcome {
        // Globally unique channel + previously accepted message identity suffice
        // for a partial event that omits guild_id. Explicit mismatches are denied.
        if channel != self.scope.channel || guild.is_some_and(|g| g != self.scope.guild) {
            return Outcome::Ignored;
        }
        let Some(old) = self.tracked.get_mut(&id) else { return Outcome::Ignored; };
        let Some(content) = content else { return Outcome::Partial; };
        let Some(next) = Fixture::parse(content) else {
            self.tracked.remove(&id);
            self.removed.insert(id);
            return Outcome::Erased;
        };
        if *old == next { return Outcome::Unchanged; }
        *old = next;
        Outcome::Updated(next)
    }

    pub fn delete(&mut self, guild: Option<u64>, channel: u64,
                  ids: impl IntoIterator<Item=u64>) -> Outcome {
        if channel != self.scope.channel || guild.is_some_and(|g| g != self.scope.guild) {
            return Outcome::Ignored;
        }
        let mut removed = 0;
        for id in ids {
            if self.tracked.remove(&id).is_some() {
                self.removed.insert(id);
                removed += 1;
            }
        }
        if removed == 0 { Outcome::Ignored } else { Outcome::Deleted(removed) }
    }

    pub fn summary(&self) -> Summary {
        let mut s = Summary::default();
        for f in self.tracked.values() {
            match f {
                Fixture::LeftEn | Fixture::LeftMs | Fixture::LeftId => s.left += 1,
                Fixture::RightEn => s.right += 1,
                Fixture::MoveControls => s.controls += 1,
            }
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const L: &str = "MSR-TEST: Left turn stops working after I respawn.";
    const R: &str = "MSR-TEST: Right turn stops working after I respawn.";
    fn state() -> State { State::new(Scope {guild: 1, channel: 2, author: 3}) }
    fn create(s: &mut State, id: u64, msg: &str) -> Outcome {
        s.create(Some(1), 2, 3, false, id, msg)
    }

    #[test] fn rejects_other_server_channel_author_dm_and_bot() {
        let mut s=state();
        for (g,c,a,b) in [(Some(9),2,3,false),(Some(1),9,3,false),
            (Some(1),2,9,false),(None,2,3,false),(Some(1),2,3,true)] {
            assert_eq!(s.create(g,c,a,b,4,L),Outcome::Ignored);
        }
        assert_eq!(s.summary(),Summary::default());
    }
    #[test] fn missing_content_and_non_fixture_are_distinct() {
        let mut s=state();
        assert_eq!(create(&mut s,4,""),Outcome::ContentMissing);
        assert_eq!(create(&mut s,4,"private text"),Outcome::NonFixture);
        assert_eq!(s.summary(),Summary::default());
    }
    #[test] fn deduplicates_exact_dispatch() {
        let mut s=state();
        assert_eq!(create(&mut s,4,L),Outcome::Created(Fixture::LeftEn));
        assert_eq!(create(&mut s,4,L),Outcome::Duplicate);
        assert_eq!(s.summary().left,1);
    }
    #[test] fn multilingual_fixture_counts() {
        let mut s=state();
        for (i,m) in [L,"MSR-TEST: Lepas respawn, motor tak boleh belok kiri.",
            "MSR-TEST: Habis respawn, tombol belok kiri nggak jalan.",R,
            "MSR-TEST: Please let me move the touch controls."].into_iter().enumerate() {
            assert!(matches!(create(&mut s,i as u64+10,m),Outcome::Created(_)));
        }
        assert_eq!(s.summary(),Summary{left:3,right:1,controls:1});
    }
    #[test] fn partial_update_and_noop() {
        let mut s=state(); create(&mut s,4,L);
        assert_eq!(s.update(None,2,4,None),Outcome::Partial);
        assert_eq!(s.update(Some(1),2,4,Some(L)),Outcome::Unchanged);
        assert_eq!(s.summary().left,1);
    }
    #[test] fn edited_fixture_updates_group() {
        let mut s=state(); create(&mut s,4,L);
        assert_eq!(s.update(Some(1),2,4,Some(R)),Outcome::Updated(Fixture::RightEn));
        assert_eq!(s.summary(),Summary{left:0,right:1,controls:0});
    }
    #[test] fn edit_to_nonfixture_erases_and_prevents_replay() {
        let mut s=state(); create(&mut s,4,L);
        assert_eq!(s.update(None,2,4,Some("other text")),Outcome::Erased);
        assert_eq!(create(&mut s,4,L),Outcome::Ignored);
        assert_eq!(s.summary(),Summary::default());
    }
    #[test] fn single_and_bulk_delete() {
        let mut s=state();
        create(&mut s,4,L); create(&mut s,5,R); create(&mut s,6,L);
        assert_eq!(s.delete(Some(1),2,[4]),Outcome::Deleted(1));
        assert_eq!(s.delete(None,2,[5,6,99]),Outcome::Deleted(2));
        assert_eq!(s.summary(),Summary::default());
        assert_eq!(create(&mut s,4,L),Outcome::Ignored);
        assert_eq!(s.update(None,2,4,Some(R)),Outcome::Ignored);
    }
    #[test] fn foreign_updates_and_deletes_are_denied() {
        let mut s=state(); create(&mut s,4,L);
        assert_eq!(s.update(Some(8),2,4,Some(R)),Outcome::Ignored);
        assert_eq!(s.delete(Some(1),8,[4]),Outcome::Ignored);
        assert_eq!(s.summary().left,1);
    }
    #[test] fn bounded_state_even_after_removal() {
        let mut s=state();
        for id in 0..MAX_TRACKED as u64 {create(&mut s,id,L);}
        s.delete(Some(1),2,[0]);
        assert_eq!(create(&mut s,999,L),Outcome::CapacityReached);
        assert_eq!(s.tracked.len()+s.removed.len(),MAX_TRACKED);
    }
    #[test] fn summary_output_cannot_leak_arbitrary_text() {
        let mut s=state();
        let result=create(&mut s,4,"token-like private text").label();
        assert_eq!(result,"non_fixture_discarded");
        assert_eq!(s.summary(),Summary::default());
    }
}

// Phase 2 scoped opt-in analysis.
pub mod feedback;

// Phase 3 offline synthetic complaint pilot. Not connected to Gateway.
pub mod complaints;
