# RFC-0001: The Binary Truth Principle & 118-Element Empirical Physics

- **Status:** Active
- **Maintainer:** `engine@pearlmind.raltecalv.com`
- **Target Crate:** `crates/pearlmind-physics`

## Governing Law
> *"1 is yes and 0 is no."* — 100% empirical physical fidelity.

Simplified arcade physics or arbitrary hit-point pools are prohibited in the core simulation. Every entity, structure, and tool is evaluated against NIST/IUPAC material constants:

- **1D Elasticity:** `σ = E · ε` (where `E` is Young's Modulus in Pa, `ε = ΔL / L₀`)
- **Linear Thermal Expansion:** `ΔL = α_L · L₀ · ΔT`
- **Required Element Fields:** Density (`g/cm³`), Young's Modulus (`GPa`), Tensile & Compressive Yield Limits (`MPa`), Mohs & Vickers Hardness, Thermal & Electrical Conductivity, and Oxidation/pH Reactivity.
- **Determinism:** Calculations must yield bit-identical outputs across `x86_64`, `ARM64`, and `WebGPU`.
