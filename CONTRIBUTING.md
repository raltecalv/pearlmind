# Contributing to PearlMind

**MAINTAINER:** `core@pearlmind.raltecalv.com` · **ENGINE:** `engine@pearlmind.raltecalv.com`  
**GOVERNING PROTOCOL:** `RMIASIN Schema Version 0300`

---

## 1. System Prerequisites

All PearlMind core crates are written in Rust (2024 edition, `1.80+`) with WebGPU compute shaders and a TypeScript/Wasm client shell:

- **Rust toolchain:** `rustup default stable` (`1.80+`)
- **Node.js runtime:** `v22.0.0` or higher
- **CMake:** `3.28+` and Vulkan SDK / Metal headers
- **Test runner:** `cargo install cargo-nextest`

---

## 2. Branch Naming Conventions

Always branch from `main` using the standard working-group prefix:

| Prefix | Target Scope |
|---|---|
| `feat/engine-*` | Physics kernel, time compression, collision, or rendering shaders |
| `feat/phi-*` | PHI Imagnetor CAD modules, material solvers, STL/STEP export |
| `feat/snpc-*` | Autonomous SNPC logic, court mechanics, PIDOSNPC immigration |
| `feat/rmiasin-*` | Cosmos auth, HMAC-SHA256 seals, 256-invite tree validator |
| `fix/physics-*` | Empirical calibration bugs, Young's modulus precision fixes |
| `docs/*` | Technical documentation, RFCs, and API guides |

---

## 3. Mandatory Pull Request Invariants

1. **100% Scientific Accuracy Check:** All material calculations must adhere to standard **NIST / IUPAC** physical constants (`σ = E · ε`, `ΔL = α_L · L₀ · ΔT`). Arbitrary hit-points are prohibited.
2. **Zero-Copyright Mandate:** 100% of 3D models, meshes, textures, code, and documentation must be original work or verified CC0/MIT public domain. Commercial game rips or third-party trademarked assets result in immediate rejection.
3. **Deterministic Tick Invariance:** Physics calculations must yield bit-identical results across `x86_64`, `ARM64`, and `WebGPU` backends.
4. **RMIASIN Schema 0300 Compliance:** All identity entities carry cryptographic HMAC-SHA256 headers.
5. **Empirical Test Coverage & Clean Build:** `cargo test` (or `cargo nextest run`) and `npm run lint` must pass with zero compiler or linter warnings.

---

## 4. Contributor License & Ownership Agreement (CLA)

Upon formal pull request merge, RFC acceptance, or repository submission to PearlMind, full legal, patent, and commercial ownership of submitted work vests exclusively in **Raltécalv™ Multiverse Studios**.

In exchange, verified contributors receive:
1. **Irrevocable Authorship & Credibility** in Git history, release notes, and RMIASIN Schema 0300 ledgers.
2. **Priority Early Access** to private cluster testbeds and unreleased planetary simulation branches.
3. **Official Departmental Standing** across PearlMind's 8 engineering working groups under Étielouène Raltécalv Shalvéran.
4. **Future Departmental Employment Pipeline** consideration as Raltécalv™ subsidiaries scale.
5. **Milestone Compensation & Production Rewards** eligibility for deployed commercial subsystems.
