# 0004. OpenAI-compatible providers in a fallback chain

- Status: accepted
- Date: 2026-12-09

## Context
The owner wants free providers such as NVIDIA NIM. Free tiers rate-limit often,
and their limits change without notice.

## Decision
Every LLM backend implements `Provider`. Two wire formats are supported: OpenAI
`/v1/chat/completions` and Anthropic Messages. `ProviderChain` tries providers in
the configured order and moves on after HTTP 429, a 5xx or a network error. A
rejected request is not retried elsewhere. Music and volume commands bypass the
LLM through the fast path.

## Consequences
- Several free tiers together behave like one reliable endpoint.
- Tool-calling quality varies per model, so each provider gets a startup check.
- Replies may come from different models within one conversation.
