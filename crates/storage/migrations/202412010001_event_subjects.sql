CREATE TABLE IF NOT EXISTS event_subjects (
  event_id TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  subject_id TEXT NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
  position INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (event_id, subject_id)
);

INSERT OR IGNORE INTO subjects(id, name)
SELECT 'subject-' || lower(trim(area)), trim(area)
FROM events
WHERE trim(area) <> '';

INSERT OR IGNORE INTO event_subjects(event_id, subject_id, position)
SELECT e.id, s.id, 0
FROM events e
JOIN subjects s ON lower(trim(s.name)) = lower(trim(e.area))
WHERE trim(e.area) <> '';
