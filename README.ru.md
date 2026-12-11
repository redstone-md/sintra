<div align="center">

<img src="docs/assets/banner.svg" alt="Sintra" width="100%">

[English](README.md) · **Русский**

[![Release](https://img.shields.io/github/v/release/redstone-md/sintra?include_prereleases&label=release)](https://github.com/redstone-md/sintra/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)
[![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-orange)](rust-toolchain.toml)

Sintra — открытый self-hosted ИИ-ассистент. Он сидит в голосовом канале
Discord, в Telegram и Slack, откликается на своё имя, включает музыку и меняет
громкость по команде, а для дел использует MCP-серверы и скиллы. Написан на Rust
и рассчитан на Raspberry Pi 4 с 4 ГБ памяти: распознавание и синтез речи
работают прямо на Pi.

</div>

> **Статус:** ранняя разработка. Текстовый чат (терминал, веб-панель, Telegram,
> Discord) работает с настоящими LLM-провайдерами, инструментами, `acl.toml` и
> историей в SQLite. Локальная речь работает прямо на машине, по-русски и
> по-английски, а `sintra voice-test` проводит целый голосовой ход без Discord.
> Голос и музыка в Discord собраны, но ещё не проверены на живом сервере, а на
> Raspberry Pi пока ничего не измерено; см. [роадмап](docs/architecture.md#roadmap).

## Содержание

- [Возможности](#возможности)
- [Быстрый старт](#быстрый-старт)
- [Использование](#использование)
- [Конфигурация](#конфигурация)
- [Структура проекта](#структура-проекта)
- [Документация](#документация)
- [Как внести вклад](#как-внести-вклад)
- [Лицензия](#лицензия)

## Возможности

Работает сейчас:

- **Локальная речь, без облака:** `sintra-speech` определяет речь (Silero),
  потоково распознаёт её (zipformer) и синтезирует голос (Piper) через
  sherpa-onnx на русском и английском; `sintra serve` сам запускает и
  перезапускает его. Распознавание подтянуто к имени «Синтра»: по-русски оно
  слышно в 4 из 5 синтезированных команд, по-английски начальное "Sintra"
  ещё часто теряется.
- **Профили железа вплоть до сервера:** `pi4`, `pi5`, `desktop`, `server` или
  `auto`, по умолчанию: он определяет машину сам. На `desktop` и `server` каждая законченная фраза распознаётся ещё
  раз моделью GigaAM v3 или Parakeet TDT, которая слышит имя в 29 из 32
  русских и 59 из 64 английских тестовых команд при WER 1,5% и 5,3%; `server`
  ещё обслуживает 16 говорящих сразу и говорит голосами Supertonic 3 с
  частотой 44,1 кГц ([docs/getting-started.md](docs/getting-started.md#running-on-a-server)).
- **Облачный итоговый текст по желанию:** с `[speech] final_recognizer =
  "nvidia"` и бесплатным `NVIDIA_API_KEY` итоговый текст каждой фразы даёт
  облачный Whisper large-v3 от NVIDIA, а при любой ошибке используется
  локальный. По умолчанию выключено: когда включено, запись фраз уходит с
  машины.
- **Выбор голоса:** 19 голосов Piper `medium` (4 русских, 15 английских),
  3 голоса Piper `high`, 20 голосов Supertonic (10 русских, 10 английских) и
  5 русских голосов Vosk, из них 19 русских, с проверенными лицензиями
  датасетов; каждый выбирает голос и скорость голосом
  («смени голос на Ирину», "speak faster") или `/voice`, у комнаты может быть
  свой, а в панели голоса скачиваются, прослушиваются и назначаются по
  умолчанию ([docs/voice.md](docs/voice.md#choosing-a-voice)).
- **Русский текст читается как человеком:** числа, даты, деньги, единицы,
  сокращения и английские названия становятся словами в нужном падеже,
  восстанавливается ё, а ударения ставит RUAccent ещё до синтеза
  ([docs/speech.md](docs/speech.md#russian-text-front-end)).
- **Выразительная речь:** агент размечает голосовые ответы настроением,
  громкостью, паузами и звуками (`[радостно]`, `[whisper]`, `[пауза 400]`,
  `[звук:бадум-тсс]`); ядро превращает их в темп и громкость, не трогая
  высоту голоса, а `sintra voice-test --say` даёт их послушать
  ([docs/voice.md](docs/voice.md#expressive-speech)).
- **Саундпад:** своя папка мемных звуков, которые играют в голосовом канале
  по воле агента, по `/sound bruh` или «Синтра, звук бадум-тсс»; новые
  берутся с MyInstants, Freesound, по ссылке или из файла и выравниваются по
  громкости под голос ([docs/soundpad.md](docs/soundpad.md)).
- **Запись:** «Синтра, начни запись» или `/record start` записывает
  голосовой канал: по дорожке Ogg Opus на каждого участника, на Синтру,
  музыку и звуки, плюс общий микс; все в канале получают уведомление, и
  остановить запись может любой. Записи слушаются в панели как многодорожечные
  (mute, solo и громкость дорожки) или воспроизводятся в канале
  ([docs/recording.md](docs/recording.md)).
- **Голосовой ход без Discord:** `sintra voice-test ru.wav` пропускает запись
  через тот же звуковой тракт, что и Discord, и показывает расшифровку,
  обращение по имени, быструю команду и озвученный ответ
  ([docs/voice.md](docs/voice.md#running-on-a-raspberry-pi)).
- **Быстрые команды без LLM:** «Синтра, включи джаз», "louder", «чуть тише»,
  «громкость сорок», «следующую», а также `/play`, `/skip`, `/volume` в чате
  Discord, по-русски и по-английски ([docs/music.md](docs/music.md)).
- **Бесплатные провайдеры цепочкой:** NVIDIA NIM, Gemini, Groq, OpenRouter или
  свой llama.cpp; при лимите Sintra переходит к следующему, а сбойный
  отдыхает с растущей паузой. Объём истории для ответа берётся из окна
  контекста модели на models.dev, а длинные разговоры сворачиваются в сводку в
  фоне с сохранением постоянных просьб вроде тона или режима, а не обрезаются.
- **Аккаунт ChatGPT как провайдер:** вход с подпиской ChatGPT Plus или Pro
  (`sintra auth login chatgpt`, код устройства для Pi без экрана или из
  веб-панели) и модели Codex без API-ключа
  ([docs/chatgpt.md](docs/chatgpt.md)).
- **Сначала права доступа:** люди и их аккаунты Telegram и Discord перечислены
  в `acl.toml`, незнакомцев Sintra не слушает; роли, уровень доверия к личности
  и размер аудитории проверяются перед каждым вызовом инструмента; запрещённые
  инструменты модель не видит. На странице «Пользователи» в панели можно
  добавить людей, привязать аккаунты (в том числе тех, кто только что написал),
  изменить роли и правила и применить их без перезапуска
  ([docs/users.md](docs/users.md)).
- **Помощь на каждый день:** поиск в интернете (SearXNG, Brave, Tavily или
  DuckDuckGo без ключа) и чтение страниц с защитой локальной сети, погода из
  Open-Meteo, калькулятор с единицами измерения, курсы валют, личные заметки
  и списки («добавь молоко в список покупок») и время в других городах;
  ответы короткие, по-русски или по-английски ([docs/tools.md](docs/tools.md)).
- **Помнит разговоры:** история чатов веб-панели, каналов и терминала хранится в
  одном файле SQLite и переживает перезапуск.
- **Помнит вас:** после «запомни, что я живу в Казани» погода по умолчанию
  берётся для Казани; факты, имя для обращения, «ты» или «вы», тон и длина
  ответов хранятся для каждого человека и влияют только на ответы ему. Пароли
  и номера карт не сохраняются, имя и характер ассистента задаются один раз,
  и всё остаётся на устройстве, кроме подсказки вашему LLM-провайдеру.
  Голос, Telegram, Discord и панель делят одну память и знают, что вы
  недавно говорили в других
  ([docs/memory.md](docs/memory.md)).
- **Команды в чате:** `/help`, `/clear`, `/stop`, `/context`, `/btw`, `/model`,
  `/status`, `/reminders`, `/memory` и `/profile` Sintra выполняет без языковой модели, по-русски или по-английски,
  и показывает в меню команд Telegram и Discord
  ([docs/channels.md](docs/channels.md#commands)).
- **MCP-серверы:** инструменты любого сервера Model Context Protocol через
  stdio или streamable HTTP, по тем же правилам доступа; большие наборы
  инструментов скрыты, пока их не найдёт `tools.search`
  ([docs/mcp.md](docs/mcp.md)).
- **Навыки:** навыки `SKILL.md` в формате Claude и OpenClaw: список в промпте,
  загрузка по требованию, `/use <навык>`, установка с GitHub с замком SHA-256
  или правка прямо в панели с предпросмотром Markdown. Загруженный навык
  остаётся включённым в разговоре, пока его не выключат
  ([docs/skills.md](docs/skills.md)).
- **Веб-панель:** все настройки в браузере, её раздаёт тот же бинарник:
  цепочка LLM из 25 готовых пресетов провайдеров, модели с возможностями и
  ценами из models.dev, ключи, голос и музыка, боты Telegram и Discord с их
  текущим состоянием, запланированные задания, память и профиль каждого
  человека, персона, а также разбор фраз; боковая панель по задачам с
  живыми счётчиками, страница каналов, светлая и тёмная темы, русский и
  английский, меню команд по Ctrl+K.
- **Мониторинг в реальном времени:** процессор и память по процессам
  (Sintra, речевой движок, Chrome, ffmpeg, yt-dlp, MCP-серверы), p50/p90/p99
  каждого этапа ответа, сравнение LLM-провайдеров и инструментов, ошибки и
  переключения на запасного провайдера, что выполняется прямо сейчас и
  водопад каждого недавнего хода, раз в секунду в веб-панели; по желанию
  Prometheus `/metrics`. Текст сообщений не записывается
  ([docs/metrics.md](docs/metrics.md)).
- **Собирается для Raspberry Pi 4:** `sintra` и `sintra-speech`
  кросс-компилируются под 64-битную Raspberry Pi OS; звук голоса хранится
  только в памяти и не пишется на диск.

Собрано, но ещё не проверено на живом сервере Discord:

- **Голос в Discord:** по `/join` (или следом за владельцем) Sintra заходит в
  голосовой канал, слушает только тех, кто есть в `acl.toml`, отвечает
  голосом, приглушает музыку, пока говорит, и замолкает, если её перебить.
  Команды действуют только на тот голосовой канал, где вы сидите, а ответ,
  который не удалось озвучить, приходит вам в личные сообщения, а не в чат
  канала. Шифрование DAVE даёт songbird.
- **Разговор:** после ответа несколько секунд можно продолжать без имени;
  «Синтра, давай поболтаем» включает режим болтовни для комнаты до «хватит
  болтать». Если заговорить поверх ответа, Sintra замолкает и отменяет ответ
  (услышанное остаётся в истории), «стоп» просто заставляет её замолчать, а
  ответ звучит по предложениям, пока модель его пишет
  ([docs/voice.md](docs/voice.md#conversation)).
- **Музыка:** интернет-радио с radio-browser.info (поиск «джаз» и переход на
  другую станцию проверены вживую), YouTube, SoundCloud и ссылки через yt-dlp;
  ссылки Spotify играют тот же трек из SoundCloud или YouTube. Запрос получает
  ответ сразу, а музыка включается, когда найдена.
- **Состояние переживает перезапуск:** после сбоя или `systemctl restart`
  Sintra возвращается в голосовой канал, если там ещё есть люди, и
  восстанавливает очередь, место в текущем треке и громкость; `/leave` это
  забывает ([docs/voice.md](docs/voice.md#state-across-restarts)).

- **Таймеры, будильники и напоминания:** «поставь таймер на 5 минут» или
  "set a timer for 10 minutes" выполняются сразу, без LLM; «напомни завтра в
  9 позвонить маме», будильники по будням и задачи агента вроде «каждое утро
  в 8 рассказывай погоду» идут через модель. Sintra отвечает в тот же чат
  Telegram или Discord, в личные сообщения или голосом в голосовом канале
  после сигнала. Задания переживают перезапуск
  ([docs/scheduler.md](docs/scheduler.md)).
- **Наблюдения:** «следи за доской и говори, когда я похожу» — Sintra сама
  опрашивает страницу или её API и заговаривает при изменении, в том же чате
  или голосовом канале; с `http.request` она может сделать свой ход
  ([docs/watch.md](docs/watch.md)).
- **Встроенный браузер:** Sintra управляет настоящим Chrome или Firefox с
  постоянным профилем, чтобы играть с вами в браузерные игры, пользоваться
  веб-приложениями и читать страницы на скриптах; каждая страница приходит к
  ней коротким текстом с пронумерованными кнопками; доски без кнопок
  (chessground, игры на canvas) читаются как рамки элементов, а ходы делаются
  настоящими нажатиями и перетаскиванием указателя; наблюдение за вкладкой
  позволяет отвечать на ходы других игроков. Без stealth-трюков ни в одном из
  браузеров: если сайт показывает
  капчу или проверку Cloudflare, вы проходите её один раз в живом просмотре
  панели ([docs/browser.md](docs/browser.md)).
- **Lichess:** Sintra играет в шахматы на Lichess со своего BOT-аккаунта через
  официальный Bot API, а не с обычного аккаунта в браузере. О вызовах знакомых
  игроков она сообщает или принимает их сама, а когда наступает её ход,
  ходит без напоминаний и называет ход соперника и свой ответ в чате или
  голосовом канале ([docs/lichess.md](docs/lichess.md)).

В планах:

- Скорость и память, измеренные на настоящем Pi 4.
- Слово-активатор, различение русского и английского на слух и озвучка
  ответа, пока LLM ещё пишет.
- Локальные музыкальные файлы, Spotify, MCP-серверы и скиллы, умные колонки.

## Быстрый старт

Архивы релизов для Linux x86-64 и arm64 (Raspberry Pi 4/5, 64-битная ОС)
содержат бинарник, веб-панель и пример конфигурации:

```bash
gh release download --repo redstone-md/sintra --pattern '*aarch64*' --pattern SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf sintra-*-aarch64-unknown-linux-gnu.tar.gz
cd sintra-*-aarch64-unknown-linux-gnu
./sintra check-config --config configs/sintra.example.toml
```

Из исходников (Rust 1.89 или новее, Git):

```bash
git clone https://github.com/redstone-md/sintra.git
cd sintra
cargo build --release
./target/release/sintra check-config --config configs/sintra.example.toml
```

## Использование

Посмотреть, как Sintra понимает фразу:

```bash
./target/release/sintra parse "Синтра, включи джаз на радио"
```

```json
{
  "addressed": true,
  "text": "включи джаз на радио",
  "fast_intent": { "Play": { "text": "джаз", "source": "radio" } }
}
```

Полный список музыкальных команд и команд громкости — в
[docs/music.md](docs/music.md).

Спросить агента через цепочку LLM (сначала задайте ключ в окружении или в
веб-панели):

```bash
export GROQ_API_KEY=...
./target/release/sintra chat --config configs/sintra.example.toml "Который час?"
```

С `--session <имя>` разговор сохраняется в `sintra.db` и продолжается при
следующем вызове.

Пустить людей через каналы чата: скопируйте
[configs/acl.example.toml](configs/acl.example.toml) в `acl.toml` рядом с
`sintra.toml`, впишите id их аккаунтов и включите канал в `[channels]`
([docs/configuration.md](docs/configuration.md#channels)). Как завести ботов
Telegram и Discord, работа в группах и как узнать свой id:
[docs/channels.md](docs/channels.md).

В Discord зайдите в голосовой канал и наберите `/join`, затем скажите
«Синтра, включи джаз» или наберите `/play jazz`. Для YouTube и SoundCloud
нужны [yt-dlp](https://github.com/yt-dlp/yt-dlp) и `ffmpeg` в `PATH`. Речь
распознаётся и синтезируется на самой машине: `sintra serve` сам запускает
`sintra-speech` и общается с ним через `[speech] socket`; с
`voice.speech_loopback = true` вместо речи звучит короткий сигнал ([docs/voice.md](docs/voice.md)).

Открыть веб-панель (Node.js нужен только для сборки):

```bash
npm --prefix web ci && npm --prefix web run build
export SINTRA_GATEWAY_TOKEN=$(openssl rand -hex 32)
./target/release/sintra serve --config configs/sintra.example.toml --web-dir web/dist
```

Затем откройте http://127.0.0.1:7400 и вставьте токен. Подробнее: [docs/dashboard.md](docs/dashboard.md).

Запустить локальную речь (VAD, распознавание и синтез на этой машине, без облака):

```bash
cargo build --release -p sintra-speech
./target/release/sintra-speech models download     # закреплённые модели, около 290 МБ (1,1 ГБ для profile = "server")
./target/release/sintra-speech say --locale ru -o hi.wav "Привет, я Синтра."
./target/release/sintra-speech transcribe --locale ru hi.wav
./target/release/sintra-speech diagnose --locale ru hi.wav   # уровни, реплики, текст каждого этапа
./target/release/sintra-speech serve               # Unix-сокет из [speech]
```

Проверить целый голосовой ход без Discord (`sintra` сам запустит движок речи):

```bash
./target/release/sintra-speech say --locale ru -o ru.wav "Синтра, включи джаз"
./target/release/sintra voice-test --locale ru --reply-out reply.wav ru.wav
```

По желанию: итоговый текст от облачного Whisper large-v3 NVIDIA (запись фраз
уходит в NVIDIA; бесплатный ключ `nvapi-` выдают на
[build.nvidia.com](https://build.nvidia.com/openai/whisper-large-v3)):

```bash
export NVIDIA_API_KEY=nvapi-PLACEHOLDER
./target/release/sintra-speech cloud --locale ru ru.wav   # текст и время ответа
# затем [speech] final_recognizer = "nvidia" и перезапуск
```

Подробнее: [docs/speech.md](docs/speech.md).

## Конфигурация

| Переменная | По умолчанию | Описание |
|---|---|---|
| `SINTRA_CONFIG` | `sintra.toml` | Путь к файлу конфигурации |
| `SINTRA_LOG` | не задана | Фильтр логов, например `info` |
| `SINTRA_ACL` | `acl.toml` рядом с конфигурацией | Люди и правила доступа |
| `SINTRA_DB` | `sintra.db` рядом с конфигурацией | История чатов |
| `NVIDIA_API_KEY`, `GEMINI_API_KEY`, `GROQ_API_KEY` | — | Ключи провайдеров, имена задаются в `sintra.toml`; `NVIDIA_API_KEY` также нужен облачному итоговому тексту |
| `TELEGRAM_BOT_TOKEN`, `DISCORD_BOT_TOKEN` | — | Токены ботов включённых каналов |
| `BRAVE_API_KEY`, `TAVILY_API_KEY` | — | Необязательные ключи веб-поиска |

Раздел `[agent]` в `sintra.toml` задаёт лимит раундов инструментов, сколько
истории видит ответ (по умолчанию по окну контекста модели) и когда старые
сообщения сворачиваются в сводку. Все параметры:
[docs/configuration.md](docs/configuration.md).

## Структура проекта

```
crates/
├── sintra/                  # бинарник: сборка зависимостей и CLI
├── sintra-shared/           # ошибки, типизированные id, языки
├── sintra-identity/         # пользователи, роли, acl.toml, проверка инструментов
├── sintra-agent/            # агентный цикл, история чатов в памяти и SQLite
├── sintra-llm/              # провайдеры по HTTP и цепочка с переключением
├── sintra-tools/            # порт инструмента, реестр с учётом прав, встроенные инструменты
├── sintra-channels/         # порт канала для Discord, Telegram, Slack, устройств
├── sintra-host/             # сообщения каналов в ходы агента, супервизор каналов
├── sintra-media/            # источники музыки, маршрутизация, словарь жанров
├── sintra-soundpad/         # мемные звуки: индекс, поиск по имени, громкость, источники
├── sintra-recording/        # записи голосовых каналов: дорожки, микс, манифест, хранение
├── sintra-voice/            # обращение по имени, грамматики быстрых команд
├── sintra-scheduler/        # таймеры, будильники, напоминания, задачи по расписанию, наблюдения
├── sintra-browser/          # встроенный браузер: Chrome через DevTools или Firefox через BiDi, вкладки, снимки, живой просмотр
├── sintra-lichess/          # Bot API Lichess: вызовы, партии, ходы, ход Sintra по событию
├── sintra-memory/           # долговременные факты и профили каждого человека
├── sintra-metrics/          # ряды нагрузки и задержек, трассы ходов, живая лента событий
├── sintra-config/           # схема sintra.toml и профили железа
├── sintra-catalog/          # пресеты провайдеров и каталог моделей models.dev
├── sintra-gateway/          # HTTP API и статика веб-панели
├── sintra-speech-protocol/  # сообщения и кадры между sintra и sintra-speech
├── sintra-riva/             # gRPC-клиент NVIDIA Riva ASR (облачный Whisper)
└── sintra-speech/           # бинарник: локальные VAD, STT и TTS (sherpa-onnx), модели
web/                         # веб-панель (React, shadcn/ui), собирается в статику
```

## Документация

- [Архитектура](docs/architecture.md)
- [Голос на Raspberry Pi](docs/voice.md)
- [Локальная речь (`sintra-speech`)](docs/speech.md)
- [Музыка](docs/music.md)
- [Повседневные инструменты](docs/tools.md)
- [Провайдеры](docs/providers.md)
- [Аккаунт ChatGPT](docs/chatgpt.md)
- [Веб-панель](docs/dashboard.md)
- [MCP-серверы](docs/mcp.md)
- [Навыки](docs/skills.md)
- [Пользователи и роли](docs/users.md)
- [Начало работы](docs/getting-started.md)
- [Каналы чата](docs/channels.md)
- [Таймеры, будильники и напоминания](docs/scheduler.md)
- [Наблюдения](docs/watch.md)
- [Саундпад](docs/soundpad.md)
- [Запись](docs/recording.md)
- [Встроенный браузер](docs/browser.md)
- [Lichess](docs/lichess.md)
- [Метрики и мониторинг](docs/metrics.md)
- [Паритет функций с picoclaw](docs/parity/README.md)
- [Конфигурация](docs/configuration.md)
- [Решения (ADR)](docs/adr/)
- [Список изменений](CHANGELOG.md)

Страницы документации написаны на английском.

## Как внести вклад

1. Создайте ветку: `feature/short-description` ([Conventional Branch](https://conventional-branch.github.io/)).
2. Пишите коммиты по [Conventional Commits](https://www.conventionalcommits.org/): `feat(voice): add a phrase`.
3. Запустите проверки: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
4. Откройте pull request в `main`.

Файлы исходников не длиннее 300 строк; это проверяет релизный workflow.

## Лицензия

GPL-3.0-or-later. См. [LICENSE](LICENSE).
