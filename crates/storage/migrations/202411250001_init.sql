PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS teachers (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  color TEXT NOT NULL DEFAULT '#2d8cff',
  display_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS rooms (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  capacity INTEGER CHECK (capacity IS NULL OR capacity >= 0),
  display_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS subjects (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL COLLATE NOCASE UNIQUE,
  display_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS teacher_subjects (
  teacher_id TEXT NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
  subject_id TEXT NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
  position INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (teacher_id, subject_id)
);

CREATE TABLE IF NOT EXISTS events (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL DEFAULT '',
  day_index INTEGER NOT NULL CHECK (day_index >= 0),
  start_time TEXT NOT NULL,
  end_time TEXT NOT NULL,
  area TEXT NOT NULL DEFAULT '',
  room_id TEXT REFERENCES rooms(id) ON DELETE SET NULL,
  primary_teacher_id TEXT REFERENCES teachers(id) ON DELETE SET NULL,
  color TEXT NOT NULL DEFAULT '#2d8cff',
  class_size INTEGER CHECK (class_size IS NULL OR class_size >= 0),
  CHECK (start_time < end_time)
);

CREATE TABLE IF NOT EXISTS event_teachers (
  event_id TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  teacher_id TEXT NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
  position INTEGER NOT NULL DEFAULT 0,
  is_primary INTEGER NOT NULL DEFAULT 0 CHECK (is_primary IN (0,1)),
  PRIMARY KEY (event_id, teacher_id)
);

CREATE TABLE IF NOT EXISTS breaks (
  id TEXT PRIMARY KEY,
  day_index INTEGER NOT NULL CHECK (day_index >= 0),
  start_time TEXT NOT NULL,
  end_time TEXT NOT NULL,
  label TEXT NOT NULL DEFAULT 'Break',
  color TEXT NOT NULL DEFAULT '#EDEFF2',
  CHECK (start_time < end_time)
);

CREATE TABLE IF NOT EXISTS room_subject_limits (
  id TEXT PRIMARY KEY,
  room_id TEXT NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
  area TEXT NOT NULL,
  max_per_week INTEGER NOT NULL CHECK (max_per_week >= 0)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_room_subject_limit
  ON room_subject_limits(room_id, lower(trim(area)));

CREATE TABLE IF NOT EXISTS teacher_subject_limits (
  id TEXT PRIMARY KEY,
  teacher_id TEXT NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
  area TEXT NOT NULL,
  max_per_week INTEGER NOT NULL CHECK (max_per_week >= 0)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_teacher_subject_limit
  ON teacher_subject_limits(teacher_id, lower(trim(area)));

CREATE TABLE IF NOT EXISTS teacher_unavailability (
  id TEXT PRIMARY KEY,
  teacher_id TEXT NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
  day_index INTEGER NOT NULL CHECK (day_index >= 0),
  start_time TEXT NOT NULL,
  end_time TEXT NOT NULL,
  note TEXT,
  CHECK (start_time < end_time)
);

CREATE TABLE IF NOT EXISTS subject_time_windows (
  id TEXT PRIMARY KEY,
  area TEXT NOT NULL,
  day_index INTEGER NOT NULL CHECK (day_index >= 0),
  start_time TEXT NOT NULL,
  end_time TEXT NOT NULL,
  mode TEXT NOT NULL CHECK (mode IN ('allow','forbid')),
  note TEXT,
  CHECK (start_time < end_time)
);

CREATE TABLE IF NOT EXISTS app_settings (
  setting_key TEXT PRIMARY KEY,
  value_json TEXT NOT NULL,
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS local_profile (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  name TEXT NOT NULL DEFAULT '',
  email TEXT NOT NULL DEFAULT '',
  password_hash TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS ix_events_day_time ON events(day_index,start_time,end_time);
CREATE INDEX IF NOT EXISTS ix_events_room_day ON events(room_id,day_index);
CREATE INDEX IF NOT EXISTS ix_events_teacher_day ON events(primary_teacher_id,day_index);
CREATE INDEX IF NOT EXISTS ix_events_area ON events(area);
CREATE INDEX IF NOT EXISTS ix_breaks_day_time ON breaks(day_index,start_time,end_time);
