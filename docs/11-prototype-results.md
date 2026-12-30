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
