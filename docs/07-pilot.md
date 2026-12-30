[Project home](../README.md)

# Validation and pilot

No live server, Rust bot or model has been tested. The offline lab exercises selected state transitions only. We need real test-guild checks before processing real reports. Proposed criteria should be agreed with the owner.

## Test guild protocol and security

| Test | Required outcome |
| --- | --- |
| Connect / resume | Official bot identifies, receives Ready and heartbeat acknowledgements; recover on network break or record unknown gap if invalid session |
| Permissions and intents | Test configured and denied channels. Observe expected empty content without privileged intent. Never store forbidden payloads. |
| Create, update, delete and bulk delete fixtures | Duplicate ID/replay does not duplicate cases. Partial update does not erase known fields. Edits reopen review and group data is recomputed. Deleted source is not resurrected by stale events. |
| Commands and forms | Private initial response in under 3 seconds. Failed write never claims accepted; repeated interaction ID does not double-count. |
| Role change and access | Deny cross-guild, unlisted channel/thread/DM, other user's ticket and staff role revoked mid-interaction. |
| Staff output | Recheck destination, mention suppression, no public fallback and no raw player information in digest. |
| Erasure | Withdrawal, edits, expiry, bulk deletion, restart and failed correction verified. |
| Failure tests | 401, 403, 404, 429 with retry duration, offline, disk full, duplicate event, lost response and full queue. |

Use test-only fictitious cases. Mock bursts of 1,000 accepted submissions in ten minutes and 20 events/second for 30 seconds. Measure p95 response latency, queue age, memory, DB size and CPU. Do not load-test Discord's servers. Proposed target: initial acknowledgement p95 below two seconds, zero missed three-second deadlines, zero unauthorized outputs, zero lost accepted records.

## Language and usefulness

Create at least 20 fresh fictional cases per group (English, Malay, Indonesian and mixed). Have fluent moderators independently label expected pairs and ambiguous situations. Assess precision = correct suggested pairs / all suggested pairs and recall = correct suggested pairs / all true duplicate pairs. Record counts and undefined ratios. Candidate gates: at least 90% precision on at least 30 evaluated suggestions, 70% recall, no systematic merges across device/direction. Lower confidence abstains and routes to review. Test malicious text, mentions, links and apparent negation. Nothing in text should execute.

Compare manual versus bot using matched invented batches and time median minutes per 10 reports. Proposed goal is at least 25% less review time, with equal or better grouping quality.

## Seven-day trial (after approval)

Select one permitted server workflow and one moderator with a backup. Verify the schedule, form, notices, expiry, paused state and fallback. For days 1–2 preview every digest. For days 3–6 track coverage, reviewed counts, accuracy and which developer decisions the digest helped. Day 7 review the results and spending. Avoid publishing personal data or raw case text in the report.

Keep the bot only if there were zero unauthorized exposures, all deletions worked, no charges arose, sample was adequate, accuracy/time targets met and staff can name at least two actionable decisions. If evidence is inadequate, remain in the narrower workflow. Do not automatically expand access. On stop, remove trial data and posts, remove app access and return to the existing community process.
