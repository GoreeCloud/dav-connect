# GoreeCloud DAV Connect — Integrations

| Document control | Value |
|---|---|
| Document type | Project planning record |
| Authority | GoreeCloud founder |
| Status | Public repository planning baseline; implementation unverified |
| Internal document revision | rev.1 |
| External document version | Not assigned |
| Prepared | 2026-12-10 |
| Last edited | 2026-12-10T11:28:39+00:00 |
| Canonical location | GoreeCloud/dav-connect/docs/INTEGRATIONS.md |
| Scope | DAV Connect |
| Format | UTF-8 Markdown (.md) |

I will integrate all six MIPS: GoreeCloud UI (design), GoreeShield (consent/privacy), Wardveil (security), Identity (optional auth/device grants), Mesh (scoped service/MCP/automation), Open Sync (explicit opt-in application-state scopes only; sensitive data off by default; consent/revoke/offline/conflict/migration evidence). DAV backend and Radicale are PIM targets; Contacts/Calendar/Dialer consume native providers or qualified APIs; Tasks uses VTODO adapters, no duplication of Plane work authority; Sync handles advanced file transfer; Notify handles redacted alerts; Backup integrates approved recoverable export; AI and OpenRouter optional, free-first, local deterministic rules default. No MIPS contracts or provider integrations verified yet. External provider credentials are per-account and never sent to AI; no user data sent without granular consent. Respect native service ownership and no rival sync backend.
