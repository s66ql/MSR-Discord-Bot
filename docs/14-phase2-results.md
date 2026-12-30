# Phase 2 test and deployment results

30 December 2026. Implementation initiated after verified Phase 1 results. Scope: authorized private test only, local rules, no third-party AI or paid services. The owner-approved report channel needs separate View Channel and Send Messages permission from the tester; no broad access. Until CI and live runtime evidence arrive, no new tests or deployment are claimed as passed.

Build changes: separate feedback mode preserving the Phase 1 executable and smoke; bounded fixed-label aggregate state; opt-in multilingual topic and intent classification; privacy checks on both text channels; one automatic private digest at normal expiration; no raw content, no user profiles, no persistent data, no global posting. Test suite includes a synthetic multilingual corpus and operational checks. See [Phase 2 setup](13-phase2-feedback.md).

## Evidence

### Free CI run — SUCCESS

[GitHub Actions run 52740011758](https://github.com/s66ql/MSR-Discord-Bot/actions/runs/52740011758), code commit `5d0e6c81e47886e5bb7b490017f7dbb93e1d506c`.

| Check | Observed result |
| --- | --- |
| Rust library tests (old + new) | 21 passed |
| Runtime/SDK unit tests | 3 passed |
| Integration corpus tests | 2 passed, 63/63 authored synthetic classification cases |
| Research lab regression | 11 passed |
| Optimized release compile | Passed in 2m20s |
| Missing config | Expected fail-closed exit code 2 |
| Phase 1 offline smoke | Passed |
| Phase 2 offline smoke | Passed; final aggregate bugs=3 suggestions=1 review=1 total=5 |

No Rust tests failed. A local Python diagnostic mirroring the lexicon also found no corpus mismatches; it is not independent validation of Rust behavior. The CI Rust results are authoritative. The 63 designed examples are overlap with the rule design and not a benchmark of unknown real-world messages. No new dependencies or commercial API credentials.

### Railway one-shot runtime validation — SUCCESS

30 December 2026, 19:29–19:32 MYT. Checked workspace Trial plan with $5.00 displayed allowance and $0.00 bill before deploying. Connected the existing single, bounded, restart-Never service to the pinned branch/commit. Set `MSR_MODE=feedback-smoke`, `MSR_CONTENT_INTENT=off` without exposing or changing the token. Build completed and Railway reported SUCCESS. Sanitized runtime log (UTC):

```text
11:31:52.869 Booting VM for replica 1
11:31:55.292 feedback_smoke_pass bugs=3 suggestions=1 review=1 total=5 (no network)
11:31:55.387 Stopping VM for replica 1
```

Read-back: 0.25 vCPU, 250 MB cap, one Singapore replica, Never restart; no extra resources created. Current bill $0.00, $5.00 displayed trial allowance; permanent recurring free hosting still unverified and usage may lag. The service remains in no-network smoke mode. No Phase 2 live messages or reports were sent. User requested all preparation first and one consolidated live test at the end. Next: owner-approved private report channel setup and final test per [Phase 2 setup](13-phase2-feedback.md).

### Private report channel — CONFIGURED (live test pending)

30 December 2026, approximately 20:00–20:05 MYT. At the user's request, used the existing Sabir Windows MCP connection to interact with Discord through its normal desktop UI. Acquired and released the PC coordination lock; no client credentials accessed, no other active workloads altered. Reused the existing `#msr-reports` in the friend-group test guild rather than creating a duplicate. The channel was initially non-private. Set and saved the explicit `@everyone` View Channel deny. Read back Private Channel enabled, the red deny for `@everyone`, and existing explicit green View Channel and Send Messages allows for MSR Prototype. No additional bot or server-wide permissions granted. Discord's server owner and administrator roles inherently retain access, so it is not a channel limited solely to the bot and tester; use synthetic data only.

Copied the channel ID through the Discord UI and configured `MSR_REPORT_CHANNEL_ID` on the existing Railway prototype service using skipDeploys=true. Verified the variable name was present, no staged changes, and latest deployment remained the same successful network-free smoke deployment. Workspace bill and projected bill both $0.00; $5.00 displayed trial balance. No Discord content processed or reports posted by the bot in this setup step. IDs, chat contents, screenshots and token are deliberately omitted. Final live test still pending; the runtime must verify both private channels and the configured scope before reading test messages or posting a digest.

### Consolidated Phase 2 live Discord integration — PASS

30 December 2026, 20:27–20:53 MYT. The user authorized all final test actions through Sabir MCP. Because the existing bugs channel was in active normal use, created a separate new `#msr-test-intake` for fictional fixtures; no existing normal channel permissions changed. Saved and checked explicit @everyone View Channel deny, bot-member View Channel allow, and set explicit denies for Send Messages, Send Messages in Threads, Read Message History and Manage Messages. Server administrators and owner retain inherent access. The existing report channel stayed separate and private. Updated only the intake scope channel ID (guild, consenting-author and bot credentials unchanged) and test runtime variables. Confirmed $0 bill and $5 Trial allowance before launch; no paid services added. PC coordination lock acquired and released; no user token/API or direct Discord client network automation used. The desktop tunnel briefly timed out, and the UI Type tool did not support the message composer; recovered by checking saved state and using foreground-guarded normal Windows keyboard input in the visible Discord client. Only fictional test submissions were sent.

Railway deployment `62f356ac-30d7-406e-9ea5-7aced6e3ccd1` reached SUCCESS from commit `98f12088bc751bf300cb818adcc450eb2d5f8c52` (documentation-only change after the reviewed green code commit). The runtime verified both private channels and connected to the real Discord Gateway. Used a 600-second bounded session to accommodate remote UI latency. No restarts.

| Live check | Result |
| --- | --- |
| Seven originally scripted marked English/Malay/Indonesian messages | All seven classified with expected topics; 4 bugs, 2 suggestions, 1 review |
| Repeated steering issue | Grouped left-after-respawn twice, right-after-respawn once |
| Unmarked ordinary test message | Discarded; counts unchanged |
| Edit first left-steering report to right-steering | Classified as updated RightAfterRespawn; total unchanged |
| Delete that edited synthetic message | 1 removed; 3 bugs, 2 suggestions, 1 review |
| Extra performance report, then edit to remove marker | Incremented then withdrawn; returned to 6 |
| Same-author marked message in private report channel (out-of-intake control) | Visible in Discord, no corresponding classification log; final counts unchanged. This verifies no observed classification, not proof of transport receipt by the bot. |
| Automatic digest via real Discord REST API | Exactly 1 digest posted in the separate private report channel; observed in Discord UI and Railway logs |
| Digest topic counts | Left steering after respawn=1; right steering after respawn=1; performance/FPS/lag=1; controls/interface=1; bikes/customization=1; review=1 |
| Report content | Fixed labels, counts, session limit, and caveat only; no user IDs, raw message contents or mentions |
| Automatic shutdown | Session expired; REST post success; feedback_test_end; VM stopping observed |
| Post-test configuration | Restored feedback-smoke and content intent off with skipDeploys=true; latest deployment unchanged, no staged changes |
| Billing | $0.00 current/projected bill, $5.00 displayed Trial balance; no payment method or plan upgrade added; usage lag possible |

Sanitized live runtime evidence (UTC):

```text
12:41:34.698 Booting VM for replica 1
12:41:45.468 feedback_private_channels_verified
12:41:45.469 feedback_test_start session_seconds=600
12:41:46.362 feedback_gateway_ready
12:43:23.296 feedback_create kind=Bug topic=LeftAfterRespawn | bugs=1 suggestions=0 review=0 total=1
12:43:52.803 feedback_create kind=Bug topic=LeftAfterRespawn | bugs=2 suggestions=0 review=0 total=2
12:43:54.806 feedback_create kind=Bug topic=RightAfterRespawn | bugs=3 suggestions=0 review=0 total=3
12:43:56.188 feedback_create kind=Bug topic=Performance | bugs=4 suggestions=0 review=0 total=4
12:43:57.282 feedback_create kind=Suggestion topic=Controls | bugs=4 suggestions=1 review=0 total=5
12:43:58.878 feedback_create kind=Suggestion topic=Bikes | bugs=4 suggestions=2 review=0 total=6
12:44:00.534 feedback_create kind=Review topic=Unclear | bugs=4 suggestions=2 review=1 total=7
12:44:01.786 feedback_unmarked_discarded | bugs=4 suggestions=2 review=1 total=7
12:45:08.131 feedback_update kind=Bug topic=RightAfterRespawn | bugs=4 suggestions=2 review=1 total=7
12:46:12.480 feedback_delete tracked_removed=1 | bugs=3 suggestions=2 review=1 total=6
12:46:43.731 feedback_create kind=Bug topic=Performance | bugs=4 suggestions=2 review=1 total=7
12:47:41.435 feedback_withdrawn | bugs=3 suggestions=2 review=1 total=6
12:51:45.432 feedback_session_expired
12:51:46.873 feedback_report_sent | bugs=3 suggestions=2 review=1 total=6
12:51:46.873 feedback_test_end
12:51:47.105 Stopping VM for replica 1
```

Observed Railway one-minute metrics during the session: memory approximately 16.7–16.8 MB (decimal, non-null sample values 16,709,632.5–16,806,228.5 bytes); CPU rate 0.000638–0.003797 cores (non-null samples, including startup; not a production performance benchmark). One Singapore replica, 0.25 vCPU, 250 MB memory cap, Never restart. The bot digest is left visible for handover; only the fictional scope-control message was deleted from the report channel afterwards, and remaining fictional intake fixtures were retained for demonstration. No screenshots, private IDs, message bodies from normal chats, or credentials in GitHub. The PC lock was released and the desktop control state returned to ready.

**Verdict:** Phase 2's bounded private opt-in classification and aggregate digest milestone passed end to end. The test does not prove general sentiment/AI accuracy, moderation alerts, bulk deletion or separate-author live controls, 24/7 availability, persistent daily reporting, server-wide scope, or any Roblox integration. The private rule-based classifier is not an LLM. No claim of a perpetually free Railway worker; the service is deliberately dormant. A production rollout needs owner-approved scope, consent/notice and retention plan, real workload validation, and a sustainable free hosting decision. PR #2 remains for owner review; no merge or production rollout performed.
