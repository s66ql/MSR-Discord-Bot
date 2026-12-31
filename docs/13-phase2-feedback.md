# Phase 2 — free opt-in feedback analyzer and private digest

## What is implemented

Phase 1 proved the actual Discord Gateway with exact fixtures. Phase 2 replaces those fixtures in a separate mode with deterministic, local, explainable multilingual rules. It is not an LLM or trained model. No commercial AI API, external data provider, paid dependency, dashboard, or Roblox integration. The first deployment will use only the narrow private test scope from Phase 1.

Only the configured consenting tester in the configured guild and intake channel can submit. A message must start with one of the supported explicit markers (case-insensitive):

- `bug:`, `lapor bug:`, `laporan bug:`
- `suggestion:`, `cadangan:`, `saran:`, `usulan:`
- `feedback:`, `maklum balas:`, `masukan:` (rules infer category or abstain)

The analyzer accepts new wording rather than five exact strings. It normalizes Unicode case/punctuation and compares token sequences across English, Malay and Indonesian. It groups bug candidates and suggestions by a fixed topic taxonomy, rejects chat without a marker, and routes unknown, conflicting, uncertain or mixed-topic submissions to staff review. Counts are submissions, not unique players or proven defects. It does not perform individual sentiment profiling, spam enforcement or moderation. No AI is trained on Discord content.

| Topics | Behavior |
| --- | --- |
| Left and right steering failures after respawn | Separate groups; context words such as motor or button do not override steering |
| Other steering, performance, crashes, spawn, progress loss | Candidate bug groups |
| Rewards/economy, controls/interface, bikes/customization, maps/tracks, multiplayer | Bug or suggestion groups when clear |
| Unclear or mixed | Review rather than overconfident classification |

## Data boundaries

- The code uses the same bot gateway with no broad cache/history reads, only exact scoped author/guild/channel. The intake and report channels must be separate guild text channels which explicitly deny View Channel to @everyone.
- The bot never posts in intake. Only a normally completed session posts one aggregate message in the configured private report channel. The report channel is revalidated immediately before sending; mentions explicitly disabled. The server owner must still confirm private role/member overrides: a deny for @everyone is not a complete ACL audit.
- Volatile state stores only up to 512 message IDs and enum labels/tombstones; no raw message text, user history, names, attachments, persistence or external AI requests. Nonmarked, blank and overlength inputs are discarded; edits/deletions correct the counters. Unknown edits are ignored; edits removing the submission marker withdraw it.
- Digest is fixed vocabulary and counts, sorted by number of submissions; marks capacity limit if hit. Late events after freeze cannot change the snapshot. An interrupted/failed session skips publication. An authorized tester should remove the fictional digest later if needed.
- Update/delete events can arrive out of order; no historical recovery or durable state. This is not a production ticket service. Daily scheduling needs durable authorized intake, retention, correction, and uptime that have not been validated.

## Setup for private test

1. Use the existing owner-authorized friendgroup test server and private intake text channel, bot visible there only. Create a **separate private report text channel**, explicitly deny @everyone View Channel, and grant the bot View Channel and Send Messages only in the report channel. Only approved tester/staff can view. No Administrator or Read Message History. Do not broaden server permissions.
2. Keep the Discord token and existing scope IDs in the Railway service. Add `MSR_REPORT_CHANNEL_ID` in Railway directly; do not post IDs or token publicly. Only once code and CI pass, set `MSR_MODE=feedback-test`, `MSR_CONTENT_INTENT=on`, and `MSR_SESSION_SECONDS=240`, then deploy the reviewed commit. Do not upgrade or add a payment method. Confirm no-charge allowance first.
3. Wait for `feedback_private_channels_verified` and `feedback_gateway_ready`. The tester sends these **separately**, without mentioning the bot. The following are fictional examples, not actual player feedback.

```
feedback: My moped can't turn left after respawn.
lapor bug: lepas spawn motor tak boleh belok kiri
masukan: habis respawn tombol belok kanan nggak jalan
feedback: FPS drop whenever I join the race
cadangan: tambah kawalan yang boleh ubah
saran: pengen skin motor baru
feedback: maybe something weird happened
```

Expected: 4 bug candidates (left 2, right 1, performance 1), 2 suggestions (controls 1, bikes 1), 1 review. An ordinary unmarked `hello` does not enter the report.

Edit the first message to `bug: right steering is broken after respawn`. Expected left 1, right 2, performance 1. Delete that same message; expected left 1, right 1, performance 1, 2 suggestions and 1 review (6 total). Optionally send one new marked report and edit it to remove the marker; no net change. If approved, send a fixture in a separate private channel where the bot is denied access; no event should be classified. These negative live controls are tracked separately.

4. At session expiry the digest must arrive in the private report channel, with the final aggregates and no raw text or mentions. Verify `feedback_report_sent`, `feedback_test_end`, and host VM stopped. A tester verifies the visible post without exposing private contents. Verify no extra paid resources/bill.
5. Restore `MSR_MODE=feedback-smoke` and `MSR_CONTENT_INTENT=off` without redeploying. The host is stopped. The owner can keep or remove the synthetic report.

## Testing

- Existing Phase 1 tests and smoke must still pass.
- New synthetic multilingual corpus covers common categories, abstention, bad prefixes, multiple topics and negation. It's an authored QA set, not held-out real-world accuracy.
- State tests cover permissions scope, unmarked/empty/overlong, duplicate dispatch, distinct report counting, edits/deletes, withdrawal, foreign events, partial updates, bounded capacity, freeze, digest size and redaction.
- SDK tests cover exact guild/channel and privacy guard. CI tests release executable without token and feedback smoke mode without network. Real Gateway, REST posting and test end must be confirmed in Railway separately.

Official references: [Serenity ChannelId](https://docs.rs/serenity/0.12.5/serenity/model/id/struct.ChannelId.html), [GuildChannel](https://docs.rs/serenity/0.12.5/serenity/model/channel/struct.GuildChannel.html), [allowed mentions](https://docs.rs/serenity/0.12.5/serenity/builder/struct.CreateAllowedMentions.html). No new dependency or lockfile changes.

## Verified demo handover (30 December 2026)

The final live test used dedicated private `#msr-test-intake` and separate `#msr-reports`, not the active existing bugs channel. The bot explicitly has View Channel allow and Send Messages, Send Messages in Threads, Read Message History, and Manage Messages denies on intake; report has View Channel and Send Messages allow. Both channels explicitly deny @everyone View Channel, but administrator/owner access remains. The live session used 600 seconds (remote UI latency) and left the report visible with six fictional grouped submissions. See [verified results](14-phase2-results.md). The service is stopped with feedback-smoke and intent off, and no recurring deployment was enabled. Use private IDs and credentials directly in Railway only. Future live reruns need the owner-approved scope, cost check and explicit activation.
