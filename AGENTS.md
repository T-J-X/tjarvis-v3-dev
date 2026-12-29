# Working on TJARVIS V3

Use the [readiness board](docs/STATUS.md#v3-readiness) for current work and the [isolated checks](docs/ISOLATED_VALIDATION.md) for acceptance. This project covers the existing V3 bot and admin console. Keep V4 separate. Historical handovers and live checklists do not authorize deployment.

## Scope and ownership

- The coordinator verifies the current PR head and base, preserves existing edits and assigns one writer per file. Keep Rust, dashboard and independent review work separate when running in parallel.
- Rust owns guild authorization, write gates, jobs and PostgreSQL. The admin reviewer checks the compiled Next routes against synthetic fixtures. Follow [admin instructions](apps/admin/AGENTS.md) and the installed Next guides before editing the dashboard. The [existing preview rules](.agents/AGENTS.md) govern UI review links.
- The reviewer checks the diff, audit results and package contents. Use synthetic data and disposable services only. Keep credentials, private messages, private screenshots, archives and host configuration out of patches. Owner-approved synthetic product screenshots may be included only in README documentation with reviewed provenance and no live data (see [README capture provenance](docs/readme-assets/PROVENANCE.md)). Never run live provisioning or service installers as a test.

## Skills and tools

For dashboard work, follow the [V3 review skill](.agents/skills/v3-dashboard-review/SKILL.md) and [current visual review](task.md). The readiness board remains the record for broader V3 work.

The review workspace provided `cloud-environment:cloud-environment-runtime` for setup, `codex-security:resolve-dependency-alert` and `codex-security:fix-finding` for advisory review, and `openai-library:library` for private delivery. Recheck availability each session.

Use the GitHub connector for refs and CI evidence and the Library connector for authorized private handoffs. No project MCP server is required. Git, Cargo, npm, Docker and Playwright perform local checks. No Discord or production database connector is needed. If a tool is missing, run the independent checks and record the gap.

## Signing handoff

Record the branch, signed parent, tested tree, commands and remaining failures. Stage only reviewed paths. Run `git diff --cached --check` and record the final `git write-tree` result, including documentation. Export `git diff --cached --full-index --binary` to a patch outside the checkout. Record its SHA-256 and verify replay against the parent. If the branch moves, reconcile before signing. The owner signs locally with GPG. Keep private keys off the cloud workspace.
