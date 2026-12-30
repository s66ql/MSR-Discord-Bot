# MSR Discord Bot — technical research and proposal

**Moped Street Racing · 30 December 2026 · Zero additional spending**

The idea is to build an official Discord bot that can receive authorized server events in real time and turn player feedback into useful information for the development team. Research first, a private synthetic Gateway prototype next, and live rollout only with the owner’s agreement. The bot will operate inside Discord. It will not need a Roblox integration, paid API, external dashboard or subscription.

## What we learned about Discord bots

A Discord bot is a separate application account. A program connects to Discord's **Gateway** over WebSocket to receive events and uses the **REST API** to send messages, manage commands and perform authorized lookups. The application must be installed, have the right permissions in each channel and receive the appropriate event intents. The Message Content privileged intent governs unrestricted access to the text of ordinary messages.

A bot can technically handle new messages, modifications, deletions, reactions, threads and selected moderator actions. It cannot automatically see every conversation, use a normal member’s identity or recover every event after a prolonged outage.

Discord's [Developer Policy](https://support-dev.discord.com/hc/en-us/articles/8563934450327-Discord-Developer-Policy) restricts unnecessary data collection, scraping, data mining, user profiling and AI training. We can implement a legitimate, purpose-specific feedback and moderation service using the official interfaces. Server-wide conversation archiving for general analytics is outside the proposed scope.

## Proposed system

```mermaid
flowchart TD
    D["MSR Discord server"] --> G["Gateway events and commands"]
    G --> P{"Authorized purpose and channel?"}
    P -->|No| X["Discard"]
    P -->|Yes| B["Rust bot"]
    B --> R["Feedback and review"]
    B --> M["Moderation assistance"]
    R --> S[("Protected local SQLite")]
    S --> A["Local rules and optional offline AI"]
    A --> Q["Staff review"]
    M --> Q
    Q --> O["Discord reports and alerts"]
```

**First prove** the bot connection, events, permissions, command responses and recovery using fictional examples in a test guild. Then implement the feedback service. Expand live event handling for specifically disclosed functions only after reviewing permissions, policy and necessity. Staff should be able to review suggestions, inspect bug clusters and receive summaries without opening another app.

## Research and build documents

| Start here | Contents |
| --- | --- |
| [How Discord bots work](docs/00-discord-mechanics.md) | Bot identity, Gateway lifecycle, REST, event types, intents, permission model, history, interactions, rate limits and threads |
| [Owner briefing](docs/01-owner-pitch.md) | Objective, demonstration, decision and expectations |
| [Technical research and alternatives](docs/02-research.md) | What to reuse, available libraries, feature feasibility, local AI |
| [Feature specification](docs/03-workflow.md) | Feedback, moderation, messages, commands and staff reporting |
| [Architecture and data flows](docs/04-architecture.md) | Rust implementation, storage, classification, reliability and scale |
| [Permissions and privacy](docs/05-privacy.md) | Access configuration, policy, deletion and safety |
| [Zero-cost delivery and GitHub roadmap](docs/06-delivery.md) | Work items, $0 tools, hosting, CI and deployment |
| [Testing and release criteria](docs/07-pilot.md) | Synthetic event, language, authorization, failure and pilot tests |
| [Sources](docs/08-sources.md) | Primary documentation behind the decisions |
| [Free hosting comparison](docs/09-free-hosting.md) | Railway Free and alternatives, quota and no-card constraints |
| [Prototype setup and live test](docs/10-prototype-setup.md) | Create the official test app, deploy the bounded listener and compare content intent on/off |
| [Prototype results](docs/11-prototype-results.md) | Confirmed work and outstanding validation |
| [Owner handover](docs/12-owner-handover.md) | Collaboration, ownership, isolation and next steps |
| [Phase 2 feedback analyzer](docs/13-phase2-feedback.md) | Scoped local classification and automatic private digest |\n| [Phase 2 results](docs/14-phase2-results.md) | CI and live test evidence |\n| [Offline event lab](lab/README.md) | Executable synthetic checks of how a bot should process events |

## Budget and current status

**$0 additional spending.** Everything required for the design is free software or a free platform feature. For a cloud test, use Railway Free within its recurring free allowance and with no payment method. Existing authorized hardware is the fallback. No paid hosting, subscriptions, commercial AI APIs or billing methods. A bounded smoke-test used existing trial credit; sustained hosting must qualify for recurring free allowance. Existing equipment, electricity, connectivity and volunteer time are assumptions. There is no continuous uptime promise when that computer is off.

This is a public research repository. No real Discord data, IDs, secrets, logs or configuration belong here. The narrowly scoped Rust prototype has passed GitHub Actions, Railway container smoke testing, and seven live Discord message operations in a private authorized test channel (five exact fixture creates, one edit and one deletion). A separate intent-off control received three scoped events with empty content and zero classified fixtures; the tester confirmed sending the exact control message, completing the comparison. Both live sessions shut down automatically, and Railway displayed a $0.00 bill on Trial. The service is dormant. This is not a general-purpose language classifier or 24/7 production deployment. No connection to the live MSR server has been made.
\nPhase 2 adds a separate opt-in, rules-based private feedback test mode and a one-shot aggregate Discord report. Free CI passed (26 Rust tests, 63/63 authored synthetic classification examples and 11 Python regression tests), plus a no-network Railway container smoke test. Live Phase 2 intake, edit/delete, private digest and shutdown remain pending the consolidated authorized test. No production deployment.\n

## Actual complaint analyst (Phase 4)

The new actual bot mode, `MSR_MODE=complaint-live`, listens for real game complaint candidates in explicitly owner-approved feedback **text channels** (no prefixes), classifies English/Malay/Indonesian locally and sends private scheduled aggregate summaries. No synthetic tester IDs in this mode; no history, raw text storage, user profiles or paid AI API. It fails closed on missing owner-notice gate, unsafe effective channel permissions, extra guilds, and unavailable report channel. 

See [Phase 4 real deployment / handoff](docs/16-live-feedback.md) for setup variables, required owner permissions and notice, free trial limits, verification, and restart/accuracy limitations. The existing pilot modes are unchanged. 
