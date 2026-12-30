[Project home](../README.md)

# Research evidence and references

Reviewed 30 December 2026. The following are official platform documentation, library documentation or primary project pages. The server's actual traffic, staff, member count, features, language distribution and workload were not measured. All budget choices, sizing scenarios, schedules, examples and evaluation thresholds are proposals.

## Discord mechanics and API

- [Getting started](https://docs.discord.com/developers/quick-start/getting-started) — bot identity, Developer Portal and guild installation.
- [Gateway](https://docs.discord.com/developers/events/gateway) and [Gateway events](https://docs.discord.com/developers/events/gateway-events) — handshake, heartbeats, sequence, resume, intents and event payloads.
- [Permissions](https://docs.discord.com/developers/topics/permissions) and [Threads](https://docs.discord.com/developers/topics/threads) — effective channel access and special thread visibility.
- [Message resource](https://docs.discord.com/developers/resources/message) — message fields, specific and list reads, guild search endpoint, page limits and content restrictions.
- [Privileged intent review](https://support-dev.discord.com/hc/en-us/articles/6205754771351-How-do-I-get-Privileged-Intents-for-my-bot) and [official review change notice](https://support-dev.discord.com/hc/en-us/articles/40281523410967-Changes-to-Privileged-Intent-Access-for-Discord-Apps) — the more recent 10,000 accessible-user review threshold. Recheck the Portal before requesting content access.
- [Application commands](https://docs.discord.com/developers/interactions/application-commands), [interactions overview](https://docs.discord.com/developers/interactions/overview), [receiving and responding](https://docs.discord.com/developers/interactions/receiving-and-responding), and [components](https://docs.discord.com/developers/components/reference) — commands, interaction transport, acknowledgements, forms and current component schemas.
- [Rate limits](https://docs.discord.com/developers/topics/rate-limits) — route buckets, retry timing, global limits and invalid-request behavior.

## Discord policy

- [Developer Policy](https://support-dev.discord.com/hc/en-us/articles/8563934450327-Discord-Developer-Policy) — especially sections 15–21 (purpose, prohibited profiling, sensitive and commercial uses, mining, scraping and AI training). Also requires a mechanism for handling app-related issues.
- [Developer Terms](https://support-dev.discord.com/hc/en-us/articles/8562894815383-Discord-Developer-Terms-of-Service) — especially sections 4–5 and 12 (rights, privacy notice, disclosure, deletion, encryption and service providers).
- [Self-bot rule](https://support.discord.com/hc/en-us/articles/115002192352-Automated-User-Accounts-Self-Bots) — use official bot authentication.

Technical permission, app review, owner authorization and policy compliance are separate checks. The project has not been approved or reviewed by Discord.

## Discord features

- [Forum Channels FAQ](https://support.discord.com/hc/en-us/articles/6208479917079-Forum-Channels-FAQ) — native forum organization and tags.
- [AutoMod FAQ](https://support.discord.com/hc/en-us/articles/4421269296535-AutoMod-FAQ) — spam/keyword controls, alerts and limitations.

## Engineering

- [Rust licensing](https://rust-lang.org/policies/licenses/), [Serenity](https://github.com/serenity-rs/serenity), [event handler reference](https://docs.rs/serenity/latest/serenity/client/trait.EventHandler.html), [Poise](https://github.com/serenity-rs/poise), [Twilight](https://github.com/twilight-rs/twilight), [discord.js](https://github.com/discordjs/discord.js), [discord.py](https://github.com/Rapptz/discord.py) — tool and language candidates.
- [Tokio channels](https://tokio.rs/tokio/tutorial/channels), [SQLx](https://github.com/transact-rs/sqlx), [SQLite usage](https://sqlite.org/whentouse.html), [WAL](https://www.sqlite.org/wal.html), [SQLite licensing](https://sqlite.org/copyright.html) — asynchronous work and single-host storage.
- [OWASP prompt injection](https://cheatsheetseries.owasp.org/cheatsheets/LLM_Prompt_Injection_Prevention_Cheat_Sheet.html) and [logging](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html) — application security and handling untrusted inputs.
- [llama.cpp](https://github.com/ggml-org/llama.cpp) and [Qwen3-4B](https://huggingface.co/Qwen/Qwen3-4B) — potential local inference tools. No installation, hardware test or model evaluation was performed. Verify runtime and weights licenses independently.

## Delivery and pricing

- [GitHub plans](https://docs.github.com/en/get-started/learning-about-github/githubs-plans), [Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions), [limits](https://docs.github.com/en/actions/reference/limits) and [secure use](https://docs.github.com/en/actions/reference/security/secure-use) — public repos, free standard runners, paid exceptions and CI limits.
- [Cargo CI guide](https://doc.rust-lang.org/cargo/guide/continuous-integration.html), [RustSec](https://rustsec.org/) — dependency and implementation checks.

## What was tested

The [offline lab](../lab/README.md) ran 11 standard-library unit tests successfully in this research workspace. It uses fabricated event shapes and an in-memory model. This verifies only the demonstrated behaviors, not a live Discord connection, production SDK, real permissions, hosting, throughput, security or AI. See [release criteria](07-pilot.md) for those tests.
