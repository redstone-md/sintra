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
- Architecture, voice, music, provider and configuration docs, and ADRs 0001-0006.
