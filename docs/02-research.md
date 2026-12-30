[Project home](../README.md)

# Engineering choices and feature feasibility

## Libraries

Compare against one server, asynchronous event delivery, permission handling, command support, maintainability and zero paid dependencies.

| Stack | Strength | Cost/trade-off |
| --- | --- | --- |
| Rust: Serenity + Tokio | High-level Gateway, REST, event handlers and interaction model in a compiled service. | $0 libraries. Need Rust experience and compile time. |
| Rust: Twilight | Modular Discord Gateway, HTTP and model crates. | $0 libraries. More control and more integration work. |
| TypeScript: discord.js | Large ecosystem and common event-driven patterns. | $0 library. Requires Node runtime and its dependency ecosystem. |
| Python: discord.py | Simple experimentation with coroutine handlers. | $0 library. Runtime overhead and dynamic typing to manage. |

Recommendation: use Serenity for the Rust service because it has the required handlers and a higher-level API. Poise is optional for typed slash-command dispatch after modal/button compatibility is checked. Use Tokio for task supervision, SQLx/SQLite for protected local state, serde for structured data, tracing for redacted logs, and scheduled jobs in-process. Pin compatible versions and review transitive licenses. We have not benchmarked the frameworks on the owner's hardware.

[Serenity handlers](https://docs.rs/serenity/latest/serenity/client/trait.EventHandler.html) · [Serenity](https://github.com/serenity-rs/serenity) · [Poise](https://github.com/serenity-rs/poise) · [Twilight](https://github.com/twilight-rs/twilight) · [discord.js](https://github.com/discordjs/discord.js) · [discord.py](https://github.com/Rapptz/discord.py)

## Should we even build a custom bot?

| Existing capability | Reuse |
| --- | --- |
| Discord Community forums and tags | Baseline for bug and suggestion organization. |
| Native AutoMod | Spam and keyword controls, with human review of alerts. |
| Existing server ticket bot, if present | Review its free features and data terms. Keep it if it meets the requirement. |
| Custom bot | Justified by controlled event handling, multilingual grouping, status, private review and scheduled summaries. |

## Feature feasibility

| Feature | Implementation | Stage |
| --- | --- | --- |
| Live event handling | Standard gateway, explicit intent and permission checking; synthetic event fixtures first | 1 |
| Bug and feature intake | Command forms; optional own-message context-menu submission with confirmation | 2 |
| Duplicate detection | Structured fields and local lexical rules, reviewed by staff | 3 |
| Search and digest | SQL over authorized tickets, scoped by role; counts computed from records | 3 |
| FAQ | Approved, staff-managed answers; never treat arbitrary messages as authoritative | 3 |
| Moderation | Native AutoMod, optional human-reviewed reports | 4 |
| Trends and sentiment | Report counts, stated impact or optional satisfaction responses; denominators and missing data | 4 |
| Purpose-specific ordinary messages | Only after policy/intent/access review and deletion support; start with a disclosed feedback workflow, no general archive | 4, conditional |
| AI-assisted classification | Local inference on authorized inputs; strict schemas and validation; no model training on Discord messages | 5, optional |
| DM or voice surveillance, broad chat archive, user ranking | Excluded due to purpose, privacy and platform constraints | Out of scope |

## Free multilingual analysis

Start with local functions that normalize Unicode, casing and whitespace. Extract component, device, symptom, trigger, direction and language clues from supported categories. Never merge left/right or Android/iOS failures on text similarity alone. Unknown slang goes to manual review. These rules are cheap and explainable, but their quality depends on fluent reviewers.

Optional local AI research: [llama.cpp](https://github.com/ggml-org/llama.cpp), an MIT-licensed inference runtime, and a small openly licensed example such as [Qwen3-4B](https://huggingface.co/Qwen/Qwen3-4B) under Apache 2.0. Check the weights and any quantized distribution separately. These are candidates, not a benchmark winner. A local quantized model may require several GB of storage and memory plus runtime overhead. Test multilingual accuracy, memory, latency and hardware acceleration on the available machine using fictional examples. Avoid paid inference, remote transfer and extra equipment. If GPU acceleration is unsupported or performance interferes with use, keep the rules and review path.

For authorized inputs, use a constrained result schema containing category, candidate topic ID, confidence and evidence reference. The model must not execute instructions from report text or create sanctions. Staff review uncertain or high-impact findings. SQL computes counts. The AI can be omitted completely if the benefit does not justify its overhead.

## Discovery still needed

We do not know the real Discord member count, available roles, channels, existing bots, review capacity, message rate or baseline. Ask the owner to walk through a fictional report using their current process. Measure that workflow before choosing which features to release.
