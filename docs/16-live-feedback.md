# Phase 4 — MSR Feedback Analyst (real complaint mode)

30 December 2026 (MYT). Sabir explicitly requested skipping the synthetic demonstration and proceeding with the actual bot. This phase keeps the existing dedicated Discord identity/service but adds a production mode. The approved scope is **specific feedback text channels only**, initially the single channel supplied privately by Sabir. No blanket server reading, staff/private surveillance, DMs, history, message export, user profiling, or model training.

## How the actual bot works

Discord official bot Gateway → explicit guild/channel gate → reject bots/webhooks/unapproved channels → local English/Malay/Indonesian complaint classifier → fixed engineering category → bounded volatile daily window → private staff digest. No prefix, commands, paid LLM or database. The report counts complaint candidates, not verified bugs, unique players or individual behavior. It has no moderation power. Accepted message keys and fixed category labels only stay in RAM during the report window to handle duplicates, edits and deletions; discarded at rollover or exit. Ordinary chat/noncomplaints are not retained. No raw message text or usernames/author IDs in logs, report, disk or repository. The classifier is a deterministic heuristic; unseen slang and mixed/sarcastic messages may be missed and false positives are possible.

Code: `src/live_runtime.rs`, `MSR_MODE=complaint-live`. Source branch `phase4-live-feedback`. The one-shot `complaint-live-smoke` is internal automated validation, not a separate Discord demo requirement. Existing prototype modes are preserved.

## Production permissions and notice

- Miy or an authorized MSR manager installs the dedicated bot using the previously supplied guild-install invite (zero requested server-wide permissions), then restricts **effective** channel permissions. A zero-permission invitation alone does not remove inherited @everyone access.
- Bot must be installed in exactly one guild. No Administrator or broad management roles. Deny View Channel on unrelated actual channels/categories' child channels. In the selected feedback text channels allow View Channel only; deny Send Messages, Read Message History, create/send in threads and management. In a distinct staff-only report text channel, explicitly deny @everyone View Channel, grant bot View Channel + Send Messages, deny history/thread and management permissions. Authorized staff members and admins retain access as configured by Miy. Confirm report channel has no broad member role access.
- Startup and five-minute REST audits inspect only channel ACL metadata, guild roles and the bot's own member record. Fail closed if approved channels are missing, unrelated channels are visible, effective read-only/report permissions fail, or one-guild READY scope fails. The report channel is rechecked before every send. Output contains no raw content or identifiers. Threads/forum parent messages are not yet implemented; standard text channels only. No history requests.
- Post an advance member notice clearly designating the feedback channel as automated feedback triage, stating the purpose/limits, who receives aggregates, and an unmonitored alternative/support contact (e.g. support tickets), confirmed by the owner. Only game-related feedback should be submitted; do not post personal information. The gate value is an operator switch, not proof of authorization. If Discord review is required, obtain it before live use; do not bypass.

References reviewed: [Discord Developer Policy](https://support-dev.discord.com/hc/en-us/articles/8563934450327-Discord-Developer-Policy) restricts API data to stated, legitimate functionality, prohibits mining/scraping, profiles and unauthorized AI training. [Privileged Intent guidance](https://support-dev.discord.com/hc/en-us/articles/6205754771351-How-do-I-get-Privileged-Intents-for-my-bot) requires review once the app is accessible to 10,000 unique users; follow the Developer Portal's instructions. [Serenity permission calculation](https://docs.rs/serenity/latest/serenity/model/guild/struct.PartialGuild.html) uses the bot's member roles and channel overwrites.

## Production configuration (private environment variables only)

Name | Value / meaning
---|---
`DISCORD_BOT_TOKEN` | Dedicated app token; enter directly in Railway secret field, never GitHub or chat.
`MSR_MODE` | `complaint-live` (only once prerequisites verified; default dormant smoke)
`MSR_CONTENT_INTENT` | `on` (portal intent allowed)
`MSR_COMPLAINT_LIVE_GATE` | `owner-notice-posted` (set only after posted notice and verified owner scope)
`MSR_COMPLAINT_GUILD_ID` | Approved MSR server ID
`MSR_COMPLAINT_CHANNEL_IDS` | 1–32 distinct approved standard text channel IDs, comma-separated
`MSR_COMPLAINT_REPORT_CHANNEL_ID` | Distinct private staff report text channel ID
`MSR_LIVE_REPORT_SECONDS` | Default 86400 (24 hours); 300–86400 configurable. A report after 15 minutes can validate the actual mode, then switch back to daily.
`MSR_LIVE_MAX_HOURS` | Default 24-hour free-trial cap; 1–168 hours, or explicitly 0 for continuous use once hosting limits confirmed.

The report timer starts when Gateway READY is observed. It sends category counts ordered by frequency, reports zero if none, and warns on capacity. Window cap: 16,384 tracked message keys; possible undercount if reached. No durable state: restart or failure loses unsent counts; already-sent report messages in Discord are retained according to owner policy. Edit/delete only adjusts known accepted messages in the current window; no backfill. Brief ACL audits pause processing, and downtime can cause incomplete counts. A reporting failure stops the runtime rather than posting repeatedly. An initial 24-hour cap protects trial consumption; continuous operation is possible only when free hosting remains sustainable. Railway trial status is not a guarantee of permanent free hosting. No paid upgrade or external model.

## Evidence and launch status

- Implementation commits `61d639f3749c1ae2d4a2e0f145dc5959ad12f390`, `a790add511ba63b384460020a2706f4feba21b1a`, `7f6476c7a8434e32361e6ede5c19a4983e4ea8df`. [Draft PR #4](https://github.com/s66ql/MSR-Discord-Bot/pull/4).
- [CI run 52769687929](https://github.com/s66ql/MSR-Discord-Bot/actions/runs/52769687929) **SUCCESS** at `7f6476c7a8434e32361e6ede5c19a4983e4ea8df`: 26 library + 11 binary + 2 corpus Rust tests (39 total), 11 Python tests (50 total), release build, previous smoke modes, new no-network live-mode smoke, and refusal to launch without the mandatory live gate. New tests cover scope, channel ACLs, normal chat/bot/unrelated/DM rejection, corrections, deduplication, bounded cap, aggregate rollovers, no-network smoke. Prior phase smoke on Railway passed and stopped. No production live data access yet.
- Owner-installed bot/ACL and posted notice, actual feedback channel type, report channel ID, secret token, and real Gateway success are not yet verified. Do not activate until resolved. No need for another fictional-message Discord demo; verify actual production operation once approved.

### Railway production artifact preparation

The independent service was renamed `msr-feedback-analyst`; existing Phase 1/2 service is untouched. Retained 0.25 vCPU / 250 MB, one Singapore instance, restart NEVER. Set 24-hour reporting and 24-hour initial free-trial cap, content intent off, no deploy during variable preparation. Pinned the green production commit and initiated internal no-network smoke build `52b19733-c075-4208-9805-76252368fceb`. Observed BUILDING, no real Discord data or secret access. The existing approved feedback channel ID is stored privately in Railway. Billing check: $0 bill, $5 trial credit. Discord bot display name is still the dedicated app created earlier, not yet renamed (PC in use; did not interrupt unrelated work). Owner installation, report ID and token remain required for actual activation.

### Free-plan clarification — 30 December 2026

Railway's [current Free Plan documentation](https://docs.railway.com/pricing/free-plan) and [4 December 2026 changelog](https://railway.com/changelog/2026-12-04-free-plan-5-dollars) now state $0 subscription, $5 monthly resource allowance, no credit card, with services stopping when that allowance is depleted; persistent WebSocket activity can keep a bot awake. The existing account remains trial with $5 balance and $0 bill. Given user requests actual ongoing service, configured `MSR_LIVE_MAX_HOURS=0` (continuous) privately, skipDeploys=true, while leaving Discord content intent off and no-network mode. This supersedes the initial 24-hour cap configuration above; the safe code default is still 24 hours if unset. Do not upgrade the plan. Monitor actual CPU, RAM, egress and allowance after launch; continuous uptime cannot be guaranteed if the free allowance is exhausted. No live activation yet.

### Production artifact deployment result

Railway deployment `52b19733-c075-4208-9805-76252368fceb`: **SUCCESS**. Runtime logs: 14:31:31.020 UTC VM boot; 14:31:34.587 UTC `complaint_live_smoke_pass total=2 channels=2 (synthetic; no network)`; 14:31:34.801 UTC VM stop. This was an automated artifact verification, not a live Discord demo. No connection to MSR or raw member data. Post-build billing readback: plan trial, bill $0, credit balance $5; no paid upgrade. Source pinned; production credentials and permission gate remain unset. Actual bot can be activated after Miy's authorized installation, scoped ACLs, private report channel, posted notice, and bot-token secure entry. No second synthetic Discord pilot required.

### Production branding — 30 December 2026

The requested public identity is **MSR Feedback Analyst**, not a demo. Existing Railway service and production mode already use that identity. In the dedicated Discord Developer Portal application's General Information, the name and purpose-specific description were entered. Save and bot username readback could not be verified: the PC returned to user control, and Chrome DevTools MCP reported connection refused at its local debugging endpoint. Existing application/invite preserved; no bot token reset, deployment or activation. Finish saving and verify the bot username before owner installation. Historical records remain intact.

### Owner installation follow-up — 31 December 2026 (MYT)

Sabir reported that Miy added the bot to MSR. Independent installation verification is pending: Discord Chrome DevTools backend still reports connection refused, and the Windows desktop is actively in use; no interruption was made. Railway readback shows `msr-feedback-analyst` with the previous successful no-network artifact deployment and no staged changes. The service still has no `DISCORD_BOT_TOKEN`, `MSR_COMPLAINT_GUILD_ID`, `MSR_COMPLAINT_REPORT_CHANNEL_ID`, or `MSR_COMPLAINT_LIVE_GATE`. Consequently the genuine live Gateway connection, approved-channel ACL audit, and report delivery are not yet verified. No activation or paid upgrade was performed. The next steps are secure token entry, private report-channel link (includes the guild ID), and verification of notice and scoped channel permissions.

### Four-channel production scope — 31 December 2026 (MYT)

Sabir confirmed four explicit source channel IDs for game feedback and supplied a distinct report channel ID. All five IDs passed local format and uniqueness checks; source allowlist and report destination were applied privately to the dedicated `msr-feedback-analyst` Railway service with `skipDeploys=true`. Environment readback confirmed the report variable and source allowlist variable are present, no staged changes, and the same successful artifact deployment remained unchanged. OAuth readback exposes variable names only; exact values were supplied in the successful write request and have not been separately read back. Kept no-network mode, content intent off, 24-hour aggregated reports and continuous runtime setting for eventual authorized launch. No real message access or report sending occurred. Actual channel types, effective ACLs, private destination, owner-confirmed posted member notice, server ID and sealed Discord bot token remain to be verified/configured. No channel IDs or secret values are included in the repository.

### Activation preflight — 31 December 2026 (MYT)

Read back the dedicated Railway service: four-source and separate report-channel configuration variables remain present, no staged changes, previous artifact deployment remains SUCCESS, and token, guild ID and owner-notice gate are absent. Read-only Sabir MCP Chrome DevTools check returned ECONNREFUSED at its local debugging endpoint; Windows desktop control belongs to the user. No desktop interruption or credential UI capture. Rechecked the pinned live runtime's startup permission audit and message-handler scope guards. Railway billing is trial, $0 current/projected bill, $5 credit balance. Asked Sabir to supply the full report-channel link (server ID included), enter the dedicated bot token directly in Railway's secret variable field, and verify owner notice. No live-mode deployment or raw message access performed.

### Credentials and guild scope — 31 December 2026 (MYT)

Sabir supplied a full Discord link for an existing approved source channel. Extracted the guild ID and saved it privately to the dedicated Railway service, without redeploying. During the initial readback, the user had staged the bot token; on recheck the patch had been applied and `DISCORD_BOT_TOKEN` was present. Only token variable name and redacted metadata were inspected; no secret value accessed. User-triggered deployment `c7e248e1-c2df-4c74-a165-a67a8f958484` reached SUCCESS; it retained the dormant configuration, not a live Discord session. The guild ID, token name, source and report variable names are all present; no pending patch. Billing remains trial, $0 current/projected bill, $5 credit balance. Awaiting explicit owner confirmation of posted monitoring notice and scoped permissions before enabling the live gate and content intent. No new deployment initiated by the agent, no channel IDs or secrets logged.
