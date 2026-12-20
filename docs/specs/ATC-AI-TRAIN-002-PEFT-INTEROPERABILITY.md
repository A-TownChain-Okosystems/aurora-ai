---
document_id: ATC-AI-TRAIN-002
title: Parameter-Efficient Fine-Tuning Interoperability
version: 0.1.0
status: proposed
owner: A-TownChain-Okosystems
created: 2026-12-20
updated: 2026-12-20
parent: AURORA-TRAINING-001 v0.1.0, AD-P4 v1.0.0
layer: L2 (aurora-ai)
security_class: S3
evidence_gate: AURORA-001
---

# ATC-AI-TRAIN-002 — Parameter-Efficient Fine-Tuning Interoperability

**Status: PROPOSED / NOT RATIFIED / NOT IMPLEMENTED.** This contract specifies a controlled interoperability boundary for LoRA and QLoRA experiments. It does not authorize an external framework as Aurora's training authority, a production training run, a model import, or a release.

## 1. Purpose and scope

Define how parameter-efficient fine-tuning (PEFT), including LoRA and QLoRA, may be evaluated and interoperated with Aurora without introducing a second model, tensor, optimizer, training, artifact, or release authority.

This contract is subordinate to:
- AURORA-TRAINING-001 — training and Hugging Face interoperability;
- AD-P4 — canonical native training chain;
- ATC-AI-LLM-001 — Aurora model architecture and profile;
- ATC-AI-LLM-002 — ATCM artifact contract;
- ATC-AI-LLM-003 and AD-FT1 — artifact provenance and digest authority;
- ATC-AI-LLM-004 — ATCM v1 bounded tensor-payload sharding manifest;
- the canonical Aurora compute-backend and runtime authorization contracts.

If this document conflicts with any parent contract, the parent contract prevails. This document cannot silently ratify model dimensions, training objectives, quantization numerics, or release policy.

## 2. Normative ownership and authority

| Concern | Sole Aurora authority | Permitted external role |
|---|---|---|
| Model architecture and canonical tensor names | ATC-AI-LLM-001 and canonical model crate | Adapter mapping candidate only |
| Tensor operations, autograd and numerical semantics | Native Aurora tensor/model crates | Reference outputs and isolated experiments |
| Training engine, optimizer and training state | modules/atc-aurora-train, governed by AD-P4 | TRL/PEFT may act as benchmark or isolated experiment harness |
| Quantization semantics admitted to Aurora | Future owner-ratified Aurora quantization contract | BitsAndBytes NF4 may be an external reference |
| Dataset and run provenance | AURORA-TRAINING-001 and canonical manifest schemas | Hub may transport pinned data and metadata |
| Artifact format and assembly | ATC-AI-LLM-002 and ATC-AI-LLM-004 | External files are untrusted inputs |
| Digest and release authenticity | atc-aurora-digest, AD-FT1, K7 | External digest/signature claims must be independently verified |
| Compute and device access | Aurora compute-backend contract and authorized interfaces | CUDA/HF Jobs are optional execution infrastructure |

The production training SSOT remains the native Rust implementation in modules/atc-aurora-train. This contract does not authorize a parallel Python production trainer or a mandatory dependency on PyTorch, Transformers, TRL, PEFT, BitsAndBytes, or Accelerate.

No external trainer, adapter library, Hub repository, remote job, checkpoint, or model card may override Aurora's canonical architecture, tensor semantics, training state, digest, or release authority.

## 3. Workload boundary: external 7B–14B models versus Aurora-LLM-1B

The supplied QLoRA reference configuration targets an already-existing 7B–14B causal language model. Aurora's current native target is the independently developed Aurora-LLM-1B candidate profile. These workloads are not interchangeable.

| Workload | Meaning | Aurora disposition |
|---|---|---|
| External 7B–14B QLoRA SFT | Fine-tune a separately sourced model such as Qwen | External benchmark/experiment only; not Aurora model training |
| Aurora-LLM-1B pretraining | Train Aurora's own initialized model | Primary native training path; scale evidence remains required |
| Aurora SFT | Instruction adaptation of a canonical Aurora parent artifact | Native capability required; dataset/evaluation gates apply |
| Aurora LoRA | Train low-rank updates against an exact Aurora parent model | Optional method after native tensor/autograd compatibility is demonstrated |
| Aurora QLoRA | LoRA training against a quantized frozen Aurora base | Blocked until quantization semantics, kernels, gradients and artifact contract are specified and tested |

A Qwen, Llama, Mistral, or other external base model must not be relabelled, imported, or released as Aurora merely by changing its repository name or metadata. External model weights, architecture, tokenizer, remote code, and license obligations remain distinct. Any external-model experiment must be explicitly classified as non-Aurora.

The Aurora-LLM-1B target dimensions remain subject to the normative status recorded by ATC-AI-LLM-001 and the G0 profile work. This document does not promote candidate dimensions to ratified architecture.

## 4. LoRA compatibility requirements

For a compatible linear projection, the conventional adapter update is:

    W' = W + (alpha / r) * B * A

where A and B are trainable low-rank matrices and r is the adapter rank. This equation is descriptive; the canonical implementation, accumulation precision, initialization, dropout, scaling, and gradient semantics must be defined and tested in native Aurora contracts before production use.

Required metadata for every adapter:
- exact parent model identifier, immutable version and canonical artifact digest;
- parent architecture/profile ID and version;
- canonical target tensor/module names, shapes, and ordering;
- adapter format/version, rank, alpha/scaling rule, dropout, bias policy and initialization;
- adapter tensor dtype, layout, byte lengths and digests;
- tokenizer identity/revision/digest and chat-template version where applicable;
- training run ID, source commit/tree, dataset manifest digest and evaluation suite revision.

The selector target_modules="all-linear" is not a portable target specification. It is a framework selector whose expansion depends on model implementation and library version. Aurora must resolve targets against its own canonical tensor directory and reject unknown, missing, duplicated, shape-incompatible, or ambiguous targets. The resolved explicit target list—not the string all-linear—must be recorded in the run manifest.

The illustrative r=32, lora_alpha=64, lora_dropout=0.05 values are experimental starting points only. They are not Aurora defaults and must not be copied into normative configuration without controlled ablation and evaluation.

## 5. QLoRA / NF4 compatibility requirements

NF4, double quantization, and bfloat16 compute are external implementation choices in the supplied BitsAndBytes example. They are not yet normative Aurora numerical formats.

Before native QLoRA can be admitted, a separate quantization decision must define at minimum:
- exact NF4 codebook and encoding/decoding semantics;
- block/group size, scale and zero-point representation;
- double-quantization metadata and reconstruction order;
- rounding, saturation, exceptional-value and non-finite handling;
- storage layout, byte order, versioning and canonical digest coverage;
- compute dtype and accumulation precision;
- gradient flow through the frozen quantized base and trainable adapter;
- CPU reference behavior and optional accelerator kernel behavior;
- resource limits, malformed-input handling and adversarial tests.

The quantized base is frozen for QLoRA; only the declared adapter parameters may be updated. Optimizer state must not contain or mutate frozen base weights. Any deviation must be explicitly represented in the run manifest and rejected if not permitted by the selected training profile.

A BitsAndBytes NF4 checkpoint is not automatically an ATCM artifact. No quantized tensor may be written into ATCM v1 under an assumed f32 encoding. Quantized model export requires a separately specified artifact representation and compatibility decision. If the output is dequantized to canonical f32 tensors, the conversion must be deterministic within declared tolerances and independently validated before ATCM v1/sharded assembly.

No change to the ATCM v1 byte format, 1 GiB limit, or ATC-AI-LLM-004 shard rules is authorized here.

## 6. Training configuration and global batch accounting

External TRL SFTTrainer / SFTConfig examples may be used as reference configurations only. Every run must record the fully resolved configuration, not just a source script or environment defaults.

Effective global batch size is:

    B_global = B_device * gradient_accumulation_steps * world_size

The examples below yield a global batch of 32:
- 1 device: 2 × 16 × 1;
- 2 devices: 2 × 8 × 2;
- 4 devices: 2 × 4 × 4.

This arithmetic does not establish that the same optimization trajectory or throughput is obtained across different device counts. Distributed sampler behavior, dropped/padded samples, gradient reduction, accumulation boundaries and loss normalization must be recorded and tested.

The following configuration fields require explicit compatibility validation:
- maximum sequence length, truncation and packing behavior;
- tokenizer/chat-template identity and turn-boundary masking;
- train/eval split presence and immutable split digest;
- evaluation and save strategy compatibility;
- best-checkpoint metric and direction;
- local checkpoint retention versus remote Hub retention;
- distributed strategy and model placement (device_map="auto" is not by itself a DDP configuration);
- precision, TF32, attention implementation, optimizer and scheduler versions;
- timeout, cancellation, recovery and persistent-storage behavior.

If evaluation is configured as mandatory, a missing or empty validation set is a preflight failure. load_best_model_at_end must not be enabled without a compatible evaluation dataset and aligned save/evaluation strategy.

## 7. Checkpoint, resume and retention contract

A checkpoint is resumable only if it captures every state component required to continue the same run. Depending on the training implementation, this includes:
- adapter parameters and immutable parent-model reference;
- optimizer state and parameter-group configuration;
- scheduler state and global step;
- gradient-scaler state where used;
- RNG state for each participating process/device;
- sampler, data cursor, epoch, shuffle and packing state;
- resolved configuration and source/dependency/toolchain identities;
- checkpoint format/version and canonical digest.

A weights-only adapter export must be labelled NON_RESUMABLE. It must not be advertised as a recovery checkpoint.

Local retention (for example save_total_limit) and Hub/object-store retention are separate policies. A remote upload is not a substitute for validating local checkpoint integrity, remote object identity, retention behavior, or restore. Recovery tests must interrupt a run at a known step, restore into a clean environment, and compare the resumed trajectory against the declared deterministic tolerance.

Remote Jobs are untrusted and ephemeral by default. Durable checkpoints must be written to explicitly approved persistent storage, verified after upload and again after retrieval. Remote jobs must never receive K7 release keys or any secret not required for the scoped compute operation.

## 8. Dataset, packing and evaluation controls

Every SFT dataset must satisfy AURORA-TRAINING-001 dataset governance. In addition:
- system, user, assistant and tool boundaries must be preserved by a versioned template;
- loss masking must be explicit and tested against representative samples;
- packing must not join examples in a way that leaks targets, roles, or hidden context across boundaries;
- train/evaluation separation must survive deduplication, packing and preprocessing;
- at least 50 representative samples must be inspected before enabling packing for a new chat template, with the inspection report and sample-set digest retained;
- validation data must remain held out from training and hyperparameter selection rules must be declared.

Mandatory evaluation covers serialization/template correctness, task quality, regressions, hallucination and refusal behavior, tool-authority isolation, numerical stability, resource behavior, adapter load/merge correctness, parent digest binding and artifact provenance. A falling training loss alone is not an acceptance criterion.

## 9. Adapter import, merge and artifact conversion

An adapter must remain bound to exactly one immutable parent artifact digest and architecture profile. Import must fail closed if any parent, target, shape, dtype, layout, or version identity differs.

Merge is a separate deterministic transformation:
1. verify parent artifact and adapter digests;
2. resolve and validate the explicit canonical target map;
3. apply the declared scaling and accumulation semantics;
4. validate finite values and declared numerical tolerances;
5. recompute canonical model digest;
6. run architecture, inference, evaluation and regression suites;
7. write the result through the existing ATCM v1 path where it fits, or through ATC-AI-LLM-004 bounded raw tensor-payload shards where applicable;
8. bind the resulting artifact and run provenance to the existing K7/AD-FT1 authority.

No external framework may sign, publish, or authorize a production release. Hub upload status is not release status. No remote job may access release-signing keys.

## 10. Required compatibility matrix

| Capability | External reference | Native Aurora requirement | Status |
|---|---|---|---|
| LoRA low-rank math | PEFT/TRL behavior | Native formula, gradients, deterministic tests | SPECIFIED ONLY |
| Target selection | all-linear convenience selector | Explicit canonical tensor target map | BLOCKED |
| NF4 | BitsAndBytes NF4 | Ratified codebook, metadata and kernels | BLOCKED |
| Double quantization | BitsAndBytes implementation | Exact format and reconstruction contract | BLOCKED |
| Adapter checkpoint | PEFT adapter files | Versioned Aurora adapter container/manifest | BLOCKED |
| Resume | Trainer checkpoint | Full-state deterministic recovery | BLOCKED |
| SFT packing | TRL packing | Template, mask, boundary and leakage tests | BLOCKED |
| Distributed batch | Accelerate/DDP | Global batch and reduction semantics | NOT VERIFIED |
| Hub transport | Hub API | Immutable revision, digest and retrieval verification | OPTIONAL / GATED |
| Artifact conversion | External merge/export | Native validation and ATCM v1 / ATC-AI-LLM-004 assembly | BLOCKED |
| Release | Hub publication | K7 / AD-FT1 authorization | EXTERNAL AUTHORITY PROHIBITED |

## 11. Security and operational invariants

- No remote-code execution solely because code is hosted with a model or dataset.
- No secrets in source, command lines, logs, manifests, checkpoints or model artifacts.
- No K7 key material in CI, notebooks, Hub Jobs, containers or training processes.
- Dataset and checkpoint paths must be confined to approved roots; reject traversal and symlink escape.
- Enforce resource and allocation limits before trusting manifest-provided sizes.
- Treat external checkpoints, adapter files and remote job outputs as untrusted until structurally validated and digest-verified.
- Training output, prompts, model-generated text and adapter metadata grant no agent or tool capability.
- Any action that uploads, publishes, deletes, or changes access requires the existing authorization boundary and explicit approval.

## 12. Acceptance gates

| Gate | Required evidence | Failure disposition |
|---|---|---|
| T0 — Architecture and target | Reconciled parent contracts, exact Aurora parent artifact/profile, explicit workload classification | BLOCKED on ambiguity |
| T1 — LoRA semantics | Native adapter representation, target mapping, forward/backward finite-difference and deterministic tests | BLOCKED |
| T2 — QLoRA semantics | Ratified quantization format, CPU reference, accelerator parity and malformed-input tests | BLOCKED |
| T3 — Data and SFT | Dataset manifest, template/masking/packing validation, leakage and governance evidence | REJECT on unresolved failure |
| T4 — Checkpoint and recovery | Full-state checkpoint, clean restore, deterministic continuation and retention evidence | BLOCKED |
| T5 — Evaluation and artifact | Held-out quality/safety/regression suites, parent binding, deterministic merge/conversion, ATCM/shard validation | BLOCKED |
| T6 — Provenance and release | Canonical digest, K7/AD-FT1 verification, separate release authorization | NOT RELEASED without all evidence |

Statuses must distinguish SPECIFIED, IMPLEMENTED, TESTED, CI_VERIFIED, E2E_VERIFIED, VERIFIED, BLOCKED, RESIDUAL, and EXCLUDED. Documentation and green CI do not establish numerical correctness, training quality, E2E behavior, or release verification.

## 13. Sequencing and non-authorization

1. Ratify this contract and reconcile it with AURORA-TRAINING-001 and AD-P4.
2. Complete the current Aurora-LLM-1B G0 profile and ATCM v1 sharding work; do not conflate this with external 7B–14B experiments.
3. Audit the existing native trainer, tensor/autograd and checkpoint interfaces before proposing any adapter implementation.
4. Specify native LoRA representation and target mapping as a separate implementation design.
5. Specify NF4/Double-Quant only after LoRA compatibility and compute-backend evidence; do not make QLoRA a prerequisite for native pretraining.
6. Implement small deterministic CPU fixtures first; add CUDA only behind the existing optional backend boundary.
7. Validate dataset governance, packing, resume, evaluation and artifact conversion before any long-running SFT.
8. Add Hub/Jobs transport only after immutable revisions, secret handling, resource limits and checkpoint recovery pass.

This contract authorizes no training job, external model import, paid compute, Hub upload, implementation change, merge, or release. Each requires its own approved scope and evidence.

## 14. Related documents

- docs/specs/AURORA-TRAINING-001-HF-INTEROPERABILITY.md
- docs/decisions/AD-P4-TRAINING-CHAIN.md
- docs/specs/ATC-AI-LLM-001-AURORA-FOUNDATION-MODEL.md
- docs/specs/ATC-AI-LLM-002-ATCM-ARTIFACT-CONTRACT.md
- docs/specs/ATC-AI-LLM-003-ARTIFACT-PROVENANCE.md
- docs/specs/ATC-AI-LLM-004-ATCM-V1-SHARDING-MANIFEST.md
- docs/decisions/AD-FT1-DIGEST-SSOT.md
- docs/ATC_AI_COMPUTE_BACKEND_CONTRACT.md
