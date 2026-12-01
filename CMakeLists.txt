cmake_minimum_required(VERSION 3.28)
project(pearlmind VERSION 0.1.0 LANGUAGES NONE)

# Root CMake coordination manifest for PearlMind native Vulkan / Metal shader
# and CAD toolchain prerequisites (CMake 3.28+ required per Contributor Onboarding).
message(STATUS "PearlMind CMake 3.28+ toolchain anchor configured.")
message(STATUS "Use `cargo test --workspace` and `npm run lint` for crate & client checks.")
