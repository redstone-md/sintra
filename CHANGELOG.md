# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Cargo workspace with domain crates: shared kernel, identity, LLM, tools,
  channels, media, voice, config and the speech protocol.
- Access policy from `acl.toml` with roles, capability globs, assurance levels,
  confirmations and audience limits (identity).
- LLM provider port and a fallback chain over OpenAI-compatible providers (llm).
- Music source port, source router and a Russian-English genre dictionary (media).
- Addressing by name and fast-path grammars for music, volume and transport
  commands in Russian and English (voice).
- `sintra check-config` and `sintra parse` commands.
- `sintra.toml` schema with hardware profiles and strict validation: unknown keys,
  empty provider fields and repeated names, modes or sources are rejected;
  `configs/sintra.example.toml` is checked by a test.
- `sintra serve` and the `sintra-gateway` crate: a bearer-token JSON API
  (`/api/v1/status`, `/api/v1/config`, `/api/v1/parse`), `/healthz` and static
  files for the web dashboard (`--web-dir`).
- Web dashboard in `web/` (React, shadcn/ui, cosmic-night theme): token sign-in,
  overview of status, profile, LLM chain and listening settings, and a phrase
  playground; Russian and English, light and dark.
- Architecture, voice, music, provider and configuration docs, and ADRs 0001-0006.
- English and Russian READMEs with a banner.
- CI on x86-64 and arm64: formatting, clippy, tests, the minimum Rust version,
  the 300-line file limit and the dashboard build.
