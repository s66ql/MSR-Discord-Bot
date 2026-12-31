# MSR Feedback Analyst — Privacy Policy

Effective date: 31 December 2026. This policy describes the production feedback-analysis bot operated for the Moped Street Racing community by the bot maintainer and authorized MSR development team.

## Purpose and scope

The application helps the game development team understand recurring gameplay issues in selected, owner-approved MSR feedback channels. It classifies newly received game-related posts into fixed engineering categories and prepares daily aggregate counts. It does not read message history, direct messages, attachments, profiles, or unrelated channel content for analysis. It does not monitor or analyze the separate staff report server. The bot uses Discord's official API and does not use a user account token.

## Data handled

New message text and the channel/message identifiers needed for deduplication and correction may be processed within the bot's memory. The classifier is local, deterministic, and multilingual, not an external AI service. It does not retain original text, author identifiers, usernames, conversation transcripts, or user profiles. Only accepted message keys and fixed categories are held for the current daily report window, then discarded at rollover or process exit. Known edits/deletions adjust the current window; no historical fetches are made. Do not submit personal or sensitive information as game feedback.

## Reports and recipients

The bot sends aggregate game-issue counts to a distinct private Discord channel in a separate, owner-approved staff collaboration server (FG), accessible only to the authorized development team. No original messages, message links, author IDs, usernames, or individual activity records are included. Small category counts are suppressed (threshold: five complaint messages); reports are counts of candidate messages, not verified bugs or unique players. Aggregate reports remain in the private channel under the server's retention and moderation policy. No advertising, data sales, individual behavior profiling, or AI model training occurs.

## Hosting and security

The application runs on Railway and communicates with Discord using its official bot token. The token is held in a private environment variable. No message database or raw-message log is created. Guild and channel allowlists, permission audits, and fail-closed operation restrict access. Railway and Discord process data as infrastructure/platform providers under their applicable policies. The application does not deliberately disclose raw member content to external services.

## Choices, support and deletion

To avoid automated classification, use the server's unmonitored support channel/ticket route or contact the MSR moderators privately. You may ask the MSR moderation/development team to remove an original post or handle a privacy, deletion, access, or correction request using the server's existing private support mechanism. Deleting an accepted post while the bot still holds its current window removes it from that window; after aggregation, no user-to-report mapping is retained, so completed aggregate counts cannot be attributed to or selectively deleted for an individual. Do not publish private information in public GitHub issues. Contact the MSR team privately for privacy concerns, and the bot maintainer through the repository for non-sensitive technical issues.

This policy will be updated if the bot changes its data handling or recipients. The app should be activated only after the team has made this policy easily accessible from its Discord application profile and confirmed the destination's staff-only access.
