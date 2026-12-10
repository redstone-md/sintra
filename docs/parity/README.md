# Feature parity with picoclaw

[Overview](README.md) · [Matrix](matrix.md) · [Roadmap P1–P4](roadmap.md) · [Roadmap P5–P9](roadmap-later.md)

[picoclaw](https://github.com/sipeed/picoclaw) is a lightweight Go assistant inspired by OpenClaw. Sintra covers the same ground in Rust, with voice and music as its focus. This plan lists every picoclaw feature (265 inventoried from its code, August 2026), Sintra's status, the decision and the phase.

Status values: **done**, **partial**, **planned** (in Sintra docs/roadmap, no code), **missing** (not on the roadmap).
Decision values: **adopt**, **adopt-later**, **skip** (with the reason).
Milestones refer to the phases P1..P9 in section 2. The existing M2–M5 are folded into them.

## Where Sintra should deliberately differ or exceed

1. **Access control**
   - picoclaw: one `allow_from` list per channel, open when empty, plus regex guards on exec.
   - Sintra: keep default-deny ACL with roles × capability globs × assurance (Room < Voiceprint < Account) × maximum audience × confirmation.
   - Every new tool (web, exec, fs, MCP, skills install, message) declares a capability and a Risk; confirmations go through buttons or owner DM instead of model-set `confirm=true` flags.
2. **Voice first**
   - picoclaw's Discord voice uses cloud ASR/TTS, 1.5 s silence segmentation, and a `!vc join` text command.
   - Sintra:
     - a separate speech process (crash isolation, CPU priority);
     - local VAD/STT/KWS/TTS on the Pi;
     - wake names and addressing modes (wake/addressed/open);
     - a RU/EN fast-path grammar that runs music/volume/transport commands without an LLM call;
     - per-speaker identity, barge-in, clause-by-clause TTS, ducking.
   - Cloud ASR/TTS stays a fallback, not the default.
3. **Music**: picoclaw has none. Sintra's music subsystem (radio, catalogues, local library, queue, mixer, a RU→EN genre dictionary) is unique and should stay a first-class domain, reachable both by grammar and by LLM tools.
4. **Privacy by audience**
   - Memory and personal data are scoped per person.
   - Private facts are never spoken in rooms with more than one listener.
   - picoclaw keeps one shared MEMORY.md written by the model with generic file tools.
5. **Storage**: one SQLite database (WAL, 0600) for history, memory, schedules and FTS instead of picoclaw's JSONL plus a second SQLite (seahorse). Memory gets dedicated tools, not free-form file writes.
6. **Correctness fixes over picoclaw**
   - Time zones in schedules: picoclaw ignores the `tz` field.
   - Real voice support where declared: picoclaw's VK declares ASR/TTS that do not work.
   - A sandbox rather than regex deny lists.
   - No subscription-OAuth or CLI-wrapper providers that bypass API terms or run with permission-skip flags.
7. **Scope cuts**
   - No China-only channels (Feishu, DingTalk, WeCom, Weixin, QQ, OneBot), no LINE, no MaixCam/Sipeed hardware.
   - No MIPS/LoongArch/RISC-V builds, no Android/macOS/tray launcher, no separate launcher process.
   - Sintra's single `serve` process with a channel supervisor already covers the launcher's start/stop and reload role.
8. **RU-specific additions**: VK channel with working voice notes, RU number words and genre dictionary (done), and RU LLM provider presets (check API compatibility first).
9. **Resource stance**: the target is the Pi 4 4 GB, not 64 MB boards. Spend the headroom on local speech models, but keep the core process small and every heavy integration feature-gated (Matrix, Bedrock-style SDKs, hardware), with rustls only and `cargo-deny` blocking OpenSSL so zigbuild cross-compiles stay simple.
