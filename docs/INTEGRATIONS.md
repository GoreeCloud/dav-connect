# GoreeCloud DAV Connect — Integrations

| Document control | Value |
|---|---|
| Document type | Project planning record |
| Authority | GoreeCloud founder |
| Status | Public repository planning baseline; implementation unverified |
| Internal document revision | rev.2 |
| External document version | Not assigned |
| Prepared | 2026-12-10 |
| Last edited | 2026-12-10T11:40:00+00:00 |
| Canonical location | GoreeCloud/dav-connect/docs/INTEGRATIONS.md |
| Scope | DAV Connect |
| Format | UTF-8 Markdown (.md) |

I will integrate all six MIPS: GoreeCloud UI (design), GoreeShield (consent/privacy), Wardveil (security), Identity (optional auth/device grants), Mesh (scoped service/MCP/automation), Open Sync (explicit opt-in application-state scopes only; sensitive data off by default; consent/revoke/offline/conflict/migration evidence). DAV backend and Radicale are PIM targets; Contacts/Calendar/Dialer consume native providers or qualified APIs; Tasks uses VTODO adapters, no duplication of Plane work authority; Sync handles advanced file transfer; Notify handles redacted alerts; Backup integrates approved recoverable export; AI and OpenRouter optional, free-first, local deterministic rules default. No MIPS contracts or provider integrations verified yet. External provider credentials are per-account and never sent to AI; no user data sent without granular consent. Respect native service ownership and no rival sync backend.

## Development boundary

The offline Rust fixture core uses rusqlite 0.41.0 and bundled libsqlite3-sys 0.39.1; Linux dependency license metadata was inspected. No real provider or MIPS integration implemented, no server access. Full notices, provenance and advisory qualification remain outstanding before distribution.
