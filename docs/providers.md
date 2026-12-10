# LLM and speech providers

Any OpenAI-compatible `/v1/chat/completions` endpoint can be a provider, plus
the Anthropic Messages API and a ChatGPT account (see
[chatgpt.md](chatgpt.md)). Providers form a chain in `sintra.toml`; the chain
moves to the next one after HTTP 429, a 5xx or a network error (after two
short retries), and keeps a failing provider aside for a cooldown that grows
with each failure in a row. See [agent.md](agent.md#llm).
One conversation can put another configured provider first with `/model
<name>` (see [channels.md](channels.md#commands)); the others stay behind it as
fallbacks and the cooldowns are shared.

The dashboard offers these and other providers as presets (see
`crates/sintra-catalog`), with model lists and capabilities from
[models.dev](https://models.dev).

Free tiers change without notice. Mistral's free API and GitHub Models have
already gone. The figures below were checked in December 2026; always confirm
model ids with `GET <base_url>/models`.

## LLM

| Provider | Base URL | Free tier | Notes |
|---|---|---|---|
| NVIDIA NIM | `https://integrate.api.nvidia.com/v1` | About 40 RPM (community reports, not documented) | Large catalogue: Kimi, Qwen, DeepSeek, GLM. Test tool calling per model |
| Google Gemini | `https://generativelanguage.googleapis.com/v1beta/openai` | Free flash and flash-lite models | Tools and streaming work; the layer is beta. Reasoning cannot be switched off on Gemini 3 and 4. Free-tier prompts may be used to improve Google products |
| Groq | `https://api.groq.com/openai/v1` | About 1K requests a day per model | Lowest latency |
| OpenRouter | `https://openrouter.ai/api/v1` | `:free` models, 20 RPM, 50 requests a day (1,000 after a $10 top-up) | Tool support varies per model |
| Cloudflare Workers AI | `https://api.cloudflare.com/client/v4/accounts/<id>/ai/v1` | 10,000 Neurons a day | Last resort |
| Local (Ollama, llama.cpp, vLLM) | your host | — | On a machine in the LAN, not on the Pi |
| ChatGPT (Codex) account | `https://chatgpt.com/backend-api/codex` | Included in a ChatGPT Plus or Pro plan, within its usage limits | Sign-in instead of a key: [chatgpt.md](chatgpt.md) |

DeepSeek V3.2 and some Kimi and Qwen models write tool calls in their own
markup. A server that does not parse it returns the markup as text; Sintra
reads such calls and runs them, and never shows or speaks the markup (see
[agent.md](agent.md#tool-calls-returned-as-text)). If a model keeps doing it,
prefer a provider that serves it with native tool calling.

Not usable for free: Cerebras (30-day trial credit), Mistral (free keys get HTTP
402), GitHub Models (retired 30 July 2026).

### Troubleshooting: the assistant mentions "DSML" or tool-call tags

The provider returned the model's tool-call markup as text. These log lines
show it:

| Line | Level | Meaning |
|---|---|---|
| `provider returned tool-call markup as text provider=… model=… calls=… malformed=…` | WARN | Markup was taken out of the reply; `calls` were recovered and run. |
| `unreadable tool-call markup, asking the model again` | WARN | `malformed=true`: the agent repeats the request once with a hidden note. |
| `provider failed, trying next kind=unavailable` | WARN | The provider itself reported a DSML or tool-call parse error; the chain moved on. |

Frequent lines for one provider mean its server does not support the model's
tool calling: move another provider ahead of it in the chain.

## Cloud speech (optional)

Local STT and TTS on the Pi are the default. Cloud speech is a fallback for
accuracy or when more people talk at once than the Pi can transcribe.

| Service | Use | Free tier |
|---|---|---|
| Groq `whisper-large-v3-turbo` | STT per utterance after VAD | 20 RPM, 2K requests and 28,800 audio seconds a day |
| NVIDIA Riva Parakeet 1.1B RNNT multilingual | Streaming STT with Russian, over gRPC | Unverified whether free |
| Deepgram | Streaming STT | $200 credit, no card; check Russian support |
| Gemini Live API, Gemini flash TTS | Streaming speech in and out | Free tier |
