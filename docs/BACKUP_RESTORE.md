# Backup And Restore

Backups are mandatory because PostgreSQL is the source of truth.

The CLI uses the Compose Postgres container:

- `tjarvisctl backup create` writes a custom-format `pg_dump` file to `TJARVIS_BACKUP_DIR`.
- `tjarvisctl backup list` lists backup files and sizes.
- `tjarvisctl backup verify --file <path>` runs `pg_restore --list`.
- `tjarvisctl backup restore --file <path>` runs `pg_restore --clean --if-exists` and refuses to run when `TJARVIS_ENV=production`.

Future hardening should verify restores against a disposable database before live restore.
