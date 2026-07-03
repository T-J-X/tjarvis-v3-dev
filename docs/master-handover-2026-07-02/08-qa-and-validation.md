# QA And Validation

## Latest Validation

Date: 2026-07-02

Host build:

```bash
/home/terry/.cargo/bin/cargo fmt --all
/home/terry/.cargo/bin/cargo check -p tjarvis_ui
/home/terry/.cargo/bin/cargo build -p tjarvisd
```

Final host sanity:

```bash
/home/terry/.cargo/bin/cargo fmt --all -- --check
/home/terry/.cargo/bin/cargo check -p tjarvisd
curl -fsS http://100.72.197.69:8787/ready
```

Current expected ready response:

```json
{"status":"ready","database_ready":true,"error":null}
```

## Browser QA

The in-app browser surface was unavailable:

```text
BROWSERS=[]
```

Fallback used:

```text
Chrome + Playwright
```

Validated:

- mobile Guilds page
- desktop Guilds page
- footer/legal links
- page title
- old-label absence
- no `unknown` stale guild rows
- no console warnings/errors
- no horizontal overflow

## Live Mobile Metrics

Before mobile patch:

```text
Viewport: 390x844
Sidebar height: 371px
Content top: 387px
Forced single-line nav labels: yes
Console issues: 0
```

After mobile patch:

```text
Viewport: 390x844
Sidebar height: 251px
Content top: 265px
Body scroll width: 390px
Viewport width: 390px
Forced no-wrap nav labels: 0
Console issues: 0
```

## Source Hygiene

Old-label source scan:

```text
0 lines
```

Use the encoded scan from `05-operations-runbook.md` for future checks.

## Tests To Run Before Claiming Completion

Do not mark the active goal complete until these are proven:

- full workspace format/check/clippy/test passes
- admin mobile QA passes on all major pages
- Discord RBAC login callback is proven with real OAuth
- Translation Mesh live smoke is proven end-to-end
- Events recurring send/reminder live smoke is proven
- onboarding join/leave live smoke is proven
- Polls/Giveaways close/results/winner/reroll are implemented and tested
- live executors are either complete or explicitly scoped out by the owner
- no V1/V2 runtime leftovers are active
- no old-label strings are present in source/UI/docs

