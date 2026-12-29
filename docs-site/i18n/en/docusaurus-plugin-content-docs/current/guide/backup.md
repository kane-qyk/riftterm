# Backup

RiftTerm's backup and migration capabilities all run locally: encrypted `.rift` full backups, data-directory migration archives, and automatic safety backups taken before database migrations.

## Full `.rift` backups

`.rift` export/import is the configuration backup and migration path. A backup covers the application's full data contract:

- Connections, groups, and connection icons
- Proxies, tunnels, and quick commands
- Notes and folders
- Passwords, private keys, OTP, and AI configuration secrets (encrypted together with the backup file)
- Custom themes, keybindings, and appearance preferences
- Host trust records and other local settings

Export and import both require a **master password** set first (**Settings → Security**); after importing a `.rift` file, restart the application. Backup files currently use two portable snapshot format versions: schema 3 (full backup) and schema 5 (backups that include local records). Full backups written by older RiftTerm versions remain readable and importable.

Recommended use:

- Before upgrading or switching installation channels (for example, export a `.rift` backup in Preview, then import it after installing Stable)
- Before making large-scale connection, OTP, or quick-command changes, as a rollback point
- When moving to a new device, or when you need to migrate secrets and full application settings

## Data-directory backups and migration

Installed builds keep bootstrap configuration, logs, and crash reports in the fixed installation directory; the selected data root contains the database, plugins, and recordings. When switching or migrating the data directory, RiftTerm will:

- Stage and verify the database, plugins, and recordings together, hashing every regular file with SHA-256 and syncing it to disk
- Use a migration journal to mark incomplete publication; an interrupted copy can resume without deleting unrelated files
- When replacing the default directory, first archive the old database, plugins, recordings, and marker under `data-directory-backups/<migration UUID>/` in the installation directory, retaining both source and archive
- If the selected directory is missing or unusable at startup, enter recovery instead of silently recreating an empty database; failed migrations stay in recovery until retried or explicitly cancelled

Portable layouts remain unchanged and do not expose data-directory switching.

## Safety backups

The application automatically exports and verifies safety backups before performing database migrations, as the recovery point when a migration fails. Data-directory migration archives (previous section) also serve as the rollback point for directory-level recovery.

## Troubleshooting and recommendations

- If a `.rift` import fails, first confirm the master password is correct and the backup file is intact; back up the current data directory before retrying
- Treat backups that contain secrets as sensitive credentials: store them securely and delete old copies when they are no longer needed
- For data-directory problems, check the `data-directory-backups/` archives in the installation directory and the recovery prompts first
