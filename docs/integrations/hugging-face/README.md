# Hugging Face Integration Design for Aurora-AI

**Status:** PROPOSED — documentation-only integration design  
**Owner:** `aurora-ai`  
**External provider:** Hugging Face Hub and Jobs  
**User-provided Hugging Face profile/namespace:** `A-TownChain` (user-confirmed personal Hugging Face profile; live account access still unverified)  
**Target:** bidirectional model workflow (Hub download + controlled publication)  
**Baseline branch:** `main`  
**Baseline commit:** `e05b172b9fe65a5fd7b5e27f8c77558422e67cf6`  
**Created:** 2026-12-06

> This document is a proposal for review. The user confirms that `A-TownChain` is a personal Hugging Face profile, not an organization. The profile's live existence, authentication and write permissions have not been independently verified. This document does not ratify a new ATC standard, authorize a training run, grant Hugging Face permissions, or claim that a live account is connected.

## 1. Decision summary

Integrate Hugging Face as an external model, dataset and training-compute provider. Aurora-AI remains the system owner for model policy, runtime integration, provenance, evaluation and release decisions.

Apply the existing KAI boundaries:

- `atc-standards` remains the normative standards SSOT.
- `aurora-ai` owns implementation and its model lifecycle.
- `a-townchain-ecosystem` records cross-repository governance, audit evidence and release decisions.
- Hugging Face is an external provider, not an authority or implementation SSOT.
- No Hugging Face SDK, Python service, model artifact or network dependency may enter the ShivaCore TCB.
- Do not create a second Aurora runtime, tokenizer, memory store, agent runtime or model-serving authority.

## 2. Existing repository boundary

The repository README identifies these components:

- `modules/atc-aurora-core`: Rust core engine.
- `modules/atc-aurora-agents`: agent framework and role management.
- `modules/atc-aurora-memory`: memory/context services.
- `modules/atc-aurora-runtime`: runtime and integration services.
- `modules/atc-aurora-ai`: Python AI services.
- `modules/atc-aistudio`: AI development/UI tooling.

The README explicitly places Aurora outside the ShivaCore TCB and states that AI decisions do not override deterministic chain, kernel, security or governance authority.

**Integration placement:** Hugging Face adapters, training orchestration, dataset ingestion and model publishing belong in the existing non-TCB AI/integration scope. Exact module placement must be confirmed by inspecting the current module manifests and source before implementation. This design does not create a new runtime crate or duplicate existing services.

## 3. Logical architecture

```text
                 atc-standards (normative SSOT)
                           |
                           v
aurora-ai repository: existing AI / integration boundary
  +-------------------+   +-------------------------+
  | Existing Aurora   |<->| Hugging Face adapter    |
  | runtime / services|   | (Python, non-TCB)       |
  +-------------------+   +-------------------------+
                                     |
                    +----------------+----------------+
                    |                |                |
                    v                v                v
                Hub Models       Hub Datasets      HF Jobs
                read/pin         ingest/pin        train/evaluate
                    |                |                |
                    +----------------+----------------+
                                     |
                             immutable provenance
                                     |
                       Aurora evaluation / release gate
                                     |
                        explicit publish promotion
                                     v
                 private model repo under A-TownChain
                 (after namespace verification)

a-townchain-ecosystem: audit evidence / governance / release record
```

Hugging Face model access is an external dependency. The Aurora runtime must remain operable under a documented provider-unavailable policy (cached approved model, fail-closed behavior, or explicit service degradation). No implicit fallback to an unreviewed model is permitted.

## 4. Credential separation

Never commit tokens to Git, source code, notebooks, Docker images, model cards, datasets, logs, command arguments, or ordinary environment files. Never paste tokens into chat.

**Current credential risk (user-reported):** the existing Hugging Face token has full permissions. Its token type, exact scopes and live validity have not been independently inspected. Treat it as a high-privilege credential: do not inject it into training jobs, CI, notebooks or runtime services. Before activation, create narrowly scoped credentials for the required operations, verify them with read-only/limited tests, then revoke or rotate the broad token if it is no longer needed. If the broad token has been exposed outside the trusted secret manager, revoke it immediately. Never disclose its value.

Use separate credentials and trust domains:

| Credential / secret | Minimum scope | Where used |
|---|---|---|
| Job submitter credential | Permission to create/manage Jobs in the selected HF namespace | Trusted operator or controlled CI runner; not injected into training container |
| `AURORA_HF_READ_TOKEN` | Fine-grained read access only to approved model and dataset repositories | Training/evaluation job when private or gated inputs require authentication |
| `AURORA_HF_PUBLISH_TOKEN` | Fine-grained write/create access only to the designated private Aurora model repository | Separate publication/promotion job only |

The training job must not receive the publication token. The publish job must consume only a previously evaluated, immutable artifact and its manifest. Prefer a separate approval step before publication.

Hugging Face Jobs supports encrypted server-side job secrets. Pass secret *names* from the trusted launcher; do not put secret values in command-line arguments, shell history, labels, or logs. For example, use the Jobs secret mechanism to expose `AURORA_HF_READ_TOKEN` to the job environment. Do not print secret values or dump the complete environment.

Use fine-grained tokens restricted to specific repositories and actions. Revoke and rotate credentials immediately after suspected exposure. Keep a credential owner, creation date, scope, rotation date and revocation procedure in a secret inventory; never store the credential value there.

Official references:
- https://huggingface.co/docs/hub/security-tokens
- https://huggingface.co/docs/hub/jobs-configuration
- https://huggingface.co/docs/hub/jobs-training

## 5. Bidirectional workflow

### 5.1 Read / import

1. Resolve the model or dataset to an exact repository ID and immutable Hub revision/commit.
2. Record license, access terms, owner, source URL, artifact hashes, tokenizer/config metadata and provenance.
3. For datasets, record source, version, split, filtering, transformations, deduplication, PII/sensitive-data review and permitted purpose.
4. Verify hashes and validate formats before data reaches the training pipeline.
5. Reject unknown licenses, unverifiable provenance, unapproved gated access, unsafe payloads or data outside the approved purpose.
6. Store only approved inputs in the controlled training workflow; do not silently mirror entire repositories.

### 5.2 Train / evaluate

1. Launch a Hugging Face Job only from a reviewed, pinned training configuration and source revision.
2. Use a declared hardware flavor, timeout, dependency lock and budget ceiling. Hardware selection remains blocked until actual model size, sequence length, batch size, quantization strategy, dataset size and available budget are measured.
3. Persist checkpoints, logs and evaluation artifacts to a durable Hugging Face Storage Bucket or another approved artifact store. Job-local disk is ephemeral.
4. Record job ID, owner/namespace, image digest or pinned image version, source commit, configuration hash, dataset revisions, model revision, dependency versions, hardware flavor, start/end state and output hashes.
5. Run deterministic validation where feasible, security checks, quality benchmarks, regression tests and model-card/provenance checks.
6. Do not treat a successful Job exit as model acceptance.

### 5.3 Publish / export

1. Require an explicit Aurora release decision after evaluation.
2. Promote only the exact artifact digest that passed the gate.
3. Use the separate fine-grained publish token, restricted to the designated private model repository.
4. Publish model weights, tokenizer/config, model card, license/source attribution, training configuration summary, evaluation report and artifact checksums.
5. Verify the Hub revision and downloaded artifact hashes after upload.
6. Record the resulting immutable Hub revision and evidence in Aurora; cross-repository governance evidence belongs in `a-townchain-ecosystem`.

## 6. Model and dataset provenance contract

Every training run must produce a machine-readable manifest containing at least:

- schema/version identifier;
- Aurora source commit SHA;
- training code/configuration SHA-256;
- base model repository ID, immutable revision and license;
- dataset repository IDs, immutable revisions, licenses and split identifiers;
- preprocessing and filtering code revision;
- tokenizer repository/revision and tokenizer configuration hash;
- dependency lockfile hash and container image digest;
- Hugging Face Job ID, namespace, hardware flavor and terminal status;
- random seeds and determinism limitations;
- checkpoint/output artifact hashes;
- evaluation suite version, metrics and acceptance result;
- publication repository ID/revision, if published;
- approver/release decision reference.

No credentials or private personal data may appear in the manifest.

## 7. Runtime and failure policy

- Model downloads are not performed on the critical request path unless explicitly designed and reviewed.
- Production inference consumes only approved, pinned model revisions.
- Network/provider failures must not silently switch model identity or policy.
- Cache integrity is verified against the approved manifest.
- Model updates are staged, evaluated and promoted; no floating `main`, `latest` or unpinned revision in a release configuration.
- The adapter must expose explicit errors for authentication, permission, missing revision, provider outage, integrity failure and policy rejection.
- No external provider response can grant capabilities or authorize side effects. Existing Aurora tool authorization and KAI security boundaries remain authoritative.

## 8. Proposed repository layout

This is a target layout, not a claim that these files or modules already exist:

```text
docs/integrations/hugging-face/
  README.md
  SECURITY.md
  PROVENANCE.md
  TRAINING-WORKFLOW.md
  ADR.md

modules/atc-aurora-ai/
  # Extend existing Python AI integration only after source audit.
  # Do not create a parallel model runtime.

training/
  # Add only if no existing canonical training pipeline exists.
  configs/
  manifests/
  evaluation/
```

Before adding code, inspect the existing Python AI module, runtime boundaries, dependency manifests, model-loading code, CI workflows and current Aurora model artifacts. Reuse existing canonical components.

## 9. CI and acceptance gates

The integration is not VERIFIED until all applicable gates pass with exact source and run evidence.

| Gate | Acceptance condition |
|---|---|
| G0 — Ownership | Existing Aurora module and SSOT boundaries confirmed; no duplicate runtime |
| G1 — Credentials | No secret in Git/history/logs; scoped secrets verified; rotation/revocation documented |
| G2 — Import | Pinned model/dataset revisions; license/provenance/hash checks pass |
| G3 — Training | Reproducible configuration; job metadata and durable checkpoints recorded |
| G4 — Evaluation | Agreed benchmark suite, thresholds and regression checks pass |
| G5 — Publication | Separate promotion credential; exact evaluated digest uploaded to private repo; post-upload hashes verified |
| G6 — Runtime | Pinned artifact loaded through existing Aurora runtime; provider failure and integrity failure tested |
| G7 — Evidence | Commit SHA, workflow run/job/log references, artifact SHA-256 and release decision recorded |

Status vocabulary must remain explicit: `IMPLEMENTED`, `TESTED`, `CI_VERIFIED`, `E2E_VERIFIED`, `VERIFIED`, `RESIDUAL`, `BLOCKED`, `EXCLUDED`. A green CI run alone is not `VERIFIED`.

## 10. Explicit blockers before activation

- User confirms `A-TownChain` is a personal Hugging Face profile, not an organization. Live profile accessibility, authentication and write permissions remain unverified.
- User reports an existing full-permission Hugging Face token; its token type, scopes and validity are not independently verified. Do not use this broad token for training/runtime jobs. Fine-grained read, job-submission and publish credentials have not been provisioned or verified.
- GPU flavor, training budget and available credits are unknown.
- Exact training target/base model and approved dataset revisions are not yet bound to this integration.
- Existing Python AI and model-loading paths require a source-level audit before code placement.
- Publication repository ownership, visibility and licensing policy require confirmation.
- No live Hugging Face authentication, Job submission, training, upload or end-to-end verification has been performed.

## 11. Implementation sequence

1. Verify live access to the personal `A-TownChain` Hugging Face profile and confirm the required repository-creation/write permissions.
2. Ratify this design and confirm the target model repository and budget.
3. Audit current Python AI/model-loading implementation and identify the single canonical integration point.
4. Replace the reported broad-permission token for automation with separate least-privilege credentials: read-only input access, job submission where required, and narrowly scoped publication. Provision them as separate encrypted Hugging Face Job secrets; revoke/rotate the broad token after migration if it is no longer required.
5. Implement a read-only Hub connectivity/provenance smoke test.
6. Implement pinned dataset/model import and integrity validation.
7. Run a small non-production smoke training/evaluation job.
8. Implement separate publication promotion and post-upload verification.
9. Add CI/security gates and evidence records.
10. Update `atc-standards` only through its formal standards process if new normative requirements are needed; record cross-repo evidence in `a-townchain-ecosystem`.

## 12. Current verification statement

At the time this proposal was prepared, GitHub `main` was observed at:

`e05b172b9fe65a5fd7b5e27f8c77558422e67cf6`

The repository README confirms the six existing Aurora component areas and the non-TCB boundary. The user confirmed `A-TownChain` is a personal Hugging Face profile, not an organization. Live profile access and permissions remain unverified. This proposal is documentation-only. No Hugging Face account connection, credential creation, training run, model upload, implementation change or runtime verification is claimed.
