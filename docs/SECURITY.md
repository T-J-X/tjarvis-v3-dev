# Security

- Do not read or reuse legacy V1/V2 `.env` secrets.
- New V3 credentials must come from fresh Developer Portal/provider setup, not from retired archives.
- Do not commit `.env`.
- Do not log Discord tokens, webhook tokens, OAuth secrets, database passwords, or API keys.
- Keep admin UI private-first.
- Default all external Discord writes to dry-run mode.
- Live webhook create/check/send requires `TJARVIS_WRITE_MODE=live`, a new V3 `DISCORD_TOKEN`, and `TJARVIS_WEBHOOK_TOKEN_KEY`.
- Store Discord webhook tokens only as sealed ciphertext in PostgreSQL.
