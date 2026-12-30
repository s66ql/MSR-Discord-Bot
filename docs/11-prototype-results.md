# Prototype build and test record

This log is restricted to verifiable results and invented fixtures. No bot token, Discord IDs, raw chat or private configuration.

## 30 December 2026

- Official Discord Gateway handler implementation for one private test guild, channel and consenting user.
- Exact fictional fixtures; volatile bounded state; scoped create/update/delete/bulk-delete; content-intent on/off control. No network calls other than the official SDK in live mode.
- Build manifest uses Serenity 0.12.5 with no broad message cache and Tokio. Docker is a multi-stage build with an unprivileged runtime. Railway config disables automatic restarts. No database, domain, commercial AI or paid dependencies.
- Dependency lock generated using the already installed Windows Rust 1.101.0 toolchain. First attempt interrupted by PowerShell treating Cargo's progress on stderr as an error. Retried with normal stderr handling; Cargo exited 0 and locked 190 packages.
- Offline/CI build and actual Gateway test are pending until verified. No live deployment or on/off result has been claimed.

- [CI attempt 1](https://github.com/s66ql/MSR-Discord-Bot/actions/runs/52722180891): Rust compilation failed with E0050. The installed Serenity SDK requires the old/new optional message parameters for `message_update`, including in this build without the cache feature. Corrected the callback signature while retaining only the event payload. Release and offline tests were skipped by this failed run; rerun pending.
- CI also reported a Node 20 deprecation warning on the pinned checkout action; this did not cause the compilation failure.

- [CI attempt 2](https://github.com/s66ql/MSR-Discord-Bot/actions/runs/52722590362), commit `87d11bae22e774377a5f562b773da25ce75ad1dc`: SUCCESS. 11 Rust state tests and 2 Serenity payload tests passed; no failures. Optimized release compilation succeeded in 1m27s; missing-mode startup failed closed with the expected exit code 2; 11 Python event-lab tests passed. Local Python rerun also passed all 11.
- Railway workspace initially showed Trial, available $5 credit and $0 usage/current/projected bill; no paid plan or invoices. A private project `MSR-Discord-Bot`, environment `prototype`, and one empty service `discord-prototype` were created. No persistent storage, public domain, additional service or payment method was added. This is trial-backed validation only, not a promise of permanent Free availability.
- Added the explicit one-shot `MSR_MODE=offline-smoke` mode to verify the container executable and fixture processing without a token or Discord connection. It exits after printing redacted synthetic results. CI and Railway runtime evidence pending.

### Verified Railway smoke-test result

30 December 2026, 17:40–17:43 MYT (UTC+8).

| Check | Observed result |
| --- | --- |
| [CI attempt 3](https://github.com/s66ql/MSR-Discord-Bot/actions/runs/52723169056) | SUCCESS; 13 Rust tests, release build, fail-closed configuration check, one-shot smoke, 11 Python tests |
| Pinned source | ca7794ea6f2dd3f8143c36864dc60b3558f870bf |
| Railway deployment lifecycle | BUILDING → DEPLOYING → SUCCESS |
| Docker runtime | One Singapore replica booted, emitted all five fixture labels, passed assertions, and stopped |
| Initial counts | left=3 right=1 controls=1 |
| Final counts after edit/delete | left=2 right=1 controls=1 |
| Network/secret usage | Offline mode; no Discord token or Gateway connection |
| Runtime resource configuration | 0.25 vCPU, 250 MB memory cap, one replica, Never restart |
| Extra infrastructure | No domain, TCP proxy, volume, database, public endpoints or additional services |
| Billing snapshot after test | Trial, $0.00 current bill, $0.00 projected bill, $5.00 displayed credit; no paid plan or invoicing. Usage can be delayed. |

Sanitized runtime evidence (Railway logs, UTC):

```
09:42:52.880 Booting VM for replica 1
09:42:57.189 offline_smoke_start (synthetic; no Discord connection)
09:42:57.191 fixture_create label=LEFT_EN | left=1 right=0 controls=0
09:42:57.191 fixture_create label=LEFT_MS | left=2 right=0 controls=0
09:42:57.191 fixture_create label=LEFT_ID | left=3 right=0 controls=0
09:42:57.191 fixture_create label=RIGHT_EN | left=3 right=1 controls=0
09:42:57.191 fixture_create label=MOVE_CONTROLS | left=3 right=1 controls=1
09:42:57.192 offline_smoke_pass left=2 right=1 controls=1; exits without network
09:42:57.301 Stopping VM for replica 1
```

Operations note: setting the Railway config-file path was rejected as deprecated (nothing changed). Instead the service Dockerfile path, restart policy and resource limits were configured directly, and confirmed by read-back. Dockerfile was selected. The source is pinned; Markdown-only GitHub pushes will not restart the service. Build-log query returned no rows, so no build-log details are claimed.

**Outstanding live test:** the owner must create and authorize a private Discord test application/server and privately enter its token and scope IDs into Railway. No credentials are in GitHub. No live Discord message, intent-off control, connection or sustained usage has been measured; actual message delivery is unverified. The one-shot host validation is complete and the VM stopped. Repeat the bounded live test only on a verified no-charge allowance, and confirm recurring Free availability before any permanent deployment.

### Setup and handover follow-up

The developer reports creating the Discord application and enabling Message Content Intent. That report is not independent validation of application settings. Railway read-back still lists only the offline mode, content-intent and session variables; bot credentials and the test scope are not configured. The host bill remains $0.00 on Trial at this read-back. No live deployment was triggered.

The agreed direction is Discord-only, read-only feedback analysis first, with an explicitly separate private test server. No Studio, game-server integration, auto-replies, or external dashboard for this milestone. A future FAQ module, if approved, would be constrained to owner-maintained notes and have no tools or privileged access. See [owner handover](12-owner-handover.md). No private conversation or personal data reproduced.

### Private live test — connection established

30 December 2026, 18:11 MYT. Developer reported installing the bot in an authorized private test channel and entering credentials directly in Railway. Verified the seven configuration variable names without retrieving their values; reviewed the non-destructive staged update and applied it. The deployment reached SUCCESS. Sanitized runtime evidence (UTC):

```text
10:11:04.202 private_test_start content_intent=true session_seconds=600
10:11:06.238 gateway_ready
```

This independently confirms Discord Gateway readiness with content intent requested. It does not yet prove delivery or classification of a human's messages. Awaiting the consenting tester's five synthetic fixtures; no fixture events had been observed at the last check. Actual Guild/channel/author IDs and token remain private. The bounded test has a 600-second limit and Never restart policy. Pre-deploy bill was $0.00 (Trial).

Subsequent runtime log check at 18:12 MYT found four `non_fixture_discarded` events and one `content_missing_or_empty`, all with left=0 right=0 controls=0. This demonstrates that the configured scope received actual Gateway message events, including nonempty but nonmatching content, without retaining or printing raw content. No fixture classification had yet been observed, and the reason for the empty field is unknown. Exact synthetic fixtures and controlled intent-off comparison remain pending.

### Live intent-on test: 7/7 operations passed

30 December 2026, 18:13–18:15 MYT. The consenting tester sent the five exact fictional fixtures individually, edited the first to the right-turn fixture and deleted that message. Railway runtime evidence (UTC):

```text
10:13:27.811 fixture_create label=LEFT_EN | left=1 right=0 controls=0
10:13:56.126 fixture_create label=LEFT_MS | left=2 right=0 controls=0
10:13:58.528 fixture_create label=LEFT_ID | left=3 right=0 controls=0
10:14:00.996 fixture_create label=RIGHT_EN | left=3 right=1 controls=0
10:14:03.420 fixture_create label=MOVE_CONTROLS | left=3 right=1 controls=1
10:15:25.251 fixture_update label=RIGHT_EN | left=2 right=2 controls=1
10:15:46.001 fixture_delete tracked_removed=1 | left=2 right=1 controls=1
```

The actual message-create deliveries, exact multilingual fixture matching, grouping, edit and deletion passed. This is not a general-language or AI benchmark; bulk deletion and out-of-scope live controls were not exercised. Nonfixture and missing-content events did not alter the counts. [Issue #1](https://github.com/s66ql/MSR-Discord-Bot/issues/1) tracks the remaining intent-off and exit tests. Railway bill at 18:16 MYT was $0.00, with $5.00 displayed trial allowance. No raw chat, IDs or credentials published.

### Intent control, automatic exit and free-plan check

30 December 2026, 18:21–18:25 MYT.

**Intent-on automatic shutdown:**

```text
10:21:04.407 test_session_expired
10:21:04.883 private_test_end
10:21:05.059 Stopping VM for replica 1
```

The user authorized continuation of the private test. The service was redeployed with `MSR_CONTENT_INTENT=off` and a shorter 180-second session; all credentials and scope variables remained untouched. Deployment reached SUCCESS and the Gateway connected. The tester was asked to send the same exact non-mention fixture. Three scoped message events lacked content and no fixtures were classified. The exact text in this control cannot be independently recovered from the logs; tester confirmation of the requested exact fixture was outstanding at report time.

```text
10:22:10.727 private_test_start content_intent=false session_seconds=180
10:22:12.516 gateway_ready
10:23:25.650 content_missing_or_empty | left=0 right=0 controls=0
10:24:44.629 content_missing_or_empty | left=0 right=0 controls=0
10:24:51.836 content_missing_or_empty | left=0 right=0 controls=0
10:25:10.873 test_session_expired
10:25:11.568 private_test_end
10:25:11.657 Stopping VM for replica 1
```

Both bounded sessions ended without automatic restart. Intent-off observable behavior passed; exact text confirmation is separate. For the intent-on run, sampled one-minute averages ranged from 15.46 to 15.54 MB memory and 0.000293 to 0.001057 CPU cores (one missing sample); these are a small private test, not a production load benchmark. Final Railway billing snapshot was $0.00 current and projected bill, $5.00 displayed trial credit, no paid plan. Usage may be delayed; recurring Free eligibility and 24/7 costs remain unverified. No paid service or card was added.

Service left dormant: after the second VM stopped, set `MSR_MODE=offline-smoke`, `MSR_CONTENT_INTENT=off` without triggering deployments. Verified latest deployment unchanged and no staged changes. The bot token remains stored privately in Railway; no private credentials were read or logged. Service was not deployed to MSR. For the next authorized test, restore `private-test`, set intent and duration intentionally, check billing, then deploy. No production analytics or reports have been implemented.

Documentation write note: first final-results update rejected because an unsupported argument was supplied; no change was made. Retried using the supported update-file fields.

### Final tester confirmation — private Gateway milestone complete

The consenting tester confirmed that they sent the exact requested left-turn test message during the intent-off run. Together with the independently observed empty-content events and zero fixture counts, this completes the controlled intent-on versus intent-off comparison. The message body cannot be verified from the off-run logs by design; the exact input is tester-confirmed, not independently reconstructed. All seven live operations, the intent-off control, automatic shutdowns and zero-bill snapshot are complete. Production feedback classification, reports, bulk-deletion and out-of-scope live tests, sustained usage and permanent free hosting remain separate work. No additional action is needed for the bounded prototype milestone.
