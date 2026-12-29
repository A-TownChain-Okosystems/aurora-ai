//! Bounded raw tensor-payload sharding for ATCM v1.
//!
//! Shards are raw canonical tensor bytes, never partial ATCM files. This module
//! leaves the ATCM v1 reader/writer and byte format unchanged. It validates a
//! manifest against the canonical model directory and exposes shard bytes only
//! after exact length and AD-FT1 digest verification.

use core::marker::PhantomData;
use serde::de::{self, SeqAccess, Visitor};
use serde::Deserialize;

use super::read::expected_dims;
use super::{expected_name, tensor_count_for, MAX_DIM, MAX_ELEMENTS, MAX_TENSORS};
use crate::config::Config;

pub const MAX_SHARD_BYTES: u64 = 1 << 30;
pub const MAX_SHARDS: usize = 64;
pub const MAX_MANIFEST_BYTES: usize = 16 * 1024 * 1024;
const DTYPE: &str = "f32_le";
const LAYOUT: &str = "row_major";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShardingError {
    ManifestTooLarge,
    InvalidUtf8,
    BomNotAllowed,
    InvalidJson,
    NonCanonicalJson,
    UnsupportedVersion,
    InvalidModel,
    InvalidArchitecture,
    InvalidCount,
    InvalidShard,
    InvalidPath,
    InvalidTensor { index: usize },
    InvalidPacking { index: usize },
    ArithmeticOverflow,
    DigestMismatch { index: usize },
    ShardLengthMismatch { index: usize },
    TensorIndexOutOfRange,
    WrongShard,
    ManifestMismatch,
    InvalidShardRange,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Architecture {
    profile_id: String,
    profile_version: String,
    d_model: u32,
    n_layers: u32,
    n_heads: u32,
    n_kv_heads: u32,
    d_head: u32,
    d_ff: u32,
    vocab: u32,
    max_seq: u32,
    tied_embedding: bool,
    dtype: String,
    layout: String,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Shard {
    index: u64,
    path: String,
    byte_length: u64,
    sha256: String,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct TensorEntry {
    name: String,
    rank: u8,
    shape: BoundedVec<u32, 2>,
    dtype: String,
    layout: String,
    byte_length: u64,
    shard_index: u64,
    offset: u64,
    length: u64,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Manifest {
    manifest_version: String,
    model: String,
    model_version: String,
    architecture: Architecture,
    tensor_count: u64,
    total_tensor_bytes: u64,
    shard_count: u64,
    shards: BoundedVec<Shard, 64>,
    tensor_directory: BoundedVec<TensorEntry, 8194>,
}

// Never trust an attacker-controlled sequence size_hint for allocation.
#[derive(Debug, PartialEq, Eq)]
struct BoundedVec<T, const LIMIT: usize>(Vec<T>);

impl<T, const LIMIT: usize> BoundedVec<T, LIMIT> {
    fn as_slice(&self) -> &[T] {
        &self.0
    }
}

impl<'de, T: Deserialize<'de>, const LIMIT: usize> Deserialize<'de> for BoundedVec<T, LIMIT> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BoundedVisitor<T, const LIMIT: usize>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>, const LIMIT: usize> Visitor<'de> for BoundedVisitor<T, LIMIT> {
            type Value = BoundedVec<T, LIMIT>;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(f, "an array with at most {LIMIT} entries")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut values = Vec::new();
                while let Some(value) = seq.next_element()? {
                    if values.len() == LIMIT {
                        return Err(de::Error::custom("array exceeds fixed protocol limit"));
                    }
                    values.push(value);
                }
                Ok(BoundedVec(values))
            }
        }
        deserializer.deserialize_seq(BoundedVisitor::<T, LIMIT>(PhantomData))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ValidatedManifest {
    manifest: Manifest,
    digest: [u8; 32],
}

impl ValidatedManifest {
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn shard_count(&self) -> usize {
        self.manifest.shards.as_slice().len()
    }
    pub fn tensor_count(&self) -> usize {
        self.manifest.tensor_directory.as_slice().len()
    }
    pub fn total_tensor_bytes(&self) -> u64 {
        self.manifest.total_tensor_bytes
    }
}

fn parse_hex_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn expected_rank(name: &str) -> u8 {
    if name == "final_norm" || name.ends_with("_norm") {
        1
    } else {
        2
    }
}

/// Parse and validate strict RFC-8785-compatible canonical JSON against a
/// caller-selected, already-approved model configuration and profile version.
/// This validates integrity metadata only; it does not authenticate K7 provenance.
pub fn validate_manifest_json(
    bytes: &[u8],
    expected_model: &str,
    expected_model_version: &str,
    expected_profile_id: &str,
    expected_profile_version: &str,
    cfg: &Config,
) -> Result<ValidatedManifest, ShardingError> {
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(ShardingError::ManifestTooLarge);
    }
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(ShardingError::BomNotAllowed);
    }
    core::str::from_utf8(bytes).map_err(|_| ShardingError::InvalidUtf8)?;
    // Typed deserialization rejects duplicate struct keys, unknown fields,
    // wrong scalar types and out-of-range unsigned integers. BoundedVec caps
    // attacker-controlled arrays before growing their backing vectors.
    let manifest: Manifest =
        serde_json::from_slice(bytes).map_err(|_| ShardingError::InvalidJson)?;
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| ShardingError::InvalidJson)?;
    let canonical = serde_json::to_vec(&value).map_err(|_| ShardingError::InvalidJson)?;
    if canonical != bytes {
        return Err(ShardingError::NonCanonicalJson);
    }

    if manifest.manifest_version != "1" {
        return Err(ShardingError::UnsupportedVersion);
    }
    if manifest.model != expected_model || manifest.model_version != expected_model_version {
        return Err(ShardingError::InvalidModel);
    }
    cfg.validate()
        .map_err(|_| ShardingError::InvalidArchitecture)?;
    let a = &manifest.architecture;
    if a.profile_id != expected_profile_id
        || a.profile_version != expected_profile_version
        || a.d_model != cfg.d_model as u32
        || a.n_layers != cfg.n_layers as u32
        || a.n_heads != cfg.n_heads as u32
        || a.n_kv_heads != cfg.n_kv_heads as u32
        || a.d_head != cfg.d_head as u32
        || a.d_ff != cfg.d_ff as u32
        || a.vocab != cfg.vocab as u32
        || a.max_seq != cfg.max_seq as u32
        || a.tied_embedding != cfg.tied_embedding
        || a.dtype != DTYPE
        || a.layout != LAYOUT
    {
        return Err(ShardingError::InvalidArchitecture);
    }

    let expected_count = tensor_count_for(cfg.n_layers, cfg.tied_embedding);
    if expected_count > MAX_TENSORS
        || manifest.tensor_count != expected_count as u64
        || manifest.tensor_directory.as_slice().len() != expected_count
        || manifest.shard_count == 0
        || manifest.shard_count > MAX_SHARDS as u64
        || manifest.shards.as_slice().len() != manifest.shard_count as usize
    {
        return Err(ShardingError::InvalidCount);
    }

    let shards = manifest.shards.as_slice();
    for (index, shard) in shards.iter().enumerate() {
        if shard.index != index as u64
            || shard.byte_length == 0
            || shard.byte_length > MAX_SHARD_BYTES
            || !parse_hex_digest(&shard.sha256)
            || shard.path != format!("shards/{}.bin", shard.sha256)
        {
            return Err(ShardingError::InvalidShard);
        }
        if shards[..index]
            .iter()
            .any(|previous| previous.path == shard.path)
        {
            return Err(ShardingError::InvalidPath);
        }
    }

    let mut total = 0u64;
    let mut current_shard = 0usize;
    let mut current_offset = 0u64;
    for (index, entry) in manifest.tensor_directory.as_slice().iter().enumerate() {
        let mut name_buf = [0u8; 32];
        let name_len = expected_name(index, cfg.tied_embedding, cfg.n_layers, &mut name_buf)
            .ok_or(ShardingError::InvalidTensor { index })?;
        let name = core::str::from_utf8(&name_buf[..name_len])
            .map_err(|_| ShardingError::InvalidTensor { index })?;
        let (dim0, dim1) = expected_dims(cfg, index);
        let rank = expected_rank(name);
        let expected_shape = if rank == 1 {
            [dim0, 0]
        } else {
            [dim0, dim1]
        };
        let expected_shape = if rank == 1 {
            &expected_shape[..1]
        } else {
            &expected_shape[..]
        };
        let expected_bytes = (dim0 as u64)
            .checked_mul(dim1 as u64)
            .and_then(|v| v.checked_mul(4))
            .ok_or(ShardingError::ArithmeticOverflow)?;
        if dim0 == 0
            || dim1 == 0
            || dim0 > MAX_DIM
            || dim1 > MAX_DIM
            || expected_bytes / 4 > MAX_ELEMENTS
            || entry.name != name
            || entry.rank != rank
            || entry.shape.as_slice() != expected_shape
            || entry.dtype != DTYPE
            || entry.layout != LAYOUT
            || entry.byte_length != expected_bytes
            || entry.length != expected_bytes
            || expected_bytes == 0
            || expected_bytes > MAX_SHARD_BYTES
        {
            return Err(ShardingError::InvalidTensor { index });
        }

        // First-fit sequential packing: a tensor is never split and each shard
        // is exactly filled by contiguous canonical tensor ranges.
        if current_offset
            .checked_add(expected_bytes)
            .ok_or(ShardingError::ArithmeticOverflow)?
            > MAX_SHARD_BYTES
        {
            if current_offset == 0 {
                return Err(ShardingError::InvalidPacking { index });
            }
            if shards.get(current_shard).map(|s| s.byte_length) != Some(current_offset) {
                return Err(ShardingError::InvalidPacking { index });
            }
            current_shard += 1;
            current_offset = 0;
        }
        if entry.shard_index != current_shard as u64 || entry.offset != current_offset {
            return Err(ShardingError::InvalidPacking { index });
        }
        current_offset = current_offset
            .checked_add(expected_bytes)
            .ok_or(ShardingError::ArithmeticOverflow)?;
        total = total
            .checked_add(expected_bytes)
            .ok_or(ShardingError::ArithmeticOverflow)?;
    }
    if shards.get(current_shard).map(|s| s.byte_length) != Some(current_offset)
        || current_shard + 1 != shards.len()
        || total != manifest.total_tensor_bytes
        || shards
            .iter()
            .try_fold(0u64, |sum, s| sum.checked_add(s.byte_length))
            != Some(total)
    {
        return Err(ShardingError::InvalidPacking {
            index: manifest.tensor_directory.as_slice().len(),
        });
    }

    Ok(ValidatedManifest {
        manifest,
        digest: atc_aurora_digest::digest(bytes),
    })
}

/// A shard whose exact size and AD-FT1 SHA-256 digest have been checked.
#[derive(Debug, PartialEq, Eq)]
pub struct VerifiedShard<'a> {
    index: usize,
    bytes: &'a [u8],
    manifest_digest: [u8; 32],
}

impl<'a> VerifiedShard<'a> {
    pub fn index(&self) -> usize {
        self.index
    }

    /// Borrow one tensor range only when it belongs to this verified shard.
    /// No full-model buffer or hidden allocation is performed.
    pub fn tensor_bytes<'m>(
        &self,
        manifest: &'m ValidatedManifest,
        tensor_index: usize,
    ) -> Result<&'a [u8], ShardingError> {
        if self.manifest_digest != manifest.digest {
            return Err(ShardingError::ManifestMismatch);
        }
        let entry = manifest
            .manifest
            .tensor_directory
            .as_slice()
            .get(tensor_index)
            .ok_or(ShardingError::TensorIndexOutOfRange)?;
        if entry.shard_index != self.index as u64 {
            return Err(ShardingError::WrongShard);
        }
        let start = usize::try_from(entry.offset).map_err(|_| ShardingError::InvalidShardRange)?;
        let len = usize::try_from(entry.length).map_err(|_| ShardingError::InvalidShardRange)?;
        let end = start
            .checked_add(len)
            .ok_or(ShardingError::ArithmeticOverflow)?;
        self.bytes
            .get(start..end)
            .ok_or(ShardingError::InvalidShardRange)
    }
}

/// Verify a shard before exposing any of its tensor payload bytes.
pub fn verify_shard<'a>(
    manifest: &ValidatedManifest,
    index: usize,
    bytes: &'a [u8],
) -> Result<VerifiedShard<'a>, ShardingError> {
    let shard = manifest
        .manifest
        .shards
        .as_slice()
        .get(index)
        .ok_or(ShardingError::InvalidShard)?;
    if bytes.len() as u64 != shard.byte_length {
        return Err(ShardingError::ShardLengthMismatch { index });
    }
    let actual = atc_aurora_digest::hex(&atc_aurora_digest::digest(bytes));
    if actual != shard.sha256 {
        return Err(ShardingError::DigestMismatch { index });
    }
    Ok(VerifiedShard {
        index,
        bytes,
        manifest_digest: manifest.digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn cfg() -> Config {
        Config {
            d_model: 16,
            n_layers: 2,
            n_heads: 4,
            n_kv_heads: 2,
            d_head: 4,
            d_ff: 32,
            vocab: 32,
            max_seq: 8,
            tied_embedding: true,
        }
    }

    fn fixture() -> (Vec<u8>, Vec<u8>) {
        let cfg = cfg();
        let mut directory = Vec::new();
        let mut payload = Vec::new();
        for index in 0..tensor_count_for(cfg.n_layers, cfg.tied_embedding) {
            let mut name_buf = [0u8; 32];
            let n = expected_name(index, cfg.tied_embedding, cfg.n_layers, &mut name_buf).unwrap();
            let name = core::str::from_utf8(&name_buf[..n]).unwrap();
            let (d0, d1) = expected_dims(&cfg, index);
            let rank = expected_rank(name);
            let len = (d0 as u64) * (d1 as u64) * 4;
            directory.push(json!({
                "name": name, "rank": rank,
                "shape": if rank == 1 { json!([d0]) } else { json!([d0,d1]) },
                "dtype": DTYPE, "layout": LAYOUT,
                "byte_length": len, "shard_index": 0,
                "offset": payload.len() as u64, "length": len
            }));
            payload.resize(payload.len() + len as usize, 0);
        }
        let digest = atc_aurora_digest::hex(&atc_aurora_digest::digest(&payload));
        let manifest = json!({
            "manifest_version": "1",
            "model": "aurora-llm-1b",
            "model_version": "1.0.0",
            "architecture": {
                "profile_id": "test-profile", "profile_version": "1",
                "d_model": cfg.d_model, "n_layers": cfg.n_layers,
                "n_heads": cfg.n_heads, "n_kv_heads": cfg.n_kv_heads,
                "d_head": cfg.d_head, "d_ff": cfg.d_ff, "vocab": cfg.vocab,
                "max_seq": cfg.max_seq, "tied_embedding": cfg.tied_embedding,
                "dtype": DTYPE, "layout": LAYOUT
            },
            "tensor_count": directory.len(),
            "total_tensor_bytes": payload.len(),
            "shard_count": 1,
            "shards": [{
                "index": 0, "path": format!("shards/{digest}.bin"),
                "byte_length": payload.len(), "sha256": digest
            }],
            "tensor_directory": directory
        });
        (serde_json::to_vec(&manifest).unwrap(), payload)
    }

    fn validate(bytes: &[u8]) -> Result<ValidatedManifest, ShardingError> {
        validate_manifest_json(bytes, "aurora-llm-1b", "1.0.0", "test-profile", "1", &cfg())
    }

    #[test]
    fn canonical_small_fixture_validates_and_shard_is_verified_before_borrow() {
        let (bytes, payload) = fixture();
        let manifest = validate(&bytes).unwrap();
        assert_eq!(manifest.tensor_count(), tensor_count_for(2, true));
        assert_eq!(manifest.shard_count(), 1);
        let shard = verify_shard(&manifest, 0, &payload).unwrap();
        assert_eq!(shard.tensor_bytes(&manifest, 0).unwrap().len(), 32 * 16 * 4);
    }

    #[test]
    fn rejects_noncanonical_json() {
        let (bytes, _) = fixture();
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        let pretty = serde_json::to_vec_pretty(&value).unwrap();
        assert_eq!(validate(&pretty), Err(ShardingError::NonCanonicalJson));
    }

    #[test]
    fn rejects_duplicate_json_keys() {
        let (bytes, _) = fixture();
        let text = core::str::from_utf8(&bytes).unwrap();
        let duplicate = text.replacen(
            "\"manifest_version\":\"1\"",
            "\"manifest_version\":\"1\",\"manifest_version\":\"1\"",
            1,
        );
        assert_eq!(
            validate(duplicate.as_bytes()),
            Err(ShardingError::InvalidJson)
        );
    }

    #[test]
    fn rejects_unknown_fields() {
        let (bytes, _) = fixture();
        let mut value: Value = serde_json::from_slice(&bytes).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .insert("unexpected".into(), json!(true));
        let changed = serde_json::to_vec(&value).unwrap();
        assert_eq!(validate(&changed), Err(ShardingError::InvalidJson));
    }

    #[test]
    fn rejects_wrong_canonical_tensor_shape() {
        let (bytes, _) = fixture();
        let mut value: Value = serde_json::from_slice(&bytes).unwrap();
        value["tensor_directory"][0]["shape"] = json!([1, 512]);
        let changed = serde_json::to_vec(&value).unwrap();
        assert!(matches!(
            validate(&changed),
            Err(ShardingError::InvalidTensor { index: 0 })
        ));
    }

    #[test]
    fn rejects_noncontiguous_or_overlapping_ranges() {
        let (bytes, _) = fixture();
        let mut value: Value = serde_json::from_slice(&bytes).unwrap();
        value["tensor_directory"][1]["offset"] = json!(0);
        let changed = serde_json::to_vec(&value).unwrap();
        assert!(matches!(
            validate(&changed),
            Err(ShardingError::InvalidPacking { index: 1 })
        ));
    }

    #[test]
    fn rejects_shard_digest_mismatch_and_wrong_length() {
        let (bytes, payload) = fixture();
        let manifest = validate(&bytes).unwrap();
        let mut changed = payload.clone();
        changed[0] = 1;
        assert_eq!(
            verify_shard(&manifest, 0, &changed),
            Err(ShardingError::DigestMismatch { index: 0 })
        );
        assert_eq!(
            verify_shard(&manifest, 0, &payload[..payload.len() - 1]),
            Err(ShardingError::ShardLengthMismatch { index: 0 })
        );
    }

    #[test]
    fn verified_shard_is_bound_to_the_manifest_that_was_checked() {
        let (bytes, payload) = fixture();
        let manifest = validate(&bytes).unwrap();
        let shard = verify_shard(&manifest, 0, &payload).unwrap();

        let mut value: Value = serde_json::from_slice(&bytes).unwrap();
        value["model_version"] = json!("1.0.1");
        let other_bytes = serde_json::to_vec(&value).unwrap();
        let other = validate_manifest_json(
            &other_bytes,
            "aurora-llm-1b",
            "1.0.1",
            "test-profile",
            "1",
            &cfg(),
        )
        .unwrap();

        assert_eq!(
            shard.tensor_bytes(&other, 0),
            Err(ShardingError::ManifestMismatch)
        );
    }

    #[test]
    fn rejects_bom_and_oversized_manifest_before_json_parse() {
        assert_eq!(
            validate(&[0xEF, 0xBB, 0xBF]),
            Err(ShardingError::BomNotAllowed)
        );
        assert_eq!(
            validate(&vec![b' '; MAX_MANIFEST_BYTES + 1]),
            Err(ShardingError::ManifestTooLarge)
        );
    }
}
