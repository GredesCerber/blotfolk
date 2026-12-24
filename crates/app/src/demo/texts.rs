//! Last messages of the made-up agents and chats: every task has its own.

/// Last messages by the English name of the task: Russian, English.
#[rustfmt::skip]
const AGENTS: &[(&str, &str, &str)] = &[
    ("Find where discounts are counted",
"Скидка считается в трёх местах, и только одно из них верное.

- `cart/total.rs`: верно, один раз на заказ.
- `cart/item.rs`: ещё раз для каждого чая.
- `receipt.rs`: своя копия правила, без округления.

Оставить стоит первое.",
"The discount is counted in three places, and only one of them is right.

- `cart/total.rs`: right, once for an order.
- `cart/item.rs`: once more for every tea.
- `receipt.rs`: its own copy of the rule, without rounding.

The first one should stay."),
    ("Rebuild the cart",
"## Корзина собрана заново
Скидка теперь считается **один раз**, а не при каждом открытии страницы.

- Сумма в корзине и в чеке совпадает.
- Пустая корзина больше не роняет кассу.
- Старые заказы не тронуты.

Проверки: 42 прошли, упавших нет.
Запрос на слияние: https://github.com/example/tea-shop/pull/27
Как это выглядит: https://example.org/tea-shop/preview

### Что осталось
1. Спросить, нужна ли скидка на чай в подарок.
2. Показать новую корзину на телефоне.",
"## The cart is rebuilt
The discount is now counted **once**, not every time the page opens.

- The sum in the cart and in the receipt is the same.
- An empty cart no longer breaks the checkout.
- Old orders are untouched.

Checks: 42 passed, none failed.
Pull request: https://github.com/example/tea-shop/pull/27
How it looks: https://example.org/tea-shop/preview

### What is left
1. Ask whether gift tea gets the discount.
2. Show the new cart on a phone."),
    ("Choose the way around rocks",
"Советую объезд **слева по дуге**: на 12 секунд дольше прямого пути, зато колесо не попадает в тень, где не видно ям.

Прямой путь оставить запасным: он нужен, когда батареи меньше 20 %.",
"I advise the **arc on the left**: 12 seconds longer than the straight way, but no wheel gets into the shadow where holes cannot be seen.

Keep the straight way in reserve: it is needed when the battery is below 20%."),
    ("Learn why the forecast is late",
"Прогноз опаздывает из-за одного города: его погоду ждут до последнего, и остальные стоят в очереди за ним.

Если спрашивать города по отдельности, прогноз выходит на 4 минуты раньше.",
"The forecast is late because of one town: everybody waits in line until its weather arrives.

Asked one by one, the towns give the forecast 4 minutes earlier."),
    ("Repair the sensor build",
"Сборка датчиков снова проходит. Она падала дважды: сначала из-за старого имени датчика, потом из-за проверки, которая ждала это старое имя.

Проверки: 18 прошли, упавших нет.",
"The sensor build passes again. It failed twice: first because of an old name of a sensor, then because of a check that expected that old name.

Checks: 18 passed, none failed."),
    ("Check payments for holes",
"Опасных дыр нет. Две мелочи:

1. Номер заказа можно угадать: идут подряд.
2. Ошибка кассы показывает лишнее, стоит писать короче.",
"No dangerous holes. Two small things:

1. The number of an order can be guessed: they go one after another.
2. An error of the checkout tells too much, it should be shorter."),
    ("Plan the rain map",
"План карты осадков, три шага:

1. Собрать осадки по городам (3 помощника, по алфавиту).
2. Сверить температуру и ветер.
3. Нарисовать карту и показать её на телефоне.",
"The plan of the rain map, three steps:

1. Collect the rain by towns (3 helpers, by the alphabet).
2. Check temperatures and wind.
3. Draw the map and look at it on a phone."),
    ("Collect all wheel settings",
"Настроек колёс 11, они лежат в четырёх файлах. Две спорят друг с другом: наибольшая скорость 5 и 8.",
"There are 11 wheel settings in four files. Two of them contradict each other: the top speed is 5 and 8."),
    ("Draw the weather icons",
"Нарисовал девять значков: солнце, облако, дождь, ливень, снег, град, туман, ветер, гроза.
Посмотреть: https://example.org/weather-owl/icons",
"Nine icons are drawn: sun, cloud, rain, shower, snow, hail, fog, wind, thunder.
To look at: https://example.org/weather-owl/icons"),
    ("Teach the rover to turn around",
"Марсоход разворачивается на месте за 9 секунд и больше не задевает камни.

Проверки: 31 прошла, упавших нет.
Запрос на слияние: https://github.com/example/moon-rover/pull/14",
"The rover turns around on the spot in 9 seconds and no longer touches the rocks.

Checks: 31 passed, none failed.
Pull request: https://github.com/example/moon-rover/pull/14"),
    ("Name the checkout buttons",
"Кнопки в кассе теперь говорят, что будет: «Оплатить 640 ₽» вместо «ОК» и «Вернуться к чаю» вместо «Отмена».",
"The buttons of the checkout now say what happens: \"Pay $8\" instead of \"OK\" and \"Back to the tea\" instead of \"Cancel\"."),
    ("Read the weather service rules",
"Можно спрашивать погоду 60 раз в минуту. Источник надо назвать на странице, хранить ответы разрешено сутки.",
"The weather may be asked for 60 times a minute. The page has to name the source, answers may be kept for a day."),
    ("Find the old routes",
"Нашёл папку со старыми маршрутами, их 14. Смотрю, какие ещё нужны…",
"Found the folder with the old routes, there are 14. Looking which of them are still needed…"),
    ("Review the new cart",
"Новую корзину можно выпускать. Одно замечание: текст «Товар закончился» появляется уже после оплаты, а нужен до неё.",
"The new cart can be released. One remark: \"Out of stock\" appears after the payment, and it is needed before."),
    ("Towns A-F", "Осадки собраны: 38 городов из 38.", "Rain collected: 38 towns of 38."),
    ("Towns G-M", "Осадки собраны: 41 город из 41.", "Rain collected: 41 towns of 41."),
    ("Towns N-Z", "Осадки собраны: 52 города из 52.", "Rain collected: 52 towns of 52."),
    ("Check temperatures",
"Температуры сошлись с метеостанциями. Самая большая разница: 1 градус.",
"The temperatures agree with the weather stations. The largest difference is 1 degree."),
    ("Check the wind",
"Ветер сошёлся во всех городах, кроме двух у моря: там станции стоят на крыше.",
"The wind agrees in all towns but two at the sea: the stations there stand on a roof."),
    ("Repair humidity",
"Влажность теперь в процентах, а не в долях: вместо 0,7 видно 70 %. Проверки прошли.",
"Humidity is now in percent, not in parts: 70% instead of 0.7. The checks passed."),
    ("Describe twelve teas",
"Готовы семь чаёв из двенадцати: улун, сенча, пуэр, матча, ассам, дарджилинг, ройбуш. Перехожу к восьмому.",
"Seven teas of twelve are ready: oolong, sencha, pu-erh, matcha, assam, darjeeling, rooibos. Going on to the eighth."),
    ("Compare delivery options",
"Сравнил почту и курьера, осталось узнать цены самовывоза. Открываю их страницу…",
"Compared the post and the courier, the prices of pickup are left. Opening their page…"),
    ("Repair the turning test",
"Тест поворота снова проходит: он сравнивал углы 0 и 360 градусов и считал их разными.",
"The turning test passes again: it compared the angles 0 and 360 degrees and thought they were different."),
    ("Rewrite the order letter",
"Новое начало письма: «Ваш чай уже собирают». Дальше перепишу срок доставки…",
"The new beginning of the letter: \"Your tea is being packed\". Next I rewrite the delivery time…"),
    ("Should the cart be stored",
"Да, но не дольше семи дней: цены меняются, и старая корзина обещает то, чего уже нет.",
"Yes, but not longer than seven days: prices change, and an old cart promises what is no longer there."),
    ("Record a trip for the show",
"Поездка записана: 40 секунд, два камня, один разворот. Файл лежит рядом с остальными показами.",
"The trip is recorded: 40 seconds, two rocks, one turn. The file lies next to the other shows."),
];

/// What a chat said last: while it works, and when it is the person's turn.
struct Said {
    working: (&'static str, &'static str),
    waiting: (&'static str, &'static str),
}

/// In the order of `CHATS`: Russian, English.
#[rustfmt::skip]
const CHATS: [Said; 6] = [
    Said {
        working: ("Собираю корзину заново. Помощники ищут, где считается скидка, и проверяют оплату. Напишу, когда всё сойдётся.",
                  "Rebuilding the cart. The helpers look for the discount and check the payment. I will write when everything fits."),
        waiting: ("Корзина собрана заново, скидка считается один раз.",
                  "The cart is rebuilt, the discount is counted once."),
    },
    Said {
        working: ("Разбираюсь, почему прогноз опаздывает. Один помощник читает, откуда приходит погода, другой рисует значки.",
                  "Finding out why the forecast is late. One helper reads where the weather comes from, another draws the icons."),
        waiting: ("Прогноз на неделю готов: семь дней, новые значки и карта осадков.\n\nОн больше не опаздывает: погоду каждого города программа запрашивает отдельно.",
                  "The weekly forecast is ready: seven days, new icons and a rain map.\n\nIt is no longer late: every town is asked on its own."),
    },
    Said {
        working: ("Учу марсоход объезжать камни. Советник выбирает дорогу, наладчик чинит сборку датчиков.",
                  "Teaching the rover to go around rocks. The advisor chooses the way, the sensor build is being repaired."),
        waiting: ("Нашёл 14 старых маршрутов, все есть в архиве. Можно ли удалить их из проекта?",
                  "Found 14 old routes, all of them are in the archive. May I delete them from the project?"),
    },
    Said {
        working: ("Описываю чаи для витрины, по две строки на каждый.",
                  "Describing the teas for the shop window, two lines each."),
        waiting: ("Тексты для витрины готовы: двенадцать чаёв, по две строки на каждый. Помощник упёрся в лимит на восьмом, остальные я дописал сам.",
                  "The texts for the shop window are ready: twelve teas, two lines each. The helper ran out of limit at the eighth, I wrote the rest myself."),
    },
    Said {
        working: ("Собираю записи о поломках за месяц.",
                  "Collecting the breakdown records of the month."),
        waiting: ("Журнал поломок собран: 23 записи за месяц. Чаще всего подводило левое заднее колесо, девять раз.",
                  "The breakdown log is ready: 23 records in a month. The left rear wheel failed most often, nine times."),
    },
    Said {
        working: ("Слушаю, какие звуки издаёт ёж.",
                  "Listening to the sounds a hedgehog makes."),
        waiting: ("Подобрал пять звуков для ежа: фырканье, шорох листьев, топот, зевок и довольное пыхтение.",
                  "Five sounds for the hedgehog: a snort, rustling leaves, little steps, a yawn and a happy puff."),
    },
];

/// The last message of whoever did this task: Russian, English.
pub fn of_task(english: &str) -> (&'static str, &'static str) {
    let found = AGENTS.iter().find(|(name, ..)| *name == english);
    found.map_or(("", ""), |(_, ru, en)| (ru, en))
}

pub fn of_chat(n: usize, is_working: bool) -> (&'static str, &'static str) {
    CHATS.get(n).map_or(("", ""), |said| match is_working {
        true => said.working,
        false => said.waiting,
    })
}
