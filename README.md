# Moped Street Racing – Discord feedback bot

**Proposal for the server owner · 30 December 2026**  
Research and a test plan only. No bot has joined a server. All examples are fictional.

**Can one moderator tell the developers what to test next without reading the whole chat?** Try one reporting channel, one private staff channel and one daily digest for seven days. Start with a private test server and decide separately whether to run the live pilot.

## A 30-second example

Three players submit a bug about steering on Android after a respawn. They describe it in different ways.

| Language | Example report |
| --- | --- |
| Malay | “Lepas respawn, motor tak boleh belok kiri.” |
| Indonesian | “Habis respawn, tombol belok kiri nggak jalan.” |
| English | “Left turn stops working after I respawn.” |

The bot suggests one issue for a moderator to check. A similar report about **right** steering stays separate. After review, the staff digest might say this.

> **Android steering after respawn**  
> 3 reports grouped by staff. Reproduction pending.  
> **Next test** — Respawn on Android and try turning left. Check whether the right button still works.  
> **Suggestion** — Two submissions ask for movable controls. Review them separately from the bug.

Counts describe submitted forms. They cannot establish unique players, game-wide demand or confirmed defects.

## What we would build

Players use `/bug` or `/suggest` and receive a private ticket number. Staff confirm or split possible duplicates, check trends and review a digest inside Discord. Players can check, correct or withdraw their own reports. The first version uses structured fields and a small multilingual dictionary. AI is an optional later experiment.

The pilot excludes server-wide collection, chat history imports, direct messages, voice, attachments, automatic punishment, an external dashboard and game integration. The [Discord Developer Policy](https://support-dev.discord.com/hc/en-us/articles/8563934450327-Discord-Developer-Policy) prohibits data mining, scraping and user profiling. A bot role alone cannot authorize those uses.

## Read in order

| Document | What it answers |
| --- | --- |
| [Owner pitch](docs/01-owner-pitch.md) | What would change for players and moderators? |
| [Research and alternatives](docs/02-research.md) | What can Discord already do? When is a bot worth building? |
| [Commands and workflow](docs/03-workflow.md) | How does a report reach the right person? |
| [Architecture](docs/04-architecture.md) | How would Rust, Discord and SQLite work together? |
| [Privacy and permissions](docs/05-privacy.md) | What can the bot access and how can someone remove their data? |
| [GitHub implementation plan](docs/06-delivery.md) | What do we build first, how much could it cost and how do we ship safely? |
| [Pilot scorecard](docs/07-pilot.md) | What would justify continuing or stopping? |
| [Source notes](docs/08-sources.md) | Which findings are documented and which are design estimates? |
| [Offline research lab](lab/README.md) | Which counting and deletion rules can we check today? |

**Decision requested now** — Approve a test with fictional reports and nominate one reviewer. Live installation, real data processing, paid hosting and external AI each need a separate decision.

> **Public repository.** Keep bug details, personal information, Discord IDs, screenshots, exports, logs and credentials out of GitHub. Use invented fixtures for contributions.
