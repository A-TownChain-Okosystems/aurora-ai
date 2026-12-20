# ATC-AI-TRAIN-003 — Read-only audit addendum

**Status:** G1 PASS · G2 PASS · G3 BOUND · G4 DRAFT PR  
**Audit class:** Documentation and evidence binding only  
**Observed at (UTC):** 2026-12-20T10:41:58.890Z  
**Repository:** `A-TownChain-Okosystems/aurora-ai`

## 1. Scope and non-authorization

This addendum records the local schema-validation result and a read-only GitHub snapshot used to bind the review baseline. It does not authorize or perform model training, model conversion, artifact publication, Hub uploads, paid compute, release signing, K7 operations, runtime changes, or merges.

The schema and this addendum are the only files in the associated documentation change. The G1 test harness was executed from the cloud working environment and is not included in the pull request.

## 2. G1 — Local schema validation

**Result: PASS**

- Schema: `docs/schemas/aurora-merge-evidence-v1.schema.json`
- JSON parsing: PASS
- Draft 2020-12 meta-schema check (`Draft202012Validator.check_schema`): PASS
- Test cases: exactly 14
- Expected outcomes matched: **14/14**
- Unexpected exceptions from the validation script: none
- Process exit code: **0**
- Runtime: Python 3.13.5; `jsonschema` available
- Fixtures: synthetic only (`SHA40 = "0" * 40`, `HEX64 = "a" * 64`)

Local validation artifact SHA-256:

`c7f2c5daed3c366565ae6f17d21cd781b1f03ea78d97669829c1711d75bb3d5e`

The successful schema tests establish schema behavior against synthetic fixtures only. They do not establish repository provenance, actual model/adapter identity, cryptographic artifact integrity, evaluation quality, parity, or release authorization.

### Test coverage

| # | Case | Expected | Actual |
|---:|---|---|---|
| 01 | GATE_PENDING with null digests | valid | valid |
| 02 | GATE_REJECTED with at least one FAIL | valid | valid |
| 03 | Complete RELEASED manifest | valid | valid |
| 04 | RELEASED without sharding manifest digest | invalid | invalid |
| 05 | RELEASED without canonical artifact digest | invalid | invalid |
| 06 | RELEASED without staging digest | invalid | invalid |
| 07 | RELEASED with R3 = NOT_ENABLED | invalid | invalid |
| 08 | GATE_REJECTED without a failed R0–R5 gate | invalid | invalid |
| 09 | Perplexity below 1 | invalid | invalid |
| 10 | Movable base-model revision alias `main` | invalid | invalid |
| 11 | RELEASED with missing gate R5 | invalid | invalid |
| 12 | Incomplete tokenizer object | invalid | invalid |
| 13 | GATE_PENDING with R6 = RELEASED | invalid | invalid |
| 14 | GATE_REJECTED with R6 = PENDING | invalid | invalid |

## 3. G2 — Read-only GitHub snapshot

**Result: PASS — all requested references were fetched.**  
No repository refs were moved during this audit.

### 3.1 Default branch

| Reference | SHA |
|---|---|
| `aurora-ai/main` HEAD | `6a140db78d5a1f494f3ad76a825ea4732333a369` |
| `aurora-ai/main` Tree | `5e4158e6363a9c08b241eeb9bc7ca3e57d716763` |

### 3.2 Pull request references

| PR | State | Head branch | Head SHA | Base branch | Base SHA |
|---:|---|---|---|---|---|
| #75 | OPEN / DRAFT / NOT MERGED | `docs/aurora-training-001-contract` | `8fc3195b7f80a43d3dd2a3f8fe74a8cd5a1ce342` | `main` | `6a140db78d5a1f494f3ad76a825ea4732333a369` |
| #77 | OPEN / DRAFT / NOT MERGED | `feat/aurora-atcm-v1-sharding-manifest` | `c4059aed06482b733bbbecb40c2359bbbd5e553b` | `feat/aurora-1b-hf-training-foundation` | `eebd7475c4f0efc5342ce19ebeb0226d6e3fe209` |
| #78 | OPEN / DRAFT / NOT MERGED | `docs/atc-ai-train-002-qlora-interop` | `a563ff1ed3ad54d8fa302ba4276e416678798baa` | `docs/aurora-training-001-contract` | `8fc3195b7f80a43d3dd2a3f8fe74a8cd5a1ce342` |

### 3.3 CI status observed for the PR head commits

The following are GitHub Actions workflow-run conclusions for the `pull_request` event. The separate combined commit-status endpoint returned no legacy status contexts for each of the three head commits; an empty legacy status list is not interpreted as CI success.

| PR | Workflow runs | Successful | Failed | Failed workflow |
|---:|---:|---:|---:|---|
| #75 | 7 | 6 | 1 | Markdown Lint |
| #77 | 3 | 2 | 1 | Aurora AI Code Quality |
| #78 | 3 | 3 | 0 | None reported |

These results are a point-in-time snapshot. They are not a claim that the PRs are merge-ready or that their documentation is ratified.

## 4. G3 — Evidence binding

The repository, branch, commit and tree references above are the exact values returned by the read-only GitHub queries at the observation timestamp in this document. No placeholder SHA values remain in this addendum.

The schema and addendum were not present on `main` at the time of the audit. They are introduced together on a separate documentation branch based on the recorded `main` HEAD.

## 5. Architecture and change boundaries

The following remain outside the scope of this change and are not modified:

- `main` and its recorded HEAD
- Existing PRs #75, #77 and #78
- `modules/atc-aurora-train` — native training SSOT
- ATCM v1 artifact contract and existing readers/writers
- ATC-AI-LLM-004 sharding-manifest contract and implementation boundary
- AD-FT1 and K7 digest/release authority

The Aurora-LLM-1B profile remains subject to the established size constraint: 4,144,308,224 bytes of FP32 tensor payload against a 1,073,741,824-byte per-shard maximum requires at least four shards. This addendum records the schema requirement for a sharding-manifest digest on RELEASED evidence; it does not claim that a runtime sharding implementation or K7 multi-shard release integration has been verified.

## 6. Gate disposition

| Gate | Disposition | Evidence |
|---|---|---|
| G1 | PASS | Schema meta-validation, 14/14 expected outcomes, exit 0 |
| G2 | PASS | Main HEAD/Tree, PR #75/#77/#78 Head/Base and CI snapshot recorded |
| G3 | BOUND | Actual observed SHAs and UTC timestamp recorded above |
| G4 | DRAFT PR | Documentation-only proposal; review required; no merge |

**Final state:** `G1=PASS | G2=PASS | G3=BOUND | G4=DRAFT`

**Ratification:** NOT RATIFIED. **Implementation:** NOT CLAIMED. **Release authorization:** NOT GRANTED.
