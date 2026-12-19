# AURORA-GPU-001 — CUDA Compatibility Assessment (G1)

| Field | Value |
|---|---|
| Work item | AURORA-GPU-001 / G1 |
| Status | `ASSESSMENT_COMPLETE / SPIKE_REQUIRED` |
| Branch | `feat/aurora-gpu-001-backend-contract` |
| Parent baseline | `263d5450a94ab31c3a55b42fe76bb43a92ac1957` |
| Assessment date | 2026-12-19 |
| Scope | Public technical documentation and repository inspection only |

## 1. Repository facts verified

At the assessment baseline, `modules/atc-aurora-tensor/Cargo.toml` declares edition 2021 and only `libm = "0.2"`. The crate root declares:

- `#![cfg_attr(not(test), no_std)]`
- `#![forbid(unsafe_code)]`
- `extern crate alloc`

The tensor crate therefore cannot directly contain a CUDA kernel launch path that requires an unsafe block without changing a deliberate safety invariant. An unconditional CUDA dependency would also compromise the minimal CPU/no_std consumer contract.

## 2. Candidate assessment

### Candidate A — cudarc 0.19.10

**Assessment: preferred host-side CUDA binding candidate; not yet approved for production integration.**

Public crate metadata and documentation indicate:

- Version `0.19.10`, edition 2021, MIT OR Apache-2.0.
- CUDA driver API and optional NVRTC, cuBLAS, cuBLASLt, NCCL, and related bindings.
- CUDA support matrix includes 12.0–12.9 and 13.0–13.4 (also 11.4–11.8).
- Dynamic loading is the documented default and can avoid requiring CUDA libraries at build time.
- Device context, stream, device slices, and host/device copy operations are represented by explicit API types.

Critical constraint: `LaunchArgs::launch` is declared `unsafe`. The current tensor crate's `forbid(unsafe_code)` means it must not invoke this API directly.

**Recommended boundary:** a narrowly scoped host adapter crate, tentatively `atc-aurora-cuda`, may contain the audited unsafe launch boundary and depend on the existing tensor crate's operation contract. It must not define a second Tensor, shape system, autograd graph, optimizer, or model. The tensor crate remains the sole owner of tensor semantics and CPU reference behavior. This is a proposed crate boundary, not a crate created by this assessment.

Before pinning cudarc, a spike must establish the exact feature set, CUDA version feature, MSRV, target support, dynamic loader behavior, and whether required NVRTC/cuBLAS calls compile on the pinned Hugging Face image. Public docs alone do not prove compatibility with the repository's Rust toolchain or runner.

### Candidate B — NVIDIA CUDA Rust (cuda-oxide / cutile-rs)

**Assessment: monitor; do not select for the first production backend yet.**

NVIDIA documents native Rust kernel authoring and a host runtime. However, NVIDIA's current project documentation explicitly labels CUDA Rust early-stage/research and warns of bugs, incomplete features, and API breakage. The September 2026 NVIDIA technical article likewise says both projects are early-stage and not production-ready. cuda-oxide currently requires a pinned custom toolchain; this creates additional reproducibility and CI maintenance risk.

This is strategically relevant to the native-Rust objective and should be re-evaluated at a later gate. It is not the lower-risk first implementation choice for the current training foundation.

### Candidate C — wgpu

**Assessment: viable safe-Rust portability alternative; not selected for the first NVIDIA-only milestone.**

wgpu is documented as a safe, cross-platform Rust API running over Vulkan, Metal, D3D12, OpenGL, and WebGPU. It avoids the specific CUDA kernel-launch unsafe boundary at the public API level and supports compute shaders, but requires a WGSL compute implementation and its own device/queue/buffer lifecycle.

It remains the preferred alternative if cross-vendor GPU support becomes a normative requirement. Choosing it now would optimize for portability that is not yet a stated first-milestone requirement, while adding a distinct shader execution toolchain.

## 3. Hugging Face runtime implications

Hugging Face Jobs define a job using a command, a container image, and a hardware flavor. GPU flavors are selected separately from the image. Hugging Face documentation examples show NVIDIA GPU flavors and CUDA-enabled container images, including a CUDA 12.4 development image.

The selected image must be pinned by immutable digest (or otherwise controlled immutable version) and must be inspected for:

- CUDA driver/runtime compatibility exposed by the host and image.
- CUDA toolkit and `nvcc` availability when compiling CUDA code.
- NVRTC availability if runtime compilation is selected.
- cuBLAS availability if GEMM is delegated to cuBLAS.
- GPU compute capability and the required PTX/cubin targets.
- Rust toolchain and linker compatibility.

A CUDA-enabled PyTorch image is not, by itself, proof that `nvcc`, NVRTC, or all CUDA development libraries are installed. Hugging Face's own image guide explicitly distinguishes framework images from images that include additional system tooling. No Hugging Face image or GPU flavor has been selected or launched in this assessment.

## 4. Decision and proposed implementation boundary

1. Keep `atc-aurora-tensor` unchanged as the no_std CPU semantic authority.
2. Define a backend-neutral operation boundary in the tensor crate only if needed by the existing API; do not introduce a parallel public Tensor type.
3. Put CUDA host runtime, device allocation, kernel launch, and the narrowly required unsafe code in a separate adapter crate (`atc-aurora-cuda`, proposed name).
4. Have the adapter consume the tensor crate's existing shapes, buffers, validation, and operation contracts.
5. Start with a CUDA/cuBLAS GEMM vertical slice using pinned CUDA 12.4 development tooling as a compatibility target for the spike; do not treat 12.4 as the final deployment pin until tested against the actual selected Hugging Face image and hardware.
6. Keep NVRTC/custom kernels as a subsequent step if cuBLAS does not cover the required operations or if custom kernels are justified by measured performance.
7. Do not select NVIDIA cuda-rust for production until its toolchain and API stability meet the project's release gate.
8. Keep wgpu as a future alternative for a concrete cross-vendor requirement.

## 5. G1 outcome

| Check | Result |
|---|---|
| Existing tensor crate safety/no_std constraints inspected | `CONFIRMED` |
| cudarc API and CUDA version range researched | `CANDIDATE_IDENTIFIED` |
| Direct cudarc use inside tensor crate | `REJECTED` (unsafe launch conflicts with forbid) |
| Separate dispatch-only adapter boundary | `PROPOSED` |
| NVIDIA CUDA Rust production readiness | `NOT_MET` |
| wgpu alternative assessed | `ASSESSED` |
| Exact HF image digest and GPU flavor | `NOT_SELECTED` |
| Rust MSRV/build compatibility spike | `NOT_EXECUTED` |
| Real GPU kernel test | `NOT_EXECUTED` |

G1 is complete as a documented architecture and candidate assessment only. It is not compile validation, GPU validation, or production backend approval. G2 implementation remains blocked on the compatibility spike and an immutable runner image decision.

## 6. Sources

- cudarc crate metadata and version: https://docs.rs/crate/cudarc/latest
- cudarc driver API and launch safety contract: https://docs.rs/cudarc/latest/cudarc/driver/safe/struct.LaunchArgs.html
- cudarc source manifest: https://github.com/chelsea0x3b/cudarc/blob/main/Cargo.toml
- NVIDIA CUDA Rust project status: https://nvidia.github.io/cuda-rust/
- NVIDIA CUDA Rust maturity statement: https://developer.nvidia.com/blog/introducing-cuda-rust-two-tracks-for-writing-gpu-kernels/
- wgpu API and backend model: https://docs.rs/wgpu/latest/wgpu/
- Hugging Face Jobs execution model: https://huggingface.co/docs/huggingface_hub/guides/jobs
- Hugging Face container image guidance: https://huggingface.co/docs/hub/jobs-images

---

Agent-ID: ATC-AI-ARCH-001
Task-ID: AURORA-GPU-001
AI-Role: software-development
Validation: DOCUMENTED_ONLY
