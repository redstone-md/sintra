# Voice

The reference target is a Raspberry Pi 4 Model B with 4 GB of RAM. Speech
recognition and synthesis run on the Pi in `sintra-speech`
([speech.md](speech.md)); the LLM is remote. No cloud speech service is used.

## Local speech stack

| Stage | Model | Licence | Pi 4 evidence |
|---|---|---|---|
| VAD | Silero VAD | MIT | Under 1 ms per chunk (vendor figure) |
| STT, Russian | `sherpa-onnx-streaming-zipformer-small-ru-vosk-int8-2025-08-16` | Apache-2.0 | CV-ru WER 11.3 (self-reported); Pi 4 RTF not yet measured |
| STT, English | `sherpa-onnx-streaming-zipformer-en-20M` int8 | Apache-2.0 | RTF 0.038 on unnamed hardware; Pi 4 not yet measured |
| TTS | Piper medium via sherpa-onnx | GPL-3.0 (espeak-ng) | `en_US-lessac-medium` RTF 0.48 at 2 threads, 0.36 at 4 |
| Wake word | sherpa-onnx keyword spotting | Apache-2.0 | See below |

Ruled out on a Pi 4: Whisper tiny and base (slower than real time for Russian),
Kokoro (RTF 2.8 to 3.2 at 4 threads), MeloTTS and VITS (RTF above 2), and a
local LLM.

### Voices

Two voices are the defaults: `piper-ru-denis` (CC0 data) and
`piper-en-kristin` (public-domain data). Seventeen more Russian, American and
British voices can be downloaded; [speech.md](speech.md#voices) lists them
with sizes, dataset licences, loudness gains and measured RTF. `ruslan`,
`irina`, `amy`, `lessac`, `ryan`, `hfc-female`, `hfc-male`, `jenny` and `alan` carry non-commercial or
unstated dataset licences and are marked `!` in `sintra-speech voices list`.
Every medium voice has the same network, so their Pi 4 RTF matches the 0.48
published for `en_US-lessac-medium`.

### Choosing a voice

Models are not shipped. Download a voice with
`sintra-speech models download piper-ru-irina`, or press Download in the
dashboard's Settings, Voices tab, then pick it:

| Who | How |
|---|---|
| Everyone, per language | `[speech] tts` or the dashboard's default per language; applies at the engine's next start |
| One person | «смени голос на Ирину», «говори женским голосом», "switch to the male voice", `/voice irina` |
| One voice room | Ask Sintra in the room to set the room's voice (tool `voice.set_room_voice`) |
| Speed | «говори быстрее», «говори медленнее», «говори обычной скоростью», "speak faster", `/voice faster`; `[speech] tts_rate` is the default |
| Back to defaults | «поставь стандартный голос», "use the default voice", `/voice reset` |
| List | `/voice`, or ask in any words (tool `voice.list_voices`) |

A named voice may be its speaker (`Ирина`, `amy`) or its catalog name; a
gender phrase moves to the next installed voice of that gender in the
person's language. Speed steps by 25 % within 0.5-2.0. A person's choice beats
the room's, which beats the default, and choices are kept per language in
`sintra.db` (scope `voice_pref`), so they survive restarts. The capabilities
`voice.set_voice`, `voice.set_room_voice` and `voice.list_voices` go through
the ACL like other voice commands; the example ACL grants `voice.*` to members.
An unknown or not yet downloaded voice is refused with the download command;
one removed later falls back to the default with a warning in the engine log.

## Running on a Raspberry Pi

Everything below runs on the Pi; nothing leaves it except the LLM request.

1. Unpack the aarch64 release archive into one directory, for example
   `/opt/sintra`: `sintra`, `sintra-speech`, `libsherpa-onnx-c-api.so` and
   `libonnxruntime.so` belong together (the engine finds the libraries in its
   own directory, and `sintra` finds the engine there). It needs glibc 2.30
   or newer: Raspberry Pi OS 11 or 12, 64-bit. Cross-compiled sizes:
   `sintra` 25 MB, `sintra-speech` 5.5 MB, the two libraries 39 MB.
2. Download the models once (287 MB download, 230 MB on disk, SHA-256
   checked):

   ```sh
   sintra-speech -c sintra.toml models download
   sintra-speech -c sintra.toml models verify
   ```

   | Model | Use | Size on disk |
   |---|---|---|
   | `silero-vad` | Voice activity | 0.6 MB |
   | `zipformer-ru-small` | Russian recognition (int8) | 28 MB |
   | `zipformer-en-20m` | English recognition (int8) | 42 MB |
   | `piper-ru-denis` | Russian voice | 79 MB |
   | `piper-en-kristin` | English voice | 80 MB |

3. Check the whole voice path without Discord. `sintra voice-test` starts
   `sintra-speech` (or uses one already serving the socket), feeds a WAV file
   as Discord would deliver it (48 kHz stereo in 20 ms packets, in real
   time, through the same `SpeakerPipeline`), prints the transcript, the
   addressing and the fast command, and synthesizes the reply locally:

   ```sh
   sintra-speech -c sintra.toml say --locale ru -o ru.wav "Синтра, включи джаз"
   sintra voice-test -c sintra.toml --locale ru --reply-out reply.wav ru.wav
   ```

   ```text
   engine ready after 3.5 s
   audio: 1.11 s, fed as 20 ms Discord packets at 1x
   transcript [Ru]: синтра включи джаз
   timing: speech 0-1560 ms, decode 34 ms, 2 partials, final 517 ms after the last frame, confidence 1.00
   decision: fast path Play(MusicQuery { text: "джаз", source: None })
   reply: "Включаю: джаз": 1.07 s at 22050 Hz, first audio after 108 ms, done after 108 ms (RTF 0.102)
   ```

   Nothing is played and the LLM is not called: a fast command speaks the
   report it would give in a voice room (a voice room keeps quiet after
   transport commands such as pause), and an agent turn is answered by
   repeating the request. `--speed 4` feeds the audio four times faster.
4. Run `sintra serve`. With Discord and its voice on, it starts
   `sintra-speech` on `[speech] socket` and restarts it with backoff if it
   exits (`[speech] spawn`). To run the engine as its own systemd unit, set
   `spawn = false`; to run it on another machine, set `[speech] tcp` on both.

Measured on an x86 Xeon at 2.3 GHz (4 cores), debug build of `sintra`,
release libraries of sherpa-onnx. The Pi has not been measured yet; a
Cortex-A72 is several times slower per core, so expect higher numbers.

| Utterance (voice) | Transcript | Decision | Final after last speech | Reply, first audio |
|---|---|---|---|---|
| «Синтра, включи джаз» (dmitri) | синтра включи джаз | play «джаз» | 517 ms | 108 ms |
| «Синтра, какая завтра погода?» (dmitri) | синтра какая завтра погода | agent turn | 563 ms | 151 ms |
| «Синтра, поставь на паузу.» (dmitri) | синтра поставь на паузу | pause | 402 ms | 67 ms |
| «Синтра, сделай погромче.» (dmitri) | тем то сделай погромче | ignored: name missed | 381 ms | — |
| "Okay Sintra, play some jazz." (amy-low) | 's centra play some jass | play "jass" | 436 ms | 86 ms |
| "Sintra, play some jazz." (ljspeech) | y some jas | ignored: name missed | 561 ms | — |

"Final after last speech" includes the 500 ms `end_of_turn_ms` of that
measurement (the default is now 700 ms); the decode
itself takes 0-35 ms. The models load in 3.3 s; the engine holds 293-369 MB
with both languages loaded and synthesizes at an RTF of 0.07-0.15 on 2
threads (short replies cost relatively more). Recognition runs at an RTF of 0.05-0.06 per stream on one thread
([speech.md](speech.md#measurements)).

The English recognizer drops about the first half second of synthesized
speech, so a leading "Sintra" is often lost; the name later in the phrase
("Okay Sintra, ...") is heard as "centra", which counts as the name. Russian
hears the name in 4 of 5 synthesized commands.

## Speech port

Voice rooms talk to the speech engine through `SpeechPort` (`sintra-voice`):
they send `CoreToSpeech` messages and subscribe to `SpeechToCore` events from
`sintra-speech-protocol`. Every stream and synthesis id comes from
`sintra_voice::next_id`, so rooms sharing one engine never collide.

| Implementation | Use |
|---|---|
| `LoopbackSpeech` | No engine: logs streams and frame counts, answers each synthesis with a 200 ms tone |
| `SocketSpeech` | Client of `sintra-speech` at `[speech] socket` (relative to the config directory) or `[speech] tcp`; reconnects with backoff (0.5 s to 10 s) and reopens live streams after a reconnect. `supervising(SpeechProcess)` ties a started engine to it |
| `SpeechProcess` | Runs `sintra-speech --config <sintra.toml> serve --socket <socket>`, restarts it with backoff from 1 s to 60 s, starts nothing while another engine answers on the socket, and kills it when dropped |

`VoiceTrial` (`sintra voice-test`) drives one turn through any `SpeechPort`:
WAV audio as Discord packets through the `SpeakerPipeline`, the final
transcript through the `VoiceRouter`, and the reply through `Synthesize`.

Each Discord speaker gets a `SpeakerPipeline`: 48 kHz interleaved stereo is
averaged to mono, resampled to 16 kHz with `rubato` (`FftFixedInOut`, 960 in,
320 out) and cut into 20 ms frames of 320 samples by a `Framer`.

`VoiceRouter` turns a final transcript into a decision: ignore it, arm the
speaker after a bare name («Синтра…»), run a fast command, or start an agent
turn. Unaddressed speech is ignored unless the `open` mode is on, a
follow-up window or chat mode is open ([Conversation](#conversation)).

### Wire format

Each message is a 4-byte big-endian length followed by the `postcard` body
(`sintra_speech_protocol::{read_frame, write_frame}`). The core opens with
`Hello { version, client }` and waits up to 5 s for
`Ready { version, server, stt, tts }`; a version mismatch closes the
connection. Audio frames sent while the socket lags are dropped, not queued.
A synthesis `Error` finishes that clause so the rest of the reply still
plays; synthesized audio is played at the `sample_rate` the engine reports.

## Wake word

No ready model for "Синтра" exists. Options, in order of preference:

1. **Addressed mode** (no training): the name is matched on the final
   transcript. The default `listen` turns on both `wake` and `addressed`, so
   this mode works while no wake model is installed. The recognizer is biased
   toward the name (`speech.name_boost`), and at the start of a phrase a word
   one letter off a name with the same first letter also counts ("синтера",
   "синтраф"; not "центра"). Works for Russian; the English model still
   loses a leading "Sintra" (see [speech.md](speech.md#the-assistants-name)).
   Spoken transcripts also split a name glued to the next word («синтратест»
   is «синтра тест»; not diminutives such as «синтрашка», case endings or
   "central"), and a standalone nominative name in the middle of a run-on
   phrase addresses what follows its last occurrence («… не ставить синтра
   тест» asks «тест»). A trailing name still addresses the words before it.
2. **sherpa-onnx keyword spotting** with the keyword "sintra" spelled in
   English tokens. No training; whether it fires reliably for Russian speakers
   is measured in M0.
3. **A trained "Синтра / Sintra" model** (microWakeWord or openWakeWord) built
   from CC0 Russian Piper voices and English voices, published under a licence
   compatible with GPL. Planned for M4.

Ready-made models and why they are not the default:

| Model | Words | Licence | Use |
|---|---|---|---|
| microWakeWord v2 | okay nabu, hey jarvis, alexa, hey mycroft | Apache-2.0 | Can be bundled; English only; needs a TFLite runtime |
| openWakeWord | alexa, hey jarvis, hey mycroft, hey rhasspy | CC BY-NC-SA 4.0 | Optional user download only |
| microWakeWord "Ирина" (community) | Ирина | CC BY-NC-SA 4.0 | Optional user download only |
| Porcupine | any | Proprietary; free tier closed in June 2026 | Not usable |

## Latency budget, Pi 4

End of speech to first audio, estimates until M0 measures them:

| Stage | Fast path | LLM reply |
|---|---|---|
| End-of-turn silence (VAD) | 700 ms (1.2 s after a conjunction) | 700 ms |
| Final transcript (streaming STT) | 50-150 ms | 50-150 ms |
| LLM time to first token | — | 200-800 ms |
| First clause synthesized (Piper, 2 threads) | 300-500 ms earcon or short phrase | 500-750 ms |
| Send to Discord | 60-100 ms | 60-100 ms |
| **Total** | **0.6-1.0 s** | **1.3-2.3 s** |

The upper end of the LLM column misses the 2.0 s target. Levers: speculative
start of the LLM request on a stable partial transcript, a shorter end-of-turn
hangover when the partial ends a clause, and providers with low time to first
token.

## CPU on four Cortex-A72 cores

- Silero VAD gates recognition: a silent speaker costs one small VAD run per
  32 ms. At most 2 streams decode at the same moment on a Pi 4
  (`Profile::max_local_stt_streams`); more concurrent speakers wait a few
  frames in their queue.
- Piper runs on 2 threads (`Profile::tts_threads`), leaving cores for STT and music.
- Music decode, resampling and Opus encode cost a few percent of one core per
  stream (estimate). Opus sources with 20 ms frames pass through without
  re-encoding when they are the only live track.
- Active cooling is required: sustained load throttles a passively cooled Pi 4.

## RAM on 4 GB (estimates)

| Component | RAM |
|---|---|
| Raspberry Pi OS Lite 64-bit | 200-300 MB |
| `sintra` | 80-150 MB |
| `sintra-speech` with ru and en STT and TTS loaded | 340-380 MB (measured on x86), plus up to `tts_memory_mb` for chosen voices |
| Music (yt-dlp and ffmpeg spikes, librespot) | 150-300 MB |
| **Peak** | **about 1.0-1.4 GB** |

## Latency and memory, server profile

Measured on a shared 4-core Xeon at 2.1 GHz under load from other builds;
a Ryzen 5 3600X is expected to be 2-2.5 times faster. Decode is the time
from the VAD end of turn to the final transcript, warm `sintra-speech serve`.

| Profile | Speech RSS after load / after use | Decode ru p50 / p90 | Decode en p50 / p90 |
|---|---|---|---|
| `pi4` | 288 / 312 MiB | 22 / 28 ms | 12 / 14 ms |
| `desktop` | 666 / 730 MiB | 271 / 334 ms | 105 / 125 ms |
| `server` | 1320 / 1419 MiB | 239 / 404 ms | 335 / 414 ms |

`sintra voice-test` on `server`, warm, `tts_threads = 4`:

| Stage | ru | en |
|---|---|---|
| Second-pass decode | 311 ms | 330 ms |
| Final transcript after the last frame | 611 ms | 691 ms |
| First reply audio, long first sentence (Supertonic) | 813 ms | 874 ms |
| First reply audio, short first clause | 698 ms | 370 ms |

The `desktop` profile with Piper reaches first audio in 95-108 ms. Supertonic
synthesizes a whole sentence before it plays, so its first-audio time grows
with the length of the first sentence; on the Ryzen a short clause stays near
the 300 ms budget, a long one does not.

## Conversation

Each room keeps one `Conversation` (`sintra-voice`, `domain/conversation/`,
pure state over the times it is given); `VoiceRouter::react` decides on each
final transcript against it (`application/dialogue.rs`).

| You say | Sintra |
|---|---|
| «Синтра» alone | Answers «Да?» / "Yes?" and takes your next phrase without the name (8 s) |
| «Синтра, какая погода?» … «а завтра?» | Answers both: after a reply its speaker goes on without the name for `follow_up_seconds` (8 s from the end of the reply, renewed on every exchange) |
| «Синтра, давай поболтаем» / "Sintra, let's chat" | «Давай! Теперь можно без имени.»: chat mode, every listed speaker is heard without the name |
| «хватит болтать» / "stop chatting" | «Хорошо, больше не болтаю.»: chat mode off |
| «пока», «хватит», «спасибо, всё», «это всё», "bye", "that's all" | Ends the follow-up window (and chat mode, announced) without a reply |
| Words over a reply (not noise; see Interruptions) | Stops speaking at once, cancels the agent turn, and takes what you say as the next request without the name |
| «стоп», «хватит», «замолчи», «тихо», "stop", "shut up" while it speaks | Stops speaking; nothing new starts and the music keeps playing |

**Follow-up window.** It opens when the reply has been spoken, for the
person answered (`follow_up_scope = "speaker"`) or anyone listed (`"room"`),
and ends after `follow_up_seconds`, on a goodbye phrase, or when someone else
calls Sintra by name (the window then belongs to them). Only phrases that
began inside the window count: the start is the arrival of the final
transcript minus the speech the engine reports and the end-of-turn silence.
Discord gives each person their own stream and the bot never hears itself,
so echo is not the risk; people talking to each other is. The guard is a
heuristic: a phrase made only of filler («ага», «угу», «ну», «блин», «хм»,
"uh", "hmm", "oh") is dropped, and while a reply is still being thought out
or spoken, speech without the name counts only if it interrupted. «да» and
«нет» are not filler, because a reply may end with a question.

**Chat mode** lasts until «хватит болтать», a goodbye phrase,
`chat_idle_minutes` (3) without an exchange (announced: «Что-то тихо…»), or
everyone leaving the channel. Filler is ignored in chat mode too.

**Interruptions.** A reply stops only for words, never for a sound alone.
The recognizer's partial transcript of someone talking over the reply must
hold two words, or one word of three letters or more after a loud stretch
(RMS above 1500 for `barge_in_ms`) in the last 3 s. Coughs, keyboards and
music come out as "а", "и", "э" or nothing, so they do not count. Who may
interrupt: anyone listed with `barge_in_scope = "anyone"` (the default), or
only the person answered with `"answered"`. Stopping cancels the
agent turn through its `CancellationToken`, so the model stops writing, and
the clauses that started playing are stored in the history as the reply,
ending in `[interrupted]`, so the model knows where it was cut off. While the
reply is still being thought out, only its asker interrupts it (they are most
likely finishing the sentence after a pause); their next phrase is then
joined to the cut-off request («какая погода» … «в Москве завтра»).
Music ducking follows the speech, so it comes back up as soon as Sintra
stops.

«стоп» is a music command when Sintra is silent, so «Синтра, стоп» while it
speaks only silences it; say it again to stop the music. Interrupting with
«стоп» inside the window works without the name.

**Shared memory.** All voice turns of one voice channel share one history
(`discord:<voice channel id>`). Spoken turns add a second system message:
short spoken replies (one to three sentences unless asked), no Markdown,
lists, links or emoji, numbers as spoken, an optional short follow-up
question, the speaker's language.

### Several people in a room

- **Labels.** Each phrase reaches the model as `[Name] text`. The name is
  `people[].name` from `acl.toml`, else the Discord display name; brackets
  and control characters are removed and it is cut at 32 characters. When
  two people present share a name, both get the last four digits of their
  Discord id (`[Max #2002]`, `[Max #3003]`). A third system message lists
  who is in the room and who speaks now («People in the voice room now:
  Лёша, Max #2002, Max #3003. Speaking now: Лёша.»); the speaker's memory
  notes («the person speaking now») belong to the last line only
  (`sintra-host`, `domain/speaker_labels.rs`, `application/host/spoken.rs`).
- **Nothing said while Sintra is busy is dropped.** A phrase addressed to
  Sintra while the room's turn runs joins the phrase already waiting, and
  the next turn gets them all in one message, a line per phrase, oldest
  first; it runs as the last speaker, whose permissions the tools use. Such
  phrases neither hit the busy limit (3 waiting turns) nor count against
  the rate limit. One phrase alone starts its turn at once, as before.
  At most 24 earlier phrases ride along; older ones go.
- **Interruptions keep both sides.** The reply is stored as far as it was
  heard, ending in `[interrupted]`; a request cut off before a word was
  spoken is stored with `[interrupted]` alone, so the next turn sees it
  unanswered. The words of the person who interrupted are the next request.
  Only when the asker cuts off their own request before it begins is it
  joined to their next phrase instead (and other people's phrases in that
  batch are still stored).
- **Side talk does not stop a reply.** With three or more people in the
  channel, someone other than the person answered stops a reply only by
  calling Sintra by name or saying a stop word alone («стоп», «тихо»…); the
  person answered stops it with any two words, as before. In a room of two
  nothing changed.
- **Audio is never guessed onto a person.** A voice packet counts only
  through Discord's SSRC announcement (op 5) on the current voice server.
  A person keeps one SSRC; when the voice server changes, earlier mappings
  stop counting until Discord announces them again, and audio from an SSRC
  without a fresh mapping is held up to 2 s and released to its owner once
  announced, else dropped. A final transcript that arrives after its stream
  was replaced or its speaker left still goes to that speaker for 60 s;
  stream ids are never reused.
- Phrases not addressed to Sintra are still ignored and not stored; with
  `follow_up_scope = "speaker"` only the person answered goes on without
  the name. Use chat mode or `follow_up_scope = "room"` when everyone
  should be heard without the name.

`sintra voice-test --reply TEXT` speaks an agent reply the way a room does,
clause by clause. On the x86 host below, «Синтра, расскажи интересный факт»
with a four-sentence reply split into 3 clauses: final transcript 340 ms
after the last speech, first audio 52 ms after the first clause was sent,
all clauses synthesized after about 0.5 s. The engine already answers a
whole reply sentence by sentence (first audio 43-54 ms in one piece), so the
gain of streaming is the LLM's: the first sentence is spoken as soon as the
model has written it instead of after the whole reply. Time to first audio
is then end of speech + 0.35 s + the provider's time to the first sentence.

## Expressive speech

With `[voice] expressive = true` (the default) voice turns get one more
system block that teaches the agent tags in square brackets. It is told to
use at most two per reply, where a person's voice would change. Russian and
English forms are equal; case, `ё`/`е`, `[звук:смех]`, `[звук смех]` and a
bare `[смех]` are all read the same way.

| Tags | Effect |
|---|---|
| `[радостно]` `[happy]` | speed x1.05, +1 dB |
| `[грустно]` `[sad]` | x0.92, -2 dB |
| `[взволнованно]` `[excited]` | x1.08, +2 dB |
| `[спокойно]` `[calm]` | x0.95, -1.5 dB |
| `[удивлённо]` `[surprised]` | x1.04, +1.5 dB |
| `[таинственно]` `[mysterious]` | x0.93, -3 dB |
| `[серьёзно]` `[serious]` | x0.97 |
| `[тихо]` `[soft]` | -6 dB |
| `[громко]` `[loud]` | +3 dB, held under -1 dBFS by a soft limiter |
| `[шёпотом]` `[whisper]` | -8 dB, x0.94 |
| `[быстро]` `[fast]` / `[медленно]` `[slow]` | x1.15 / x0.88 |
| `[обычно]` `[normal]` | back to the configured voice |
| `[пауза 400]` `[pause 1.5 s]` | silence, 100 ms to 3 s; 400 ms without a number |
| `[звук:NAME]` `[sound:NAME]` | a soundpad sound or a tone, below |

A mood, a volume and a pace each hold until another tag of the same kind or
`[обычно]`, across sentences, and combine: `[грустно] [тихо]` is sad and
soft. Speeds multiply with the voice's own speed and are clamped to 0.5-2.
When the voice changes after spoken words, a 150 ms breath separates them.

Moods change only pace and loudness. Earlier versions also shifted pitch
by playing the clip faster or slower, which moves the formants with it:
`[удивлённо]` raised the median pitch from 190 to 223 Hz and the spectral
centroid by 20%, so the voice sounded like a chipmunk or a robot. The
whisper replaced the voice with LPC-filtered noise and sounded like hiss.
Both are gone; now every mood keeps the pitch and the centroid within about
5% of the plain voice, and the whisper is the same voice, quieter and
slower.

Sounds (with `expressive_sounds = true`): `[звук:NAME]` looks NAME up in the
[soundpad](soundpad.md) first, by name or alias, in Russian or English,
transliterated or with a typo (`[звук:бадум-тсс]`, `[sound:sad trombone]`).
Then come six synthesized tones: `дзынь`/`ding`, `успех`/`success`,
`ошибка`/`error`, `вжух`/`whoosh`, `тик`/`tick`, `чпок`/`pop`; each is
0.1-1.5 s long, peaks at -10.5 dBFS at most and stays at or below -25 dBFS
RMS. A sound that is in neither is skipped and logged. The prompt lists up to
40 soundpad names, so the agent uses the sounds you have.

How it works (`sintra-voice/src/domain/expressive/`,
`application/expressive/`):

- The clause splitter never cuts inside brackets, so a tag reaches the
  reader whole. `Markup` turns each clause into cues: text with its prosody,
  a sound or a pause. A bracket that looks like a tag but is none (`[shrug]`,
  `[Alex]`) is dropped and never read aloud; a Markdown link or `[1]` is not
  tag-shaped and stays text.
- Piper has no emotion control and the speech protocol is unchanged. Speed
  goes to the engine in `Synthesize`; gain and the soft limiter are applied
  to the PCM in the core.
- Sounds and pauses join the room's speech queue between the synthesized
  clauses, so everything plays in order and barge-in stops it all.
- Replies sent to Telegram, Discord text and a privately sent fallback have
  the tags removed (`strip_markup`); text turns never get the block.

Hear it without Discord:

```bash
sintra voice-test -c sintra.toml --out demo.wav \
  --say "[радостно] Готово! [звук:бадум-тсс] [пауза 300] [шёпотом] А это секрет."
```

It prints every cue with its gain, speed, length and peak and writes one
48 kHz WAV.

## Discord voice pipeline

Code: `sintra-channels/src/infrastructure/discord/voice/`.

1. `VoiceHub` keeps one room per guild across adapter restarts, and saves
   them for process restarts ([State across restarts](#state-across-restarts)). Songbird is
   set to decode received audio (`DecodeMode::Decode`, 48 kHz stereo).
2. `SpeakingStateUpdate` maps each SSRC to a Discord user id. A user is
   admitted once per room: listed in `acl.toml` (`InboundSink::knows`) means a
   speech stream is opened (`Open` with the person's locale and the wake
   word when `wake` listening is on); anyone else is ignored and logged by
   account.
3. Every 20 ms `VoiceTick` feeds each listed speaker's packet through their
   `SpeakerPipeline` and sends the 320-sample frames. Discord sends nothing
   while a person is quiet, so silence frames follow their last packet for
   `[speech] end_of_turn_ms` plus 700 ms (1.4 s at the default 700 ms), long
   enough for the engine's VAD to close the turn at any allowed setting.
   A stream the engine refuses or loses (`Error` with the stream id, for
   example over the 16 streams of one connection) gets no more audio; a new
   stream is asked for 30 s later. A speaker silent for 5 minutes has their
   stream closed to free an engine slot; their next packet opens a new one.
4. `Final` transcripts go through `VoiceRouter::react` with the speaker's
   armed state (wake word or bare name within 8 s) and the room's
   `Conversation`. A fast command runs on the
   room if `acl.toml` gives a plain allow for its capability with the room
   size as audience; the phrase and the report join the room's history
   ([agent.md](agent.md)), so the model knows it started the music. A command from a chat, a slash command or a tool runs
   only in the voice channel the caller sits in, checked against that
   channel's audience; titles and "what's playing" are spoken back. Any other
   phrase becomes an `InboundEvent` with `Modality::Voice`, the voice channel
   as conversation and the room size as audience; its reply comes back
   through the adapter's `send` and is spoken. The reply handle
   (`voice:<guild>:<channel>:<user>`) names the channel, so a reply that
   arrives after the bot moved is dropped rather than read to another room.
5. An agent reply streams back through the adapter's `reply_stream`: each
   sentence (a sentence end followed by a space, at least 24 characters, no
   Markdown) is sent as `Synthesize` as soon as the model has written it, so
   the first clause plays while the rest is still being generated. Text the
   model writes before a tool call is spoken too. Finished clauses play in
   order as 16 kHz mono raw tracks. Music is ducked to 25 % while speech
   plays. A
   clause the engine has not finished within 20 s plus 60 ms per character
   (counted across the reply) is skipped and cancelled; so are all pending
   clauses when the engine reconnects (each connection is announced to rooms
   with its `Ready`) or the room falls behind the event stream, so a dead
   engine never leaves the queue stuck or the music ducked. When the engine
   is offline the reply goes to the person who asked by direct message,
   never to the voice channel's chat, which people outside the checked
   audience can read.
6. Barge-in and the rest of the conversation: [Conversation](#conversation).

Music plays from the songbird queue: radio streams through `HttpRequest`,
everything else through a lazy yt-dlp input piped into ffmpeg as raw PCM.
ffmpeg, not symphonia, handles SoundCloud's multi-frame ADTS HLS segments.
A play command answers at once; the search, opening the stream and track
metadata (`yt-dlp -j`, bounded to 15 s) run in a background task, and the
title is spoken when the track is queued
([music.md](music.md#requests-run-in-the-background)). The call lock is
taken only to enqueue, so a slow yt-dlp never stalls speech or voice ticks. Only
http(s) locators from yt-dlp search results are kept, so remote content
cannot pass an option to yt-dlp. Radio candidates are opened
in order with 6 s each until one plays, because directory entries are often
dead. Volume starts at 50 % (under the ceiling) and applies to every queued
track.

While a room is recorded ([recording.md](recording.md)), the receive tick
also hands each speaker's decoded 48 kHz voice to the recorder (one call in
`receive.rs`), speech and sound clips are handed over as they start playing,
and raw-PCM music inputs are tapped as songbird reads them. Recordings play
back as `SourceKind::Local` tracks decoded by ffmpeg. «Синтра, начни запись»
and «стоп запись» are fast-path phrases, checked before the music grammar.

## Timers and spoken announcements

Timer phrases spoken to Sintra («Синтра, поставь таймер на 5 минут», "Sintra,
set a timer for 10 minutes", «сколько осталось на таймере», «отмени таймер»)
are answered by the timer grammar in `sintra-voice/src/application/timer/`
without the LLM, like music commands. Everything else about time, such as
«разбуди меня в 7», goes to the agent's scheduler tools.

A job asked for by voice reports in the same voice room: `ChannelHost` keeps
the room's reply handle in `Origin::voice`, and the scheduler sends the text
to an `announce:` handle. `VoiceHub::announce` plays a two-tone chime (880 and
1318.5 Hz, 400 ms), ducks the music and speaks «Напоминаю: …» or «Таймер
«паста» закончился». If the bot has left the room, nobody is in it or speech
fails, the text goes to the person's direct messages
([scheduler.md](scheduler.md#where-results-go)).

## State across restarts

With `[voice] restore = true` (the default) each room is saved to the
`runtime_state` table of `sintra.db`: the voice channel, the music queue
(title, source and locator of each track; a request still being searched
keeps its query), the playback position of the current track, pause and
volume with the level to unmute to. A room is saved when it is joined, after
every music or volume command, when a background search ends, when a track
ends, and every 15 s while people listen. Requests still being searched are
saved after the tracks already found and searched again, without a notice,
after a restart. Writes go through a background task (`VoiceMemory`), so playback never
waits for the disk.

When the Discord cache is ready after a start (`cache_ready`), every room
saved within `restore_max_age_minutes` (default 6 h) is checked:

| Situation | Result |
|---|---|
| People are in the channel and the bot may view and connect to it | Rejoin, restore the volume and queue; the current track resumes at its position, radio restarts |
| Nobody but bots is there | Not rejoined (it would leave when alone); the room is forgotten |
| The channel is gone or the bot lost `Connect` | Not rejoined; forgotten |

Nothing is posted in chat. A yt-dlp track resumes through ffmpeg `-ss`, which
decodes up to the position and drops it, so a late position takes a few
seconds to start.

What clears the saved room: `/leave` (or the `voice.leave` tool), leaving
after `voice_idle_minutes` alone, and the bot being disconnected or the
channel deleted. What keeps it: a crash, `SIGKILL`, and a normal stop
(`SIGTERM` or Ctrl-C), so `systemctl restart sintra` comes back where it was.
To stop without coming back, `/leave` first. With `restore = false` nothing is
saved or restored. Changes to both keys apply at the next start.

## Discord specifics

- Discord requires DAVE end-to-end encryption for voice since 1 March 2026.
  `songbird` 0.6.1 always advertises DAVE (`max_dave_protocol_version`) and
  uses `davey` to encrypt what the bot sends and decrypt each user's packets;
  there is no switch to turn on. A live channel test is still open. Stage
  channels are exempt from DAVE.
- Discord delivers each speaker as a separate stream, and the bot's own output is
  not in it, so no echo cancellation is needed.
- Discord announces each speaker's SSRC (op 5) once per connection, so a
  room registers its receive handlers before joining.

## Troubleshooting voice receive

What each log line of the receive chain means, and how to turn on more:
[voice-troubleshooting.md](voice-troubleshooting.md).
