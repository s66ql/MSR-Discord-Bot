[Project home](../README.md)

# Architecture and event processing

Use a single Rust process on an existing authorized machine. The bot can run silently in the background during normal uptime. No new cloud host, GPU, database service, dashboard or external AI API is needed.

```mermaid
flowchart TD
    A["Discord Gateway"] --> B["Serenity handlers"]
    B --> C{"Event allowed for function?"}
    C -->|No| D["Drop"]
    C -->|Yes| E["Validate and authorize"]
    E --> F[("Encrypted SQLite")]
    F --> G["Durable job queue"]
    G --> H["Rules / optional local model"]
    H --> I["Staff confirmation"]
    I --> J["Discord REST responses"]
    K["Edit, delete, expiry"] --> F
    K --> I
```

## Modules and contracts

| Module | Responsibilities |
| --- | --- |
| `discord/gateway` | Serenity connection lifecycle, intents, dispatch handlers and health. No raw payload logs. |
| `discord/access` | Guild/channel/role checks, thread handling, effective rights and output destination. |
| `discord/interactions` | Registration, quick private acknowledgements, modals, buttons, context menus and status. |
| `domain` | Case workflow, reviewed grouping, ownership and state invariants. |
| `store` | SQLx, migrations, transactions, protected records, retention and erasure. |
| `triage` | Local multilingual rules and optional validated classification. |
| `jobs` | Bounded queue, daily digest, alert cooldown, retries and deletion completion. |
| `ops` | Health metrics, pause, single instance, process shutdown and recovery. |

1. Standard Discord SDK handles heartbeats, sequence, reconnect and resume. Keep handlers short. The mock test verifies application decisions, not the SDK protocol itself.
2. Validate configured guild/channel and event context, own-message confirmation, role/ownership and documented function. Ignore self-generated events to prevent loops. An invalid context has no raw data log or durable content write.
3. Use a unique interaction key or authorized source message key to deduplicate. If content is omitted due to intent settings, treat it as unavailable. If a held source is edited, invalidate prior topic membership and recompute. If deleted or bulk deleted, erase associated records and derived outputs. Do not revive deleted cases from stale updates. Test ordering and replay, with minimal short-lived invalidation markers only as necessary.
4. Insert accepted cases and pending work atomically. Use a bounded Tokio wake-up channel. A full channel must leave persisted work available for later processing. Acknowledge receipt only after committed storage. Keep ordinary-message processing disabled until the conditional scope is authorized.
5. Staff approve cluster merges and labels. Count current eligible records using SQL. Any optional model returns structured suggestions with validated source references and an abstention option. It has no privileged tools, secrets, moderation powers or direct posting rights.
6. In a scheduled digest, recheck the destination is still restricted and the record revision is current. Disable mentions. Avoid auto-reposting after an ambiguous send failure. Recompute and correct or delete affected bot posts when a source is removed. If this cannot be completed, pause publication and alert the owner privately via an agreed route.

## Proposed schema

| Table | Minimum state |
| --- | --- |
| config | Guild, permitted function/channel mapping, staff roles, timezone, feature flags, paused state |
| cases | Random ID, scoped owner reference, unique interaction/source reference, purpose, protected text, structured fields, state, revision, expiry |
| groups | Controlled label, report kind, review status |
| group_members | Current case/group relation, reviewer outcome, matching revision |
| jobs | Target case, expected revision, type, next attempt, status |
| digests | Window, authorized destination, bot post reference, coverage and delivery state |

Use UTC storage, half-open local-day intervals, parameterized queries, foreign keys, short transactions and a single writer with SQLite WAL on local storage. Encrypt at-rest data, journal, temp and swap using verified host controls. SQLite by itself does not provide that guarantee. Do not save raw events, attachment bodies or general message history. A hashed author reference remains protected data. Use scoped keyed ownership lookup and separate key storage.

Expiry and withdrawal remove source data, queued work and derived memberships, and trigger corrections of affected outputs. Persistent invalidation keys, when needed for short replay windows, must be minimized, time-limited and erased as soon as the purpose ends.

## Capacity estimates (not measured)

The game reportedly attracted thousands of simultaneous players, but the Discord workload is unknown. At 1,000 submitted cases per day, 14-day retention and 4 KiB per base row, raw rows total about 55 MiB before indexes, work state and storage overhead. Test 100 and 1,000 cases/day scenarios on the actual host. Burst-test mock events without sending traffic to Discord. Monitor acknowledgement percentiles, queue age, transaction errors, free space and CPU/RAM. If one writer repeatedly breaches criteria after tuning, evaluate PostgreSQL on already available hardware. Sharding is unnecessary to assume for one guild.

## When connectivity fails

For a resumable Gateway session, allow the library to replay missed events. If resume fails, mark an unknown coverage interval. Do not scrape history to fill it. Discord does not reliably queue slash commands while the bot is offline. Pin a manual intake path. On startup, expire/erase overdue records before accepting ordinary work, check current roles and reconcile pending posts. Send one marked overdue digest if still authorized. Never override sleep or keep the machine awake just for this project.

## Local inference

First test rules against fictional EN/MS/ID and mixed language cases. Optional llama.cpp and a small separately licensed model are research candidates. Benchmark GPU acceleration, RAM, output validity and latency with synthetic inputs. Only use already available resources and approved data. No model training on API messages, external transfer, paid API or GPU purchase. Disable the model whenever it is slow, uncertain or disruptive.

[Sources](08-sources.md)
