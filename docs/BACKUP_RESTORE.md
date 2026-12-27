# Backup and restore

PostgreSQL is the source of truth. Keep the backup directory private and on a filesystem that supports hard links. Use PostgreSQL client tools compatible with the server version.

## Connection identity

Use an explicit `DATABASE_URL` for the pool and backup tools. For TCP, `host` is the server name checked by `sslmode=verify-full` and `hostaddr` is an optional numeric IP to dial. Either query order works. An address alone supplies both values. Use a single host or socket. Duplicate host options, socket/address combinations and implicit TCP redirects through `PGHOSTADDR` are rejected.

Backup subprocesses start with a cleared environment. If the parent sets a nondefault `PGPORT` or `PGSSLMODE`, or supplies `PGSSLROOTCERT`, `PGSSLCERT` or `PGSSLKEY`, set the corresponding options explicitly in the URL. Otherwise backup creation and restore stop before contacting the database. See the [isolated TLS check](ISOLATED_VALIDATION.md#postgresql-tls).

## Create and verify

- `tjarvisctl backup create` and the queued `backup.create` job use the same configured `DATABASE_URL`, including Unix socket overrides. They write a custom-format dump in a private staging directory under `TJARVIS_BACKUP_DIR`. A unique file appears in the backup list only after verification. On Unix, new dump files use mode `0600`.
- `tjarvisctl backup list` shows files and sizes. The retention setting alone does not remove old files.
- `tjarvisctl backup verify --file <path>` uses `pg_restore` to read the archive and discard its SQL output. It makes no database connection. A successful read does not establish that the schema, extensions and data can be restored to another server.

The CLI and worker prefer installed tools. If a tool is missing, development environments can fall back to the local Compose database for creation and verification. This requires user and database `tjarvis`, an explicit `127.0.0.1:5432` endpoint, no URL query or Docker overrides, and matching Compose labels and port binding. A failed command never switches to a different database. The HTTP verifier and destructive restore require installed tools.

## Restore drill

Use a disposable database and a trusted synthetic dump for testing. Stop any workers on the disposable target before restoring, since a dump may contain queued jobs. Keep Discord credentials absent and isolate the test environment from external services. Discord Test mode does not protect PostgreSQL from destructive operations.

Set `TJARVIS_ENV` explicitly to `test` or `development` and set `DATABASE_URL` explicitly to the disposable target. Confirm that the URL points to the intended server as well as the database. For a fixture named `tjarvis_fixture`, the command is

```sh
tjarvisctl backup restore --file ./trusted-fixture.dump --confirm-database tjarvis_fixture
```

The database name must match exactly. Restore refuses production, unknown environments and implicit defaults. After verifying the same open file, it runs `pg_restore --clean --if-exists` in a single transaction and stops on errors. A successful restore replaces matching database objects. Check the expected synthetic rows, migration state and application behavior before considering a drill complete.
