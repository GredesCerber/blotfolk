//! Numbers, times and the few interface words that are the same in every world.

use guild_core::event::Millis;
use guild_kit::Lang;

pub struct Labels {
    pub history: &'static str,
    pub live: &'static str,
    pub demo: &'static str,
    pub replay: &'static str,
    pub reading: &'static str,
    pub model: &'static str,
    pub time: &'static str,
    pub cache: &'static str,
    pub checks: &'static str,
    pub project: &'static str,
    pub chat: &'static str,
    pub now: &'static str,
    pub recent: &'static str,
    pub unknown: &'static str,
    pub watch_again: &'static str,
    pub nothing_today: &'static str,
    pub team: &'static str,
    pub more: &'static str,
    pub free: &'static str,
    pub answered_at: &'static str,
    pub busy: &'static str,
    pub closed: &'static str,
    pub no_claude: &'static str,
    pub untitled: &'static str,
    pub parent: &'static str,
    pub phase: &'static str,
    pub help: &'static str,
    pub in_work: &'static str,
    pub waits_hint: &'static str,
    pub work_hint: &'static str,
    pub answered: &'static str,
    pub answered_hint: &'static str,
    pub new_mark: &'static str,
    pub since: &'static str,
    pub read: &'static str,
    pub where_: &'static str,
    pub who_does: &'static str,
    pub the_chat: &'static str,
    pub chat_does: &'static str,
    pub what: &'static str,
    pub usual: &'static str,
    pub of_tokens: &'static str,
    pub task_note: &'static str,
    pub send_task: &'static str,
    pub sent_note: &'static str,
    pub write_first: &'static str,
    pub choose_project: &'static str,
    pub restore: &'static str,
    pub delegate: &'static str,
    pub empty: &'static str,
    pub too_long: &'static str,
    pub waits: &'static str,
    pub nobody_waits: &'static str,
    pub nobody_answered: &'static str,
    pub wants_permission: &'static str,
    pub wants_answer: &'static str,
    pub open_chat: &'static str,
    pub answer_in_terminal: &'static str,
    pub in_terminal: &'static str,
    pub is_closed: &'static str,
    pub read_result: &'static str,
    pub read_unfinished: &'static str,
    pub read_last: &'static str,
    pub fetching: &'static str,
    pub nothing_said: &'static str,
    pub demo_chat: &'static str,
    pub demo_task: &'static str,
    pub demo_link: &'static str,
    pub bubbles: &'static str,
    pub marks: &'static str,
    pub is_working: &'static str,
    pub about: &'static str,
    pub hand_is: &'static str,
    pub letter_is: &'static str,
    pub flag_is: &'static str,
    pub fight_is: &'static str,
    pub level_is: &'static str,
    pub keys_1: &'static str,
    pub keys_2: &'static str,
    pub loading: &'static str,
    pub no_replay: &'static str,
    /// The name of the app, in the title of the window.
    pub name: &'static str,
    pub lost: &'static str,
    pub memory_damaged: &'static str,
    pub memory_later: &'static str,
    pub memory_shut: &'static str,
    pub welcome: &'static str,
    pub welcome_demo: &'static str,
    pub chats_alone: &'static str,
    pub back_to_now: &'static str,
    pub replay_note: &'static str,
    pub tip_working: &'static str,
    pub tip_busy_chats: &'static str,
    pub tip_done: &'static str,
    pub tip_failed: &'static str,
    pub tip_time: &'static str,
    pub tip_tokens: &'static str,
    pub tip_cached: &'static str,
    pub tip_click: &'static str,
    pub tip_world: &'static str,
    pub tip_live: &'static str,
    pub tip_demo: &'static str,
    pub tip_done_role: &'static str,
    pub tip_next: &'static str,
    pub tip_answer: &'static str,
    pub tip_only: &'static str,
    pub tip_waits: &'static str,
    pub tip_answered: &'static str,
    pub tip_terminal: &'static str,
    pub tip_foreign: &'static str,
    pub sign_waits: &'static str,
    pub sign_letter: &'static str,
    pub in_trouble: &'static str,
    pub no_folders: &'static str,
    pub folder_gone: &'static str,
    pub no_program: &'static str,
    pub not_opened: &'static str,
    pub tip_fight: &'static str,
    pub tip_fighter: &'static str,
    pub all: &'static str,
    /// Plain names of the actions, in the order of `Action::ALL`.
    pub actions: [&'static str; 9],
    /// How a task ended, plainly: done, failed, limit, stopped, vanished.
    pub outcomes: [&'static str; 5],
    /// The same as a sentence.
    pub reasons: [&'static str; 5],
    /// What the roles do, in the order of `Role::ALL`.
    pub roles_do: [&'static str; 8],
    /// What happens in the rooms, in the order of `Place::ALL`.
    pub places_do: [&'static str; 11],
}

static RU: Labels = Labels {
    history: "История",
    live: "Сейчас",
    demo: "Демо",
    replay: "Повтор",
    reading: "Читаю записи…",
    model: "Модель",
    time: "Время",
    cache: "Из кэша",
    checks: "Проверки",
    project: "Проект",
    chat: "Чат",
    now: "Сейчас",
    recent: "Последние действия",
    unknown: "неизвестно",
    watch_again: "▶ Посмотреть повтор",
    nothing_today: "За сутки таких запусков не было",
    team: "Помощники за сутки",
    more: "ещё",
    free: "свободен",
    answered_at: "ответил в",
    busy: "работает",
    closed: "закрыт",
    no_claude: "Записей Claude Code здесь нет. Посмотрите выдуманные: --demo",
    untitled: "Без названия",
    parent: "Позвал",
    phase: "Этап",
    help: "Что здесь происходит",
    in_work: "В работе",
    waits_hint: "стоят, пока вы не ответите",
    work_hint: "сейчас, без вас",
    answered: "Ответили",
    answered_hint: "за сутки, можно читать",
    new_mark: "новый",
    since: "с",
    read: "читать",
    where_: "Проект",
    who_does: "Кто сделает",
    the_chat: "Новый чат",
    chat_does: "Новый чат сделает всё сам или позовёт помощников, если решит.",
    what: "Что сделать",
    usual: "Обычно",
    of_tokens: "токенов",
    task_note: "Откроется новый чат Claude, где этот текст уже вписан. Работа начнётся, когда вы нажмёте там Enter, и потратит лимиты подписки, как любой чат.",
    send_task: "Открыть в Claude",
    sent_note: "Задание ждёт в Claude: нажмите там Enter",
    write_first: "Сначала напишите, что сделать",
    choose_project: "Сначала выберите проект",
    restore: "Вернуть прошлый текст",
    delegate: "Поручи это субагенту",
    empty: "пусто",
    too_long: "Длиннее в ссылку не помещается: конец текста отрезан",
    waits: "Ждут вас",
    nobody_waits: "сейчас никто",
    nobody_answered: "пока никто",
    wants_permission: "просит разрешение",
    wants_answer: "ждёт ответа",
    open_chat: "Открыть чат в Claude",
    answer_in_terminal: "Ответить в терминале",
    in_terminal: "Этот чат открыт в своём терминале: перейдите туда",
    is_closed: "Этот чат закрыт. Откройте его в Claude из списка чатов",
    read_result: "Прочитать результат",
    read_unfinished: "Прочитать, что успел",
    read_last: "Последний ответ",
    fetching: "Достаю из записей…",
    nothing_said: "Текста нет: агент вернул данные для другой программы или ничего не написал.",
    demo_chat: "Это демо. С вашими чатами здесь откроется нужный чат в Claude",
    demo_task: "Это демо. С вашими чатами откроется новый чат с этим текстом",
    demo_link: "Это демо: ссылки и файлы здесь выдуманные",
    bubbles: "Облачко над головой: чем занят сейчас",
    marks: "Как закончилась задача",
    is_working: "ещё в работе",
    about: "Чаты Claude Code на этом компьютере и их помощники (субагенты). В короне сам чат. Без короны его помощники: берут задачи, работают и приносят ему результат.",
    hand_is: "чат ждёт вас: щелчок по «!» откроет его",
    letter_is: "чат ответил, пока вы не смотрели",
    flag_is: "цвет проекта: в списках и на одежде",
    fight_is: "Чудище выходит, когда упала проверка или тест, и уходит, когда они прошли.",
    level_is: "Внизу роли помощников: чем больше сдано работ, тем выше уровень.",
    keys_1: "Tab другой мир · W кто ждёт · B доска · N задание · H история",
    keys_2: "L язык · Esc назад · F11 на весь экран",
    loading: "Загружаю…",
    no_replay: "Запись не читается",
    name: "Кляксики",
    lost: "Чтение остановилось: откройте программу заново",
    memory_damaged: "Файл настроек был повреждён: он отложен, начат новый",
    memory_later: "Настройки от более новой версии: здесь они не изменятся",
    memory_shut: "Настройки не сохраняются: нет доступа к папке программы",
    welcome: "В короне ваши чаты Claude Code, без короны их помощники. Щёлкните любого",
    welcome_demo: "Демо. В короне чаты Claude Code, без короны их помощники. Щёлкните любого",
    chats_alone: "Помощников сейчас нет: чаты работают сами",
    back_to_now: "← К настоящему",
    replay_note: "Так это было. Остальные чаты сейчас не показаны.",
    tip_working: "Помощники за работой прямо сейчас",
    tip_busy_chats: "чатов в короне работает",
    tip_done: "Помощники, которые сдали работу за сутки",
    tip_failed: "Не довели до конца за сутки",
    tip_time: "Время всех помощников за сутки, сложенное вместе",
    tip_tokens: "Токены помощников за сутки, без самих чатов",
    tip_cached: "и ещё из кэша, намного дешевле",
    tip_click: "Щелчок покажет список",
    tip_world: "Те же чаты и помощники, другой вид",
    tip_live: "Настоящие чаты этого компьютера",
    tip_demo: "Чаты и задачи выдуманы, ваши не показаны",
    tip_done_role: "сдано работ",
    tip_next: "осталось работ",
    tip_answer: "Щелчок откроет чат в Claude",
    tip_only: "Щелчок оставит в доме только этот чат",
    tip_waits: "Эти чаты стоят, пока вы не ответите",
    tip_answered: "Чаты, которые закончили за сутки",
    tip_terminal: "Щелчок откроет его в терминале",
    tip_foreign: "Он открыт в своём терминале",
    sign_waits: "Чат ждёт вас",
    sign_letter: "Чат ответил",
    in_trouble: "Проверка упала. Чудище уйдёт, когда она пройдёт.",
    no_folders: "Проектов пока нет: откройте любой чат в Claude",
    folder_gone: "Папки этого проекта больше нет",
    no_program: "Claude Code не найден среди программ",
    not_opened: "Не получилось открыть",
    tip_fight: "Упала проверка",
    tip_fighter: "разбирается",
    all: "все задачи",
    actions: [
        "думает",
        "читает",
        "ищет",
        "в интернете",
        "пишет",
        "запускает команду",
        "раздаёт задачи",
        "следит за командой",
        "сдаёт работу",
    ],
    outcomes: [
        "готово",
        "ошибка",
        "лимит подписки",
        "остановлен",
        "вестей больше нет",
    ],
    reasons: [
        "Работа сдана.",
        "Claude ответил ошибкой, и помощник не смог продолжить.",
        "Лимит подписки кончился посреди работы.",
        "Его остановили вы или сам чат.",
        "Вестей больше нет: чат закрыли или связь прервалась.",
    ],
    roles_do: [
        "быстро находит, где что лежит",
        "читает и объясняет",
        "даёт совет в трудных решениях",
        "ищет ошибки в готовом",
        "чинит сборку и тесты",
        "пишет и правит код",
        "составляет план работы",
        "всё остальное",
    ],
    places_do: [
        "сюда приходят новые помощники",
        "чаты за работой, сюда несут результаты",
        "помощники читают файлы",
        "ищут по проекту",
        "ищут в интернете",
        "советник думает над решением",
        "пишут и правят код",
        "запускают команды и проверки",
        "щелчок откроет список всех чатов",
        "отдыхают чаты, которые уже ответили",
        "сюда выходит чудище, когда падает проверка",
    ],
};

static EN: Labels = Labels {
    history: "History",
    live: "Live",
    demo: "Demo",
    replay: "Replay",
    reading: "Reading transcripts…",
    model: "Model",
    time: "Time",
    cache: "Cached",
    checks: "Checks",
    project: "Project",
    chat: "Chat",
    now: "Now",
    recent: "Recent actions",
    unknown: "unknown",
    watch_again: "▶ Watch the replay",
    nothing_today: "No such runs in the last 24 hours",
    team: "Helpers, last 24 hours",
    more: "more",
    free: "free",
    answered_at: "answered at",
    busy: "working",
    closed: "closed",
    no_claude: "No Claude Code transcripts here. Look at made-up ones: --demo",
    untitled: "Untitled",
    parent: "Called by",
    phase: "Phase",
    help: "What is going on here",
    in_work: "In progress",
    waits_hint: "stopped until you answer",
    work_hint: "now, without you",
    answered: "Answered",
    answered_hint: "in 24 hours, ready to read",
    new_mark: "new",
    since: "since",
    read: "read",
    where_: "Project",
    who_does: "Who does it",
    the_chat: "The new chat",
    chat_does: "The new chat does it itself, or calls helpers if it wants to.",
    what: "Task",
    usual: "Usually",
    of_tokens: "tokens",
    task_note: "A new Claude chat opens with this text filled in. Work starts when you press Enter there and counts toward your plan limits, like any chat.",
    send_task: "Open in Claude",
    sent_note: "The task waits in Claude: press Enter there",
    write_first: "First write what to do",
    choose_project: "First choose a project",
    restore: "Restore the last text",
    delegate: "Give this to the subagent",
    empty: "empty",
    too_long: "A link holds no more: the end of the text is cut off",
    waits: "Waiting for you",
    nobody_waits: "nobody now",
    nobody_answered: "nobody yet",
    wants_permission: "asks for permission",
    wants_answer: "waiting for your answer",
    open_chat: "Open the chat in Claude",
    answer_in_terminal: "Answer in a terminal",
    in_terminal: "This chat is open in its own terminal: please go there",
    is_closed: "This chat is closed. Open it in Claude from the list of chats",
    read_result: "Read the result",
    read_unfinished: "Read how far it got",
    read_last: "Last reply",
    fetching: "Looking into the transcript…",
    nothing_said: "No text: the agent returned data for another program or wrote nothing.",
    demo_chat: "This is the demo. With your chats, the right one opens in Claude",
    demo_task: "This is the demo. With your chats, a new one opens with this text",
    demo_link: "This is the demo: links and files are made up",
    bubbles: "The bubble shows what they are doing",
    marks: "How a task ended",
    is_working: "still working",
    about: "The Claude Code chats of this computer and their helpers (subagents). A crown means a chat. Those without one are its helpers: they take tasks, do them and bring the result back.",
    hand_is: "the chat waits for you: a click on \"!\" opens it",
    letter_is: "the chat has answered while you were away",
    flag_is: "colour of the project: in lists and on clothes",
    fight_is: "The monster comes when a check or a test fails and leaves once it passes.",
    level_is: "At the bottom are the roles of helpers: they level up as they finish tasks.",
    keys_1: "Tab other world · W who waits · B board · N new task · H history",
    keys_2: "L language · Esc back · F11 full screen",
    loading: "Loading…",
    no_replay: "The record cannot be read",
    name: "Klyaksiki",
    lost: "Reading has stopped: please restart the app",
    memory_damaged: "The settings file was damaged: it is set aside, a new one is begun",
    memory_later: "The settings are from a later version: they stay as they are",
    memory_shut: "Settings are not saved: no access to the folder of the app",
    welcome: "With a crown: your Claude Code chats. Without: their helpers. Click anyone",
    welcome_demo: "Demo. With a crown: Claude Code chats. Without: their helpers. Click anyone",
    chats_alone: "No helpers now: the chats work on their own",
    back_to_now: "← Back to the present",
    replay_note: "This is how it went. Other chats are not shown now.",
    tip_working: "Helpers at work right now",
    tip_busy_chats: "crowned chats at work",
    tip_done: "Helpers that finished in the last 24 hours",
    tip_failed: "Not finished in the last 24 hours",
    tip_time: "Work time of all helpers in 24 hours, added up",
    tip_tokens: "Tokens of the helpers in 24 hours, without the chats",
    tip_cached: "and from the cache, much cheaper",
    tip_click: "Click for the list",
    tip_world: "The same chats and helpers, another look",
    tip_live: "Real chats of this computer",
    tip_demo: "Made-up chats and tasks, yours are not shown",
    tip_done_role: "tasks done",
    tip_next: "tasks left",
    tip_answer: "Click to open the chat in Claude",
    tip_only: "Click to see only this chat in the house",
    tip_waits: "These chats stand still until you answer",
    tip_answered: "Chats that finished in the last 24 hours",
    tip_terminal: "Click to open it in a terminal",
    tip_foreign: "It is open in its own terminal",
    sign_waits: "The chat waits for you",
    sign_letter: "The chat has answered",
    in_trouble: "A check failed. The monster leaves once it passes.",
    no_folders: "No projects yet: open any chat in Claude",
    folder_gone: "The folder of this project is gone",
    no_program: "Claude Code is not found among the programs",
    not_opened: "It could not be opened",
    tip_fight: "A check failed",
    tip_fighter: "is on it",
    all: "all tasks",
    actions: [
        "thinks",
        "reads",
        "searches",
        "on the web",
        "writes",
        "runs a command",
        "hands out tasks",
        "watches a command",
        "turns in the work",
    ],
    outcomes: ["done", "an error", "plan limit", "stopped", "no more news"],
    reasons: [
        "The work is done.",
        "Claude answered with an error and the helper could not go on.",
        "The plan limit ran out in the middle of the work.",
        "It was stopped by you or by its chat.",
        "No more news: the chat was closed or the connection broke.",
    ],
    roles_do: [
        "quickly finds where things are",
        "reads and explains",
        "advises on hard decisions",
        "looks for mistakes in finished work",
        "repairs builds and tests",
        "writes and changes code",
        "plans the work",
        "everything else",
    ],
    places_do: [
        "new helpers come in here",
        "chats at work, results are brought here",
        "helpers read files",
        "they search the project",
        "they search the web",
        "the advisor thinks about a decision",
        "they write and change code",
        "they run commands and checks",
        "click for the list of all chats",
        "chats that have answered rest here",
        "the monster comes here when a check fails",
    ],
};

pub fn labels(lang: Lang) -> &'static Labels {
    match lang {
        Lang::Ru => &RU,
        Lang::En => &EN,
    }
}

/// `0:07`, `12:07`, `1:24:07`.
pub fn clock(ms: Millis) -> String {
    let s = ms.max(0) / 1000;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// A long time in words: `42 мин`, `1 ч 43 мин`, `46 ч`.
pub fn span(ms: Millis, lang: Lang) -> String {
    let (h, m) = match lang {
        Lang::Ru => ("ч", "мин"),
        Lang::En => ("h", "min"),
    };
    let minutes = ms.max(0) / 60_000;
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} {m}"),
        (hours @ 1..10, rest) => format!("{hours} {h} {rest} {m}"),
        (hours, _) => format!("{hours} {h}"),
    }
}

/// How long something took, to be read, not measured: `45 с`, `34 мин`, `1 ч 48 мин`.
pub fn lasted(ms: Millis, lang: Lang) -> String {
    let (h, m, s) = match lang {
        Lang::Ru => ("ч", "мин", "с"),
        Lang::En => ("h", "min", "s"),
    };
    let seconds = ms.max(0) / 1000;
    match (seconds / 3600, seconds / 60 % 60) {
        (0, 0) => format!("{seconds} {s}"),
        (0, minutes) => format!("{minutes} {m}"),
        (hours, 0) => format!("{hours} {h}"),
        (hours, minutes) => format!("{hours} {h} {minutes} {m}"),
    }
}

/// `1 помощник`, `3 помощника`, `5 помощников`.
pub fn helpers(n: usize, lang: Lang) -> String {
    let word = match (lang, n % 10, n % 100) {
        (Lang::En, ..) if n == 1 => "helper",
        (Lang::En, ..) => "helpers",
        (Lang::Ru, _, 11..=14) => "помощников",
        (Lang::Ru, 1, _) => "помощник",
        (Lang::Ru, 2..=4, _) => "помощника",
        (Lang::Ru, ..) => "помощников",
    };
    format!("{n} {word}")
}

/// Hours and minutes of a moment, `offset` being the local time zone.
pub fn hour(at: Millis, offset: Millis) -> String {
    let minutes = (at + offset).div_euclid(60_000).rem_euclid(24 * 60);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// `950`, `12K`, `1.2M` (`1,2M` in Russian).
pub fn short(n: u64, lang: Lang) -> String {
    let with_tenths = |value: f64, unit: &str| {
        let text = format!("{value:.1}{unit}");
        match lang {
            Lang::Ru => text.replace('.', ","),
            Lang::En => text,
        }
    };
    match n {
        0..1_000 => n.to_string(),
        1_000..10_000 => with_tenths((n / 100) as f64 / 10.0, "K"),
        10_000..1_000_000 => format!("{}K", n / 1000),
        1_000_000..100_000_000 => with_tenths((n / 100_000) as f64 / 10.0, "M"),
        _ => format!("{}M", n / 1_000_000),
    }
}

/// Words put into lines not wider than `max` pixels, at most `lines` of them.
pub fn wrap(text: &str, max: i32, lines: usize) -> Vec<String> {
    use guild_gfx::font;
    let mut out: Vec<String> = Vec::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(first) = words.next() {
        let mut line = first.to_string();
        while let Some(next) = words.peek() {
            let longer = format!("{line} {next}");
            if font::width(&longer) > max {
                break;
            }
            line = longer;
            words.next();
        }
        if out.len() + 1 == lines && words.peek().is_some() {
            let rest: Vec<&str> = words.collect();
            line = format!("{line} {}", rest.join(" "));
            out.push(font::fit(&line, max));
            return out;
        }
        out.push(font::fit(&line, max));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times() {
        assert_eq!(clock(7_400), "0:07");
        assert_eq!(clock(727_000), "12:07");
        assert_eq!(clock(5_047_000), "1:24:07");
        assert_eq!(clock(-5), "0:00");
        assert_eq!(span(42 * 60_000, Lang::Ru), "42 мин");
        assert_eq!(span(103 * 60_000, Lang::En), "1 h 43 min");
        assert_eq!(span(46 * 3_600_000 + 9, Lang::Ru), "46 ч");
        assert_eq!(lasted(45_900, Lang::Ru), "45 с");
        let count = |n| helpers(n, Lang::Ru);
        assert_eq!(count(21), "21 помощник");
        assert_eq!(count(3), "3 помощника");
        assert_eq!(count(12), "12 помощников");
        assert_eq!(lasted(2_049_000, Lang::En), "34 min");
        assert_eq!(lasted(6_480_000, Lang::Ru), "1 ч 48 мин");
        assert_eq!(hour(0, 5 * 3_600_000), "05:00");
        assert_eq!(hour(-60_000, 0), "23:59");
    }

    #[test]
    fn numbers() {
        assert_eq!(short(950, Lang::En), "950");
        assert_eq!(short(1_250, Lang::En), "1.2K");
        assert_eq!(short(12_900, Lang::En), "12K");
        assert_eq!(short(1_290_000, Lang::Ru), "1,2M");
        assert_eq!(short(340_000_000, Lang::Ru), "340M");
    }

    #[test]
    fn long_notes_fit_into_the_smallest_window() {
        for label in [labels(Lang::Ru), labels(Lang::En)] {
            for text in [label.memory_damaged, label.memory_later, label.memory_shut] {
                assert!(guild_gfx::font::width(text) < 440, "{text}");
            }
        }
    }

    #[test]
    fn wrapping_keeps_the_width_and_the_count() {
        let text = "Проверить перенос данных и заново собрать все отчёты за прошлый год";
        let lines = wrap(text, 90, 2);
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|l| guild_gfx::font::width(l) <= 90));
        assert!(lines[1].ends_with('…'));
        assert!(wrap("", 90, 2).is_empty());
    }
}
