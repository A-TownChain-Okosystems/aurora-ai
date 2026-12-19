//! Optional CUDA driver boundary for Aurora.
//!
//! Tensor semantics, storage contracts, and autograd remain owned by
//! `atc-aurora-tensor`. This crate only probes/owns CUDA device resources.
//! The default feature set has no CUDA dependency enabled.
//!
//! Any future unsafe operation must remain in this adapter, use a narrowly
//! scoped unsafe block with a documented safety argument, and receive review.
//! The tensor core retains its crate-wide `#![forbid(unsafe_code)]`.

#![deny(unsafe_op_in_unsafe_fn)]

/// Reports whether this build includes the optional CUDA driver adapter.
#[cfg(feature = "cuda")]
pub const fn cuda_compiled() -> bool {
    true
}

/// Reports whether this build includes the optional CUDA driver adapter.
#[cfg(not(feature = "cuda"))]
pub const fn cuda_compiled() -> bool {
    false
}

/// Initialize the CUDA driver for the requested device ordinal.
///
/// This function is compile-tested in CI but is deliberately not invoked by
/// CI: a successful build does not prove that a CUDA driver or GPU is present.
#[cfg(feature = "cuda")]
pub fn initialize_device(ordinal: usize) -> Result<(), String> {
    let _context = cudarc::driver::CudaContext::new(ordinal).map_err(|error| error.to_string())?;
    Ok(())
}

/// Returns an explicit error when the adapter was built without CUDA support.
#[cfg(not(feature = "cuda"))]
pub fn initialize_device(_ordinal: usize) -> Result<(), String> {
    Err("atc-aurora-cuda was built without the `cuda` feature".to_owned())
}
