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
