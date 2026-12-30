[Project home](../README.md)

# Permissions, safety and data boundaries

Discord provides technical access controls and separate developer obligations. Owners and members need clear information about app functionality. API data must serve the disclosed permitted function. Do not mine or scrape Discord, profile users or their relationships, commercialize API data or train models on message content without Discord's permission. The official policies also require appropriate privacy, security, user data requests and reporting. This plan is an engineering proposal, not legal advice or Discord approval.

## Least-privilege configuration

| Access | Base command bot | Later, if necessary and reviewed |
| --- | --- | --- |
| Bot installation | One guild, authorized by owner/Manage Server member | No extra guild/user installs without separate approval |
| Read channels | Named player and private staff channel as needed | Restrict to the specifically disclosed support/feedback function |
| Send | Private interactions, Send Messages in staff destination | Only necessary support replies and approved staff channels |
| Gateway | Minimal standard events (e.g. GUILDS) | Guild Messages and Message Content only when a reviewed listener requires them |
| History | None | Targeted necessary lookup with View Channel and Read Message History where approved; no bulk archive |
| Reactions, threads | Off or explicit interactions | Actual voting or visible report threads only if needed |
| Administrative actions | None | Native AutoMod or a separate, reviewed moderation design |
| Member/presence/voice/DM access | None | Outside the current plan |

No Administrator, role management, bans, kicks, unsolicited DMs, voice recording or personal user token. Do not grant broad privileges to simplify development. Recheck actual channel overrides, thread permissions, member roles and destination access with a test account. Deny unlisted contexts inside the application even if Discord exposes them.

**Live listener eligibility:** Review the exact event-to-feature relationship and Discord's policies/intent review requirements. Confirm the permitted purpose, channels, notice, retention, moderation route, edit/delete handling and support contact. Seek clarification from Discord if the scope is uncertain. If the proposed function needs a prohibited archive or an unavailable privileged intent, keep explicit submissions. No self-bot, proxy account or multiple bot tokens to bypass restrictions.

## Data handling proposal

- Case form and approved source information serve active staff review. Retain only necessary fields and scoped author lookup for up to 14 days in the pilot. Delete sooner when no longer necessary or requested. Edits do not reset the cap.
- Store no unrelated message bodies, DMs, attachment files or general chat archive. Staff digest contains approved labels and counts without authors. Correct affected posts and remove them after up to 7 days.
- Protect data at rest, journals and temp with verified encryption, a separate service user, restrictive file permissions and protected token storage. Never put tokens, guild IDs, member data, real logs or real samples in this public repository.
- Provide an accurate public notice and policy linked in the Developer Portal, including an accessible correction/deletion path, private support contact and report/appeal path. Explain data categories, purpose, recipients and retention. Do not collect sensitive info or data from users under the applicable minimum age. No AI service receives real Discord input in this project.
- Honor withdrawal, expiry, source deletion and applicable user requests. Stop access, invalidate jobs, remove retained content and regenerate or remove affected outputs. If a post is no longer accessible, stop new reports and ask the owner to remove it. Reconcile after restart.
- Pilot without live-record backups to avoid restoring erased data. Disable host snapshots of the live DB if applicable. Accept potential loss of open tickets on host failure. Test recovery using fictional records only.
- Prepare an incident process: pause, contain, rotate compromised credentials, remediate, notify Discord and affected users as applicable under the terms. On uninstall or termination, stop processing and remove data and bot posts with the owner's assistance.

All limits are design proposals. The operator must review them for applicable law and publish actual terms before live use. [Discord Developer Policy](https://support-dev.discord.com/hc/en-us/articles/8563934450327-Discord-Developer-Policy) and [Developer Terms](https://support-dev.discord.com/hc/en-us/articles/8562894815383-Discord-Developer-Terms-of-Service).
