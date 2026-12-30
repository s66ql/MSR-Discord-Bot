[Project home](../README.md)

# $0 implementation and GitHub plan

A strict additional-spending limit applies. Use free software, existing hardware, existing connectivity and volunteer time. Do not buy services, accept expiring cloud trials, enter payment details, subscribe to paid APIs or increase host uptime beyond normal use. No service is currently deployed.

| Phase | Deliverable | Acceptance evidence |
| --- | --- | --- |
| 0. Discovery | Owner-approved goals, existing channel roles, feature and policy matrix | Walk through an invented case with staff. No live data needed. |
| 1. Discord mechanics | Private test guild, Rust bot handshake, command registration, permission checks, controlled create/update/delete events and reconnect during test | Mock fixtures plus test gateway logs with no message content. Verify intents, private replies and forbidden channels. |
| 2. Feedback intake | Forms, own-message confirmation, ticket IDs, local SQLite, data rights | Duplicate interaction returns same receipt. Staff and author access isolated. Edits/deletes tested. |
| 3. Intelligence | Local rules, reviewer merge/split, FAQ and daily digest | Fictional multilingual evaluation. Counts and status match data. |
| 4. Optional reviewed features | Trends, scoped support listeners, opt-in votes, native AutoMod workflow | Only release functions with documented necessity, access and policy review. |
| 5. Optional free AI | Local model runtime and evaluation harness | Quality, latency and resource test versus rules; no paid or external service. |
| 6. Release decision | Host test, privacy notice, rollback plan, seven-day approved live trial | All gates pass. Staff agree to pilot. |

Rough base prototype estimate: 44–68 volunteer developer hours (discovery 4–6, mechanics 8–12, intake/storage 8–12, triage 8–14, reports 6–10, tests/hardening 10–14). At 20 hours/week, roughly 2–4 working weeks before a live pilot. Timing is unmeasured and excludes optional features, permission-review delays and ongoing moderation. No monetary development quote.

## Free stack

| Need | Choice | Additional charge |
| --- | --- | --- |
| Discord application | Developer Portal, standard bot install and commands | $0 required |
| Bot runtime | Rust, Serenity, Tokio | $0 |
| Storage | SQLx and SQLite on existing encrypted storage | $0 |
| Analysis | Rules and reviewer input, optional local inference using existing hardware | $0 |
| Git and test | Public GitHub, local tests, optional standard GitHub Actions runners in public repo | $0 for the selected usage |
| Hosting | Existing authorized machine during normal uptime | $0 new rental |
| Staff UI | Discord channels, commands and embeds | $0 required |

Verify current platform terms. Standard hosted Actions runners on public repos are free under documented terms, but larger runners, certain storage and other services can cost money. Avoid paid settings and artifact storage; run tests locally if terms change. Actions jobs are time-limited and do not host the live bot. Power and labor still have real cost, and an existing computer is not a guaranteed 24/7 host.

## Repository and workflow

```text
docs/                  research, architecture, policy and acceptance
lab/                   fictional event-processing proof
src/                  proposed Rust application
  discord/            gateway, commands, role and channel access
  domain/             cases, reviews and status
  store/              SQLx and retention
  triage/             multilingual analysis
  jobs/               digest, expiry and retries
migrations/            approved schema changes
tests/fixtures/        fictional events only
.github/workflows/     proposed local/standard-runner CI
```

The last five areas under development are planned, not an installed service. Create issues from the phase table after agreement. One branch per deliverable, PR review, tested migrations and no secrets. Pin Rust and check dependencies, formatting, Clippy, locked tests, release builds and RustSec advisories. Pin external GitHub Actions to reviewed full commit SHAs. Keep workflow token permissions minimal and do not expose secrets to untrusted code. No real Discord network tests in public CI.

## Deployment checklist (future)

- Owner creates and controls an app identity and test guild. Keep credentials off GitHub and separate test from production.
- Choose an already available encrypted host, run the bot as a restricted background process with a single-instance lock. On Windows, a hidden start-after-sign-in task is an option only when explicitly authorized. Do not modify unrelated workloads or sleep settings.
- Install the reviewed build to the test guild and verify commands, intents, permissions, restart behavior and withdrawal. Record commit and checksum. Use local fictional cases.
- Owner approves the separate live scope. Install paused, publish reviewed notice and verify roles and private staff channel before enabling intake.
- On failure, pause or remove the bot, preserve manual support and erase real case records and posts in accordance with the agreed policy. Never deploy paid fallback or restore deleted data.

[Free tooling and delivery documentation](08-sources.md#delivery-and-pricing).
