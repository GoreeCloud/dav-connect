# DAV Connect

| Document control | Value |
|---|---|
| Internal document revision | rev.2 |
| Last edited | 2026-12-10T11:40:00+00:00 |
| Status | Offline development core; no live DAV transport |
| Canonical location | GoreeCloud/dav-connect/README.md |

I will build a native, privacy-first, open-source DAVx5 alternative for Android and optional self-hosted/headless and desktop clients. Direct CalDAV, CardDAV, VTODO and WebDAV synchronization, durable conflict preservation, recovery, diagnostics, native providers, and an optional web control center are planned. Independent server compatibility is a goal; no mandatory account, ads or paywall.

This development revision provides an offline reconciliation library and synthetic CLI backed by a SQLite journal. No live network, authentication, DAV providers, Android application, released artifacts, or validated integrations. Use synthetic data only; the journal is not encrypted.

## Development verification

Requires Rust 1.99.1. Run `cargo +1.99.1 test --locked`, `cargo +1.99.1 clippy --locked --all-targets -- -D warnings`, and `cargo +1.99.1 run --locked -- demo`. The CLI only supports `--help`, `--version`, `doctor` and `demo`; no real records, file paths, credentials or network targets are accepted. See [offline core specification](docs/OFFLINE-CORE.md). See [roadmap](docs/ROADMAP.md), [planned features](docs/PLANNED%20FEATURES.md), [implemented features](docs/IMPLEMENTED%20FEATURES.md), [competitive objectives](docs/COMPETITIVE-OBJECTIVES.md), [integrations](docs/INTEGRATIONS.md) and [changelogs](docs/CHANGELOGS.md). Original code will use GPL-3.0-only; third-party obligations require qualification before import. See [LICENSE](LICENSE).
