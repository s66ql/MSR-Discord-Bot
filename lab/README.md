# Offline event lab

This tiny Python standard-library simulator models a few application-level decisions from the Rust design. There is no Discord connection, token, SDK, real message or data capture. IDs and text are fabricated. The lab is not the production bot or a security boundary.

Run from the repository root with Python 3.10+:

```sh
python3 -m unittest discover -s lab -v
```

The simulated test guild has two authorized feedback sources. The conditional ordinary-message path is disabled by default, and tests enable it only for the fictional fixtures. The lab checks allowlists, duplicate dispatch, missing content, updates, single and bulk deletion, group counts and expiry. It does not exercise actual Discord permissions, Gateway protocol, encryption, disk recovery, concurrent transactions, moderator roles, network limits or model inference. The test-guild milestone covers those separately.
