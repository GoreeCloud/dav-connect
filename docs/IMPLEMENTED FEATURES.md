# GoreeCloud DAV Connect — Implemented Features

| Document control | Value |
|---|---|
| Document type | Project planning record |
| Authority | GoreeCloud founder |
| Status | Development source; synthetic qualification only |
| Internal document revision | rev.2 |
| External document version | Not assigned |
| Prepared | 2026-12-10 |
| Last edited | 2026-12-10T11:40:00+00:00 |
| Canonical location | GoreeCloud/dav-connect/docs/IMPLEMENTED FEATURES.md |
| Scope | DAV Connect |
| Format | UTF-8 Markdown (.md) |

I record only evidence-backed functional features here. At initialization there are **zero verified application features**, no runtime code, no installed clients, no operational API/MCP/CLI, no deployment, no performance or security certification. Repository and planning records are administrative initialization, not implementation. Future entries must identify exact version/commit, environment, test evidence, limitations and date.

## 2026-12-10 — 0.1.0-dev.1, internal build.1

I implemented a bounded, collection/account/epoch-scoped offline three-way planner for opaque fixture records, strong ETag validation, conditional-write intents, conflict copies, incomplete-snapshot rejection, review flags for every deletion and a deletion-spike block. SQLite journal with strict schema identity, full synchronous commits, scoped operation identity, idempotent preparation, collision rejection and monotonic prepared/uncertain/verified transitions. The synthetic CLI offers version, doctor and demo. Local Rust 1.99.1: 23 integration test entries passed (including one subprocess helper; the parent crash test verifies its exit and reopen), formatter and Clippy passed. No actual DAV requests, durable conflict workflow, verified remote responses, authentication, encryption, Android provider or release. Caller-provided snapshots are trusted development input; never use live records. Exact source and hosted evidence are tracked by the pull request.
