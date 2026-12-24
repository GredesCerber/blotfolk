//! Words of the interface that every world says in its own way.

use guild_core::event::{Action, Outcome, Role};
use guild_core::layout::Place;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Ru,
    En,
}

/// One world's vocabulary in one language.
#[derive(Clone, Copy, Debug)]
pub struct Words {
    /// Name of the world on the switch button.
    pub world: &'static str,
    pub roles: [&'static str; Role::ALL.len()],
    /// Main chat.
    pub lead: &'static str,
    /// Third person, lower case: "reads scrolls". Same order as [`Action::ALL`].
    pub actions: [&'static str; Action::ALL.len()],
    /// Names of the rooms. Same order as [`Place::ALL`].
    pub places: [&'static str; Place::ALL.len()],
    pub done: &'static str,
    pub failed: &'static str,
    pub limit: &'static str,
    pub stopped: &'static str,
    pub vanished: &'static str,
    /// Heading of the list on the left: "Projects", "Lands".
    pub projects: &'static str,
    /// The entry for everything: "Whole building", "The realm".
    pub everything: &'static str,
    /// Counter labels.
    pub working: &'static str,
    pub finished: &'static str,
    pub losses: &'static str,
    pub time: &'static str,
    pub tokens: &'static str,
    /// Short word before a number: "Grade", "Lv".
    pub level: &'static str,
    /// Heading of the latest tasks on the left.
    pub tasks: &'static str,
    /// The board with chats by their state.
    pub board: &'static str,
    pub new_task: &'static str,
    /// Title of the history panel.
    pub history: &'static str,
    /// Shown over the chat that needs its person.
    pub asking: &'static str,
    /// Shown when nobody works.
    pub quiet: &'static str,
}

impl Words {
    pub fn role(&self, role: Role) -> &'static str {
        self.roles[role.index()]
    }

    pub fn action(&self, action: Action) -> &'static str {
        self.actions[action.index()]
    }

    pub fn place(&self, place: Place) -> &'static str {
        let at = Place::ALL.iter().position(|p| *p == place);
        self.places[at.unwrap_or_default()]
    }

    pub fn outcome(&self, outcome: Outcome) -> &'static str {
        match outcome {
            Outcome::Done => self.done,
            Outcome::Failed => self.failed,
            Outcome::Limit => self.limit,
            Outcome::Stopped => self.stopped,
            Outcome::Vanished => self.vanished,
        }
    }
}
