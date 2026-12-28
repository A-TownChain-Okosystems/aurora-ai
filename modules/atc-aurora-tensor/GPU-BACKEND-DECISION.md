# AURORA-GPU-001 — Native GPU Backend Contract

| Field | Value |
|---|---|
| Work item | AURORA-GPU-001 |
| Status | `DESIGN_PROPOSED` — implementation not yet enabled |
| Owner | `atc-aurora-tensor` |
| Reference baseline | `263d5450a94ab31c3a55b42fe76bb43a92ac1957` |
| Target | NVIDIA GPUs on Hugging Face Cloud Jobs |
| CPU authority | Existing `atc-aurora-tensor` operations |
| Release gate | No paid job, upload, or model training in this work item |

## 1. Decision summary

The first production target should be a **feature-gated CUDA execution backend**, while the existing CPU implementation remains the normative reference path.

CUDA is preferred over wgpu for this first target because the approved deployment target is NVIDIA GPU hardware. CUDA exposes NVIDIA device memory, streams, kernel execution, and profiling directly. wgpu offers broader hardware portability, but that portability is not the primary requirement for the first Hugging Face deployment and would introduce a second compute-shader toolchain (WGSL) to validate.

This is a backend decision proposal, not evidence that CUDA support already exists. The exact Rust CUDA binding and version must be selected only after a minimal compatibility spike confirms the repository's Rust toolchain, supported CUDA driver/toolkit, NVRTC availability, and safe API surface.

## 2. Existing implementation constraints

The current crate establishes these invariants:

- `#![cfg_attr(not(test), no_std)]` and `extern crate alloc`.
- `#![forbid(unsafe_code)]`.
- `libm` is the only declared dependency.
- Tensor payloads are contiguous row-major `Vec<f32>` buffers.
- CPU operations are implemented in `ops.rs`; autograd and its backward rules live in `autograd.rs`.
- `Budget` reserves host bytes before CPU allocation.
- The crate is also checked in a bare-metal `thumbv7em-none-eabihf` build.

These constraints prohibit an unconditional CUDA dependency or an unconditional `std` requirement. They also mean the current `Budget` cannot be treated as a GPU memory allocator: it knows nothing about device allocations, stream lifetimes, or device-side temporary buffers.

## 3. Backend boundary

The implementation must preserve one tensor semantic authority:

1. `atc-aurora-tensor` continues to own tensor shape, dtype, operation semantics, validation, and autograd rules.
2. CPU remains the always-available reference backend and the default for `no_std` consumers.
3. CUDA is an optional execution path behind an explicit feature. Enabling it may activate a host runtime, but disabling it must preserve the current `no_std` build and dependency contract.
4. CUDA kernels implement the existing operations; they must not introduce a second public Tensor type, second autograd graph, alternate model definition, or alternate optimizer.
5. Backend selection is explicit. A requested CUDA backend must return a typed initialization/device error if unavailable; it must never silently fall back to CPU.
6. Host/device transfer boundaries and synchronization points must be explicit and measurable.

A separate adapter crate is not the default design. It may be reconsidered only if the binding's runtime or licensing constraints make an in-crate optional feature incompatible with the current crate contract. Any such adapter would contain device dispatch only, never duplicate tensor semantics.

## 4. CUDA versus wgpu

| Criterion | CUDA | wgpu |
|---|---|---|
| First target | NVIDIA-specific, direct fit | Cross-vendor |
| Kernel language | CUDA C++ / NVRTC or precompiled PTX | WGSL |
| NVIDIA profiling/tooling | Direct CUDA tooling | Vulkan/backend tooling |
| Rust integration | Requires a Rust CUDA binding and compatibility proof | Rust-native API, but separate WGSL kernel stack |
| Portability | NVIDIA only | Broad backend portability |
| First Aurora milestone | Preferred | Not selected for initial milestone |

The selection is scoped to the current NVIDIA Cloud GPU target. It is not a permanent rejection of wgpu. A later portability requirement must be supported by measured evidence, not by adding an unused second backend pre-emptively.

## 5. Required implementation sequence

### G0 — Contract and compatibility spike

- Confirm the normative Aurora tensor and model contracts permit an optional host-side GPU feature.
- Identify the supported CUDA driver/toolkit/NVRTC matrix for the selected Hugging Face GPU image.
- Select and pin a Rust binding only after checking its API, MSRV, license, runtime requirements, and maintenance status.
- Prove that the default crate still builds without `std`, CUDA libraries, or GPU hardware.
- Update the dependency-governance test to distinguish unconditional core dependencies from explicitly gated optional backend dependencies. Do not weaken the existing dependency check globally.

### G1 — Device resource model

- Add typed device errors and explicit device initialization.
- Account separately for host bytes, device persistent bytes, and device temporary/workspace bytes.
- Make allocation ownership and release behavior deterministic, including error paths.
- Define stream ownership, synchronization, and host/device transfer semantics.
- Do not use the host `Budget` as a proxy for VRAM accounting.

### G2 — Kernel vertical slice

Start with `matmul`, then add the operations needed by the current model graph. Keep kernel launch and device-buffer code behind the backend boundary. CPU operations remain unchanged and callable.

### G3 — CPU/GPU numerical parity

For every enabled operation:

- Use deterministic, fixed input fixtures covering small, irregular, and boundary shapes.
- Compare CPU and GPU outputs with documented absolute and relative tolerances.
- Check NaN/Inf behavior and error propagation.
- Validate backward gradients against the CPU path and finite-difference references where applicable.
- Record device model, driver, toolkit, binding version, kernel revision, and test parameters.

A test that was skipped because no GPU was available is `NOT_EXECUTED`, not passed.

### G4 — Performance and 1B feasibility

- Benchmark transfer, allocation, kernel, synchronization, and end-to-end operation time separately.
- Measure peak allocated VRAM, fragmentation, and temporary workspace.
- Run 1B allocation/forward/backward smoke tests only after the backend parity gate is green.
- Do not infer 1B feasibility from parameter-count arithmetic or a small-model benchmark.

## 6. CI and execution policy

Required non-GPU gates:

- Default `cargo test`, `cargo clippy`, `cargo fmt --check`.
- Bare-metal `no_std` build with the GPU feature disabled.
- Feature-gated CUDA compile check on a runner with the supported CUDA toolchain.
- Static checks ensuring core CPU semantics remain present and no second Tensor/autograd authority is added.

Required GPU gates:

- Manual or explicitly authorized GPU-runner workflow only.
- GPU hardware detection must be reported as `AVAILABLE` or `NOT_AVAILABLE`.
- No automatic paid cloud job from ordinary pull-request events.
- Numerical parity must be a required result before performance claims.
- CI green alone does not establish `E2E_VERIFIED` or `VERIFIED`.

## 7. Known blockers and non-goals

| Item | Status |
|---|---|
| CUDA binding/version selected | `OPEN` |
| Supported CUDA image/driver matrix | `OPEN` |
| Device allocator and VRAM budget | `NOT_IMPLEMENTED` |
| CUDA kernels | `NOT_IMPLEMENTED` |
| CPU/GPU parity tests | `NOT_IMPLEMENTED` |
| GPU CI runner | `NOT_CONFIGURED` |
| 1B GPU benchmark | `NOT_EXECUTED` |

This work item does not start Hugging Face Jobs, create Hub repositories, upload datasets or weights, change credentials, merge PR #72, or claim a trained model.

## 8. Acceptance criteria

AURORA-GPU-001 is not complete until all of the following are evidenced against an immutable commit:

1. Default `no_std` build and existing CPU tests remain green.
2. CUDA feature compiles against the documented supported runtime.
3. At least the initial `matmul` kernel runs on a real NVIDIA GPU.
4. CPU/GPU parity passes on deterministic fixtures with documented tolerances.
5. Device memory accounting and cleanup are tested, including failure paths.
6. Backward-path parity passes for the operations enabled for training.
7. GPU benchmark evidence records hardware and software provenance.
8. No paid 1B training or upload is triggered by this pull request.

Until these conditions are met, status remains `DESIGN_PROPOSED` or `IMPLEMENTED` for explicitly completed sub-gates only; it must not be reported as `CI_VERIFIED`, `E2E_VERIFIED`, or `VERIFIED`.

---

Agent-ID: ATC-AI-ARCH-001
Task-ID: AURORA-GPU-001
AI-Role: software-development
Validation: PENDING
