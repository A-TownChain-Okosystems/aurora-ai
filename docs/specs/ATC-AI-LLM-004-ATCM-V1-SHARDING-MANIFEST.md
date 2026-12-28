---
document_id: ATC-AI-LLM-004
title: ATCM v1 bounded tensor-payload sharding manifest
version: 0.1.0
status: proposed
owner: A-TownChain-Okosystems
created: 2026-12-20
updated: 2026-12-20
parent: ATC-AI-LLM-002 v1.x, ATC-AI-LLM-003 v1.0.0
layer: L2 (aurora-ai)
security_class: S3
evidence_gate: AURORA-001
---

# ATC-AI-LLM-004 — ATCM v1 + bounded tensor-payload sharding manifest

**Status: PROPOSED — architecture selected by owner; implementation and ratification remain open.**

## 1. Decision and compatibility boundary

The canonical model artifact remains ATCM v1. Its byte layout, parser behavior,
writer behavior, digest rules, tensor ordering, and hard limits are unchanged.
In particular, `MAX_TENSOR_BYTES = 1 GiB` remains normative for every ATCM v1
file. No v1 reader or writer may silently accept a larger data section.

A separate, versioned JSON manifest describes a model assembled from bounded
**raw tensor-payload shard files**. These shard files are not ATCM files and
must never be passed to the ATCM v1 reader. They contain only concatenated,
canonical tensor bytes (f32 little-endian, row-major), with offsets and lengths
described by the manifest. The manifest is the only authority that maps these
payload ranges to canonical tensor names and shapes.

This distinction is mandatory: the existing ATCM v1 parser requires the full
canonical tensor directory for the declared architecture. It cannot parse a
partial tensor subset as a valid ATCM v1 artifact. Naming each partial shard
`.atcm` or claiming it is an independently valid ATCM v1 file is prohibited.
No changes to ATCM v1 are needed to support the external payload assembly path.

## 2. Scope and non-goals

In scope:
- A deterministic, bounded manifest for one complete model tensor set.
- Multiple immutable raw payload shards, each at most 1 GiB.
- A canonical tensor directory with exact shape, dtype, layout, byte length,
  shard index, and byte range.
- SHA-256 integrity digest for every shard and for canonical manifest bytes.
- Validation before allocation, exact coverage, no overlaps, no gaps, and
  deterministic reconstruction order.
- A detached provenance/signature integration point compatible with K7.

Out of scope:
- Changing ATCM v1 or increasing any ATCM v1 limit.
- Compression, encryption, quantization, sparse tensors, partial models,
  tensor slicing, distributed training, optimizer state, or checkpoint state.
- Defining or replacing K7 keys, signatures, trust roots, or release policy.
- Treating a shard digest as an authenticity or trust anchor.

## 3. Fixed v0.1 limits

| Limit | Value | Rule |
|---|---:|---|
| Maximum shard bytes | 1,073,741,824 | Hard inclusive limit |
| Maximum shard count | 64 | Reject before allocating index structures |
| Maximum tensor count | 8,194 | Must also satisfy architecture-derived count |
| Maximum tensor bytes | 1,073,741,824 | One tensor must fit wholly in one shard |
| Maximum manifest bytes | 16 MiB | Enforce on raw bytes before JSON parsing |
| Maximum tensor rank | 2 | Matches ATCM v1 tensor model |
| Dtype | f32 | IEEE-754 little-endian only |
| Layout | row_major | Dense contiguous storage only |
| Hash | SHA-256 | Lowercase 64-character hexadecimal |

All integer fields are unsigned JSON integers. Reject fractional, negative,
exponent-form, string-encoded, or out-of-range values. Reject duplicate JSON
object keys. Reject unknown fields in v0.1.0. JSON is UTF-8 without BOM.

## 4. Manifest structure

The schema is `docs/schemas/atcm-sharding-manifest-v0.1.schema.json`.

Required top-level fields:
- `manifest_version`: exact string `1`.
- `model`: stable model identifier.
- `model_version`: immutable model version.
- `architecture`: normative architecture profile identifier and version,
  including all dimensions needed to derive the canonical tensor directory.
- `tensor_count`: exact expected number of canonical tensors.
- `total_tensor_bytes`: exact sum of all tensor payload bytes.
- `shard_count`: exact number of shard entries.
- `shards`: ordered shard records, each with a zero-based contiguous index,
  byte length, SHA-256 digest, and immutable relative path.
- `tensor_directory`: complete canonical tensor list. Each record identifies
  a tensor by canonical name, shape, dtype, layout, byte length, and one
  shard index plus offset/length within that shard.

The architecture profile must be sufficient to independently derive the
canonical tensor names, order, and shapes. A consumer must not trust the
manifest's tensor directory merely because it is internally self-consistent:
it must compare every entry against the canonical directory derived from the
approved architecture implementation/profile.

## 5. Canonical encoding and determinism

The semantic manifest is serialized as UTF-8 JSON using RFC 8785 JSON
Canonicalization Scheme (JCS). The digest is SHA-256 over those canonical
bytes, excluding any detached signature file. Producers must emit JCS bytes.
Consumers must reject a byte sequence that is not already canonical rather
than silently normalizing it before signature or digest verification.

Shard order is ascending by `index`, starting at zero with no gaps.
Tensor directory order is the canonical ATCM tensor order from ATC-AI-LLM-002
§5, not alphabetical order. Within each shard, tensor payload ranges are
packed contiguously in that same global tensor order. No padding is allowed.
The same model tensors and architecture must therefore produce byte-identical
shard payloads and canonical manifest bytes when using the same fixed shard
packing policy.

The packing policy is first-fit sequential in canonical tensor order:
append the next whole tensor to the current shard if it fits; otherwise close
the shard and begin the next one at offset zero. A tensor is never split.
The producer must fail if an individual tensor exceeds the shard limit or if
more than 64 shards are required.

## 6. Validation order — validate before allocation

A conforming reader performs these checks in order:

1. Check raw manifest byte length against 16 MiB; reject BOM and invalid UTF-8.
2. Parse strict JSON; reject duplicate keys, unknown fields, wrong types,
   integer overflow, and non-canonical JCS encoding.
3. Validate version and all global counts/limits before allocating vectors
   proportional to untrusted counts.
4. Derive the canonical architecture tensor directory from the trusted
   architecture implementation/profile; compare exact tensor count, names,
   order, ranks, dimensions, dtype, layout, and expected byte lengths.
5. Validate shard indexes are exactly `0..shard_count-1`; validate each
   shard byte length is positive and no greater than 1 GiB; validate total
   shard count and declared aggregate sizes with checked arithmetic.
6. Validate every tensor range: positive length; length equals shape product
   times four; range lies within its referenced shard; no overlap; no gap;
   and each shard is exactly covered by its assigned tensor ranges.
7. Validate every canonical tensor occurs exactly once. No missing tensor,
   duplicate tensor name, duplicate range, alias, or unreferenced payload
   bytes are permitted.
8. Read one shard at a time under an explicit caller-provided memory budget.
   Verify exact file length and SHA-256 before exposing its bytes to tensor
   reconstruction. Do not allocate based solely on a manifest declaration.
9. Verify the detached manifest digest/signature and external trust anchor
   according to the selected K7 profile before treating the assembled model
   as an authenticated release. A self-declared digest is integrity only.

A failure at any stage aborts the entire assembly. Partial model state must
not escape to callers as a successfully loaded model.

## 7. Integrity, provenance, and trust

Each shard has a SHA-256 digest over its exact raw bytes. The manifest digest
is SHA-256 over the exact JCS canonical manifest bytes. These digests detect
accidental or post-publication byte changes; they do not prove origin.

The manifest must be bound to the model's architecture/profile version and
the canonical tensor directory. A detached signature must use the existing
K7 trust model and domain separation; this contract does not invent a new
key, signature algorithm, key role, or trust root. The exact signature
envelope and domain string must be ratified with K7 before release use.

Paths are relative, normalized, and confined to the artifact root. Absolute
paths, drive prefixes, URI schemes, parent traversal, empty path segments,
backslashes, symlinks escaping the root, and duplicate normalized paths are
rejected. Shard paths are immutable content-addressed names containing the
full lowercase SHA-256 digest.

## 8. Required adversarial tests

The implementation must include tests for at least:

- Manifest size over limit, invalid UTF-8, BOM, duplicate keys, unknown fields,
  non-canonical JSON, and wrong JSON scalar types.
- Zero, negative, fractional, exponent-form, overflowing, and excessively
  large counts/lengths.
- Shard count above 64; shard size above 1 GiB; tensor above 1 GiB.
- Missing, duplicated, reordered, or unknown canonical tensor names.
- Wrong tensor rank/shape/dtype/layout and byte-length mismatch.
- Missing shard, extra shard, duplicate shard index, index gap, duplicate path.
- Offset overflow, range outside shard, overlapping ranges, gaps, unreferenced
  bytes, and non-contiguous packing.
- Shard digest mismatch, manifest digest mismatch, invalid/missing external
  trust anchor, invalid signature, and rollback to an older manifest.
- Checked arithmetic at all aggregate and offset calculations.
- Allocation-budget exhaustion and proof that rejection happens before
  untrusted large allocation.
- Deterministic output: repeated serialization and packing produce identical
  shard bytes and canonical manifest bytes.

Tests must use small synthetic tensor fixtures for routine CI. The 1B profile
must be covered by allocation-free directory/size-plan tests; no test may
allocate the full 4.1 GB model merely to verify the plan.

## 9. Compatibility and migration

- Existing ATCM v1 artifacts remain byte-for-byte compatible.
- Existing ATCM v1 readers and writers remain unchanged.
- Ref-1 continues to use ordinary single-file ATCM v1.
- The Aurora-LLM-1B profile uses this external sharding manifest plus raw
  tensor-payload shards; it is not represented as one oversized ATCM v1 file.
- A future full ATCM v1 export is not possible under the existing 1 GiB cap.
  Any need for a monolithic export requires a separate owner-ratified format
  decision; this contract does not authorize ATCM v2.

## 10. Implementation gate and status

This document is an architecture contract proposal, not evidence of a working
reader, writer, schema validator, signature verifier, or release pipeline.
Implementation must be isolated behind a new module/crate and must not modify
ATCM v1 reader/writer behavior. Required evidence includes schema validation,
unit and adversarial tests, deterministic fixture comparison, resource-budget
tests, and CI on the exact PR head.

G0 remains BLOCKED until the complete sharded tensor payload can be written,
read, validated, reconstructed, and round-tripped under the stated limits.
A manifest-only implementation does not close G0.
