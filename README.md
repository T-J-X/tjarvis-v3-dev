<div align="center">

# TJARVIS V3

**A self-hosted Discord administration platform by TJX**

Rust · Axum · PostgreSQL · Next.js

[Console](#the-console) · [Modules](#what-is-included) · [Architecture](#how-it-works) · [Validate](#validate-in-isolation)

</div>

TJARVIS V3 gives operators a single private console for Discord workflows, translation, events, permissions and operational checks. It is the standalone V3 implementation, separate from the larger modular SaaS under development in V4.

> **Development-ready source, not a public bot service.** The signed V3 source baseline passed its hosted source validation and security audit on 27 December 2026. Deployment and live-guild acceptance remain separate owner-controlled steps.

## The console

<img src="docs/readme-assets/v3-analytics.png" width="100%" alt="The TJARVIS V3 Analytics screen from the synthetic studio in Test mode, showing fixture audit entries by module." />

<p align="center">
  <a href="docs/readme-assets/v3-overview.png"><strong>Full server console</strong></a> ·
  <a href="docs/readme-assets/v3-account-mobile.png"><strong>Mobile account navigation</strong></a> ·
  <a href="docs/readme-assets/PROVENANCE.md">Capture provenance</a>
</p>

These are authentic earlier V3 review captures, not mockups. The synthetic studio shows Test mode, fixture counts and actual readiness controls; its warning state is illustrative, not current production telemetry.

## What is included

| Area | Current source and validation scope |
| --- | --- |
| Owner console | Next.js administration with Rust/Axum authentication and guild data. The built-in Leptos console is retained as a fallback. |
| Translation and events | Route planning, translation mesh, provider checks, event feed ingestion and guarded announcement workflows. |
| Community and moderation | Module settings, welcome/goodbye previews, polls, role workflows, ticket forms and moderation planning. Individual live execution remains gated. |
| Data and operations | PostgreSQL migrations, CLI database checks, backups, restore guards, audit receipts and daemon health/readiness. |
| Access | Separate shared-secret and signed-session authentication, dry-run defaults, and explicit guild/module/target checks before permitted live actions. |

## How it works

```mermaid
flowchart LR
    U["Operator"] --> N["Next.js admin"]
    N --> A["Rust / Axum API"]
    A --> D["PostgreSQL"]
    A --> W["Worker and guarded delivery"]
    W -. "Explicit live authorization" .-> G["Discord"]
    A --> L["Leptos fallback console"]
```

The browser is not execution authority. The backend decides access, validates the target and records receipts. Test mode is the default; live operations additionally require the daemon and guild to allow them, plus applicable module and target checks. See the [admin frontend contract](docs/NEXT_ADMIN_FRONTEND.md) and [operations runbook](docs/RUNBOOK.md).

## Validate in isolation

The [isolated validation guide](docs/ISOLATED_VALIDATION.md) contains safe commands for a disposable Linux workspace, including Rust, PostgreSQL TLS, backup/restore, packaging and the dashboard. The fixtures do not require real Discord credentials or an existing database.

- [Source Validation, signed baseline](https://github.com/T-J-X/tjarvis-v3-dev/actions/runs/52107831294)
- [Security Audit, signed baseline](https://github.com/T-J-X/tjarvis-v3-dev/actions/runs/52107831299)

The historical [status notes](docs/STATUS.md) document earlier milestones; the linked hosted runs are the signed source-readiness evidence.

## Developer login and operational safety

The optional developer login is a test-only owner session for one synthetic guild. It is disabled by default and rejected in production. Both services require an explicit development/test environment, RBAC mode, the expected guild ID and server-only credentials. Follow the [frontend contract](docs/NEXT_ADMIN_FRONTEND.md) before enabling it.

- Do not commit environment files or copy old V1/V2 credentials.
- Keep the admin console private; use PostgreSQL for production.
- Never enable live Discord writes solely because a fixture test passed.
- Read [agent guidance](AGENTS.md) before modifying the implementation.

## Copyright and licensing

TJARVIS V3 original source and documentation owned by TJX are all rights reserved. Public GitHub visibility is not an open-source or commercial-use license. See [the copyright notice](LICENSE.md); third-party materials remain under their own applicable terms.

Created by TJX.
