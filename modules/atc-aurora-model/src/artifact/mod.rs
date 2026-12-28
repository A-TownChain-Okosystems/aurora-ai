//! Artefaktvertrag ATCM v1 and its bounded raw-payload sharding adapter.

pub mod read;
pub mod sha256;
pub mod write;
pub mod sharding;

#[cfg(test)]
mod tests;

pub use read::{read, Artifact, ReadOptions, TensorDesc, TrustAnchor};
pub use sha256::Sha256;
pub use write::write;
pub use sharding::{
    validate_manifest_json, verify_shard, ShardingError, ValidatedManifest, VerifiedShard,
    MAX_MANIFEST_BYTES, MAX_SHARDS, MAX_SHARD_BYTES,
};
