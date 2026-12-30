# Phase 3 proposal — natural-language game complaint detection

30 December 2026. User requests listening for complaint messages across channels without requiring `bug:` or `feedback:`. Phase 2 remains tested and dormant. This branch adds an offline classifier and bounded synthetic multi-channel pilot only; **no new Discord permissions, Gateway handler, deployment, or live broad reading has been enabled**.

## Proposed experience

- Observe only new text events in the owner-approved gameplay channels; no history backfill, DMs, voice/audio, private staff rooms, user profiles, member scraping, or broad ingestion of unrelated conversations.
- Recognize natural English, Malay and Indonesian game complaints, including colloquial phrases. Separate performance, handling, crashes, progression, economy, controls, race balance, suspected cheating, content, and matchmaking. Ambiguous mixed reports are review candidates, never verified defects or allegations.
- Do not count greetings, social conversation, positive comments, ordinary requests/suggestions, resolved issues or irrelevant complaints. The current heuristic intentionally abstains on ambiguous/off-topic content; sarcasm and unseen slang may be missed.
- Send fixed-category counts only to the private staff report channel. Never publish names, raw message text, per-user sentiment scores, or retrospective dossiers. No external AI calls, scraping, model training or paid dependency.

## Rollout gate — not implicitly authorized

Discord access is constrained by channel permissions and the privileged Message Content intent. Review [Gateway restrictions](https://docs.discord.com/developers/events/gateway), [Privileged Intents](https://support-dev.discord.com/hc/en-us/articles/6207308062871-What-are-Privileged-Intents) and the [Developer Policy](https://support-dev.discord.com/hc/en-us/articles/8563934450327-Discord-Developer-Policy). The latter limits API Data to the stated legitimate app functionality and prohibits mining/scraping, user profiling, and unauthorized AI training. A wider passive monitoring use case must be reviewed for policy compliance (and Discord approval where required); a server owner permission alone is not sufficient to bypass platform rules. Provide transparent advance notice, a support/contact mechanism and a way for members to avoid participating. Default to specific gameplay channels, not a blanket read-all permission; explicit allowlist covers the approved channels and rejects newly created or unreviewed channels. No real user processing until the scope, notice, retention and approval are confirmed.

## Offline pilot

The `src/complaints.rs` module accepts natural-language text, returns only a fixed topic candidate, and provides a two-or-more-channel synthetic state with explicit guild, channel and consenting tester IDs and a distinct report channel. No network operations. Rejected noncomplaints are not retained. Accepted messages have bounded volatile message keys/topic labels for correction/deduplication/deletion; no text or author history. This is a single test session, not a persistent production support system. It deliberately does not score or identify individual users. Phase 2's proven runtime remains untouched.

The test fixtures are invented. Compile and regression results must be verified before claiming success; authored fixture accuracy is not a held-out language or production accuracy benchmark. Next: owner's approved two-channel synthetic test with distinct report channel; then only consider a production allowlist and approved data use after policy/consent review and free-hosting verification. Do not enable long-running Railway deployment during this phase.

## User scope decision — 30 December 2026

User selected **only owner-approved feedback, bug and support text channels**, not every channel, and selected **MSR production server as the first live test**, conditional on Miy approving the exact scope and advance member notice. Do not test against the friendgroup's ordinary chat, and do not enable any live production data access until all rollout gates are satisfied. Synthetic offline tests continue independently. Before activation, Miy must identify channels and confirm authorization; publish a concise notice explaining real-time complaint detection and private aggregated reports, excluded channels, no raw-message history/training or user profiling, a support contact, and an alternative/opt-out route. Verify the application's allowed use with Discord, including privileged-intent review where required. The first live MSR trial should be bounded, reviewed and use a consenting tester's fictional examples before any real member content is eligible. No server-wide monitor or paid service has been enabled.
