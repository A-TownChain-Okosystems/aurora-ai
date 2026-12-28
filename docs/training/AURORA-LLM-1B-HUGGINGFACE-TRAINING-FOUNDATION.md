# Aurora-LLM-1B — Hugging Face Cloud Training Foundation

Status: IMPLEMENTATION FOUNDATION / TRAINING NOT AUTHORIZED TO START
Branch: feat/aurora-1b-hf-training-foundation
Base: 6a140db78d5a1f494f3ad76a825ea4732333a369

## 1. Owner-approved target and derived candidate profile

The owner explicitly approved the parameter target (1,036,077,056), d_ff=5632,
and Hugging Face Cloud GPU as the intended execution platform. The remaining
shape fields below are an exact candidate derived from the current parameter
formula; they are not separately owner-ratified architecture decisions. They
must be confirmed against the normative Aurora architecture contract before
any costly training run.

| Field | Value |
|---|---:|
| Parameters | 1,036,077,056 |
| d_model | 2,048 |
| Layers | 20 |
| Attention | 16 query heads, 16 KV heads |
| d_head | 128 |
| d_ff | 5,632 |
| Vocabulary | 4,096 |
| Context | 512 |
| Embeddings | tied |
| Numeric type in current native tensor contract | f32 |

The candidate dimensions are an exact solution under the current model's parameter
accounting contract. They do not change the existing Ref-1 profile (5,868,800
parameters), which remains the small regression/test configuration.

## 2. Parameter-count proof

For tied embeddings, MHA, no bias terms, and the current three-matrix SwiGLU
layout, the implemented accounting is:

P = V*d + L*(4*d*d + 3*d*d_ff + 2*d) + d

With V=4096, d=2048, L=20, d_ff=5632:

| Component | Parameters |
|---|---:|
| Token embedding / tied output | 8,388,608 |
| Attention projections | 335,544,320 |
| SwiGLU MLP | 692,060,160 |
| Per-block RMSNorms | 81,920 |
| Final RMSNorm | 2,048 |
| **Total** | **1,036,077,056** |

This is enforced by `Config::aurora_1b()` and an exact unit test. The total is
not an estimate and is not inferred from a model name.

## 2.1 G0 profile and ATCM compatibility result

The native model crate now exposes the derived profile through
`Config::aurora_1b()`. The profile remains a candidate: the exact parameter
target and `d_ff` are owner-approved, while the other shape fields must still
be ratified against the normative architecture decision before a paid run.

An allocation-free test walks the same canonical tensor-shape function used by
the ATCM reader and verifies 162 tensors, 1,036,077,056 total elements, and
4,144,308,224 bytes for f32 weights. It deliberately does not instantiate the
full model or allocate those weights.

**G0 blocker — ATCM v1 cannot contain the full 1B model.** The current
`ATC-AI-LLM-002` contract and implementation cap the complete tensor-data
section at 1 GiB (`MAX_TENSOR_BYTES`). The 1B f32 tensor payload is
4,144,308,224 bytes, approximately 3.86 GiB, and therefore exceeds that cap.
The reader and writer cannot complete a full 1B ATCM round-trip under v1.

This limit is not increased. The owner has selected **ATCM v1 + a separate,
versioned bounded tensor-payload sharding manifest** as the architecture path.
The proposed contract is `ATC-AI-LLM-004` and the schema is
`docs/schemas/atcm-sharding-manifest-v0.1.schema.json`.

The shard files are raw canonical tensor-payload blobs, not partial `.atcm`
files: the existing ATCM v1 reader requires the complete canonical tensor
directory and cannot parse a partial tensor subset. The manifest maps every canonical
tensor exactly once to a bounded shard range. Every shard is at most 1 GiB;
ATCM v1 reader/writer code and format remain unchanged. The sharding contract
and schema are currently proposed; a validating implementation, adversarial
tests, and deterministic round-trip evidence are still required. G0 remains
BLOCKED until those gates pass.

## 3. Existing implementation audit

Present on main at the recorded base:

- Native Rust tensor/autograd implementation; f32 and no_std + alloc contract.
- Native model forward path with causal attention, RoPE, RMSNorm and SwiGLU.
- Native AdamW training loop, evaluation, checkpoint and in-memory registry.
- Byte-level BPE tokenizer with no external tokenizer dependency.

Material gaps before a real cloud training run:

- The tensor crate explicitly has no GPU backend, SIMD path or gradient
  checkpointing. Its current matrix operations are host-side Rust.
- The model/training stack has not demonstrated memory-safe, performant
  allocation or throughput for the 1.036B profile.
- Training currently documents no sampler/data pipeline, learning-rate
  scheduler, distributed execution or durable checkpoint store.
- The current Ref-1 forward test does not prove a 1B forward/backward pass.
- CI_VERIFIED and E2E_VERIFIED remain open in the current training status.

Therefore Hugging Face Jobs can provide orchestration and GPU allocation, but
cannot make the existing Rust tensor code execute on a GPU by itself. Do not
launch a costly 1B job until a native GPU execution path or an explicitly
approved, parity-tested backend exists. Do not substitute PyTorch/Transformers
as a second model implementation.

## 4. Memory floor and hardware gate

At f32, weights alone require 4,144,308,224 bytes (about 3.86 GiB).
A conventional AdamW run additionally needs first and second moments and
gradients. The lower-bound parameter-state footprint is therefore roughly
16.6 GB decimal / 15.4 GiB before activations, temporary tensors, allocator
overhead, checkpoint copies, and dataset buffers. Actual peak memory must be
measured on the implemented training path; this estimate is not a GPU sizing
guarantee.

A GPU flavor is to be selected only after a short hardware discovery job and
a representative peak-memory benchmark. Multi-GPU training is not assumed:
the current code has no demonstrated distributed sharding or collective path.

## 5. Hugging Face integration contract

Target namespace: personal profile `A-TownChain`.
Target model repository: `A-TownChain/Aurora-LLM-1B` (create as private first).
Target dataset repository: separate, private, revision-pinned dataset repo.
Training runs: Hugging Face Jobs, with immutable job metadata and artifacts.

Security:

- Use a dedicated fine-grained token scoped to the target model/dataset
  resources and only the permissions required for the run.
- Inject it as an encrypted Hugging Face Job secret (for example HF_TOKEN).
- Never commit tokens, place them in command arguments, or print them in logs.
- Do not use the reported broad personal token in CI, jobs or notebooks.
- Keep model and dataset repositories private until release gates pass.

Job provenance must record:

- source Git commit and tree, model config digest, tokenizer artifact digest;
- dataset repository/revision, license and provenance manifest digest;
- job ID, hardware flavor, GPU count, image digest, command/config digest;
- seed, optimizer and scheduler settings, token count, step count;
- checkpoint digest, evaluation results and final artifact digest.

## 6. Required execution gates

| Gate | Required evidence | Status |
|---|---|---|
| G0 Architecture | exact parameter-count, canonical tensor directory, bounded shard writer/reader, manifest validation, deterministic reconstruction | profile/shape plan implemented on PR #72; sharding contract/schema proposed on dependent branch; runtime implementation and tests open |
| G1 Model viability | 1B allocation + forward/backward smoke test | blocked: GPU path absent |
| G2 Data | licensed, deduplicated, revision-pinned corpus manifest | open |
| G3 GPU backend | native backend, parity tests and benchmark | blocked |
| G4 Training | loss decreases on held-out split; deterministic resume | not run |
| G5 Evaluation | perplexity, quality, safety and regression report | not run |
| G6 Publication | private Hub upload, digests and model card | not run |

No claim of trained, converged, verified or published weights is permitted until
the corresponding gate has evidence.

## 7. Immediate next implementation slice

1. Implement the ATC-AI-LLM-004 validator and bounded raw tensor-payload shard reader/writer behind a separate module; keep ATCM v1 unchanged.
2. Add allocation-budget and adversarial manifest/shard tests, then prove deterministic reconstruction with small synthetic fixtures and the 1B allocation-free directory plan.
3. Profile the existing Rust tensor/autograd path on a small GPU-independent
   benchmark and establish a backend boundary without duplicating tensor math.
3. Design and implement a native GPU backend behind the existing tensor
   authority; require numerical parity against the CPU reference.
4. Add durable checkpoint streaming and a deterministic data loader/sampler.
5. Add a Hugging Face Jobs launcher only after G1/G3 pass. Start with a
   short, low-cost smoke job, not full pretraining.

## 8. Scope and non-claims

This document and branch do not start a Hugging Face job, create a Hub
repository, upload data or weights, change secrets, or publish a model.
No Hugging Face authentication was available to this workflow.
