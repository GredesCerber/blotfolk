//! A run told again from its beginning.

use guild_core::event::{AgentId, Event, EventKind, Millis};

use crate::chat::Chat;
use crate::feed::Feed;
use crate::names::Names;
use crate::reader::Reader;
use crate::run::{Around, Stage};

impl Reader {
    /// All events of one run (its chat, start, actions, tokens over time, checks,
    /// end), for a replay. Streams the file.
    pub fn replay(&self, agent: AgentId) -> Option<Vec<Event>> {
        let known = self.runs.get(&agent)?;
        let (mut feed, mut names) = (Feed::default(), Names::default());
        let mut run = known.fresh();
        run.look();
        if run.unread() > 0 && run.read(&mut feed, &mut names, u64::MAX, self.now) == 0 {
            return None;
        }
        let journal = known.flow.as_ref().and_then(|f| self.journals.get(f));
        let around = Around {
            now: self.now,
            gone: matches!(known.stage, Stage::Old(_)),
            result: journal.is_some_and(|j| j.done.contains(&agent)),
            note: journal.and_then(|j| j.notes.get(&agent)),
            outcome: known.told_end(),
            silent_since: Millis::MIN,
        };
        let mut events = Vec::new();
        run.tell(&around, &mut names, &mut events);

        let (project, title) = match self.chats.get(&run.chat) {
            Some(chat) => chat.intro(),
            None => {
                let mut chat = Chat::new(run.chat);
                chat.has_agents = true;
                chat.set_file(|| self.tree.main_file(run.chat));
                chat.find_project(&mut feed, &mut names, run.track.project.as_ref());
                chat.read(&mut feed, &mut names, u64::MAX);
                chat.intro()
            }
        };
        let chat = EventKind::Chat {
            chat: run.chat,
            project,
            title,
        };
        events.insert(0, Event::new(run.started_at(), chat));
        feed.wipe();
        Some(events)
    }
}
