# atc-aurora-cuda

Status: **G1b compile spike — pending CI validation; not production-approved.**

This crate is the only planned CUDA driver boundary for Aurora. It depends on
`atc-aurora-tensor`; it does not implement tensors, operators, autograd,
optimizers, model layers, or CPU fallbacks.

## Build modes

- Default features: no CUDA dependency is enabled.
- `--features cuda`: enables the exact-pinned `cudarc = 0.19.10` driver
  integration with dynamic loading and CUDA 12.4 bindings.
- The adapter and tensor core both forbid unsafe Rust in this spike. Kernel
  launch is intentionally out of scope; if a future launch path requires
  unsafe code, it must be reviewed and isolated here without weakening the
  tensor core's `#![forbid(unsafe_code)]`.

## Local compile checks

```sh
cargo check --manifest-path modules/atc-aurora-tensor/Cargo.toml
cargo check --manifest-path modules/atc-aurora-cuda/Cargo.toml
cargo check --manifest-path modules/atc-aurora-cuda/Cargo.toml --features cuda
```

The CUDA-feature check uses cudarc's dynamic-loading mode and should not need
CUDA libraries at link time. It still requires successful dependency resolution
and compilation; this repository's CI result is the evidence for that claim.

## Explicit non-claims

A successful `cargo check` proves compile-time API compatibility only. It
does not prove driver availability, device initialization, memory allocation,
kernel execution, GEMM correctness, CPU/GPU parity, or performance. CI never
calls `initialize_device` and never requests a GPU runner.

No CUDA kernel, cuBLAS operation, NVRTC program, Hugging Face Job, image pin,
GPU hardware selection, model upload, or training run is part of this spike.
