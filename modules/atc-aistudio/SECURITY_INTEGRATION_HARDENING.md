# ATC-AI-Studio Integration Security Hardening

**Status:** Draft implementation; not security-verified  
**Scope:** Google Workspace metrics demo and Notion OAuth callback  
**Baseline:** Mainline `e05b172b9fe65a5fd7b5e27f8c77558422e67cf6`

## Implemented in this change

### Google Sheets metrics demo

- Removed authentication-triggered spreadsheet creation.
- Removed the 60-second background write interval.
- Spreadsheet creation now requires an explicit action in the Integrations UI.
- Appending one row is a separate explicit user action.
- The sheet title, tab title, header and UI identify the values as synthetic demo data.
- The spreadsheet ID is namespaced by Firebase UID in local storage.
- Removed broad Drive and Calendar write scopes and redundant broad Docs/Sheets scopes.
- Retained the Sheets write scope required by the explicit demo writer.

### Notion OAuth

- Replaced predictable UID-as-state with a 256-bit random state value.
- Store only SHA-256(state), user UID, browser-session hash and expiry server-side.
- Consume state atomically only when state, browser session and expiry match.
- Reject missing, invalid, expired and replayed state values.
- Do not create a user row from callback-provided data.
- Bind the success postMessage to the configured application origin.
- Validate exact message origin and expected popup WindowProxy in the client.
- Use a Firebase ID token for Notion connection checks.
- Added migration: `migrations/0001_notion_oauth_transactions.sql`.

## Deployment requirement

Apply `migrations/0001_notion_oauth_transactions.sql` to the ATC-AI-Studio
PostgreSQL database before enabling this build. The application runtime does not
create schema objects. If the migration is absent, OAuth initiation fails closed.

## Residual risks / blockers

1. **Notion token at-rest encryption is not implemented.** The existing
   `users.notion_access_token` column remains plaintext. Do not mark token
   custody as secure or this integration as production-ready. A separate change
   must define managed key custody, authenticated encryption, rotation,
   legacy-token migration and revocation.
2. **Browser-session binding is implemented** using a short-lived HttpOnly,
   SameSite=Lax cookie scoped to the OAuth callback path. Validate cookie
   delivery and HTTPS behavior in deployment integration tests.
3. **Google Sheets scope remains broad enough to write spreadsheets.** Review
   whether a Drive file-scoped design can satisfy the API behavior without
   breaking the existing viewer.
4. **Metrics are synthetic.** No hardware telemetry collector is connected.
   Demo rows must not be used for operational monitoring, billing, security
   decisions or capacity planning.
5. **Account disconnect is incomplete.** Google sign-out clears in-memory auth,
   but the local spreadsheet mapping remains under the user's UID. Add a
   destination unlink/delete control and test account lifecycle.
6. **Consent evidence is not durable.** Explicit UI action is implemented, but
   no server-side consent record is stored. Add auditable consent capture if
   organizational policy requires it.

## Required verification

- TypeScript lint/build and the existing ATC-AI-Studio test suite pass on the
  exact PR HEAD.
- Google authentication alone produces zero Sheets POST/PUT requests.
- Explicit create action produces one spreadsheet creation and one header write.
- Explicit append action produces one append request with synthetic classification.
- No periodic or background timer causes Sheets writes.
- User A's stored spreadsheet ID is never used while User B is authenticated.
- OAuth missing, invalid, expired and replayed states are rejected.
- A state used with a different browser-session cookie is rejected.
- A valid state can be consumed only once.
- Callback never inserts a user based on a supplied UID.
- postMessage from an unexpected origin or popup source is ignored.
- Notion pages endpoint rejects missing or invalid Firebase ID tokens.

## Release classification

Until required verification passes and token-custody requirements are addressed:

- Code changes: **IMPLEMENTED (pending CI)**
- Runtime behavior: **NOT TESTED**
- Security controls: **PARTIALLY IMPLEMENTED**
- Production readiness: **BLOCKED**
