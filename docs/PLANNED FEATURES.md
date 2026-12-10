# GoreeCloud DAV Connect — Planned Features

| Document control | Value |
|---|---|
| Document type | Project planning record |
| Authority | GoreeCloud founder |
| Status | Public repository planning baseline; implementation unverified |
| Internal document revision | rev.2 |
| External document version | Not assigned |
| Prepared | 2026-12-10 |
| Last edited | 2026-12-10T11:40:00+00:00 |
| Canonical location | GoreeCloud/dav-connect/docs/PLANNED FEATURES.md |
| Scope | DAV Connect |
| Format | UTF-8 Markdown (.md) |

## Core
I will support CardDAV vCard 3/4, two-way contacts, groups, images, custom fields, read-only/shared address books, selective sync and duplicate linking; CalDAV events, recurring instances, exceptions, attendees/invitations, reminders, time zones, free/busy, colors, shared/read-only collections and ICS/Webcal; VTODO/VJOURNAL, subtasks, recurrence, completion, priorities and deadlines, Tasks.org/OpenTasks/jtx Board adapters where supported; WebDAV browsing, Android SAF, upload/download/copy/move/rename, preview, offline cache, supported resumable transfers and Sync handoff. Unlimited connections subject to device/server capacity, profiles, QR enrollment, discovery, per-collection policies, permissions and diagnostics.
## Signature capabilities
| Capability | Intended outcome |
|---|---|
| Sync Intelligence | Adaptive scheduling, battery/network/server-aware policy |
| SyncGuard | Deletion threshold, loops, anomalies, guarded overwrites |
| Sync Timeline | Searchable redacted operation history |
| Conflict Studio | Three-way, field-level comparison and controlled resolution |
| Connection Hub | Accounts, collections, provider capabilities and apps |
| Sync Doctor | DNS/TLS/permission/auth/scheduler troubleshooting |
| Recovery Vault | Encrypted local pending changes and recovery checkpoints, opt-in retention |
| SyncFlow | Schedules, conditions, triggers, scoped Mesh automation |
| Sync Radar | Discovery and health |
| Migration Studio | Previewed, verified, explicitly authorized migration |
## Administration and clients
I will support optional device/fleet control, revocation, remote requests, policies, health/notifications, audit, headless jobs, explicit server-to-server mappings; CLI/API/MCP, optional AI assistance, native Android, tablets/foldables, Linux/Windows/macOS, limited iOS/iPadOS, Wear OS and optional Firefox/Chrome endpoint handoff. No TV client. Every control must show real availability and failure states; no pretend features.

## Foundation status

Offline planner and synthetic journal are now in development; complete SyncGuard, Conflict Studio, durable encrypted Recovery Vault, remote verification, semantic DAV conversion, real providers, service/UI and all other roadmap features remain planned. No verified full-feature completion.
