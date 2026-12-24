//! The whole app without a window: clicks, panels, replay, both worlds.

use agent_guild::app::{App, Edit, Input, Key, MIN_SIZE, Mode, Only, Pace, Request};
use agent_guild::args::Panel;
use agent_guild::demo::{Demo, LOOP, PICTURE_TIME};
use agent_guild::feed::Order;
use agent_guild::open::Target;
use agent_guild::report::Report;
use agent_guild::ui::Command;
use guild_claude::Who;
use guild_core::event::*;
use guild_core::model::Filter;
use guild_core::stage::ActorId;
use guild_gfx::Canvas;
use guild_kit::Lang;

struct Show {
    app: App,
    demo: Demo,
    now: Millis,
    canvas: Canvas,
}

impl Show {
    fn at(second: i64, lang: Lang) -> Self {
        let mut demo = Demo::new(PICTURE_TIME, lang);
        let mut app = App::new(Mode::Demo, 0, lang, PICTURE_TIME, 0);
        app.begin(&demo.past());
        app.begin(&demo.poll(PICTURE_TIME));
        let mut show = Self {
            app,
            demo,
            now: PICTURE_TIME,
            canvas: Canvas::new(MIN_SIZE.0, MIN_SIZE.1),
        };
        show.run(second);
        show
    }

    fn run(&mut self, seconds: i64) {
        for _ in 0..seconds * 10 {
            self.now += 100;
            let events = self.demo.poll(self.now);
            self.app.update(self.now, 0.1, &events);
        }
        self.draw();
    }

    fn draw(&mut self) {
        self.app.render(&mut self.canvas);
    }

    /// The way from the button of the card to the replay.
    fn watch(&mut self, agent: AgentId) {
        self.app.loading = Some(agent);
        self.app.play(agent, self.demo.replay(agent));
    }

    fn click(&mut self, x: i32, y: i32) -> Option<Request> {
        let request = self.app.input(Input::Click(x, y));
        self.draw();
        request
    }

    fn key(&mut self, key: Key) -> Option<Request> {
        let request = self.app.input(Input::Key(key));
        self.app.skip_wipe();
        self.draw();
        request
    }
}

#[test]
fn both_worlds_show_the_same_state() {
    let mut show = Show::at(40, Lang::Ru);
    let office = show.canvas.clone();
    let before: Vec<_> = show
        .app
        .stage
        .actors
        .iter()
        .map(|a| (a.id, a.act))
        .collect();
    show.key(Key::World);
    assert_eq!(show.app.world, 1);
    let after: Vec<_> = show
        .app
        .stage
        .actors
        .iter()
        .map(|a| (a.id, a.act))
        .collect();
    assert_eq!(before, after, "switching changes only the picture");
    assert_ne!(office.pixels(), show.canvas.pixels());
    show.key(Key::World);
    assert_eq!(office.pixels(), show.canvas.pixels());
}

#[test]
fn one_world_wipes_away_the_other() {
    let mut show = Show::at(40, Lang::Ru);
    let office = show.canvas.clone();
    show.app.input(Input::Key(Key::World));
    show.draw();
    let edge = |c: &Canvas| c.get(c.width() - 1, 200);
    assert_eq!(
        edge(&show.canvas),
        edge(&office),
        "the old world is still there"
    );
    assert_eq!(show.app.pace(), Pace::Smooth);
    show.run(1);
    assert_ne!(show.app.pace(), Pace::Smooth);
}

#[test]
fn a_click_on_an_actor_opens_its_card() {
    let mut show = Show::at(40, Lang::En);
    let actor = show
        .app
        .stage
        .actors
        .iter()
        .find(|a| matches!(a.id, ActorId::Worker(_)) && a.is_settled())
        .expect("somebody works")
        .clone();
    let (dx, dy) = scene_corner();
    show.click(dx + actor.x as i32, dy + actor.y as i32 - 8);
    assert_eq!(show.app.panel, Panel::Card);
    assert_eq!(show.app.selected, Some(actor.id));
    show.key(Key::Escape);
    assert_eq!(show.app.panel, Panel::None);
}

fn scene_corner() -> (i32, i32) {
    let area = agent_guild::ui::scene_area(MIN_SIZE.0, MIN_SIZE.1);
    (
        area.x + (area.w - guild_core::layout::WIDTH) / 2,
        area.y + (area.h - guild_core::layout::HEIGHT) / 2,
    )
}

#[test]
fn choosing_a_project_leaves_only_its_people() {
    let mut show = Show::at(40, Lang::En);
    let all = show.app.stage.actors.len();
    show.app.set_filter(Filter::Project("tea-shop".into()));
    show.draw();
    let some = show.app.stage.actors.len();
    assert!(some > 0 && some < all, "{some} of {all}");
    for a in &show.app.stage.actors {
        if let ActorId::Worker(id) = a.id {
            let chat = show.app.guild.agents[&id].intro.chat;
            assert_eq!(show.app.guild.project_of(chat).as_ref(), "tea-shop");
        }
    }
}

#[test]
fn a_finished_run_can_be_watched_again() {
    let mut show = Show::at(60, Lang::En);
    let agent = AgentId::of("demo-past-3");
    show.watch(agent);
    show.draw();
    let replay = show.app.replay.as_ref().expect("a replay runs");
    assert!(replay.speed > 1.0, "minutes are shown in seconds");
    assert_eq!(replay.guild.agents.len(), 1);
    show.run(20);
    let middle = show.app.replay.as_ref().unwrap().progress();
    assert!(middle > 0.1, "{middle}");
    show.key(Key::Pause);
    show.run(5);
    assert_eq!(show.app.replay.as_ref().unwrap().progress(), middle);
    show.key(Key::Pause);
    show.run(120);
    let replay = show.app.replay.as_ref().unwrap();
    assert!(replay.is_over());
    assert!(
        replay.stage.actor(ActorId::Worker(agent)).is_none(),
        "it went home at the end"
    );
    show.key(Key::Escape);
    assert!(show.app.replay.is_none());
}

#[test]
fn jumping_in_a_replay_equals_waiting() {
    let mut show = Show::at(5, Lang::En);
    let agent = AgentId::of("demo-past-1");
    show.watch(agent);
    let replay = show.app.replay.as_mut().unwrap();
    let middle = replay.from + (replay.to - replay.from) / 2;
    replay.jump(middle);
    let jumped = replay.guild.agents[&agent].tokens;
    replay.jump(replay.from);
    assert_eq!(replay.guild.agents[&agent].tokens.headline(), 0);
    while show.app.replay.as_ref().unwrap().clock < middle as f64 {
        show.app.update(show.now, 0.001, &[]);
    }
    let waited = show.app.replay.as_ref().unwrap().guild.agents[&agent].tokens;
    assert_eq!(jumped, waited);
}

#[test]
fn a_replay_survives_a_long_gap() {
    let mut show = Show::at(5, Lang::En);
    show.watch(AgentId::of("demo-past-1"));
    show.app.update(show.now + 60_000, 60.0, &[]);
    let part = show.app.replay.as_ref().unwrap().progress();
    assert!(part < 0.05, "the laptop slept, the replay waited: {part}");
}

#[test]
fn choosing_somebody_else_ends_the_replay() {
    let mut show = Show::at(5, Lang::En);
    show.watch(AgentId::of("demo-past-1"));
    let other = ActorId::Worker(AgentId::of("demo-past-2"));
    show.app.select(Some(other));
    show.draw();
    assert!(show.app.replay.is_none());
    assert_eq!(show.app.panel, Panel::Card);
}

#[test]
fn a_late_or_empty_replay_does_no_harm() {
    let mut show = Show::at(5, Lang::En);
    let agent = AgentId::of("demo-past-1");
    show.app.play(agent, show.demo.replay(agent));
    assert!(show.app.replay.is_none(), "nobody waits for it any more");
    show.app.loading = Some(agent);
    show.app.play(agent, Vec::new());
    assert!(show.app.replay.is_none());
    assert_eq!(show.app.no_replay, Some(agent));
    show.draw();
}

#[test]
fn lists_do_not_scroll_beyond_their_end() {
    let mut show = Show::at(60, Lang::En);
    show.key(Key::History);
    show.app.input(Input::Move(500, 200));
    show.draw();
    for _ in 0..200 {
        show.app.input(Input::Wheel(-3.0));
    }
    show.draw();
    let end = show.app.history_scroll;
    assert!(end > 0 && end < 2000, "{end}");
    show.app.input(Input::Wheel(1.0));
    show.draw();
    assert!(show.app.history_scroll < end, "moves at once");
    show.app.input(Input::Move(20, 200));
    show.app.input(Input::Wheel(-300.0));
    show.draw();
    assert_eq!(show.app.projects_scroll, 0, "a short list does not move");
}

#[test]
fn a_new_day_forgets_the_old_runs_but_not_the_levels() {
    let mut show = Show::at(60, Lang::En);
    show.app.mode = Mode::Live;
    let levels = |app: &App| Role::ALL.map(|r| app.guild.skill(r));
    let before = levels(&show.app);
    let runs = show.app.guild.agents.len();
    let day = 24 * 3_600_000;
    // Yesterday's runs are kept for one more day.
    show.app.update(show.now + day, 0.1, &[]);
    assert_eq!(show.app.guild.agents.len(), runs);
    show.app.update(show.now + 2 * day, 0.1, &[]);
    assert!(show.app.guild.agents.len() < runs);
    assert_eq!(levels(&show.app), before);
}

#[test]
fn the_demo_does_not_grow_for_ever() {
    let mut show = Show::at(0, Lang::En);
    let mut most = 0;
    for _ in 0..(30 * 60) {
        // A minute at a time, thirty hours long.
        show.now += 60_000;
        let events = show.demo.poll(show.now);
        show.app.update(show.now, 0.1, &events);
        most = most.max(show.app.guild.agents.len());
    }
    assert!(most < 6_000, "{most}");
    assert!(
        show.demo.remembered() < 60_000,
        "{}",
        show.demo.remembered()
    );
}

/// A real chat (not the demo) that waits for its person.
fn waiting_show(door: Door) -> (Show, ChatId) {
    let mut show = Show::at(20, Lang::En);
    show.app.mode = Mode::Live;
    let chat = ChatId(77);
    let place = Box::new(Whereabouts {
        door,
        needs_permission: true,
        ..Whereabouts::default()
    });
    let kinds = [
        EventKind::Chat {
            chat,
            project: "bakery".into(),
            title: "Bread plan".into(),
        },
        EventKind::ChatAt { chat, place },
        EventKind::ChatState {
            chat,
            state: ChatState::Asking,
        },
    ];
    let events: Vec<Event> = kinds.map(|k| Event::new(show.now, k)).into();
    show.app.begin(&events);
    show.draw();
    (show, chat)
}

#[test]
fn one_click_opens_the_chat_that_waits() {
    let door = Door::App("local_01234567-89ab-cdef-0123-456789abcdef".into());
    let open = Some(Request::Open(Target::Chat(door.clone())));
    let (mut show, chat) = waiting_show(door);
    // On top of the left column.
    assert_eq!(show.click(40, 24 + 26), open);
    // The raised hand in the house.
    let (dx, dy) = scene_corner();
    let lead = show.app.stage.actor(ActorId::Lead(chat)).unwrap().clone();
    assert!(lead.asking);
    let (x, y) = (dx + lead.x as i32, dy + lead.y as i32 - 38);
    assert_eq!(show.click(x, y), open);
    // The key.
    assert_eq!(show.key(Key::Waiting), open);
    assert_eq!(show.app.panel, Panel::None, "nothing else happened");
}

#[test]
fn a_chat_in_a_terminal_is_explained_not_opened() {
    let (mut show, _) = waiting_show(Door::Terminal);
    assert_eq!(show.click(40, 24 + 26), None);
    assert!(show.app.notice.is_some());
    show.run(6);
    assert!(show.app.notice.is_none(), "and the message goes away");
}

#[test]
fn the_key_goes_round_all_chats_that_can_be_opened() {
    let door = |n: u64| Door::App(format!("local_{n:08}-89ab-cdef-0123-456789abcdef").into());
    let (mut show, _) = waiting_show(Door::Terminal);
    let mut events = Vec::new();
    for n in 1..=5 {
        let chat = ChatId(100 + n);
        let place = Box::new(Whereabouts {
            door: door(n),
            ..Whereabouts::default()
        });
        let at = show.now + n as Millis;
        events.push(Event::new(at, EventKind::ChatAt { chat, place }));
        let state = ChatState::Asking;
        events.push(Event::new(at, EventKind::ChatState { chat, state }));
    }
    show.app.begin(&events);
    show.draw();
    let mut seen = Vec::new();
    for _ in 0..6 {
        match show.key(Key::Waiting) {
            Some(Request::Open(Target::Chat(d))) => seen.push(d),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(seen[..5], [door(1), door(2), door(3), door(4), door(5)]);
    assert_eq!(seen[5], door(1));
    // All of them can be reached on the board.
    show.key(Key::Board);
    show.app.input(Input::Move(300, 200));
    for _ in 0..20 {
        show.app.input(Input::Wheel(-3.0));
    }
    show.draw();
    let last = show.app.places(&Command::OpenChat(ChatId(105)));
    assert!(last.iter().any(|r| r.x > 150), "{last:?}");
}

#[test]
fn a_result_is_read_and_its_links_are_opened() {
    let mut show = Show::at(60, Lang::En);
    show.app.mode = Mode::Live;
    let agent = AgentId::of("demo-past-2");
    show.app.select(Some(ActorId::Worker(agent)));
    show.draw();
    let button = show.app.places(&Command::Read(Who::Agent(agent)));
    let request = show.click(button[0].x + 5, button[0].y + 5);
    let who = Who::Agent(agent);
    let folder = "C:\\demo\\tea-shop".into();
    assert_eq!(request, Some(Request::Order(Order::Said(who, folder))));
    let long = format!("See https://example.org/x\n{}", "word \n".repeat(200));
    show.app.read(who, Some(Report::new(&long, "")));
    show.draw();
    let link = show.app.places(&Command::Link(0));
    let page = Target::Web("https://example.org/x".to_string());
    assert_eq!(
        show.click(link[0].x + 3, link[0].y + 3),
        Some(Request::Open(page))
    );
    for _ in 0..200 {
        show.app.input(Input::Wheel(-3.0));
    }
    show.draw();
    let end = show.app.reading.as_ref().unwrap().scroll;
    assert!(end > 100 && end < 2300, "{end}");
    show.key(Key::Escape);
    assert!(show.app.reading.is_none(), "the text is dropped");
    show.app.read(who, Some(Report::new("late", "")));
    assert!(show.app.reading.is_none(), "a late answer opens nothing");
}

#[test]
fn a_task_is_written_and_goes_to_claude() {
    let folder = std::env::temp_dir().to_string_lossy().into_owned();
    let (mut show, chat) = waiting_show(Door::Terminal);
    let place = Box::new(Whereabouts {
        folder: folder.as_str().into(),
        root: folder.as_str().into(),
        ..Whereabouts::default()
    });
    let at = Event::new(show.now + 1, EventKind::ChatAt { chat, place });
    show.app.begin(&[at]);
    show.key(Key::NewTask);
    assert!(show.app.is_typing());
    let project = show.app.places(&Command::Project(folder.as_str().into()));
    show.click(project[0].x + 3, project[0].y + 3);
    let send = show.app.places(&Command::SendTask);
    assert_eq!(show.click(send[0].x + 3, send[0].y + 3), None);
    assert!(show.app.notice.is_some(), "it says that there is no text");

    // Letters that are commands elsewhere are letters here.
    show.app.input(Input::Text("Hello, хлеб".to_string()));
    show.app.input(Input::Edit(Edit::Backspace));
    show.app.input(Input::Text("б!\n2".to_string()));
    show.draw();
    let kind = show.app.places(&Command::Kind(Some("scout".into())));
    show.click(kind[0].x + 3, kind[0].y + 3);
    let send = show.app.places(&Command::SendTask);
    let request = show.click(send[0].x + 3, send[0].y + 3);
    let text = "Give this to the subagent `scout`:\n\nHello, хлеб!\n2".to_string();
    let target = Target::NewChat { folder, text };
    assert_eq!(request, Some(Request::Open(target.clone())));
    // Only when Claude has really opened the text leaves the form.
    assert_eq!(show.app.task.field.text(), "Hello, хлеб!\n2");
    show.app.opened(&target);
    assert_eq!(show.app.panel, Panel::None);
    assert!(show.app.task.field.is_blank());
    show.key(Key::NewTask);
    let back = show.app.places(&Command::Restore);
    show.click(back[0].x + 3, back[0].y + 3);
    assert_eq!(show.app.task.field.text(), "Hello, хлеб!\n2");
}

#[test]
fn a_draft_survives_a_closed_form() {
    let mut show = Show::at(30, Lang::Ru);
    show.key(Key::NewTask);
    show.app.input(Input::Text("черновик".to_string()));
    show.key(Key::Escape);
    assert!(!show.app.is_typing());
    show.app.input(Input::Text("мимо".to_string()));
    show.key(Key::NewTask);
    assert_eq!(show.app.task.field.text(), "черновик");
    assert_eq!(
        show.app.input(Input::Edit(Edit::Send)),
        None,
        "the demo sends nothing"
    );
    assert_eq!(show.app.task.field.text(), "черновик");
}

#[test]
fn the_board_shows_every_chat_in_its_column() {
    let door = Door::App("local_01234567-89ab-cdef-0123-456789abcdef".into());
    let (mut show, chat) = waiting_show(door.clone());
    // The board on the wall opens it.
    let (dx, dy) = scene_corner();
    show.click(dx + 160, dy + 115);
    assert_eq!(show.app.panel, Panel::Board);
    let card = show.app.places(&Command::OpenChat(chat));
    let on_board = card.iter().max_by_key(|r| r.x).unwrap();
    assert_eq!(
        show.click(on_board.x + 20, on_board.y + 5),
        Some(Request::Open(Target::Chat(door)))
    );
    for size in [(640, 360), (960, 540)] {
        show.canvas = Canvas::new(size.0, size.1);
        show.draw();
    }
}

#[test]
fn the_demo_opens_nothing() {
    let mut show = Show::at(45, Lang::Ru);
    assert!(!show.app.guild.waiting().is_empty());
    assert_eq!(show.key(Key::Waiting), None);
    assert!(show.app.notice.is_some());
}

#[test]
fn history_asks_for_a_replay() {
    let mut show = Show::at(30, Lang::En);
    show.key(Key::History);
    assert_eq!(show.app.panel, Panel::History);
    let ended = show
        .app
        .guild
        .agents
        .values()
        .find(|a| !a.is_working())
        .expect("the day has history")
        .id;
    show.app.select(Some(ActorId::Worker(ended)));
    show.draw();
    // The only wide button of the card is the replay one: look for it from below.
    let mut asked = None;
    for y in (0..MIN_SIZE.1).rev() {
        for x in [240, 540] {
            asked = asked.or(show.app.input(Input::Click(x, y)));
        }
        if asked.is_some() {
            break;
        }
        show.app.select(Some(ActorId::Worker(ended)));
        show.draw();
    }
    assert_eq!(asked, Some(Request::Order(Order::Replay(ended))));
}

#[test]
fn nothing_breaks_in_any_size_language_or_moment() {
    let mut show = Show::at(1, Lang::Ru);
    for (step, size) in [(640, 360), (641, 377), (960, 540), (1300, 420)]
        .into_iter()
        .cycle()
        .take(24)
        .enumerate()
    {
        show.canvas = Canvas::new(size.0, size.1);
        show.key(Key::World);
        if step % 3 == 0 {
            show.key(Key::Language);
        }
        if step % 4 == 0 {
            show.key(Key::History);
        }
        show.app.input(Input::Move(size.0 / 2 + 5, size.1 / 2));
        show.app.input(Input::Wheel(-3.0));
        show.run(LOOP / 20);
        assert_eq!(show.canvas.get(size.0 - 1, size.1 - 1) >> 24, 255);
    }
}

#[test]
fn an_empty_house_is_quiet() {
    let mut app = App::new(Mode::Live, 0, Lang::En, PICTURE_TIME, 0);
    app.update(PICTURE_TIME, 0.1, &[]);
    assert_eq!(app.pace(), Pace::Quiet);
    let mut c = Canvas::new(MIN_SIZE.0, MIN_SIZE.1);
    app.render(&mut c);
    let busy = Show::at(40, Lang::En);
    assert_ne!(busy.app.pace(), Pace::Quiet);
}

#[test]
fn the_work_of_the_night_is_there_in_the_morning() {
    let mut show = Show::at(60, Lang::En);
    show.app.mode = Mode::Live;
    let hour = 3_600_000;
    let count = |app: &App| app.guild.visible(&Filter::All, app.since()).count();
    let runs = count(&show.app);
    show.app.update(show.now + 12 * hour, 0.1, &[]);
    assert_eq!(count(&show.app), runs);
    show.app.update(show.now + 25 * hour, 0.1, &[]);
    assert!(count(&show.app) < runs);
}

/// What the first people who saw the app stumbled over.
mod first_meeting {
    use super::*;

    fn state(chat: ChatId, state: ChatState, at: Millis) -> Event {
        Event::new(at, EventKind::ChatState { chat, state })
    }

    #[test]
    fn an_answer_is_announced_until_somebody_looks() {
        let door = Door::App("local_01234567-89ab-cdef-0123-456789abcdef".into());
        let open = Some(Request::Open(Target::Chat(door.clone())));
        let (mut show, chat) = waiting_show(door);
        assert!(!show.app.is_news(chat));
        show.now += 1000;
        let events = [
            state(chat, ChatState::Busy, show.now - 900),
            state(chat, ChatState::Idle, show.now),
        ];
        show.app.update(show.now, 0.1, &events);
        show.draw();
        assert!(show.app.is_news(chat));
        // It is the latest answer in the left column; a click opens the chat.
        let row = show.app.places(&Command::OpenChat(chat));
        assert_eq!(show.click(row[0].x + 5, row[0].y + 5), open);
        assert!(!show.app.is_news(chat), "seen");
        // An old record that is read late is no news.
        let old = [
            state(chat, ChatState::Busy, PICTURE_TIME - 9000),
            state(chat, ChatState::Idle, PICTURE_TIME - 5000),
        ];
        show.app.update(show.now + 100, 0.1, &old);
        assert!(!show.app.is_news(chat));
    }

    #[test]
    fn the_letter_in_the_house_opens_the_chat() {
        let door = Door::App("local_01234567-89ab-cdef-0123-456789abcdef".into());
        let (mut show, chat) = waiting_show(door.clone());
        let end = state(chat, ChatState::Idle, show.now + 1);
        show.now += 100;
        show.app.update(show.now, 0.1, &[end]);
        show.run(20);
        let lead = show.app.stage.actor(ActorId::Lead(chat)).unwrap().clone();
        assert!(lead.is_settled() && !lead.asking);
        let (dx, dy) = scene_corner();
        let (x, y) = (dx + lead.x as i32, dy + lead.y as i32 - 38);
        assert!(show.app.is_clickable(x, y));
        let target = Request::Open(Target::Chat(door));
        assert_eq!(show.click(x, y), Some(target));
    }

    #[test]
    fn nothing_moves_when_somebody_begins_to_wait() {
        let mut show = Show::at(20, Lang::Ru);
        let all = Command::Filter(Filter::All);
        assert!(show.app.guild.waiting().is_empty());
        let before = show.app.places(&all);
        show.run(20);
        assert_eq!(show.app.guild.waiting().len(), 1);
        assert_eq!(show.app.places(&all), before);
    }

    #[test]
    fn projects_keep_their_places_under_the_mouse() {
        let mut show = Show::at(20, Lang::Ru);
        let names =
            |app: &App| -> Vec<_> { app.projects().iter().map(|p| p.name.clone()).collect() };
        let before = names(&show.app);
        let mut changed = false;
        for _ in 0..LOOP {
            show.app.input(Input::Move(30, 150));
            show.run(1);
            let mut free = show.app.guild.projects(show.app.since());
            free.sort_by_key(|p| p.working == 0 && !p.busy && !p.asking);
            changed |= free
                .iter()
                .map(|p| p.name.clone())
                .ne(before.iter().cloned());
            assert_eq!(names(&show.app), before);
        }
        assert!(changed, "there was a reason to move");
    }

    #[test]
    fn the_list_of_tasks_follows_the_choice_at_once() {
        let mut show = Show::at(60, Lang::En);
        let projects = |app: &App| -> Vec<_> {
            let chats = app.latest().map(|a| a.intro.chat);
            let mut names: Vec<_> = chats.map(|c| app.guild.project_of(c)).collect();
            names.sort();
            names.dedup();
            names
        };
        assert!(projects(&show.app).len() > 1);
        let row = show
            .app
            .places(&Command::Filter(Filter::Project("tea-shop".into())));
        show.click(row[0].x + 9, row[0].y + 5);
        assert_eq!(
            projects(&show.app),
            ["tea-shop".into()],
            "the mouse is still there"
        );
        // A chat under its project: only it, and its card with the way to it.
        let chat = show
            .app
            .projects()
            .iter()
            .find(|p| &*p.name == "tea-shop")
            .unwrap()
            .chats[0];
        let row = show.app.places(&Command::Filter(Filter::Chat(chat)));
        show.click(row[0].x + 9, row[0].y + 5);
        assert_eq!(show.app.selected, Some(ActorId::Lead(chat)));
        assert!(!show.app.places(&Command::OpenChat(chat)).is_empty());
    }

    #[test]
    fn all_five_numbers_have_room() {
        for lang in [Lang::Ru, Lang::En] {
            let mut show = Show::at(60, lang);
            let agents: Vec<AgentId> = show.app.guild.agents.keys().copied().collect();
            let tokens = Tokens {
                output: 88_800_000,
                ..Tokens::default()
            };
            let used = |agent| Event::new(show.now, EventKind::Used { agent, tokens });
            let events: Vec<Event> = agents.iter().take(1).map(|a| used(*a)).collect();
            show.app.update(show.now, 0.1, &events);
            for _ in 0..2 {
                show.key(Key::World);
                let last = show.app.places(&Command::Show(Only::Costly));
                assert!(!last.is_empty(), "{lang:?} {}", show.app.world);
            }
        }
    }

    #[test]
    fn a_counter_leads_to_its_runs() {
        let mut show = Show::at(60, Lang::En);
        let place = show.app.places(&Command::Show(Only::Failed));
        show.click(place[0].x + 4, place[0].y + 4);
        assert_eq!(
            (show.app.panel.clone(), show.app.only),
            (Panel::History, Only::Failed)
        );
        let bad: Vec<AgentId> = show
            .app
            .guild
            .agents
            .values()
            .filter(|a| a.outcome().is_some_and(|o| !o.is_good()))
            .map(|a| a.id)
            .collect();
        assert!(!bad.is_empty());
        let good = AgentId::of("demo-past-1");
        let row = |show: &Show, id| {
            let places = show.app.places(&Command::Select(ActorId::Worker(id)));
            places.into_iter().find(|r| r.x > 300)
        };
        assert!(row(&show, good).is_none(), "only those that failed");
        // From the list to a card, and back with Esc.
        let first = row(&show, bad[0]).unwrap();
        show.click(first.x + 5, first.y + 5);
        assert_eq!(show.app.panel, Panel::Card);
        show.key(Key::Escape);
        assert_eq!(
            (show.app.panel.clone(), show.app.only),
            (Panel::History, Only::Failed)
        );
        show.key(Key::Escape);
        assert_eq!(show.app.panel, Panel::None);
        show.key(Key::History);
        assert_eq!(show.app.only, Only::All);
    }

    #[test]
    fn the_monster_leads_to_whoever_fights_it() {
        let mut show = Show::at(45, Lang::En);
        let fighter = show.app.fighter().expect("a check has failed").id;
        let (dx, dy) = scene_corner();
        let (x, y) = (dx + 460, dy + 262);
        assert!(show.app.is_clickable(x, y));
        show.click(x, y);
        assert_eq!(show.app.selected, Some(ActorId::Worker(fighter)));
    }

    #[test]
    fn a_replay_does_not_show_the_present() {
        let mut show = Show::at(30, Lang::En);
        show.watch(AgentId::of("demo-past-3"));
        show.draw();
        assert!(show.app.places(&Command::Filter(Filter::All)).is_empty());
        let back = show.app.places(&Command::StopReplay);
        show.click(back[0].x + 5, back[0].y + 5);
        assert!(show.app.replay.is_none());
    }

    #[test]
    fn a_result_leads_to_its_chat() {
        let mut show = Show::at(60, Lang::En);
        let agent = AgentId::of("demo-past-1");
        let report = show.demo.said(Who::Agent(agent));
        show.app.show_result(Who::Agent(agent), report);
        show.draw();
        let chat = show.app.guild.agents[&agent].intro.chat;
        assert!(!show.app.places(&Command::OpenChat(chat)).is_empty());
        // Both the button and the address in the text open the page.
        assert!(show.app.places(&Command::Link(0)).len() >= 2);
    }

    #[test]
    fn nothing_opens_unseen_under_the_reading_sheet() {
        let mut show = Show::at(60, Lang::En);
        for key in [Key::Board, Key::History, Key::Help, Key::NewTask] {
            let agent = AgentId::of("demo-past-1");
            let report = show.demo.said(Who::Agent(agent));
            show.app.show_result(Who::Agent(agent), report);
            show.draw();
            show.key(key);
            assert!(show.app.reading.is_none(), "{key:?}");
            assert_ne!(show.app.panel, Panel::None);
            show.key(Key::Escape);
            assert_eq!(show.app.panel, Panel::None);
        }
    }

    #[test]
    fn a_click_beside_a_list_does_not_eat_the_next_escape() {
        let mut show = Show::at(60, Lang::En);
        show.key(Key::History);
        let (dx, dy) = scene_corner();
        show.click(dx + 240, dy + 5);
        show.key(Key::Escape);
        assert_eq!(show.app.panel, Panel::None);
    }

    #[test]
    fn the_filter_comes_back_after_the_history_of_a_chat() {
        let mut show = Show::at(60, Lang::En);
        show.app.set_filter(Filter::Project("tea-shop".into()));
        let chat = *show.app.guild.chats.keys().next().unwrap();
        // The line "3 more" of a chat's card.
        let team = Command::Team(chat);
        show.app.act(team);
        show.draw();
        assert_eq!(show.app.filter, Filter::Chat(chat));
        assert_eq!(show.app.panel, Panel::History);
        show.key(Key::Escape);
        assert_eq!(show.app.filter, Filter::Project("tea-shop".into()));
    }

    #[test]
    fn a_longer_address_is_not_taken_for_a_shorter_one() {
        let mut show = Show::at(60, Lang::En);
        let who = Who::Agent(AgentId::of("demo-past-1"));
        let pull = "https://github.com/ann/bakery/pull";
        let text = format!("First {pull}/2\nthen {pull}/27");
        show.app.show_result(who, Report::new(&text, ""));
        show.draw();
        for (n, y) in [(0, 0), (1, 11)] {
            let places = show.app.places(&Command::Link(n));
            let lines: Vec<i32> = places.iter().filter(|r| r.w > 300).map(|r| r.y).collect();
            assert_eq!(lines.len(), 1, "link {n}");
            let first = show.app.places(&Command::Link(0));
            let top = first.iter().find(|r| r.w > 300).unwrap().y;
            assert_eq!(lines[0], top + y);
        }
    }

    #[test]
    fn a_late_replay_does_not_close_the_form() {
        let mut show = Show::at(30, Lang::En);
        let agent = AgentId::of("demo-past-3");
        show.app.loading = Some(agent);
        show.key(Key::NewTask);
        show.app.input(Input::Text("wake up".to_string()));
        let events = show.demo.replay(agent);
        show.app.play(agent, events);
        assert!(show.app.is_typing() && show.app.replay.is_none());
    }

    #[test]
    fn the_form_follows_the_project_on_the_left_but_not_against_a_choice() {
        let mut show = Show::at(30, Lang::En);
        let folder = |name: &str| Some(format!("C:\\demo\\{name}").into());
        let see = |show: &mut Show, name: &str| {
            show.app.set_filter(Filter::Project(name.into()));
            show.key(Key::NewTask);
        };
        see(&mut show, "tea-shop");
        assert_eq!(show.app.task.project, folder("tea-shop"));
        show.app.input(Input::Text("a draft".to_string()));
        show.key(Key::Escape);
        see(&mut show, "pocket-zoo");
        assert_eq!(show.app.task.project, folder("pocket-zoo"));
        // Chosen by hand: opening the form again does not change it.
        show.app
            .act(Command::Project("C:\\demo\\moon-rover".into()));
        show.key(Key::Escape);
        see(&mut show, "pocket-zoo");
        assert_eq!(show.app.task.project, folder("moon-rover"));
    }

    #[test]
    fn an_unread_answer_comes_before_a_later_one() {
        let door = Door::App("local_01234567-89ab-cdef-0123-456789abcdef".into());
        let (mut show, chat) = waiting_show(door);
        show.now += 1000;
        let other = ChatId(78);
        let title = EventKind::Chat {
            chat: other,
            project: "bakery".into(),
            title: "Cakes".into(),
        };
        let events = [
            Event::new(show.now, title),
            state(chat, ChatState::Idle, show.now),
            state(other, ChatState::Busy, show.now),
            state(other, ChatState::Idle, show.now + 500),
        ];
        show.now += 600;
        show.app.update(show.now, 0.1, &events);
        show.draw();
        let first = |show: &Show, id| !show.app.places(&Command::OpenChat(id)).is_empty();
        assert!(first(&show, other) && !first(&show, chat), "the latest");
        show.app.act(Command::Read(Who::Chat(other)));
        show.key(Key::Escape);
        assert!(first(&show, chat) && !first(&show, other), "the unread one");
    }

    #[test]
    fn whoever_waits_is_seen_during_a_replay() {
        let mut show = Show::at(40, Lang::En);
        let waiting = show.app.first_waiting().expect("somebody waits").id;
        show.watch(AgentId::of("demo-past-3"));
        show.draw();
        assert!(!show.app.places(&Command::OpenChat(waiting)).is_empty());
    }

    #[test]
    fn a_demo_that_ran_for_hours_still_has_its_results() {
        let mut show = Show::at(0, Lang::En);
        for _ in 0..(5 * 60) {
            show.now += 60_000;
            let events = show.demo.poll(show.now);
            show.app.update(show.now, 0.1, &events);
        }
        let ended = show.app.guild.agents.values().filter(|a| !a.is_working());
        for a in ended {
            assert!(!show.demo.said(Who::Agent(a.id)).text.is_empty());
        }
    }

    #[test]
    fn every_panel_fits_in_both_languages_and_worlds() {
        for lang in [Lang::Ru, Lang::En] {
            let mut show = Show::at(60, lang);
            for _ in 0..2 {
                for key in [
                    Key::Help,
                    Key::Board,
                    Key::NewTask,
                    Key::Escape,
                    Key::History,
                ] {
                    show.key(key);
                    for x in (5..MIN_SIZE.0).step_by(45) {
                        for y in [8, 40, 70, 90, 200, 345] {
                            show.app.input(Input::Move(x, y));
                            show.draw();
                        }
                    }
                }
                show.key(Key::Escape);
                show.key(Key::World);
            }
        }
    }
}
