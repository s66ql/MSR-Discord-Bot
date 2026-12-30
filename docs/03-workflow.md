[Project home](../README.md)

# Product specification

The bot's function is to handle feedback and support cases and improve staff review. The owner selects one configured server, one or more appropriate intake destinations and one private staff destination. Explicit forms and commands provide immediate usefulness. An approved scoped listener can later react to feedback events when members use a dedicated, disclosed workflow. General chat remains outside the stored dataset.

| Command | Who | Function |
| --- | --- | --- |
| `/bug`, `/suggest` | Player | Open a short modal and return a private ticket number. |
| Submit own feedback (message context menu) | Player | In the configured feedback channel, let the author confirm/edit a selected message into a new ticket. |
| `/status`, `/edit`, `/withdraw` | Ticket author | View, correct or erase their report privately. |
| `/faq` | Player | Get staff-approved guidance in a private reply. |
| `/help`, `/privacy` | Member | Explain capabilities, covered channels, retention, data rights and support contact. |
| `/review` | Reviewer | Confirm, split, dismiss or annotate candidate cases. |
| `/bugs`, `/suggestions` | Reviewer | Ranked groups, status and supporting case counts. |
| `/search`, `/ask` | Reviewer | Filter the authorized ticket dataset or answer a bounded question with case references. |
| `/trends`, `/stats` | Reviewer | Compare ticket counts and stated impact across complete time windows. |
| `/report` | Reviewer/publisher | Preview and optionally publish the staff digest. |
| `/pause`, `/resume`, `/health` | Operator | Manage processing and view operational state without raw data. |

Commands must use exact guild, channel, role and case ownership checks. Recheck on each button, context action and form submission. An unimplemented command remains hidden. Never copy other members' messages into forms.

## Intake and review

A bug form asks for platform, component, symptom and reproduction steps. A suggestion asks for the desired change and why. Provide English, Malay and Indonesian guidance. Use short fields and avoid sensitive data. The modal submission interaction gets a prompt private acknowledgement, followed by a ticket code once a durable DB transaction succeeds.

If a later live listener is reviewed and necessary, only process the exact feedback workflow described to members. Use the message identifier to associate the case and handle edits/deletions. Avoid subscribing to or retaining unrelated content. No past chat import. Provide a withdrawal route. For context menu selection, require the original author, display a confirmation and discard the selected message payload after creating the independently submitted case.

| Fictional input | Result |
| --- | --- |
| Android: lepas respawn, motor tak boleh belok kiri | Candidate group A |
| Android: habis respawn, tombol belok kiri nggak jalan | Candidate A |
| Android: left turn stops working after respawn | Candidate A |
| Android: tak boleh belok kanan lepas respawn | Different group |
| Android: dah okay, kiri dah boleh | Abstain. May be a recovery report. |
| Request to move touch buttons | Suggestion. Separate queue. |

Normalize and compare platform, component, trigger and direction. Staff confirm candidates and determine whether the game issue is reproduced. A report count is a count of reports, not unique players or proven bugs.

## Example digest

> **Daily feedback (fictional) — previous complete Malaysia calendar day**  
> 4 bug submissions and 2 suggestions.  
> 3 describe failure to steer left after Android respawn. Reproduction pending.  
> 1 describes right steering. Test separately.  
> 2 request repositionable controls. Review UI options.  
> 0 records pending review in this example.

List approved labels, scoped totals, time window, unreviewed items and coverage gaps. Exclude names and raw messages from scheduled posts. Preview early digests. Mark downtime rather than pretending all conversation was covered.

A possible loss of progress receives a generic private staff review alert. Cool down repeats and let staff decide severity. Use native AutoMod and the moderator's existing process for spam, scams and harassment. Do not generate accusations or apply punishment based on an AI or text match.

## Trends and FAQ

Rank groups by current reviewed submissions (ties by oldest group). Compare equal local-day windows, report the denominator, show new/insufficient data for zero-baseline or missing windows. An optional satisfaction form measures stated feedback; avoid individual sentiment profiles. Staff-controlled FAQ entries have revision dates and approved answers. Search only the scoped ticket/FAQ dataset and allow “insufficient evidence.”
