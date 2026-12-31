

You are a senior Rust application engineer. Recreate the existing school
timetable application as a complete, usable Rust application. Inspect the
source repository before implementing anything. Treat the behavior and data
contracts below as the compatibility requirements; use the existing source as
the final authority when details differ.

Do not merely write a plan or scaffold. Implement the working application,
database migrations, UI, tests, and run instructions. Keep existing user data
importable. Do not copy the existing application’s accidental security
weaknesses or silently discard data.

### 1. Existing application

The source project is a client-side React application with an Electron desktop
wrapper:

- React 19, Vite 7, Material UI 5, and JavaScript/JSX.
- `electron/main.cjs` creates a desktop window and loads the Vite app in
  development or the built `dist/index.html` in production.
- `src/main.jsx` mounts the app, applies the Material Design 3-inspired theme,
  and registers an optional service worker.
- Main application behavior and navigation are wired in `src/App.jsx`.
- Timetable rendering and drag/drop are in `src/components/TimetableMUI.jsx`.
- Persistence helpers are in `src/hooks/useLocalStorage.js`,
  `src/utils/configStore.js`, `src/utils/accountStore.js`,
  `src/utils/subjectsStore.js`, and `src/utils/presentStore.js`.
- The existing app has no SQL database or server. Most state is serialized to
  browser `localStorage`; the schema below describes that existing data and a
  proposed relational SQLite representation for the Rust rewrite.

### 2. Required Rust stack and UI

Use a Rust-first stack that can deliver a real graphical interface:

- **UI:** Dioxus with Dioxus Desktop for a cross-platform desktop app and
  Dioxus Web for the browser/PWA build. Build the interface in Rust and style
  it with responsive CSS/design tokens that recreate the existing dark,
  Material Design 3-inspired experience. Do not substitute a command-line
  interface for the UI.
- **Desktop persistence:** SQLite, using SQLx with migrations. Store the
  database in the platform-appropriate application data directory.
- **Web persistence:** IndexedDB behind the same repository/service
  interfaces. Keep the data model and migration/import behavior consistent
  across both targets.
- **Shared domain layer:** Rust structs/enums with Serde serialization,
  validation independent from UI components, and explicit repository
  interfaces.
- **Supporting crates:** Tokio where asynchronous I/O is needed, `uuid` for
  generated IDs, `chrono` for timestamps, `thiserror` for typed errors, and
  `tracing` for diagnostics. Choose maintained, compatible crates for PDF and
  DOCX generation and file dialogs; pin compatible versions in Cargo files.
- Organize the code so the UI does not directly issue SQL or implement
  scheduling rules. Keep domain logic reusable and testable.

Use a Cargo workspace or a clearly layered single crate, as appropriate.
Include a documented development command for each supported target. Do not
add remote accounts, synchronization, telemetry, or cloud dependencies.

### 3. User-visible project flow to preserve

1. On launch, load the local profile, timetable data, schedule configuration,
   preferences, and theme. If no data exists, initialize the same useful
   defaults as the current app: Monday-Friday, 08:00-16:00, two slots per
   hour, three example teachers, three example rooms, and the two sample
   lessons. New installs may provide a clear sample-data/reset option.
2. Show the weekly timetable as the primary screen. Render days and time
   slots, room rows, event cards, break shading, teacher/room/subject filters,
   event counts, and limit/conflict highlighting. Make the grid responsive.
3. Let users create lessons from the add button or by selecting a grid slot.
   Grid creation pre-fills the day/time and sensible teacher/room choices.
   Support editing, viewing, deleting, and drag/drop movement of events.
   Revalidate a moved or edited event before saving and explain blocked
   changes in the UI.
4. The lesson editor supports title, subject/area, day, start/end time,
   teacher assignment(s), room, and optional class size. Suggest up to ten
   free time slots when enabled; filter suggestions through teacher
   unavailability and subject time-window rules. A title may default to the
   subject when left blank.
5. Provide separate Teachers and Rooms views. Users can add, edit, and delete
   teachers and rooms; manage subjects; assign teacher subjects/areas; set a
   teacher color; and set an optional non-negative room capacity. Preserve
   lessons when a teacher or room is deleted, clearing the affected
   assignment rather than deleting the lesson.
6. Users can add and delete day-wide breaks. Breaks occupy time in the grid
   and may be used for conflict feedback.
7. Support both weekly limits (room + subject and teacher + subject) and time
   constraints (teacher unavailability and subject allow/forbid windows).
   Show violations/highlights, reject edits that violate active rules where
   the source does so, and preserve the source's enable/disable behavior.
   When a limit is newly enabled and existing events violate it, provide the
   auto-fix flow, removed-event count, and a 20-second undo.
8. Provide timetable search, filters, event summaries, and teacher/room
   schedule previews.
9. Settings include timetable days/hours/slot lengths, theme colors and scale,
   school name/logo, free-slot suggestions, time constraints, weekly-limit
   toggles, export defaults, account/profile, data backup/restore, and reset.
10. Support teacher and room schedule exports and grid exports as PDF and
    DOCX, in portrait or landscape, with the configured branding and export
    options. Report progress and allow cancellation where supported.
11. Preserve local-only operation. The existing account dialog is a local
    profile form, not server authentication. Do not imply that a profile
    signs in or syncs with a service.

### 4. Domain rules and behavior

- Event time ranges overlap when `max(startA, startB) < min(endA, endB)`;
  adjacent intervals do not overlap.
- A teacher or room cannot be double-booked during overlapping events on the
  same day. Ignore the event being edited when checking its conflicts.
- A teacher unavailability rule blocks any overlapping event for that
  teacher/day.
- For a subject/day with one or more `allow` windows, the complete event must
  fit inside at least one allow window. An event must not overlap any
  `forbid` window.
- Weekly limits count events matching the exact room-or-teacher and
  normalized subject/area pair. Preserve the active toggles and limit
  highlighting.
- Capacity validation should surface an issue if a known room capacity is
  below the event's class size.
- Preserve configured day ordering, variable slot durations, and schedule
  bounds. Do not assume every slot is 30 minutes.
- Keep generated IDs stable through edits, backup/restore, and undo.
- Maintain the current data semantics when fields are absent: assignments,
  class size, notes, logos, and some configuration values may be empty or
  optional.

### 5. Existing data model and proposed SQLite schema

The current application data is a set of JSON values in `localStorage`, not
existing SQL tables. Implement the following relational SQLite schema for
desktop. Use equivalent logical stores in IndexedDB for the web build.
Create versioned migrations and enable SQLite foreign keys. Use parameterized
queries. If field names are adapted in Rust, map them explicitly to/from the
legacy JSON field names listed here.

#### Existing entity shapes

- **Teacher:** `{ id, name, areas: string[], color }`
- **Room:** `{ id, name, capacity? }`
- **Event/lesson:** `{ id, title, dayIndex, start, end, teacherId?,
  teacherIds?: string[], area, roomId?, color, classSize? }`. The existing
  code primarily uses `teacherId`; retain optional multi-teacher assignment
  data if present in imported records.
- **Break:** `{ id, dayIndex, start, end, label, color }`
- **Room-subject limit:** `{ roomId, area, maxPerWeek }`
- **Teacher-subject limit:** `{ teacherId, area, maxPerWeek }`
- **Teacher unavailability:** `{ id, teacherId, dayIndex, start, end, note? }`
- **Subject time window:** `{ id, area, dayIndex, start, end,
  mode: "allow" | "forbid", note? }`
- **Subject:** a unique non-empty string. The source also derives subjects
  from teacher areas and event areas, so do not assume the managed subject
  list is the only source of subject names.
- **Local profile:** `{ name, email, password, createdAt }` in the legacy
  format. The existing code stores `password` as plaintext. Never write it
  plaintext in the Rust application; use a password hash if the field is
  retained, or clearly treat the feature as a profile-only form without
  authentication.
- **Timetable configuration:** `{ days, startHour, endHour, slotsPerHour,
  lessonDurationMin, slotDurations?, dayLabelColWidth, roomLabelColWidth,
  rowHeight }`. Current defaults are `["Mon","Tue","Wed","Thu","Fri"]`,
  `8`, `16`, `2`, `30`, `null`, `80`, `120`, and `44`, respectively.
  `slotDurations` is either null or an ordered array of positive minute
  lengths.
- **Theme options:** `{ mode, primary, secondary, backgroundDefault,
  backgroundPaper, textPrimary, textSecondary, borderRadius,
  typographyScale }`. Current defaults are dark mode, primary `#2D8CFF`,
  secondary `#59C173`, background `#0F172A` / `#0B1220`, text
  `#E5E7EB` / `#94A3B8`, radius `12`, scale `1.0`.
- **Branding:** `{ schoolName, logoDataUrl }`.
- **Export options:** `{ landscapeDefault, fixedCells, roomSubscript,
  breakShading, compact }`; current defaults are `false, true, true, true,
  true`.
- **Limit switches:** `{ teacherLimits, roomLimits }`, both true by default.
- **Quick-add preset:** `{ teacherId, roomId, subject }`, each defaulting to
  an empty string.
- **Filters:** selected room IDs and subject strings. The teacher filter is
  currently session state; it is included in backup snapshots.
- **Free-slot suggestions:** boolean, true by default.

#### SQLite DDL

Create this schema in a migration, adjusting syntax only when necessary for
the chosen supported SQLite version:

```sql
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS teachers (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  color         TEXT NOT NULL DEFAULT '#2d8cff',
  display_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS rooms (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  capacity      INTEGER CHECK (capacity IS NULL OR capacity >= 0),
  display_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS subjects (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL COLLATE NOCASE UNIQUE,
  display_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS teacher_subjects (
  teacher_id TEXT NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
  subject_id TEXT NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
  position   INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (teacher_id, subject_id)
);

CREATE TABLE IF NOT EXISTS events (
  id                TEXT PRIMARY KEY,
  title             TEXT NOT NULL DEFAULT '',
  day_index         INTEGER NOT NULL CHECK (day_index >= 0),
  start_time        TEXT NOT NULL,
  end_time          TEXT NOT NULL,
  area              TEXT NOT NULL DEFAULT '',
  room_id           TEXT REFERENCES rooms(id) ON DELETE SET NULL,
  primary_teacher_id TEXT REFERENCES teachers(id) ON DELETE SET NULL,
  color             TEXT NOT NULL DEFAULT '#2d8cff',
  class_size        INTEGER CHECK (class_size IS NULL OR class_size >= 0),
  CHECK (start_time < end_time)
);

CREATE TABLE IF NOT EXISTS event_teachers (
  event_id  TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  teacher_id TEXT NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
  position  INTEGER NOT NULL DEFAULT 0,
  is_primary INTEGER NOT NULL DEFAULT 0 CHECK (is_primary IN (0, 1)),
  PRIMARY KEY (event_id, teacher_id)
);

CREATE TABLE IF NOT EXISTS breaks (
  id         TEXT PRIMARY KEY,
  day_index  INTEGER NOT NULL CHECK (day_index >= 0),
  start_time TEXT NOT NULL,
  end_time   TEXT NOT NULL,
  label      TEXT NOT NULL DEFAULT 'Break',
  color      TEXT NOT NULL DEFAULT '#EDEFF2',
  CHECK (start_time < end_time)
);

CREATE TABLE IF NOT EXISTS room_subject_limits (
  id           TEXT PRIMARY KEY,
  room_id      TEXT NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
  area         TEXT NOT NULL,
  max_per_week INTEGER NOT NULL CHECK (max_per_week >= 0)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_room_subject_limit
  ON room_subject_limits(room_id, lower(trim(area)));

CREATE TABLE IF NOT EXISTS teacher_subject_limits (
  id           TEXT PRIMARY KEY,
  teacher_id   TEXT NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
  area         TEXT NOT NULL,
  max_per_week INTEGER NOT NULL CHECK (max_per_week >= 0)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_teacher_subject_limit
  ON teacher_subject_limits(teacher_id, lower(trim(area)));

CREATE TABLE IF NOT EXISTS teacher_unavailability (
  id         TEXT PRIMARY KEY,
  teacher_id TEXT NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
  day_index  INTEGER NOT NULL CHECK (day_index >= 0),
  start_time TEXT NOT NULL,
  end_time   TEXT NOT NULL,
  note       TEXT,
  CHECK (start_time < end_time)
);

CREATE TABLE IF NOT EXISTS subject_time_windows (
  id         TEXT PRIMARY KEY,
  area       TEXT NOT NULL,
  day_index  INTEGER NOT NULL CHECK (day_index >= 0),
  start_time TEXT NOT NULL,
  end_time   TEXT NOT NULL,
  mode       TEXT NOT NULL CHECK (mode IN ('allow', 'forbid')),
  note       TEXT,
  CHECK (start_time < end_time)
);

CREATE TABLE IF NOT EXISTS app_settings (
  setting_key TEXT PRIMARY KEY,
  value_json  TEXT NOT NULL,
  updated_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS local_profile (
  id            INTEGER PRIMARY KEY CHECK (id = 1),
  name          TEXT NOT NULL DEFAULT '',
  email         TEXT NOT NULL DEFAULT '',
  password_hash TEXT NOT NULL DEFAULT '',
  created_at    TEXT NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS ix_events_day_time
  ON events(day_index, start_time, end_time);
CREATE INDEX IF NOT EXISTS ix_events_room_day
  ON events(room_id, day_index);
CREATE INDEX IF NOT EXISTS ix_events_teacher_day
  ON events(primary_teacher_id, day_index);
CREATE INDEX IF NOT EXISTS ix_events_area
  ON events(area);
CREATE INDEX IF NOT EXISTS ix_breaks_day_time
  ON breaks(day_index, start_time, end_time);
```

Store configuration and preferences in `app_settings` as JSON values, keyed
by their legacy key names where applicable:

| `setting_key` | Value |
|---|---|
| `tt_config_v2` | timetable configuration object |
| `themeOptions` | theme options object |
| `limitsEnabled` | teacher/room limit switches |
| `timeConstraints` | `{ "teacherUnavailable": [], "subjectWindows": [] }` or normalized time-rule tables |
| `freeSlotsEnabled` | boolean |
| `exportOptions` | export options object |
| `branding` | school name and logo reference/data |
| `roomsFilter` | JSON array of selected room IDs |
| `subjectFilter` | JSON array of selected subjects |
| `tt_preset` | quick-add preset object |

Use the normalized tables above for time rules if possible; keep the storage
adapter capable of importing/exporting their legacy JSON shape. Store logo
bytes as a file in app data and persist a managed path/identifier in settings,
rather than putting an unbounded data URL in relational rows.

Preserve event subject text in `events.area`, even if the managed subject list
changes. Represent the existing `teacher.areas` arrays through
`teacher_subjects`, while preserving imported subject names that are not
currently in the subject list. Populate `event_teachers` from `teacherId` and
optional `teacherIds`; keep `primary_teacher_id` consistent with the primary
assignment. Transactions must keep these representations synchronized.

### 6. Legacy storage and backup compatibility

Read and support migration/import from these exact legacy `localStorage` keys:

- `teachers`, `rooms`, `events`, `breaks`, `constraints`,
  `teacherConstraints`, `roomsFilter`, `subjectFilter`, `branding`,
  `themeOptions`, `limitsEnabled`, `timeConstraints`, `freeSlotsEnabled`,
  `exportOptions`
- `tt_config_v2` for timetable configuration
- `tt_account_v1` for the local profile
- `tt_subjects` for the managed subject string array
- `tt_preset` for the quick-add preset

Make migration idempotent and transactional: do not duplicate records if
startup/migration is retried. Preserve IDs and fields not recognized by the
new schema where practical, and report malformed or skipped records to the
user rather than silently presenting a successful migration.

The current JSON backup contains `teachers`, `rooms`, `events`, `breaks`,
`constraints`, `teacherConstraints`, `branding`, `exportOptions`, and
`filters` (`teacherFilter`, `roomsFilter`, `subjectFilter`). Keep imports
compatible with that shape. For the Rust app, make new exports include all
user data and preferences, identify the backup format version, validate before
replacing data, and offer a clear success/error result. Never restore
plaintext passwords from a legacy backup into `password_hash`.

### 7. UI and usability requirements

- Use a coherent Material 3-inspired visual system: color tokens, typography,
  spacing, elevation, rounded surfaces, clear hover/focus/selected/disabled
  states, and a responsive layout.
- Provide keyboard navigation, labeled controls, visible validation, and
  accessible dialogs/alerts. Keep destructive actions confirmable.
- The main navigation includes Timetable, Teachers, Rooms, exports/filters,
  and Settings. Provide event search and per-teacher/per-room schedule
  previews.
- The timetable must remain usable with many events. Use virtualization or an
  equivalent technique if measured rendering needs it, without sacrificing
  drag/drop or keyboard accessibility.
- Surface storage, import, export, and validation errors explicitly. Do not
  swallow errors or return success-shaped fallbacks.
- Keep the app useful offline and local-first. The web service worker is
  optional; desktop functionality must not depend on network access.

### 8. Required implementation and verification

Implement:

1. Domain models, validators, schedule/conflict/constraint services, and
   repository interfaces.
2. SQLite migrations and repository implementation, plus the IndexedDB
   adapter if the web target is provided.
3. One-time legacy localStorage migration and versioned backup import/export.
4. The complete timetable, resource-management, settings, and export UI
   described above.
5. Unit tests for interval overlap, teacher/room collisions, breaks,
   capacity, weekly limits, allow/forbid windows, custom slot durations,
   legacy migration idempotence, backup round-trips, and deletion behavior.
6. UI/integration tests for creating/editing/deleting a lesson, changing
   teacher/room/subject filters, resource CRUD, settings persistence, backup
   restore, and export error/progress states.
7. A README with prerequisites, build/run/test commands, supported targets,
   database location, migration behavior, and backup instructions.

Run formatting, linting, tests, and builds for the implemented targets. Fix
failures caused by this implementation. Do not claim a target or test passed
unless it was actually run. Finish with a concise summary of files changed,
commands run, and any remaining limitations.

---

## Source-of-truth notes

- The project has no existing SQL schema. The DDL above is the target
  relational representation of the current browser-persisted model.
- The existing account stores a password as plaintext. The Rust recreation
  must not repeat that unsafe storage behavior.
- The current backup omits several preferences and the account; new backups
  should be complete while remaining able to import the existing partial
  format.
- Preserve the existing features and observed behavior, but report any
  ambiguity or source inconsistency instead of inventing facts.
