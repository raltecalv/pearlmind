# PEARLMIND™

**The Sovereign 100% Scientifically Accurate Digital Reality Multiverse**  
*Engineered by Raltécalv™ Multiverse Studios · Founded by Étielouène Raltécalv Shalvéran*

> **Primary Axiom — The Binary Truth Principle:** *"1 is yes and 0 is no."*  
> **Portal:** [pearlmind.raltecalv.com](https://pearlmind.raltecalv.com) · **Governing Schema:** `RMIASIN Schema Version 0300`

---

## Overview

**PearlMind** is an empirical digital reality multiverse built from atomic, material, thermodynamic, and gravitational first principles. Every entity, vehicle, planetary structure, and autonomous agent in PearlMind obeys real-world IUPAC/NIST physical constants and verifiable cryptographic accountability under `RMIASIN Schema 0300` — with zero arbitrary hit-points and zero copyright infringement.

For the interactive developer portal, live 118-element evaluator, and Planet Hope showcase, visit [pearlmind.raltecalv.com](https://pearlmind.raltecalv.com) (`raltecalv/pearlmind-portal`).

---

## 1. System Prerequisites

All PearlMind core crates are written in **Rust (2024 edition, 1.80+)** with WebGPU compute shaders and a TypeScript/Wasm client shell. You must have the following tools installed:

- **Rust toolchain:** `rustup default stable` (Rust `1.80+`, 2024 edition)
- **Node.js runtime:** `v22.0.0` or higher
- **CMake `3.28+`** and **Vulkan SDK / Metal headers**
- **Cargo nextest** for parallel deterministic test runs (`cargo install cargo-nextest`)

---

## 2. Repository Directory Layout

```text
pearlmind/
├── crates/
│   ├── pearlmind-kernel/       # UMAM 24/7 continuous tick engine & time compression
│   ├── pearlmind-physics/      # 118-element empirical formulas & Young's modulus solvers
│   ├── pearlmind-phi/          # PHI Imagnetor CAD expansion math & conflict algorithms
│   ├── pearlmind-snpc/         # PIDOSNPC immigration, Storm Strikers & forensic detectives
│   └── pearlmind-rmiasin/      # Schema 0300 HMAC-SHA256 identity seals & Cosmos auth
├── packages/
│   ├── client-web/             # WebGPU / Three.js viewport client
│   └── phi-desktop/            # Standalone PHI Imagnetor workbench application
└── docs/
    └── rfcs/                   # Standardized Architecture RFCs
```

---

## 3. Quickstart

```bash
# 1. Clone the PearlMind repository
git clone https://github.com/raltecalv/pearlmind.git
cd pearlmind

# 2. Install build prerequisites (Rust 1.80+, Node 22+, CMake 3.28+)
cargo install cargo-nextest
npm install

# 3. Verify scientific material test suite
cargo test --package pearlmind-physics --test material_stress_tests
npm run test:scientific-db

# 4. Launch local PHI Imagnetor simulator shell
npm run dev:phi-imagnetor
```

---

## 4. Contribution Flow

1. Fork the repository and create a branch adhering to prefix standards (e.g., `feat/engine-youngs-modulus`).
2. Implement tests proving empirical accuracy against **IUPAC/NIST** material benchmarks.
3. Ensure `cargo test` and `npm run lint` pass with zero errors.
4. Submit a pull request referencing the related RFC, or email maintainers at **`core@pearlmind.raltecalv.com`**.
5. Accept the **Contributor License Agreement** assigning submitted work to **Raltécalv™ Multiverse Studios** in exchange for permanent git attribution, early cluster access, working group standing, future job consideration, and milestone reward eligibility.

See [`CONTRIBUTING.md`](./CONTRIBUTING.md) and [`docs/rfcs/`](./docs/rfcs/README.md) for complete protocols.

---

## 5. Departmental Maintainers

| Working Group | Maintainer Endpoint | Scope |
|---|---|---|
| Core Maintainers & Governance | `core@pearlmind.raltecalv.com` | RFC triage, CI/CD governance, release stewardship |
| Multiverse Physics & Kernel | `engine@pearlmind.raltecalv.com` | `pearlmind-kernel`, `pearlmind-physics`, WebGPU/Vulkan shaders |
| PHI Imagnetor & CAD Suite | `phi@pearlmind.raltecalv.com` | `pearlmind-phi`, `phi-desktop`, STEP/STL exporters |
| Planetary Systems & Worldbuilding | `worldbuilding@pearlmind.raltecalv.com` | Planet Hope, orbital mechanics, tectonics, biomes |
| Autonomous SNPC Intelligence | `snpc@pearlmind.raltecalv.com` | `pearlmind-snpc`, PIDOSNPC, Storm Strikers, Law Farm |
| RMIASIN Identity & Cosmos | `rmiasin@pearlmind.raltecalv.com` | `pearlmind-rmiasin`, Schema 0300, 256-invite tree |
| Celestial Comms (rMail & rLine) | `comms@pearlmind.raltecalv.com` | rMail (565/1024 caps) & rLine SRTP/DTLS protocols |
| Sandboxing & Security Auditing | `security@pearlmind.raltecalv.com` | Wasmtime isolation, invariant proofs, anti-tamper audits |

---

*RMIASIN SCHEMA 0300 · PEARLMIND.RALTECALV.COM*  
*“The world has chosen you for a reason. Let your ideas germinate.”* — **Étielouène Raltécalv Shalvéran**
