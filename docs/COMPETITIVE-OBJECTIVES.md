# GoreeCloud DAV Connect — Competitive Objectives

| Document control | Value |
|---|---|
| Document type | Project planning record |
| Authority | GoreeCloud founder |
| Status | Public repository planning baseline; implementation unverified |
| Internal document revision | rev.2 |
| External document version | Not assigned |
| Prepared | 2026-12-10 |
| Last edited | 2026-12-10T11:40:00+00:00 |
| Canonical location | GoreeCloud/dav-connect/docs/COMPETITIVE-OBJECTIVES.md |
| Scope | DAV Connect |
| Format | UTF-8 Markdown (.md) |

I will target parity with DAVx⁵'s Android CalDAV/CardDAV, task and WebDAV integration, multi-account management, discovery and background sync, then improve safe conflict preservation, diagnostics, recovery, web/CLI/MCP and self-hosted operation. Compare vdirsyncer headless workflows and native Apple account support; avoid claiming competitors lack features without evidence.
| Problem scenario from preliminary review | Acceptance target |
|---|---|
| Background sync delayed or suppressed | Expose reason, last attempt and pending queue; test Doze, reboot, permission changes and OEM scheduling |
| Battery drain from repeated failures | Retry budget, jitter, circuit breaker; measure failure-loop CPU/network/battery |
| Duplicates/unlinked contacts | Idempotent retry, stable source identity, non-destructive review; no duplicate after repeated unchanged sync |
| Unsynced changes lost or disappearing records after upgrade | Journal before mutation; crash/migration fixtures preserve all pending edits |
| Delayed uploads | Visible pending queue and deterministic convergence after connectivity resumes |
| Task/provider discovery mismatch | Capability matrix, diagnostics and adapter contract tests |
I will require no silent loss of unsynchronized records in synthetic fault tests, zero unauthorized cross-account writes, conditional conflict handling, documented provider limitations and comparison under identical workload. Historical reports are research leads, not proof current DAVx⁵ releases remain affected. See OPEN SOURCE AUDIT.md for actual reviewed source and remaining evidence gaps.

## First regression baseline

Offline synthetic tests now exercise incomplete-snapshot deletion denial, scope/epoch isolation, conflict-copy preservation, deletion spikes, stale journal writers and abrupt exit. These are narrow regression fixtures, not competitor benchmarks or real DAV interoperability evidence.
