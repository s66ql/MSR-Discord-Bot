[Project home](../README.md)

# MSR Gateway prototype — setup and live test

**Scope:** A read-only, temporary test with an official Discord bot in a private test guild. One consenting member and one exact text channel. Five fictional fixtures only. It proves the SDK and content-intent behavior before work on the full feedback service. No message history, broad monitoring, database, moderation, AI, Discord posting or production installation.

## 1. Create the Discord application (free)

1. In your Discord client, make a private test server. Create one private test text channel named "msr-prototype". Only invite the consenting tester. Do not reuse the live MSR server.
2. At [Discord Developer Portal](https://discord.com/developers/applications), create an application named MSR Prototype. Open its Bot page. Enable Message Content Intent for this temporary authorized test. No Member or Presence intents.
3. In Installation, choose Guild Install with bot scope and only View Channel. The prototype never sends a message or reads history. No Administrator, Manage Messages, Manage Server, Read Message History, members or voice permissions. The installer needs permission to install the app into the test guild; the bot itself does not.
4. Copy the install link or generate it under OAuth2 and select only the test server. Configure channel overrides so the bot sees only the test text channel; confirm normal server channels and private threads deny visibility.
5. Turn Developer Mode on in Discord (Settings → Advanced). Right-click the test server, test channel and your own user to copy the corresponding IDs. These are configuration values, not bot tokens. Keep all IDs private and never commit them.
6. On the Portal Bot page, privately copy the bot token. Treat it as a password. Never send it in Discord, chat, a screenshot or GitHub commit. Reset the token if exposed. Do not use a personal Discord user token.

## 2. Deploy on Railway Free (no payment details)

Confirm account and workspace show the permanent **Free** plan (US$5 monthly usage allowance as of 30 December 2026). The one-time trial is not the dependency. If the required network access, build, or deploy is unavailable on Free, do not upgrade. Stop, and use the local test fallback. Don't add a card, public domain, database, volume, GPU, extra replica or paid service.

- Sign in at [Railway](https://railway.com), New Project → Deploy from GitHub repo → s66ql/MSR-Discord-Bot. Grant GitHub App access to this repository only where offered.
- Use main with the reviewed successful test commit and root Dockerfile. The service is an outbound Gateway client, so it has no public port, HTTP health endpoint or public domain. Verify one replica and no restart loop. Disable auto deployments after the initial test is prepared; a report-only commit must not restart a test.
- In Service → Variables, add the following exactly. Enter the token only into Railway, preferably seal the variable if available. The builder never uses it as a build argument or writes it to the image.

| Variable | Value |
| --- | --- |
| DISCORD_BOT_TOKEN | Paste token privately |
| MSR_MODE | private-test |
| MSR_TEST_GUILD_ID | Test server ID |
| MSR_TEST_CHANNEL_ID | Test text channel ID |
| MSR_TEST_AUTHOR_ID | Your ID (the consenting tester) |
| MSR_CONTENT_INTENT | on |
| MSR_SESSION_SECONDS | 600 |

Review staged changes. Deploy. Open deployment logs, verify "private_test_start" and "gateway_ready". If not ready, diagnose token/intent/network and check the actual deployment state. The app exits after its time limit and has a Never restart policy. Normal ending is expected. Never extend the run to keep a free service artificially active.

### Optional cloud smoke test (no credentials)

Set only `MSR_MODE=offline-smoke` and deploy the reviewed commit. It runs the synthetic create/edit/delete and scope checks in the release executable and exits. Expect `offline_smoke_pass left=2 right=1 controls=1`. It makes no Discord connection. A runtime smoke test can use an existing no-charge Trial allowance, but normal operation must use the recurring Free allowance or the local fallback. Then add the real private-test variables together and switch the mode to `private-test` when you are ready for the actual Discord test. Keep restart policy Never.

## 3. Exercise actual message delivery

Write the following five separate messages from your ordinary human test account, exactly as printed. Do not mention the bot. Use the private configured test channel only. These are made-up reports.

```
MSR-TEST: Left turn stops working after I respawn.
MSR-TEST: Lepas respawn, motor tak boleh belok kiri.
MSR-TEST: Habis respawn, tombol belok kiri nggak jalan.
MSR-TEST: Right turn stops working after I respawn.
MSR-TEST: Please let me move the touch controls.
```

Expected (not measured until a live run): five "fixture_create" log lines with labels LEFT_EN, LEFT_MS, LEFT_ID, RIGHT_EN, MOVE_CONTROLS. Final counts left=3 right=1 controls=1. The exact fixture matches prove content reached the SDK. The bot neither prints nor saves general message text.

- Edit the first message to the exact right-turn fixture. Expect fixture_update label=RIGHT_EN, left=2 right=2 controls=1. Delete it. Expect fixture_delete tracked_removed=1, left=2 right=1 controls=1.
- Send an invented nonfixture message. Expect non_fixture_discarded, no changes to counts. Send the same fixture in another private channel you control where the bot is absent. No fixture log.
- For bulk deletion, a test moderator may use Discord's ordinary supported tools to delete fictional fixtures; do not grant the bot Manage Messages. If no test bulk-delete action is available, mark that real event untested. Single/bulk handling have offline checks.
- Stop the test, confirm it ended and turn MSR_CONTENT_INTENT to off, then manually redeploy for another bounded run. Keep the portal intent enabled so the only test difference is the requested Gateway intent. Send a new ordinary fixture with no bot mention. Expect content_missing_or_empty (or no fixture classification) with zero counts. This checks the control. Compare with the on run. Never claim a live pass from just the offline test.
- Stop the service/remove the test application from the guild when finished. If your workspace still shows usage, check the project. Share only redacted logs with synthetic fixture labels, timestamps, pass/fail and resource totals. Do not share the Railway Variables screen or member message contents.

## 4. Local fallback (optional)

If the Railway Free account is unavailable, use the existing Rust toolchain on an authorized machine. Clone the public repository; cargo build --locked --release. Set the same scope variables in the process environment privately. Prefer a secure prompt or host secret store for DISCORD_BOT_TOKEN; do not paste a command containing the token into shell history. Stop with Ctrl+C. Do not configure auto-start or leave an unattended test running.

## Current limitations

Only exact matches against 5 fixed fictional strings are recognized. An empty field is not conclusive evidence that the intent is disabled since messages can legitimately be empty; the controlled comparison matters. The finite in-memory state drops unknown/edit-before-create events and deduplicates tracked fixtures within a run. Handler tasks may be scheduled out of order, and restart loses all state. There is no historical replay guarantee for the application and no live group accuracy benchmark. No server-wide archive, logging, profiling or external model. The production service requires a separate authorized workflow.

See [the research](00-discord-mechanics.md), [hosting evaluation](09-free-hosting.md), [Railway Dockerfile docs](https://docs.railway.com/builds/dockerfiles), [variables](https://docs.railway.com/variables), [restart policy](https://docs.railway.com/deployments/restart-policy) and [Discord application setup](https://docs.discord.com/developers/quick-start/getting-started).
