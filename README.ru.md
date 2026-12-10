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

> **Статус:** ранняя разработка. Агент отвечает в терминале и веб-панели через
> настоящих LLM-провайдеров с инструментами и политикой доступа и хранит историю
> чатов в SQLite; грамматики команд на русском и английском работают. Sintra
> отвечает в Telegram и текстовых каналах Discord, люди и права заданы в
> `acl.toml`. `sintra-speech` локально распознаёт и озвучивает русскую и
> английскую речь; голос в Discord и воспроизведение музыки в работе; см.
> [роадмап](docs/architecture.md#roadmap).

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

- **Живёт в голосовом Discord:** по `/join` (или следом за владельцем)
  заходит в голосовой канал; знает, кто говорит, по аккаунту Discord, не
  слушает тех, кого нет в `acl.toml`, отвечает голосом и замолкает, если её
  перебить. Голос со сквозным шифрованием (DAVE) через songbird.
- **Музыка как у умной колонки:** «Синтра, включи джаз» запускает джазовое
  радио с radio-browser.info; YouTube и SoundCloud играют через yt-dlp;
  «громче», «чуть тише», «громкость сорок», «следующую» срабатывают без
  ожидания LLM, а в любом чате Discord — как `/play`, `/skip`, `/volume`.
- **Русский и английский на равных:** грамматики, голоса и модели речи для обоих
  языков.
- **Работает на Raspberry Pi 4:** VAD, распознавание и синтез речи локально на
  четырёх ядрах Cortex-A72; LLM — любой OpenAI-совместимый endpoint.
- **Бесплатные провайдеры цепочкой:** NVIDIA NIM, Gemini, Groq, OpenRouter или
  свой llama.cpp; при лимите Sintra переходит к следующему, а сбойный
  отдыхает с растущей паузой. Ответы идут потоком, по токенам, а длинные
  разговоры сворачиваются в сводку, а не обрезаются.
- **Сначала права доступа:** люди и их аккаунты Telegram и Discord перечислены
  в `acl.toml`, незнакомцев Sintra не слушает; роли, уровень доверия к личности
  и размер аудитории проверяются перед каждым вызовом инструмента; запрещённые
  инструменты модель не видит.
- **Помнит разговоры:** история чатов веб-панели, каналов и терминала хранится в
  одном файле SQLite и переживает перезапуск.
- **Команды в чате:** `/help`, `/clear`, `/stop`, `/context`, `/btw`, `/model`
  и `/status` Sintra выполняет без языковой модели, по-русски или по-английски,
  и показывает в меню команд Telegram и Discord
  ([docs/channels.md](docs/channels.md#commands)).
- **Приватность по умолчанию:** звук хранится только в памяти и не пишется на
  диск, пока вы не попросите запись.
- **Расширения без Rust:** MCP-серверы и скиллы на любом языке.
- **Веб-панель:** все настройки в браузере, её раздаёт тот же бинарник:
  цепочка LLM из 24 готовых пресетов провайдеров, модели с возможностями и
  ценами из models.dev, ключи, голос и музыка, боты Telegram и Discord с их
  текущим состоянием, а также разбор фраз.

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
нужен [yt-dlp](https://github.com/yt-dlp/yt-dlp) в `PATH`. Речь
распознаётся и синтезируется на самой машине через `sintra-speech` по
сокету `[speech] socket`; с `voice.speech_loopback = true` вместо речи
звучит короткий сигнал ([docs/voice.md](docs/voice.md)).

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
./target/release/sintra-speech models download     # закреплённые модели, около 290 МБ
./target/release/sintra-speech say --locale ru -o hi.wav "Привет, я Синтра."
./target/release/sintra-speech transcribe --locale ru hi.wav
./target/release/sintra-speech serve               # Unix-сокет из [speech]
```

Подробнее: [docs/speech.md](docs/speech.md).

## Конфигурация

| Переменная | По умолчанию | Описание |
|---|---|---|
| `SINTRA_CONFIG` | `sintra.toml` | Путь к файлу конфигурации |
| `SINTRA_LOG` | не задана | Фильтр логов, например `info` |
| `SINTRA_ACL` | `acl.toml` рядом с конфигурацией | Люди и правила доступа |
| `SINTRA_DB` | `sintra.db` рядом с конфигурацией | История чатов |
| `NVIDIA_API_KEY`, `GEMINI_API_KEY`, `GROQ_API_KEY` | — | Ключи провайдеров, имена задаются в `sintra.toml` |
| `TELEGRAM_BOT_TOKEN`, `DISCORD_BOT_TOKEN` | — | Токены ботов включённых каналов |

Раздел `[agent]` в `sintra.toml` задаёт лимит раундов инструментов, сколько
сообщений хранит разговор и когда старые сворачиваются в сводку. Все параметры:
[docs/configuration.md](docs/configuration.md).

## Структура проекта

```
crates/
├── sintra/                  # бинарник: сборка зависимостей и CLI
├── sintra-shared/           # ошибки, типизированные id, языки
├── sintra-identity/         # пользователи, роли, acl.toml, проверка инструментов
├── sintra-agent/            # агентный цикл, история чатов в памяти и SQLite
├── sintra-llm/              # провайдеры по HTTP и цепочка с переключением
├── sintra-tools/            # порт инструмента и реестр с учётом прав
├── sintra-channels/         # порт канала для Discord, Telegram, Slack, устройств
├── sintra-host/             # сообщения каналов в ходы агента, супервизор каналов
├── sintra-media/            # источники музыки, маршрутизация, словарь жанров
├── sintra-voice/            # обращение по имени, грамматики быстрых команд
├── sintra-config/           # схема sintra.toml и профили железа
├── sintra-catalog/          # пресеты провайдеров и каталог моделей models.dev
├── sintra-gateway/          # HTTP API и статика веб-панели
├── sintra-speech-protocol/  # сообщения и кадры между sintra и sintra-speech
└── sintra-speech/           # бинарник: локальные VAD, STT и TTS (sherpa-onnx), модели
web/                         # веб-панель (React, shadcn/ui), собирается в статику
```

## Документация

- [Архитектура](docs/architecture.md)
- [Голос на Raspberry Pi](docs/voice.md)
- [Локальная речь (`sintra-speech`)](docs/speech.md)
- [Музыка](docs/music.md)
- [Провайдеры](docs/providers.md)
- [Веб-панель](docs/dashboard.md)
- [Начало работы](docs/getting-started.md)
- [Каналы чата](docs/channels.md)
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
