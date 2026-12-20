---
document_id: AURORA-TRAINING-001
title: Aurora Training and Hugging Face Interoperability Contract
version: 0.1.0
status: draft
owner: A-TownChain-Okosystems
created: 2026-12-20
updated: 2026-12-20
layer: L2 (aurora-ai)
security_class: S3
evidence_gate: AURORA-001
---

# AURORA-TRAINING-001 — Training and Hugging Face Interoperability Contract

**Status: DRAFT / NOT RATIFIED / NOT IMPLEMENTED.** This document defines an integration boundary and acceptance gates. It does not authorize implementation, model release, training-data publication, or changes to the canonical model architecture.

## 1. Purpose and scope

Define how Aurora may interoperate with Hugging Face Hub and optional external training infrastructure without transferring architectural, implementation, artifact, or release authority away from Aurora.

The contract covers:
- model and dataset repository interoperability;
- optional remote compute/job orchestration;
- native Aurora training and controlled adapter-based experiments;
- run manifests, checkpoint integrity, evaluation, and provenance;
- staged acceptance gates G0–G5.

It does not specify a new tensor engine, model implementation, tokenizer, optimizer, training runtime, registry, or release authority.

## 2. Normative ownership and SSOT

| Concern | Canonical authority | External role |
|---|---|---|
| Model architecture and parameter profile | Aurora foundation-model specification and canonical Aurora model crates | Hub may mirror released artifacts and metadata |
| Tensor operations and autograd | Existing native Aurora tensor/model implementation | No replacement |
| Native training engine and state | `modules/atc-aurora-train` | External frameworks may be used only in isolated, explicitly approved experiments |
| Tokenizer | Canonical Aurora tokenizer crate and tokenizer artifact contract | Hub may transport an exact compatible artifact |
| Digest | `atc-aurora-digest` / ATC-AI-DIGEST-001 | External digests are inputs to verification, not a second authority |
| Artifact format | ATC-AI-LLM-002 (ATCM) | Hub storage is non-authoritative |
| Artifact provenance and release signatures | ATC-AI-LLM-003 / K7 and AD-FT1 | Hub identity or upload status is not release authorization |
| Compute backend | Aurora compute-backend contract and authorized GlobusOS interfaces | Remote GPU providers are optional execution infrastructure |

No Hugging Face repository, account, model card, job result, framework checkpoint, or provider status may override an Aurora-owned contract or release decision.

## 3. Existing native baseline

The existing P4 training chain is the baseline and must be reconciled before any extension:

```text
Aurora tokenizer → native model/forward graph → autograd
 → native optimizer/trainer → evaluation → checkpoint/registry
 → native inference path
```

The canonical training implementation is `modules/atc-aurora-train`. Existing architecture decisions, including AD-P4, remain in force.

The foundation-model specification explicitly requires an independently developed Aurora model and prohibits mandatory external AI-framework dependencies in the production path. Therefore:

1. TRL, Transformers Trainer, Axolotl, Unsloth, PEFT, PyTorch, and similar stacks are not production dependencies by virtue of this contract.
2. An external framework may be evaluated only behind an isolated adapter/experiment boundary and only after architecture, numerical, license, and artifact compatibility review.
3. No external base-model weights, tokenizer, architecture, or remote model code may silently become part of Aurora.
4. A compile, successful remote job, falling loss, or uploaded checkpoint is not proof of model quality or release readiness.

## 4. Hugging Face interoperability boundary

### 4.1 Hub repositories

Hub repositories are optional transport and collaboration endpoints for:
- approved, license-cleared datasets;
- explicitly approved base/reference artifacts where permitted by Aurora's architecture policy;
- Aurora-produced experiment outputs and release artifacts;
- model cards, dataset cards, and non-secret run metadata.

Every referenced object must be pinned by immutable revision/commit and cryptographic digest. Mutable tags such as `main` or `latest` are discovery conveniences only and are not sufficient provenance.

### 4.2 Compute and Jobs

Hugging Face Jobs or another GPU provider may execute an approved, reproducible workload. Remote compute is an untrusted execution environment until its outputs have been independently validated.

Requirements:
- explicit resource, wall-clock, storage, and cost limits;
- pinned container/image, source revision, dependencies, and job configuration;
- checkpoint cadence and resumability where supported;
- cancellation and timeout behavior;
- no secrets in logs, artifacts, command lines, or manifests;
- least-privilege, short-lived credentials where supported;
- output retrieval followed by local digest, schema, compatibility, and provenance verification.

Remote execution does not gain access to Aurora release keys. `HF_TOKEN` and provider credentials must be injected through a supported secret mechanism and must never be committed or embedded in artifacts.

### 4.3 No remote-code trust

Remote repository code, custom model code, training scripts, dataset loaders, and serialized executable objects must not be executed merely because they are hosted on Hugging Face. Any required code must be reviewed, pinned, and admitted through the repository's normal dependency and security gates. Prefer non-executable data formats and safe loading modes.

## 5. Training stages and status discipline

| Stage | Intended use | Contract status |
|---|---|---|
| Pre-training | Native Aurora weight initialization and large-scale training | Capability/scale evidence required; not implied by P4 unit tests |
| SFT | Supervised domain and instruction adaptation | Planned extension; data and native trainer compatibility required |
| LoRA / QLoRA | Parameter-efficient experiments | Optional experiment method; not a new model SSOT |
| DPO / KTO | Preference optimization | Planned; objective, data schema, and native compatibility required |
| GRPO | Verifiable reward-based post-training | Planned; reward isolation and adversarial validation required |
| Evaluation | Quality, safety, determinism, and regression assessment | Mandatory gate for every candidate |

LoRA/QLoRA are parameter-efficient adaptation methods, not training stages in themselves. An adapter is not a standalone released Aurora model. Adapter merge, quantization, or conversion must preserve an auditable parent-model relationship and pass the artifact contract.

## 6. Dataset governance

A dataset cannot enter an approved training run until its manifest records:
- immutable source and revision;
- license and permitted use;
- collection/creation provenance;
- schema and chat-template version, if applicable;
- language, task, and split definitions;
- deduplication method and leakage checks;
- PII and sensitive-data screening outcome;
- filtering, transformation, and preprocessing code revision;
- content digest and record counts.

Reject datasets with unknown or incompatible licensing, unresolved personal-data exposure, malformed records, untracked transformations, train/evaluation contamination, or mutable-only references.

Dataset publication to a public Hub repository requires a separate explicit authorization. Private storage does not waive license, privacy, or provenance checks.

## 7. Run manifest and checkpoint contract

Every run must emit a machine-readable manifest containing at minimum:

- contract version and run ID;
- Aurora source commit SHA and tree SHA;
- model architecture/profile ID and parent artifact digest;
- tokenizer ID, revision, and digest;
- dataset IDs, immutable revisions, digests, and governance results;
- training stage, objective, hyperparameters, seed, and deterministic settings;
- framework, library, compiler, driver, runtime, and container versions;
- compute provider, device identity/class, precision, and resource limits;
- checkpoint format/version, step, optimizer state presence, and digest;
- evaluation suite revision, metrics, thresholds, and raw result digests;
- final status and explicit residual/blocked findings.

A resumable training checkpoint must include all state required to continue the same run (including optimizer and scheduler state when applicable). A weights-only export must be explicitly labelled non-resumable.

Checkpoints and model artifacts must be verified by the canonical Aurora digest implementation. An ATCM artifact remains governed by ATC-AI-LLM-002; provenance signatures remain governed by K7/ATC-AI-LLM-003. Do not invent a parallel digest or signature scheme.

## 8. Evaluation and release controls

Every candidate must be evaluated against pinned, versioned suites. At minimum:
- tokenizer and serialization compatibility;
- architecture and parameter-count conformance;
- numerical stability and deterministic/repeatability checks within declared tolerances;
- task/domain quality against held-out data;
- regression against the approved baseline;
- safety, refusal, and tool-authority boundary tests;
- resource use, throughput, latency, and failure behavior;
- artifact read/write and digest verification;
- provenance and release-signature verification.

Model output, prompts, training data, and reward scores carry no execution authority. Training must not weaken Aurora's action authorization boundary or grant agents capabilities.

A passing evaluation is necessary but not sufficient for release. AD-FT1/K7 release authority remains independent of training orchestration and Hub publication. No job may publish a production release or access release-signing keys.

## 9. Compute backend requirements

CUDA is optional. CPU remains the baseline fallback where supported. ROCm, Intel GPU, NPU, and other accelerators are optional and must be capability-detected; no vendor or device support may be inferred from its name alone.

The CUDA spike (G1b) is a separate workstream. This contract does not create, modify, or make CUDA mandatory for the training path. External training orchestration must not bypass the existing compute-backend contract, authorized device handles, resource limits, or GlobusOS-mediated security boundary.

## 10. Acceptance gates

| Gate | Required evidence | Failure disposition |
|---|---|---|
| G0 — Architecture and SSOT | Reconciled source inventory, ownership map, dependency direction, conflict review against ATC-AI-LLM-001, AD-P4, ATC-AI-LLM-002/003, AD-FT1, and compute contract | BLOCKED on ownership or architecture conflict |
| G1 — Compute compatibility | CPU baseline; optional backend detection; exact toolchain/driver matrix; bounded resource and failure tests; CUDA evidence kept separate | BLOCKED for unsupported or unproven backend |
| G2 — Dataset validation | Immutable manifests, license/privacy checks, schema validation, deduplication, leakage and provenance evidence | REJECT dataset on any unresolved governance failure |
| G3 — Training and checkpoint integrity | Exact-SHA run, pinned config/dependencies, resumability test, checkpoint digest and resource/timeout evidence | TESTED only for executed tests; no inferred completion |
| G4 — Evaluation and regression | Pinned eval suites, thresholds, baseline comparison, safety/authority tests, reproducible reports | BLOCKED on failed or missing mandatory evaluations |
| G5 — Release and provenance | ATCM validation, canonical digest, K7 signature/threshold verification, release authorization and complete provenance chain | NOT RELEASED without all required evidence |

Statuses must distinguish at least `SPECIFIED`, `IMPLEMENTED`, `TESTED`, `CI_VERIFIED`, `E2E_VERIFIED`, `VERIFIED`, `BLOCKED`, and `RESIDUAL`. A document or green CI alone never establishes `VERIFIED`.

## 11. Repository integration boundaries

Expected ownership:
- `aurora-ai`: integration contract, orchestration policy, manifests, governance, and evidence.
- `modules/atc-aurora-train`: canonical native training engine; extend in place after source audit.
- `atc-aurora-core`: existing canonical core responsibilities; no duplicate model/training authority.
- `atc-aurora-cuda`: proposed optional adapter only if G1b and subsequent architecture review justify it; not created or authorized by this document.
- Hugging Face Hub/Jobs: external artifact transport and optional compute only.

Do not create a second trainer, tensor engine, tokenizer, digest implementation, model registry, or release authority. Any new crate or repository requires an ownership and dependency review first.

## 12. Sequencing and non-authorization

1. Complete G1b CUDA compile spike independently on its own branch and report exact evidence.
2. Complete G0 source/SSOT reconciliation for the existing native training crates and artifact contracts.
3. Specify the run-manifest and dataset-manifest schemas before implementing orchestration.
4. Implement a no-secret, local/dry-run orchestration path and validation tests.
5. Add Hub transport only after immutable revision and digest verification are tested.
6. Add remote GPU Jobs only after secret handling, resource limits, checkpoint recovery, and output verification pass.
7. Add SFT/DPO/GRPO or external framework adapters individually, each with a separate compatibility decision and evidence.

This document authorizes none of the implementation steps above. Owner ratification and a separately reviewed implementation PR are required.

## 13. Open decisions for owner review

1. Which exact Aurora artifact/profile is the first permitted training target: current Ref-1, the 1B prototype profile, or a separately versioned profile? These must not be conflated.
2. Which dataset classes and licensing policy are permitted for public versus private Hub repositories?
3. Is external framework execution permitted for experiments only, or also for producing candidate weights that are later imported and validated by the native Aurora pipeline?
4. Which provider/region and maximum spend/runtime limits are approved for remote jobs?
5. What are the normative evaluation suites and numeric release thresholds for each training stage?

Until these decisions are resolved, the relevant gates remain BLOCKED or SPECIFIED; no production training or release claim is permitted.

## 14. Related contracts and decisions

- `docs/specs/ATC-AI-LLM-001-AURORA-FOUNDATION-MODEL.md`
- `docs/decisions/AD-P4-TRAINING-CHAIN.md`
- `docs/specs/ATC-AI-LLM-002-ATCM-ARTIFACT-CONTRACT.md`
- `docs/specs/ATC-AI-LLM-003-ARTIFACT-PROVENANCE.md`
- `docs/decisions/AD-FT1-DIGEST-SSOT.md`
- `docs/ATC_AI_COMPUTE_BACKEND_CONTRACT.md`
- `docs/AURORA_RUNTIME_EXECUTION_SSOT_DECISION.md`
