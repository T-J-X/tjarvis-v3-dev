# Host Clean State

Verified on remote host `tjarvis-node` at `100.72.197.69`.

## Active TJARVIS Path

```text
/home/terry/tjarvis-v3-rust
```

## Legacy Archive

```text
/home/terry/legacy-archive/tjarvis-pre-v3-20260701T040920Z
```

Moved into the archive:

- `tjarvis-current`
- `tjarvis-local-dev`
- `tjarvis-backups`
- `tjarvis-docker-audit.sh`
- old editor metadata for the retired tree

Old `.env` contents were not read or printed.

## Active Docker State

Containers:

```text
tjarvis-v3-postgres-1
tjarvis-v3-libretranslate-1
```

Volume:

```text
tjarvis-v3_postgres_data
```

Network:

```text
tjarvis-v3_tjarvis_private
```

Compose project:

```text
tjarvis-v3
```

## Removed Legacy Docker State

Removed old volumes:

```text
tjarvis-current_tjarvis_current_libretranslate_db
tjarvis-current_tjarvis_current_libretranslate_models
tjarvis-current_tjarvis_current_libsql
tjarvis-dev_tjarvis_current_libretranslate_db
tjarvis-dev_tjarvis_current_libretranslate_models
```

Removed old networks:

```text
tjarvis-command-center_default
tjarvis-ide_default
```

## Policy

V3 is the only active TJARVIS deployment. Legacy archives are not a source of code, config, or secrets for V3.

