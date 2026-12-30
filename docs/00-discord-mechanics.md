[Project home](../README.md)

# How Discord bots actually work

Research date: 30 December 2026. The sections below explain the official API before making product decisions. The exact capabilities of the MSR server are unknown until its owner demonstrates the configuration.

## 1. Application identity and installation

Create a Discord application in the [Developer Portal](https://discord.com/developers/applications). Its bot identity is a service account authenticated by a bot token. An owner or another authorized member with Manage Server can approve a Guild Install. The OAuth scopes for this design are `bot` and `applications.commands` (included with the bot scope). The application installs its own identity and commands. It never signs in as the owner's personal Discord account.

There are three separate controls:

| Control | Where | What it does |
| --- | --- | --- |
| Install scope | Developer Portal and authorization screen | Grants integration access to the server and application commands |
| Permissions | Guild roles and channel overrides | Determine which channel resources and actions the bot may access |
| Gateway intents | Portal settings and the connection's Identify payload | Select what categories of Gateway events arrive and what privileged fields may be populated |

All applicable controls must allow a requested operation. The app then adds its own allowlist and purpose checks. Owner installation is not a blanket right to process all server communications.

## 2. Gateway and REST serve different jobs

```mermaid
sequenceDiagram
    participant App as Bot process
    participant GW as Discord Gateway
    participant API as Discord REST
    participant Member as Discord member
    App->>GW: Open WebSocket
    GW-->>App: Hello and heartbeat interval
    App->>GW: Identify with bot token and intents
    GW-->>App: Ready
    loop While connected
      App->>GW: Heartbeat with latest sequence
      GW-->>App: Heartbeat ACK
    end
    Member->>GW: Authorized server event
    GW-->>App: Dispatch with event type, data, sequence
    App->>API: Authorized reply or action
    API-->>App: Success or rate-limit response
```

WebSocket dispatch pushes changes as they happen. It eliminates the need to constantly poll channels. The app gets a Hello, authenticates with Identify, receives Ready and maintains heartbeat acknowledgements. Each Dispatch includes event data and a sequence value. Serenity should operate this protocol.

After a recoverable connection loss, a valid session can resume with the resume URL, session identifier and last sequence. Discord replays missed dispatches for that session. If a session is invalid, the bot must identify again. The missing period may be unrecoverable. Record gaps and avoid claiming complete coverage. Do not use broad history crawling to fill them.

HTTP REST handles sending/editing the bot's messages, command registration and specific permitted resource reads. Application interactions can arrive via Gateway or an HTTP callback, configured as alternative delivery methods. An always-running Gateway client works without a public web server or domain.

[Gateway source](https://docs.discord.com/developers/events/gateway) · [Interactions source](https://docs.discord.com/developers/interactions/receiving-and-responding)

## 3. Understand the event model

| Event or input | What Discord delivers | Relevant intents or permissions | MSR use |
| --- | --- | --- | --- |
| `READY`, guild/channel/thread updates | Connection and topology changes | Standard `GUILDS` as relevant | Maintain allowed guild/channel configuration and access checks |
| `MESSAGE_CREATE` | Message identifier, channel, author and fields when available | `GUILD_MESSAGES` plus `MESSAGE_CONTENT` when needed for ordinary text, and channel visibility | React to a disclosed report or support workflow if approved |
| `MESSAGE_UPDATE` | Changed message fields, possibly partial | Same as guild message events | Invalidate and re-review an edited record held for an authorized function |
| `MESSAGE_DELETE` / `MESSAGE_DELETE_BULK` | Message ID or list of IDs and channel | `GUILD_MESSAGES` | Remove affected source records and derived outputs, without needing deleted text |
| Reaction add/remove | IDs and emoji | `GUILD_MESSAGE_REACTIONS` | Optional explicit ticket voting if later required, count only approved vote actions |
| `INTERACTION_CREATE` | Slash command, context-menu selection, form or component action | App installation and command/channel access | On-demand intake, review, reports and buttons |
| Member join/leave | Changes to membership | `GUILD_MEMBERS` privileged intent | Unneeded for this initial design |
| Presence / activity | User status signals | `GUILD_PRESENCES` privileged intent | Unneeded |
| AutoMod activity | Rule execution/configuration, subject to intent and permission | AutoMod-related events and access | Prefer native AutoMod first. Evaluate a narrowly scoped human-review alert later. |

Events can be replayed. A single message may arrive twice or be edited before a worker finishes. A missing content field is missing data, not proof of an empty message. Deletion may give only IDs. Use stable identifiers and revision checks. Read the [Gateway event definitions](https://docs.discord.com/developers/events/gateway-events) and confirm Serenity's current event signatures.

## 4. Reading text and history is conditional

- `GUILD_MESSAGES` selects guild message events. `MESSAGE_CONTENT` affects user-entered fields across Discord API surfaces. The content, embeds, attachments, components and polls may be unavailable without it.
- The app can still receive the content it is directly given through interactions, selected messages within a message command, and certain documented exceptions such as messages mentioning the app. These exceptions support explicit interaction. They are not a way to bypass permissions or collect general chat.
- Discord adopted user-based privileged-intent review. Around **10,000 unique users with access to the app across its installed servers**, the team needs to apply for continued privileged access and reapply periodically. The specific help guidance and Portal control should be checked before requesting it. This differs from old advice based purely on the number of guilds. Game CCU does not tell us the number of Discord users.
- History is a separate API capability. `GET /channels/{channel.id}/messages` requires channel visibility and Read Message History to return guild messages. Its page size is 1–100. Specific-message retrieval also requires appropriate access. Discord now documents a guild message search endpoint with access and content-intent conditions. We will use targeted lookup for a necessary authorized case if needed, never exhaustively collect or search the server for analytics.
- Guild channels are not equivalent to DMs, restricted staff channels or private threads. Discord's thread access rules, parent visibility, membership and effective permissions can constrain each. A forum post is a thread. Test these independently. Do not grant Manage Threads just to expand visibility.

[Message API](https://docs.discord.com/developers/resources/message) · [Thread documentation](https://docs.discord.com/developers/topics/threads) · [Privileged-intent review](https://support-dev.discord.com/hc/en-us/articles/6205754771351-How-do-I-get-Privileged-Intents-for-my-bot) · [Review change notice](https://support-dev.discord.com/hc/en-us/articles/40281523410967-Changes-to-Privileged-Intent-Access-for-Discord-Apps)

## 5. Interactions and API limits

Register commands to one test guild before exposing them to the real guild. Slash commands can open a modal for a form. A message context menu allows a member to select a message. Buttons and selection menus send another interaction. Respond within **3 seconds**. A deferred response can acknowledge work that needs longer, then be edited when ready. Discord interaction tokens expire after **15 minutes**. Opening a form must be the appropriate initial response to its own interaction.

Discord limits REST calls per route and globally. Its standard documented bot global ceiling is 50 requests per second. Interaction endpoints have separate behavior. Respect rate-limit buckets and the server's retry duration on HTTP 429. Never hard-code the global ceiling as the target, send each incoming event to REST, or spread requests across tokens to evade limits. Discord documents temporary restrictions for excessive invalid requests. Stop and diagnose 401, pause forbidden routes on 403, reconcile a missing resource on 404, and bound retries on transient faults.

## 6. What technically can and cannot be done

A full-featured bot can participate in support channels, keep track of reports that players choose to submit, respond to commands and produce staff-facing summaries. A properly disclosed and approved moderation function may process necessary events as they arrive. API access and Discord policy are different questions. Discord restricts scraping/mining, profiling and use beyond a stated function. An invite does not permit unrestricted surveillance or permanent archives. Avoid self-bots, private DMs, voice capture and exporting chat to third parties.

**Design conclusion** — First build an official event-driven bot on a test server. Treat the user-facing feature and purpose as the gate for each event. Start with commands, own-message selection and controlled test events. Enable real message listeners only for a reviewed purpose and explicit authorized channels when needed. If content access is denied or intent review fails, interaction-based features remain usable.

[Developer Policy](https://support-dev.discord.com/hc/en-us/articles/8563934450327-Discord-Developer-Policy) · [Developer Terms](https://support-dev.discord.com/hc/en-us/articles/8562894815383-Discord-Developer-Terms-of-Service) · [Self-bot rule](https://support.discord.com/hc/en-us/articles/115002192352-Automated-User-Accounts-Self-Bots) · [Limits](https://docs.discord.com/developers/topics/rate-limits) · [Permissions](https://docs.discord.com/developers/topics/permissions)
