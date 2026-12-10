# Scheduler

Timers, alarms, reminders and scheduled agent tasks. Sintra writes the result
in Telegram or Discord, or says it aloud in the Discord voice room. The code
is in `crates/sintra-scheduler`; jobs are stored in `sintra.db`. Watches,
which poll a page and start a turn when it changes, live in the same crate
and are described in [watch.md](watch.md).

## What people can ask

| Phrase | Result |
|---|---|
| «поставь таймер на 5 минут», "set a timer for 10 minutes" | A timer, answered at once without the LLM: «Готово: таймер на 5 минут, сработает через 5 минут.» |
| «таймер на полчаса», «поставь таймер паста на 10 минут», "set a pasta timer for twenty minutes" | The same, with a name when one is given |
| «сколько осталось на таймере», "how much time is left on the timer" | Time left on each running timer |
| «отмени таймер», "cancel the pasta timer" | Cancels the named timer, or the one ending soonest |
| «разбуди меня в 7:30 по будням» | `alarm.set` through the LLM, repeating Monday to Friday |
| «напомни завтра в 9 позвонить маме» | `reminder.set` with an absolute time |
| «напомни Саше в 18:00 купить хлеб» | A reminder for another person; needs `remind.others` |
| «каждое утро в 8 рассказывай погоду» | `schedule.task`: an agent turn at 08:00 every day, answer delivered like a reminder |
| «напиши в дискорд, что я опоздаю» | `message.send` now |
| `/reminders`, `/reminders 3` | The list with numbers; cancel job 3 |

Timer phrases are recognized in chat messages and spoken turns, in Russian
and English, by the grammar in `crates/sintra-voice/src/application/timer/`.
Anything the grammar does not cover goes to the LLM, which uses the tools
below. Tool descriptions tell the model to call `time.now` and pass absolute
ISO 8601 times (`2026-12-11T09:00:00+03:00`) or durations (`PT10M`); the
scheduler never parses "tomorrow" itself.

When a job fires, a reminder says «Напоминаю: позвонить маме» ("Reminder:
call mom"), a timer «Таймер «паста» закончился» ("The pasta timer is up"), an
alarm its label or the time. In a voice room a two-tone chime plays first and
music is ducked while Sintra speaks.

## Job kinds and schedules

| Kind | Made by | Schedule |
|---|---|---|
| Timer | fast path, `timer.set` | Once, after 1 s to 24 h |
| Alarm | `alarm.set` | A time of day: once (next occurrence or a date) or on weekdays (cron) |
| Reminder | `reminder.set` | Once (`at` or `in`), every interval (`every`, at least 1 minute) or cron |
| Task | `schedule.task` | Same as a reminder; runs an agent turn as the owner |

Cron patterns have five fields (`0 8 * * 1-5`) and are read in the job's IANA
zone, so 08:00 stays 08:00 across daylight saving time changes. A local time
that does not exist (a spring-forward gap) runs at the first valid instant
after it; a repeated hour (fall back) runs once. The zone is, in order: the
`timezone` argument of the tool, the person's `timezone` in `acl.toml`,
`[scheduler] timezone`, the system zone.

## Where results go

`deliver_to` is one of:

| Value | Route |
|---|---|
| `here` (default) | Where it was asked: the same chat or topic, or spoken in the Discord voice room when asked by voice |
| `dm` | Direct message to the recipient |
| `voice` | Spoken in the Discord voice room the recipient is in |
| `telegram`, `discord` | That platform: the same chat when asked there, otherwise a direct message |

Every route is followed by direct messages to the recipient's accounts, the
platform they asked on first. When the bot is not in a voice room, the room is
empty or speaking fails, the text goes to a direct message instead. Jobs made
in the dashboard or `sintra chat` (no channel account) go to the direct
messages of the people with the `owner` role.

Each delivery has 60 seconds; then the next route is tried. A job with no
working route is logged at `warn` as `no route delivered a job`.

## Permissions

Every tool name is an `acl.toml` capability: `timer.set`, `timer.list`,
`timer.cancel`, `alarm.*`, `reminder.*`, `schedule.task`, `message.send`. The
fast path checks `timer.set`, `timer.list` and `timer.cancel`. Two extra
capabilities guard other people:

| Capability | Allows |
|---|---|
| `remind.others` | Reminders and tasks for another person (`for_person`), listing and cancelling them |
| `message.others` | `message.send` to another person or another chat |

A person may always list and cancel their own jobs, and jobs others made for
them. The owner's `*` covers everything. Tool risks: lists are `read`, setting
and cancelling `act`, `schedule.task` `sensitive`, `message.send` `exfil`, so
`confirm` and `max_audience` rules apply as for other tools. A scheduled task
runs as its owner with the roles they have when it fires, the audience of the
chat it was asked in and a fresh history.

`[scheduler] max_jobs_per_person` (50) caps active jobs per owner.

## The runner

`sintra serve` starts one runner. It sleeps until the next due job (at most
10 minutes, to notice clock changes) and is woken when a job is added or
cancelled, so it does not poll. For each due job it saves the next run before
delivering, so a crash during delivery never repeats a reminder; a crash
before the save may lose that one run. Agent tasks run in the background so
a slow model does not delay other jobs.

### After a restart

Due times are kept in `sintra.db`, so jobs survive restarts. On start the
runner looks at jobs whose time passed while Sintra was down:

| Job | Late by at most `grace_seconds` (300) | Later |
|---|---|---|
| One-shot | Runs now | Marked `missed`; the recipient gets «Пропущено, пока я была выключена (…): …» |
| Repeating | Runs now | Missed runs are skipped silently; the next one is scheduled |

Finished, missed and cancelled jobs stay visible for 7 days, then are
removed.

## Dashboard and API

The dashboard's **Schedule** page lists every job with its kind, text,
recipient, next run in the job's zone, route and state, and cancels active
ones. Settings → Schedule edits `[scheduler]`. The endpoints are
`GET /api/v1/schedule` and `DELETE /api/v1/schedule/{id}` ([api.md](api.md#schedule)).

## Configuration

```toml
[scheduler]
enabled = true
grace_seconds = 300
max_jobs_per_person = 50
# timezone = "Europe/Moscow"
```

See [configuration.md](configuration.md#scheduler). Changes apply after a
restart. With `enabled = false` the tools refuse, the fast path leaves timer
phrases to the LLM and nothing fires; stored jobs are kept.

## Storage

Table `scheduled_jobs` in `sintra.db`: `id`, `owner`, `recipient`, `active`,
`next_run` (Unix seconds, indexed with `active`), `job` (the whole job as
JSON) and `updated_at`. The adapter is `SqliteJobs` in `sintra-agent`, on the
same connection as the chat history.
