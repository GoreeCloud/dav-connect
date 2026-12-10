# GoreeCloud DAV Connect — Roadmap

| Document control | Value |
|---|---|
| Document type | Project planning record |
| Authority | GoreeCloud founder |
| Status | Public repository planning baseline; implementation unverified |
| Internal document revision | rev.1 |
| External document version | Not assigned |
| Prepared | 2026-12-10 |
| Last edited | 2026-12-10T11:28:39+00:00 |
| Canonical location | GoreeCloud/dav-connect/docs/ROADMAP.md |
| Scope | DAV Connect |
| Format | UTF-8 Markdown (.md) |

I will deliver the self-hosted control service and web control center jointly first, followed by Android (primary mobile), then Linux, Windows, macOS and limited companions.
| Milestone | Planned acceptance |
|---|---|
| 0.1.0 | Foundation, protocol contracts, fixtures, durable journal, CLI and service foundation |
| 0.2.0 | Discovery, authentication, CalDAV/CardDAV, ETags, incremental sync, failure recovery |
| 0.3.0 | Web control center, headless workers, connection management and diagnostics |
| 0.4.0 | Android account/providers, WorkManager scheduling and native UI |
| 0.5.0 | VTODO/VJOURNAL, WebDAV, task adapters, subscriptions and provider conformance |
| 0.6.0 | SyncGuard, conflict studio, encrypted recovery vault and timeline |
| 0.7.0 | SyncFlow, Migration Studio, optional AI, MCP and six MIPS contracts |
| 0.8.0 | Linux then Windows/macOS, Firefox/Chrome, supported Apple and wearable companions |
| 1.0.0 | Independent recovery, security, accessibility, performance, interoperability and release gates |
I treat these as milestones, not deadlines or delivered releases. I will introduce data-loss guards in the foundation, not postpone basic safety until 0.6.0. No production cutover before verified Candidate acceptance and authorized migration.
