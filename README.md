# Timetable Rust

A local-first Rust recreation of the existing Electron/React timetable application.

## Prerequisites

Install the Rust toolchain before building:

```powershell
winget install Rustlang.Rustup
rustup default stable
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli
```

Windows users can alternatively use `rustup-init.exe`.

## Build and run

```powershell
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p timetable-app
```

Desktop development:

```powershell
cargo run -p timetable-app
```

Web development:

```powershell
dx serve --platform web -p timetable-app
```

Web production build:

```powershell
dx build --release --platform web -p timetable-app
```

## Targets

- Desktop: Dioxus Desktop + SQLite through SQLx.
- Web: Dioxus Web. Browser state is persisted in IndexedDB.
- No server, account synchronization, telemetry, or remote storage is used.

## Managing timetable data

Add subjects in **Subjects** first, then assign one or more catalog subjects to each teacher and lesson. On the weekly timetable, drag a lesson to a different day, room, or time slot to move it. Drop it into the temporary tray below the grid to park it while rearranging; its saved position stays unchanged until you drop it back onto the grid. Tray contents are session-only.

Use **Database editor** to load and edit the complete versioned JSON snapshot of the application models, including scheduling rules and settings. Invalid JSON or invalid model references are rejected before applying changes. Keep a backup before making bulk edits.

## Database

The desktop database is stored in the platform application-data directory:

- Windows: `%APPDATA%\Timetable\Timetable\timetable.db`
- Linux: `$XDG_DATA_HOME/Timetable/timetable.db` or `~/.local/share/Timetable/timetable.db`
- macOS: `~/Library/Application Support/Timetable/timetable.db`

SQLx migrations are transactional and live in `crates/storage/migrations`. The default database migration is idempotent and initializes the same useful sample data as the source app: Monday-Friday, 08:00-16:00, 30-minute slots, three teachers, three rooms, and two lessons.

## Backup

Use **Settings > Export backup** to write a versioned JSON snapshot. **Settings > Restore backup** validates and replaces local data. Legacy partial backups and the source app's `teachers`, `rooms`, `events`, `breaks`, `constraints`, `teacherConstraints`, `branding`, `exportOptions`, and `filters` shape are accepted. Plaintext legacy profile passwords are not restored.

The desktop adapter preserves event, teacher, room, and break IDs. Invalid or malformed records are reported in the restore result where practical.

## Project layout

- `crates/domain`: shared models, validation, overlap/conflict rules, free-slot suggestions, and backup types.
- `crates/storage`: SQLx SQLite repository and versioned migrations.
- `crates/app`: Dioxus desktop/web interface and PDF/DOCX export.

## Tests

```powershell
cargo test -p timetable-domain
cargo test -p timetable-storage
cargo test --workspace
```

The Rust toolchain is installed. Formatting passed locally; the first workspace test/build dependency compilation was stopped before completion.
