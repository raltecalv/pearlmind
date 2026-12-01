## Summary
<!-- Describe your change and reference the related RFC (e.g., RFC-0001) or maintainer endpoint (core@pearlmind.raltecalv.com). -->

## Branch Prefix Check
- [ ] Branch uses an approved prefix (`feat/engine-*`, `feat/phi-*`, `feat/snpc-*`, `feat/rmiasin-*`, `fix/physics-*`, `docs/*`)

## Mandatory PR Invariants
- [ ] **100% Scientific Accuracy:** All material calculations follow empirical NIST / IUPAC constants (zero synthetic hit-points).
- [ ] **Zero-Copyright Mandate:** 100% original work or verified CC0/MIT public domain; zero commercial game rips or trademarked assets.
- [ ] **Deterministic Tick Invariance:** Outputs are bit-identical across `x86_64`, `ARM64`, and `WebGPU`.
- [ ] **RMIASIN Schema 0300 Compliance:** Identity entities carry cryptographic HMAC-SHA256 headers.
- [ ] **Clean Build:** `cargo test` and `npm run lint` pass with zero warnings.
- [ ] **Contributor License Agreement:** I accept the Raltécalv™ Multiverse Studios CLA in [`CONTRIBUTING.md`](../../CONTRIBUTING.md).
