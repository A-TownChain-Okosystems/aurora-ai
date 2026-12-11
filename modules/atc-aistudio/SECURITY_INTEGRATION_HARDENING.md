# ATC-AI-Studio Integration Security Hardening

**Status:** Draft implementation; not security-verified  
**Scope:** Google Workspace metrics demo and Notion OAuth callback  
**Baseline:** Mainline `e05b172b9fe65a5fd7b5e27f8c77558422e67cf6`

## Implemented in this change

### Google Sheets metrics demo

- Removed authentication-triggered spreadsheet creation.
- Removed the 60-second background write interval.
-  Spreadsheet creation is now initiated from the Integrations UI by an explicit
  user action.
- Appending one row is a separate explicit user action.
-  The sheet title, tab title, header and UI identify the values as synthetic
  demo data.
-  The spreadsheet ID is namespaced by Firebase UID in local storage to prevent
  accidental reuse across signed-in accounts.
-  Google OAuth scopes were narrowed: broad Drive and Calendar write scopes and
  broad Docs/Sheets duplicates were removed. The Sheets write scope remains
  necessary for the explicit demo writer; read-only scopes remain for the
  integration viewer.

### Notion OAuth

- Replaced predictable UID-as-state with a 256-bit random state value.
-  Store only SHA-256(state), user UID and expiry in a server-side transaction
  table.
-  Consume the state atomically with a DELETE ... RETURNING operation and reject
  missing, expired or replayed values.
- Do not create a user row from callback-provided data.
- Bind the success postMessage to the configured application origin.
-  Validate both exact message origin and the expected popup WindowProxy in the
  client.
-  Corrected the Notion connection check to use a Firebase ID token rather than
  the UID as a Bearer token.
- Added migration: `migrations/0001_notion_oauth_transactions.sql`.

## Deployment requirement

Apply `migrations/0001_notion_oauth_transactions.sql` to the ATC-AI-Studio
PostgreSQL
database before enabling this build. The application runtime intentionally does
not
create schema objects. If the migration is absent, OAuth initiation/callback
must fail
closed.

## Residual risks / blockers

1.  **Notion token at-rest encryption is not implemented in this change.** The
   existing
`users.notion_access_token` column remains plaintext. Do not mark token custody
as
secure or this integration as production-ready. A separate change must define
managed
key custody, authenticated encryption, rotation, legacy-token migration and
revocation.
2.  **Browser/session binding:** the random, expiring, single-use server-side
   state
prevents predictable-state and replay behavior, but the current transaction is
bound to
the authenticated UID rather than a browser-session cookie. Add session binding
if the
deployment's session architecture supports it.
3.  **Google scopes:** the Sheets write scope remains broader than a single
   spreadsheet.
Review whether a Drive file-scoped design can satisfy the API behavior without
breaking
the existing viewer.
4.  **Metrics are synthetic:** no hardware telemetry collector is connected.
   These demo
rows must not be used for operational monitoring, billing, security decisions or
capacity planning.
5.  **Account disconnect:** Google sign-out clears in-memory auth, but local
   spreadsheet
mapping is retained under the user's UID. Add a dedicated destination
unlink/delete
control and test account lifecycle.
6.  **Consent evidence:** explicit UI action is implemented, but no durable
   consent
record is stored server-side. Add auditable consent capture if organizational
policy
requires it.

## Required verification

-  TypeScript lint/build and the existing ATC-AI-Studio test suite pass on the
  exact PR HEAD.
- Google authentication alone produces zero Sheets POST/PUT requests.
- Explicit create action produces one spreadsheet creation and one header write.
-  Explicit append action produces one append request, with synthetic
  classification.
- No periodic or background timer causes Sheets writes.
- User A's stored spreadsheet ID is never used while User B is authenticated.
- OAuth missing, invalid, expired and replayed states are rejected.
- A valid state can be consumed only once.
- Callback never inserts a user based on a supplied UID.
- postMessage from an unexpected origin or popup source is ignored.
- Notion pages endpoint rejects missing/invalid Firebase ID tokens.

## Release classification

Until all required verification passes and residual token-custody requirements
are
addressed:

- Code changes: **IMPLEMENTED (pending CI)**
- Runtime behavior: **NOT TESTED**
- Security controls: **PARTIALLY IMPLEMENTED**
- Production readiness: **BLOCKED**
