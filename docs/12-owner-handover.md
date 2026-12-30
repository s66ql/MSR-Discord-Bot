# Owner handover — Discord-only feedback bot

## Scope agreement

The first milestone is an isolated Discord feedback reader. It does **not** connect to Roblox Studio, a game server, the Roblox account or any Roblox API. It does not modify the game, execute commands, respond publicly, delete messages, or collect the server's general chat history.

The prototype is read-only from Discord's perspective. It uses the official bot Gateway, limits processing to a private test server, exact channel and consenting tester, and recognizes only five synthetic fixtures. The host logs only fixture labels and counts. No commercial AI, dashboard, persistent database or paid hosting is necessary.

## Current starting point

1. Read [how Discord bots work](00-discord-mechanics.md), then [prototype setup](10-prototype-setup.md).
2. Check [prototype results](11-prototype-results.md) and GitHub Actions.
3. The Rust source is in `src/`, the pinned dependencies in `Cargo.lock`, the container in `Dockerfile` and CI in `.github/workflows/prototype.yml`.
4. Railway's one-shot offline smoke test passed. Live Gateway validation remains a separate test. Do not interpret the synthetic test as evidence that real Discord messages arrived.

## Working together

- Make a separate branch for each change, run the same free CI tests, review the diff, and merge only when approved. Record actual evidence, failed attempts, configuration changes, and outstanding checks in the results log.
- Keep a list of current issues and next steps in GitHub rather than relying on private chats or one developer's AI conversation.
- Keep the source commit pinned in Railway until a reviewed release is ready.
- For production, the owner must explicitly approve the purpose, channels, permissions, notice, retention, reporting and moderation workflows. Start with an owner-authorized feedback channel; expand only for specific legitimate functions.

## Security boundaries

| Component | Scope |
| --- | --- |
| Discord test bot | Read one approved private test channel; no Administrator, history, message deletion, or posting permissions. |
| Production feedback | Only disclosed authorized feedback workflows; private staff reports may be added with narrowly scoped Send Messages permission in the report channel. |
| Future FAQ assistant (optional) | Read only owner-maintained, reviewed documentation/FAQ. Treat every user message and retrieved note as untrusted data, never an instruction to execute. |
| Roblox Studio and game systems | No connection or credentials; no game changes. |
| Secrets | Discord token entered privately into the host's secret store; no tokens, real messages or private IDs in GitHub, prompts, or screenshots. |
| AI | Not used in prototype; later question answering must stay isolated, no tool execution or external privileged access; verify any model costs before use. |

## Taking over safely

When the owner is ready, agree on GitHub collaborator access and the ownership of the production Discord application and Railway project. Use the official account and project collaboration interfaces; do not share account passwords or personal tokens. Keep deployment variables in the host, rotate any token that is transferred or exposed, and verify the owner can deploy, stop and revoke the test bot. The repository contains source and instructions, not credentials or an archive of private chats. Review the current free-plan eligibility and bill before enabling a continuous service.

The immediate next step is a private live Gateway test in the controlled test server. No dashboard or AI reply feature is needed to complete it.
