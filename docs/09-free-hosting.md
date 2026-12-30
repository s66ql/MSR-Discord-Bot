# Free hosting research — 30 December 2026

The prototype needs an outgoing persistent Discord Gateway WebSocket. A free static website or a request-only function by itself cannot receive the ordinary Gateway event stream. No payments, subscriptions, paid upgrades, metered overages or reliance on expiring trial credits.

| Option | Free allowance | Fit for MSR |
| --- | --- | --- |
| Railway Free | US$5 in recurring monthly usage, no credit card, up to 1 vCPU and 0.5 GB memory per service, 0.5 GB volume | **First cloud candidate.** Its idle rule uses outbound traffic; the docs explicitly describe a bot with a WebSocket. Service stops on credit exhaustion. Budget and uptime need a real measurement. |
| Existing authorized PC | No additional rental; existing power and internet | Good for initial development and test. Bot stops during sleep, shutdown or internet loss. |
| Oracle Always Free | Eligible AMD micro or ARM A1 compute; A1 allowance described as equivalent to 2 OCPUs and 12 GB RAM for Always Free accounts | Potential VM option, but signup needs payment-card verification, availability varies, idle instances may be reclaimed. Exclude under current no-card constraint. |
| Render Free | Free web service with 750 shared instance hours per month | Inbound inactivity causes sleep; outbound Discord client traffic does not make it a normal inbound web application. Ephemeral filesystem. Free background worker unavailable. |
| Koyeb Free | Free instance, idle scale-to-zero after one hour | Incoming-traffic sleep rule is unsuitable for a standalone outbound listener. |
| Google Cloud Free Tier | Eligible free resources within limits with a billing account | Trial ends, payment method required, paid account can incur overages. Exclude. |
| GitHub Actions | Standard public hosted runner usage free subject to documented limits | CI only. Jobs terminate; cannot host a persistent Discord bot. |

## Selected cloud experiment: Railway Free

Railway's [December 4, 2026 announcement](https://railway.com/changelog/2026-12-04-free-plan-5-dollars) reports the increase to US$5/month recurring usage. Its [Free Plan](https://docs.railway.com/pricing/free-plan) distinguishes the permanent free allowance from the one-time trial, documents the outbound-idle behavior, and says services stop when usage is exhausted. Confirm the actual workspace is Free and outbound Discord connectivity is permitted. Do not upgrade or add card details.

[Resource pricing](https://docs.railway.com/pricing) currently lists RAM at $10/GB-month, CPU at $20/vCPU-month, outbound traffic at $0.05/GB, and volume at $0.15/GB-month. One service, no separate database service, no extra replicas. For a full month:

| Illustrative workload | Monthly metered usage estimate (USD) |
| --- | ---: |
| 64 MB average memory (0.064 GB), 0.02 vCPU average, 2 GB egress, no volume | $1.14 |
| 128 MB (0.128 GB), 0.05 vCPU, 5 GB egress, 0.1 GB volume | $2.55 |
| 256 MB (0.256 GB), 0.10 vCPU, 5 GB egress, 0.1 GB volume | $4.83 |

These are arithmetic hypotheses, not benchmarks, quotes or actual consumption. The 500 MB memory cap and combined spend matter even with low CPU usage. Check build/redeploy, volume and network usage and any platform terms before activation. A volatile prototype needs no volume; any real stored data requires the privacy, security and deletion design. Use environment variables configured privately in the selected service; never publish bot tokens to GitHub. No external inference service. A local AI model is not part of this cloud experiment because the allowance is designed for the lightweight listener.

If the free trial or Free plan cannot reach the Discord API, or real usage cannot fit $5/month, stop and use existing hardware. Do not bypass provider limits by artificial uptime traffic. No hosting account or deployment has been created in this research.

## Sources

- [Railway Free Plan](https://docs.railway.com/pricing/free-plan)
- [Railway resource pricing](https://docs.railway.com/pricing)
- [Oracle Always Free Resources](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm)
- [Oracle Free Tier FAQ](https://www.oracle.com/cloud/free/faq/)
- [Render free services](https://render.com/docs/free)
- [Koyeb scale-to-zero](https://www.koyeb.com/docs/run-and-scale/scale-to-zero)
- [Google Cloud Free program](https://docs.cloud.google.com/free/docs/free-cloud-features)
- [GitHub Actions limits](https://docs.github.com/en/actions/reference/limits)
