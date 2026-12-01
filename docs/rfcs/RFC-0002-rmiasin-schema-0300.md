# RFC-0002: RMIASIN Schema 0300 Identity Spine & 256-Invite Tree

- **Status:** Active
- **Maintainer:** `rmiasin@pearlmind.raltecalv.com`
- **Target Crate:** `crates/pearlmind-rmiasin`

## Specification Summary
Every human participant, SNPC, application, and in-world artifact in the Raltécalv™ ecosystem carries an authenticated **RMIASIN (Raltécalv Multiverse Identity Authentication Systems Identity Number)** governed by **Schema Version 0300**.

- **Cryptographic Seals:** Multi-segment `HMAC-SHA256` identity headers verified through **COSMOS**.
- **Anti-Sybil Invite Tree:** Each verified identity starts with a **256-invite** cap (`INVITE_BATCH_CAP = 256`, maximum `3584` via formal review).
- **24-Hour Onboarding Queue & Dual Recovery:** Mandatory verification queue and separate Real-World / PearlMind recovery custody.
- **Celestial Comms Binding:** Powers `rMail` (`@raltecalv.me`, `@raltecalv.space`, `entity.pearlmind@raltecalv.me`) and `rLine` SRTP/DTLS verified lines.
