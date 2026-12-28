# Aurora Dataset and Run Manifest v1.0.0

**Status: DRAFT / NOT RATIFIED.** These schemas define evidence records; they do not authorize dataset publication, remote execution, model release, or signing.

## Files
- `aurora-dataset-manifest.schema.json`: immutable dataset source, licensing, provenance, split counts, preprocessing, digest, and governance decisions.
- `aurora-run-manifest.schema.json`: exact source/model/tokenizer/dataset pins, training configuration, toolchain, compute limits, checkpoint/resume state, evaluation result, and terminal outcome.

## Canonicalization and digest
The JSON documents are transport representations, not new cryptographic authorities. Before hashing, serialize with a pinned canonical JSON procedure (RFC 8785 JCS) and hash through the existing `atc-aurora-digest` implementation under AD-FT1. The schema's `ATC-AI-DIGEST-001/SHA-256` identifier is a reference to that SSOT, not permission to add a second SHA-256 implementation.

## Admission rules
1. Reject mutable-only dataset or tokenizer references. Require immutable commit/revision IDs and content digests.
2. Reject a dataset unless license, permitted use, PII screening, sensitive-data review, and approval are all `passed/approved`.
3. Require train/evaluation split separation and record deduplication and leakage checks. A `not_run` result blocks admission.
4. Bind every run to the exact Git commit and tree, model profile, tokenizer, dataset-manifest digest, toolchain, and resource limits.
5. A resumable checkpoint must contain ATCM weights plus the complete `AURST001` optimizer/trainer state. Weights-only exports are not resumable.
6. Record provider/device/driver/runtime, but never put credentials, tokens, private keys, signed URLs, or secret environment values in either manifest.
7. A remote job is untrusted. Recompute and verify all returned artifact and manifest digests locally before accepting output.
8. G4 evaluation must reference a pinned suite revision and immutable result digest. Missing tests are `not_run`, not passed.
9. G5 release requires independent ATCM validation and K7/AD-FT1 authorization. Hub upload or job success is not a release event.

## G0 reconciliation findings
- Native trainer is `modules/atc-aurora-train`; it delegates tensor/autograd/model/digest ownership to existing crates and contains no second tensor or hash implementation.
- Existing checkpoint is an in-memory pair: ATCM model bytes plus `AURST001` state. Restore validates the model digest anchor and state digest, and checks step/token counters.
- Native training is deterministic and currently has no persisted storage, dataset loader, scheduler, or remote job lifecycle. These are adapters/extensions, not reasons to replace the trainer.
- Current P4 evidence (15 local tests) does not establish full-scale Ref-1 training, GPU execution, distributed resume, G4 quality/safety, or G5 release provenance.
- ATCM document says its format is specified while implementation status in the spec is not fully reconciled with current code; verify implementation against exact ATCM contract and K7 before claiming release evidence.
