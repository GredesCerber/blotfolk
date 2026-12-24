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
    pub tokens: &'static str,
    pub cache: &'static str,
    pub checks: &'static str,
    pub project: &'static str,
    pub chat: &'static str,
    pub kind: &'static str,
    pub now: &'static str,
    pub recent: &'static str,
    pub unknown: &'static str,
    pub watch_again: &'static str,
    pub nothing_today: &'static str,
    pub team: &'static str,
    pub idle: &'static str,
    pub busy: &'static str,
    pub closed: &'static str,
    pub no_claude: &'static str,
    pub untitled: &'static str,
    pub parent: &'static str,
    pub phase: &'static str,
    pub help: &'static str,
    pub in_work: &'static str,
    pub answered: &'static str,
    pub answered_hint: &'static str,
    pub read: &'static str,
    pub helpers: &'static str,
    pub where_: &'static str,
    pub who_does: &'static str,
    pub the_chat: &'static str,
    pub what: &'static str,
    pub usual: &'static str,
    pub of_tokens: &'static str,
    pub task_note: &'static str,
    pub send_task: &'static str,
    pub restore: &'static str,
    pub delegate: &'static str,
    pub empty: &'static str,
    pub too_long: &'static str,
    /// Heading of the chats that need the person.
    pub waits: &'static str,
    pub wants_permission: &'static str,
    pub wants_answer: &'static str,
    pub open_chat: &'static str,
    pub answer_in_terminal: &'static str,
    pub in_terminal: &'static str,
    pub read_result: &'static str,
    pub read_last: &'static str,
    pub fetching: &'static str,
    pub nothing_said: &'static str,
    pub only_demo: &'static str,
    pub bubbles: &'static str,
    pub marks: &'static str,
    pub people: &'static str,
    pub is_working: &'static str,
    /// Plain names of the actions, in the order of `Action::ALL`.
    pub actions: [&'static str; 9],
    pub lead_is: &'static str,
    pub lead_asks: &'static str,
    pub flag_is: &'static str,
    pub fight_is: &'static str,
    pub level_is: &'static str,
    pub key_list: &'static str,
    pub loading: &'static str,
    pub no_replay: &'static str,
    pub lost: &'static str,
}

static RU: Labels = Labels {
    history: "История",
    live: "Сейчас",
    demo: "Демо",
    replay: "Повтор",
    reading: "Читаю записи…",
    model: "Модель",
    time: "Время",
    tokens: "Токены",
    cache: "Из кэша",
    checks: "Проверки",
    project: "Проект",
    chat: "Чат",
    kind: "Тип",
    now: "Сейчас",
    recent: "Последние действия",
    unknown: "неизвестно",
    watch_again: "▶ Посмотреть повтор",
    nothing_today: "За сутки запусков не было",
    team: "Помощники",
    idle: "отдыхает",
    busy: "работает",
    closed: "закрыт",
    no_claude: "Папка с записями Claude Code не найдена. Попробуйте --demo",
    untitled: "Без названия",
    parent: "Позвал",
    phase: "Этап",
    help: "Что есть что",
    in_work: "В работе",
    answered: "Ответили",
    answered_hint: "за сутки, теперь ход за вами",
    read: "читать",
    helpers: "помощники",
    where_: "Где",
    who_does: "Кому",
    the_chat: "сам чат",
    what: "Что сделать",
    usual: "Обычно такая работа",
    of_tokens: "токенов",
    task_note: "Откроется новый чат Claude, где этот текст уже вписан. Работа начнётся, когда вы нажмёте там Enter, и потратит лимиты подписки, как любой чат.",
    send_task: "Открыть в Claude",
    restore: "Вернуть прошлый текст",
    delegate: "Поручи это субагенту",
    empty: "пусто",
    too_long: "Длиннее в ссылку не помещается: конец текста отрезан",
    waits: "Ждут вас",
    wants_permission: "просит разрешение",
    wants_answer: "ждёт ответа",
    open_chat: "Открыть чат в Claude",
    answer_in_terminal: "Ответить в терминале",
    in_terminal: "Этот чат открыт в своём терминале: перейдите туда",
    read_result: "Прочитать результат",
    read_last: "Последний ответ",
    fetching: "Достаю из записей…",
    nothing_said: "Текста нет: агент вернул данные для другой программы или ничего не написал.",
    only_demo: "Это демо: чаты и ссылки здесь выдуманные",
    bubbles: "Облачко над головой: чем занят сейчас",
    marks: "Значки задач",
    people: "Кто здесь",
    is_working: "работает",
    actions: [
        "думает",
        "читает",
        "ищет",
        "в интернете",
        "пишет",
        "запускает команду",
        "раздаёт задачи",
        "ждёт",
        "сдаёт работу",
    ],
    lead_is: "в короне: главный чат, ему несут результаты",
    lead_asks: "машет рукой: ждёт вас, щелчок по «!» откроет чат",
    flag_is: "цвет проекта: полоска в списке и деталь одежды",
    fight_is: "Чудище выходит, когда упала проверка или тест, и сдаётся, когда они прошли.",
    level_is: "Внизу роли: чем больше сделано работ, тем выше уровень.",
    key_list: "Tab мир · W ждут вас · B доска · N задание · H история · L язык · Esc",
    loading: "Загружаю…",
    no_replay: "Запись не читается",
    lost: "Чтение остановилось: откройте программу заново",
};

static EN: Labels = Labels {
    history: "History",
    live: "Live",
    demo: "Demo",
    replay: "Replay",
    reading: "Reading transcripts…",
    model: "Model",
    time: "Time",
    tokens: "Tokens",
    cache: "From cache",
    checks: "Checks",
    project: "Project",
    chat: "Chat",
    kind: "Type",
    now: "Now",
    recent: "Recent actions",
    unknown: "unknown",
    watch_again: "▶ Watch the replay",
    nothing_today: "No runs in the last 24 hours",
    team: "Helpers",
    idle: "resting",
    busy: "working",
    closed: "closed",
    no_claude: "No Claude Code transcripts found. Try --demo",
    untitled: "Untitled",
    parent: "Called by",
    phase: "Phase",
    help: "What is what",
    in_work: "In work",
    answered: "Answered",
    answered_hint: "in 24 hours, your turn now",
    read: "read",
    helpers: "helpers",
    where_: "Where",
    who_does: "For whom",
    the_chat: "the chat itself",
    what: "What to do",
    usual: "Such work usually takes",
    of_tokens: "tokens",
    task_note: "A new Claude chat opens with this text filled in. The work begins when you press Enter there, and it uses the limits of your plan like any chat.",
    send_task: "Open in Claude",
    restore: "Take the last text back",
    delegate: "Give this to the subagent",
    empty: "empty",
    too_long: "A link holds no more: the end of the text is cut off",
    waits: "Waiting for you",
    wants_permission: "asks for a permission",
    wants_answer: "waits for an answer",
    open_chat: "Open the chat in Claude",
    answer_in_terminal: "Answer in a terminal",
    in_terminal: "This chat is open in its own terminal: please go there",
    read_result: "Read the result",
    read_last: "Last reply",
    fetching: "Looking into the transcript…",
    nothing_said: "No text: the agent returned data for another program or wrote nothing.",
    only_demo: "This is the demo: chats and links are made up",
    bubbles: "Bubble over a head: what it does now",
    marks: "Marks of tasks",
    people: "Who is here",
    is_working: "at work",
    actions: [
        "thinks",
        "reads",
        "searches",
        "on the web",
        "writes",
        "runs a command",
        "hands out tasks",
        "waits",
        "turns in the work",
    ],
    lead_is: "with a crown: a main chat, results go to it",
    lead_asks: "waves a hand: waits for you, a click on it opens the chat",
    flag_is: "project colour: the stripe in lists and a bit of clothing",
    fight_is: "The monster comes when a check or a test fails and gives up when it passes.",
    level_is: "Below are the roles: the more work done, the higher the level.",
    key_list: "Tab world · W waiting · B board · N new task · H history · L language · Esc",
    loading: "Loading…",
    no_replay: "The record cannot be read",
    lost: "Reading has stopped: please restart the app",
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

/// A long time in words: `42 м`, `1 ч 43 м`, `46 ч`.
pub fn span(ms: Millis, lang: Lang) -> String {
    let (h, m) = match lang {
        Lang::Ru => ("ч", "м"),
        Lang::En => ("h", "m"),
    };
    let minutes = ms.max(0) / 60_000;
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} {m}"),
        (hours @ 1..10, rest) => format!("{hours} {h} {rest} {m}"),
        (hours, _) => format!("{hours} {h}"),
    }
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
        assert_eq!(span(42 * 60_000, Lang::Ru), "42 м");
        assert_eq!(span(103 * 60_000, Lang::En), "1 h 43 m");
        assert_eq!(span(46 * 3_600_000 + 9, Lang::Ru), "46 ч");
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
    fn wrapping_keeps_the_width_and_the_count() {
        let text = "Проверить перенос данных и заново собрать все отчёты за прошлый год";
        let lines = wrap(text, 90, 2);
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|l| guild_gfx::font::width(l) <= 90));
        assert!(lines[1].ends_with('…'));
        assert!(wrap("", 90, 2).is_empty());
    }
}
