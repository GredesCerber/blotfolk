//! What the roles have learned: their good runs, counted by the day a run began. That day
//! never changes, whatever happens to its transcript, so the same run is not counted twice:
//! not after a restart, not from a copy, not when somebody goes on with it.

use std::collections::BTreeMap;

use crate::event::{AgentId, Day, Role};

/// Good runs of every role by the day they began.
pub type Past = BTreeMap<Day, [u32; Role::ALL.len()]>;

/// One finished run is worth this much experience.
const RUN_XP: u32 = 10;

/// Experience of a role.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Skill {
    pub runs: u32,
    pub level: u32,
    /// Runs since the current level began, and runs needed for the next one.
    pub step: u32,
    pub step_len: u32,
}

impl Skill {
    /// Level n+1 needs n more runs than level n did: 1, 3, 6, 10, 15...
    pub fn from_runs(runs: u32) -> Self {
        let (mut level, mut left) = (1, runs);
        while left >= level {
            left -= level;
            level += 1;
        }
        Self {
            runs,
            level,
            step: left,
            step_len: level,
        }
    }

    pub fn xp(&self) -> u32 {
        self.runs * RUN_XP
    }
}

/// Takes the larger number of every day. The transcripts of a day only become fewer, so a
/// day that was counted twice is still counted once, in any order.
pub fn merge(into: &mut Past, other: &Past) {
    for (day, runs) in other {
        let mine = into.entry(*day).or_default();
        for (mine, runs) in mine.iter_mut().zip(runs) {
            *mine = (*mine).max(*runs);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Experience {
    /// Every run met as an agent, and whether it ended well. They stay when their agents
    /// are let go of.
    met: BTreeMap<AgentId, (Day, Role, bool)>,
    /// The good ones of them.
    good: Past,
    /// Runs from before the watched period whose transcripts are still there.
    veterans: Past,
    /// All of this as it was known in earlier days: some of the transcripts are deleted now.
    remembered: Past,
    /// The sum of all days.
    total: [u32; Role::ALL.len()],
}

impl Experience {
    pub fn skill(&self, role: Role) -> Skill {
        Skill::from_runs(self.total[role.index()])
    }

    /// Good runs of every role, for noticing that something is new.
    pub fn total(&self) -> [u32; Role::ALL.len()] {
        self.total
    }

    /// Everything known, to be remembered.
    pub fn past(&self) -> Past {
        let mut seen = self.good.clone();
        for (day, runs) in &self.veterans {
            let sum = seen.entry(*day).or_default();
            for (sum, runs) in sum.iter_mut().zip(runs) {
                *sum = sum.saturating_add(*runs);
            }
        }
        merge(&mut seen, &self.remembered);
        seen.retain(|_, runs| runs.iter().any(|n| *n > 0));
        seen
    }

    /// Adds what was known in earlier days.
    pub fn remember(&mut self, past: &Past) {
        for (day, runs) in past {
            for (role, runs) in Role::ALL.into_iter().zip(runs) {
                self.change(*day, role, |all| {
                    let known = cell(&mut all.remembered, *day, role);
                    *known = (*known).max(*runs);
                });
            }
        }
    }

    /// So many old runs of a day are on disk.
    pub(crate) fn veterans(&mut self, day: Day, role: Role, runs: u32) {
        self.change(day, role, |all| *cell(&mut all.veterans, day, role) = runs);
    }

    /// An agent as it is now. It may have been met before with a later beginning: somebody
    /// went on with it.
    pub(crate) fn meet(&mut self, agent: AgentId, day: Day, role: Role, is_good: bool) {
        let known = self.met.get(&agent).copied();
        let day = known.map_or(day, |(known, ..)| known.min(day));
        if known == Some((day, role, is_good)) {
            return;
        }
        if let Some((day, role, true)) = known {
            self.change(day, role, |all| {
                let runs = cell(&mut all.good, day, role);
                *runs = runs.saturating_sub(1);
            });
        }
        if is_good {
            self.change(day, role, |all| *cell(&mut all.good, day, role) += 1);
        }
        self.met.insert(agent, (day, role, is_good));
    }

    /// Runs of a role on a day, by everything that is known.
    fn count(&self, day: Day, role: Role) -> u32 {
        let of = |past: &Past| past.get(&day).map_or(0, |runs| runs[role.index()]);
        let seen = of(&self.good).saturating_add(of(&self.veterans));
        seen.max(of(&self.remembered))
    }

    fn change(&mut self, day: Day, role: Role, how: impl FnOnce(&mut Self)) {
        let before = self.count(day, role);
        how(self);
        let after = self.count(day, role);
        let total = &mut self.total[role.index()];
        *total = total.saturating_sub(before).saturating_add(after);
    }
}

fn cell(past: &mut Past, day: Day, role: Role) -> &mut u32 {
    &mut past.entry(day).or_default()[role.index()]
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCOUT: Role = Role::Scout;

    fn scouts(days: &[(Day, u32)]) -> Past {
        let runs = |n| {
            let mut runs = [0; Role::ALL.len()];
            runs[SCOUT.index()] = n;
            runs
        };
        days.iter().map(|(day, n)| (*day, runs(*n))).collect()
    }

    fn runs(all: &Experience) -> u32 {
        all.skill(SCOUT).runs
    }

    /// A new start of the app that reads what the last one wrote.
    fn restart(all: &Experience) -> Experience {
        let mut next = Experience::default();
        next.remember(&all.past());
        assert_eq!(next.total(), all.total(), "nothing is lost");
        next
    }

    #[test]
    fn levels_grow_slower_and_slower() {
        let level = |runs| Skill::from_runs(runs).level;
        assert_eq!(level(0), 1);
        assert_eq!(level(1), 2);
        assert_eq!(level(2), 2);
        assert_eq!(level(3), 3);
        assert_eq!(level(6), 4);
        let s = Skill::from_runs(4);
        assert_eq!((s.level, s.step, s.step_len), (3, 1, 3));
    }

    #[test]
    fn a_level_does_not_fall_with_the_transcripts() {
        let mut all = Experience::default();
        all.remember(&scouts(&[(10, 6)]));
        assert_eq!(runs(&all), 6, "nothing is read yet");
        all.veterans(10, SCOUT, 2);
        assert_eq!(runs(&all), 6, "most of that day is deleted");
        all.veterans(11, SCOUT, 3);
        assert_eq!(runs(&all), 9, "a new day counts at once");
        all.veterans(10, SCOUT, 8);
        assert_eq!(runs(&all), 11, "more than was known");
        all.veterans(11, SCOUT, 0);
        assert_eq!(runs(&all), 8, "the only ones of a day went on");
        assert_eq!(all.past(), scouts(&[(10, 8)]));
        restart(&restart(&all));
    }

    #[test]
    fn the_same_run_is_counted_once_through_all_its_life() {
        let agent = AgentId(7);
        // Today an agent, written down...
        let mut all = Experience::default();
        all.meet(agent, 10, SCOUT, false);
        assert_eq!(runs(&all), 0, "still at work");
        all.meet(agent, 10, SCOUT, true);
        all.meet(agent, 10, SCOUT, true);
        assert_eq!(runs(&all), 1);
        // ...read again after a restart an hour later...
        let mut all = restart(&all);
        all.meet(agent, 10, SCOUT, true);
        assert_eq!(runs(&all), 1);
        // ...the next week an old run, whatever the time of its file is...
        let mut all = restart(&all);
        all.veterans(10, SCOUT, 1);
        assert_eq!(runs(&all), 1);
        // ...somebody goes on with it...
        all.veterans(10, SCOUT, 0);
        all.meet(agent, 10, SCOUT, false);
        assert_eq!(runs(&all), 1, "it was good once");
        all.meet(agent, 10, SCOUT, true);
        assert_eq!(runs(&all), 1);
        // ...and in the end its transcript is deleted.
        assert_eq!(runs(&restart(&all)), 1);
    }

    #[test]
    fn whoever_comes_back_later_keeps_the_first_day() {
        let agent = AgentId(7);
        let mut all = Experience::default();
        all.meet(agent, 10, SCOUT, true);
        // The agent was let go of and is told again from the middle.
        all.meet(agent, 12, SCOUT, false);
        assert_eq!(runs(&all), 0, "at work again, and nothing is remembered");
        all.meet(agent, 12, SCOUT, true);
        assert_eq!(all.past(), scouts(&[(10, 1)]));
        // Its role became clear only now.
        all.meet(agent, 12, Role::Maker, true);
        assert_eq!((runs(&all), all.skill(Role::Maker).runs), (0, 1));
    }

    #[test]
    fn two_counts_of_the_past_agree_in_any_order() {
        let roles = |a, b| [a, b, 0, 0, 0, 0, 0, 0];
        let a = Past::from([(1, roles(3, 0)), (2, roles(1, 1))]);
        let b = Past::from([(2, roles(0, 4)), (3, roles(2, 2))]);
        let (mut ab, mut ba) = (a.clone(), b.clone());
        merge(&mut ab, &b);
        merge(&mut ba, &a);
        assert_eq!(ab, ba);
        let both = [(1, roles(3, 0)), (2, roles(1, 4)), (3, roles(2, 2))];
        assert_eq!(ab, Past::from(both));
        merge(&mut ab, &a);
        assert_eq!(ab, ba);
    }

    #[test]
    fn the_sum_is_the_sum_of_the_days() {
        // A long random life, against counting everything anew.
        let mut all = Experience::default();
        let mut dice = 12_345_u64;
        for _ in 0..3_000 {
            dice = dice
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(99);
            let n = |of: u64, shift: u32| (dice >> shift) % of;
            let (day, role) = (n(5, 20) as Day, Role::ALL[n(8, 24) as usize]);
            match n(5, 40) {
                0 => all.veterans(day, role, n(4, 30) as u32),
                1 => all.remember(&scouts(&[(day, n(6, 30) as u32)])),
                _ => all.meet(AgentId(n(40, 30)), day, role, n(2, 50) == 1),
            }
            let mut sum = [0; Role::ALL.len()];
            for runs in all.past().values() {
                sum.iter_mut().zip(runs).for_each(|(sum, n)| *sum += n);
            }
            assert_eq!(all.total(), sum);
        }
    }
}
