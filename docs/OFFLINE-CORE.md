# DAV Connect offline core

| Document control | Value |
|---|---|
| Internal document revision | rev.1 |
| External document version | Not assigned |
| Last edited | 2026-12-10T11:40:00+00:00 |
| Status | Development-only; synthetic fixtures |
| Canonical location | GoreeCloud/dav-connect/docs/OFFLINE-CORE.md |

I implement a deterministic three-way reconciliation preview over complete, caller-supplied base, local and remote snapshots in the same account/collection/epoch. Keys are opaque bounded identifiers, not paths; remote strong ETags are required. Identical states converge without a write. Local-only edits produce upload intents, remote-only edits produce download intents, divergent edits preserve all three opaque versions, and deletions always require review. In upload intents, absent If-Match means create-only with If-None-Match: * in a future dispatcher, never unconditional PUT. Two or more deletions reaching 20 percent of baseline, or ten deletions, block the plan. A partial listing never produces a plan. No executor exists.

I retain fixture payloads in a SQLite journal. Prepare is idempotent for the exact scoped operation and payload; changed content under the same ID is rejected. A durable uncertain state precedes hypothetical dispatch; verified state is an explicit caller-driven transition, not proof of network verification. Stale state transitions fail. Journal records are bounded in size/count, full synchronous, schema identity guarded; no pruning or reset API. The prototype is not a trusted-file validator: path ownership, encryption, key lifecycle, database tamper resistance, complete schema validation, production quotas and retention remain open. No real records, secrets or provider access permitted.

Linux-only development target with Rust 1.99.1; bundled SQLite through rusqlite 0.41.0 / libsqlite3-sys 0.39.1. Original application code GPL-3.0-only. Linux dependency metadata: rusqlite/libsqlite3-sys MIT, foldhash Zlib, others MIT or Apache-2.0 (legacy slash expressions interpreted only after review). Full source notices, bundled SQLite public-domain status, locked-graph advisories and all-platform dependency provenance remain qualification obligations. No upstream application source copied. No installed or distributed binary.

Verification: 23 integration test entries passed; one helper invoked as a subprocess with exit 73 for the crash recovery test. Local formatting and Clippy passed. The CLI demo reports one synthetic intent and zero remote writes; doctor explicitly reports network disabled. No actual HTTP, CalDAV, CardDAV, VTODO, WebDAV, platform provider, AI or MIPS contract has been exercised.
