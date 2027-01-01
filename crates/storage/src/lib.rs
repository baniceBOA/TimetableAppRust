use std::{collections::HashSet, path::PathBuf};

use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    Row, SqlitePool,
};
use timetable_domain::*;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid backup: {0}")]
    Backup(String),
}

pub type StorageResult<T> = std::result::Result<T, StorageError>;

#[derive(Clone)]
pub struct SqliteRepository {
    pool: SqlitePool,
}

impl SqliteRepository {
    pub async fn open() -> StorageResult<Self> {
        let path = database_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(sqlx::Error::Io)?;
        }
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn open_at(path: PathBuf) -> StorageResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(sqlx::Error::Io)?;
        }
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self { pool })
    }

    pub fn database_path() -> StorageResult<PathBuf> {
        database_path()
    }

    pub async fn initialize_defaults(&self) -> StorageResult<()> {
        let mut tx = self.pool.begin().await?;
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM teachers")
            .fetch_one(&mut *tx)
            .await?;
        if count == 0 {
            sqlx::query(
                "INSERT OR IGNORE INTO teachers(id,name,color,display_order) VALUES (?1,?2,?3,?4)",
            )
            .bind("t-1")
            .bind("Ms. Ahmed")
            .bind("#59c173")
            .bind(0)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "INSERT OR IGNORE INTO teachers(id,name,color,display_order) VALUES (?1,?2,?3,?4)",
            )
            .bind("t-2")
            .bind("Mr. Kamau")
            .bind("#2d8cff")
            .bind(1)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "INSERT OR IGNORE INTO teachers(id,name,color,display_order) VALUES (?1,?2,?3,?4)",
            )
            .bind("t-3")
            .bind("Mrs. Otieno")
            .bind("#f953c6")
            .bind(2)
            .execute(&mut *tx)
            .await?;
            for (id, name, capacity) in [
                ("r-1", "Room A2", 40),
                ("r-2", "Lab 2", 25),
                ("r-3", "Hall 1", 120),
            ] {
                sqlx::query("INSERT OR IGNORE INTO rooms(id,name,capacity,display_order) VALUES (?1,?2,?3,?4)")
                    .bind(id).bind(name).bind(capacity).bind(id == "r-1").execute(&mut *tx).await?;
            }
            for subject in [
                "Mathematics",
                "Physics",
                "English",
                "Literature",
                "Chemistry",
                "Biology",
            ] {
                let id = format!("subject-{}", subject.to_lowercase());
                sqlx::query(
                    "INSERT OR IGNORE INTO subjects(id,name,display_order) VALUES (?1,?2,?3)",
                )
                .bind(id)
                .bind(subject)
                .bind(0)
                .execute(&mut *tx)
                .await?;
            }
            sqlx::query("INSERT OR IGNORE INTO teacher_subjects(teacher_id,subject_id,position) SELECT 't-1',id,0 FROM subjects WHERE lower(name) IN ('mathematics','physics')")
                .execute(&mut *tx).await?;
            sqlx::query("INSERT OR IGNORE INTO teacher_subjects(teacher_id,subject_id,position) SELECT 't-2',id,0 FROM subjects WHERE lower(name) IN ('english','literature')")
                .execute(&mut *tx).await?;
            sqlx::query("INSERT OR IGNORE INTO teacher_subjects(teacher_id,subject_id,position) SELECT 't-3',id,0 FROM subjects WHERE lower(name) IN ('chemistry','biology')")
                .execute(&mut *tx).await?;
            sqlx::query("INSERT OR IGNORE INTO events(id,title,day_index,start_time,end_time,area,room_id,primary_teacher_id,color,class_size) VALUES (?1,?2,0,?3,?4,?5,?6,?7,?8,NULL)")
                .bind("sample-algebra").bind("Grade 8 Algebra").bind("09:00").bind("10:30")
                .bind("Mathematics").bind("r-1").bind("t-1").bind("#59c173").execute(&mut *tx).await?;
            sqlx::query("INSERT OR IGNORE INTO events(id,title,day_index,start_time,end_time,area,room_id,primary_teacher_id,color,class_size) VALUES (?1,?2,2,?3,?4,?5,?6,?7,?8,NULL)")
                .bind("sample-biology").bind("Biology Lab").bind("13:00").bind("15:00")
                .bind("Biology").bind("r-2").bind("t-3").bind("#f953c6").execute(&mut *tx).await?;
            sqlx::query("INSERT OR IGNORE INTO event_teachers(event_id,teacher_id,position,is_primary) VALUES ('sample-algebra','t-1',0,1)")
                .execute(&mut *tx).await?;
            sqlx::query("INSERT OR IGNORE INTO event_teachers(event_id,teacher_id,position,is_primary) VALUES ('sample-biology','t-3',0,1)")
                .execute(&mut *tx).await?;
            sqlx::query("INSERT OR IGNORE INTO event_subjects(event_id,subject_id,position) SELECT e.id,s.id,0 FROM events e JOIN subjects s ON lower(trim(s.name))=lower(trim(e.area))")
                .execute(&mut *tx).await?;
        }
        tx.commit().await?;
        self.ensure_default_settings().await
    }

    async fn ensure_default_settings(&self) -> StorageResult<()> {
        let mut tx = self.pool.begin().await?;
        let defaults = [
            (
                "tt_config_v2",
                serde_json::to_string(&TimetableConfig::default())?,
            ),
            (
                "themeOptions",
                serde_json::to_string(&ThemeOptions::default())?,
            ),
            (
                "limitsEnabled",
                serde_json::to_string(&LimitSwitches::default())?,
            ),
            (
                "timeConstraints",
                r#"{"teacherUnavailable":[],"subjectWindows":[]}"#.to_string(),
            ),
            ("freeSlotsEnabled", "true".to_string()),
            (
                "exportOptions",
                serde_json::to_string(&ExportOptions::default())?,
            ),
            (
                "branding",
                r#"{"schoolName":"School Timetable","logoDataUrl":""}"#.to_string(),
            ),
            ("roomsFilter", "[]".to_string()),
            ("subjectFilter", "[]".to_string()),
            (
                "tt_preset",
                r#"{"teacherId":"","roomId":"","subject":""}"#.to_string(),
            ),
        ];
        for (key, value) in defaults {
            sqlx::query(
                "INSERT OR IGNORE INTO app_settings(setting_key,value_json) VALUES (?1,?2)",
            )
            .bind(key)
            .bind(value)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_teachers(&self) -> StorageResult<Vec<Teacher>> {
        let rows = sqlx::query("SELECT id,name,color FROM teachers ORDER BY display_order,id")
            .fetch_all(&self.pool)
            .await?;
        let mut teachers = Vec::new();
        for row in rows {
            let id: String = row.try_get("id")?;
            let areas = sqlx::query("SELECT s.name FROM teacher_subjects ts JOIN subjects s ON s.id=ts.subject_id WHERE ts.teacher_id=?1 ORDER BY ts.position,s.name")
                .bind(&id).fetch_all(&self.pool).await?
                .into_iter().filter_map(|row| row.try_get("name").ok()).collect();
            teachers.push(Teacher {
                id,
                name: row.try_get("name")?,
                areas,
                color: row.try_get("color")?,
            });
        }
        Ok(teachers)
    }

    pub async fn save_teacher(&self, teacher: &Teacher) -> StorageResult<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("INSERT INTO teachers(id,name,color,display_order) VALUES (?1,?2,?3,(SELECT COUNT(*) FROM teachers)) ON CONFLICT(id) DO UPDATE SET name=excluded.name,color=excluded.color")
            .bind(&teacher.id).bind(&teacher.name).bind(&teacher.color).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM teacher_subjects WHERE teacher_id=?1")
            .bind(&teacher.id)
            .execute(&mut *tx)
            .await?;
        for (position, area) in teacher.areas.iter().enumerate() {
            let subject_id = format!("subject-{}", area.trim().to_lowercase());
            sqlx::query("INSERT OR IGNORE INTO subjects(id,name) VALUES (?1,?2)")
                .bind(&subject_id)
                .bind(area.trim())
                .execute(&mut *tx)
                .await?;
            let subject_id: String = sqlx::query_scalar(
                "SELECT id FROM subjects WHERE lower(trim(name))=lower(trim(?1))",
            )
            .bind(area.trim())
            .fetch_one(&mut *tx)
            .await?;
            sqlx::query("INSERT OR IGNORE INTO teacher_subjects(teacher_id,subject_id,position) VALUES (?1,?2,?3)")
                .bind(&teacher.id).bind(&subject_id).bind(position as i64).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn delete_teacher(&self, id: &str) -> StorageResult<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE events SET primary_teacher_id=NULL WHERE primary_teacher_id=?1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM teachers WHERE id=?1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_rooms(&self) -> StorageResult<Vec<Room>> {
        let rows = sqlx::query(
            "SELECT id,name,capacity,parent_room_id FROM rooms ORDER BY display_order,id",
        )
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| Room {
                id: row.try_get("id").unwrap_or_default(),
                name: row.try_get("name").unwrap_or_default(),
                capacity: row
                    .try_get::<Option<i64>, _>("capacity")
                    .ok()
                    .flatten()
                    .map(|v| v as u32),
                parent_room_id: row.try_get("parent_room_id").ok().flatten(),
            })
            .collect())
    }

    pub async fn save_subject(&self, name: &str) -> StorageResult<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(StorageError::Backup("subject name cannot be empty".into()));
        }
        let id = format!("subject-{}", normalize_subject(name));
        sqlx::query("INSERT OR IGNORE INTO subjects(id,name,display_order) VALUES (?1,?2,(SELECT COUNT(*) FROM subjects))")
            .bind(id)
            .bind(name)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn rename_subject(&self, old_name: &str, new_name: &str) -> StorageResult<()> {
        let old_name = old_name.trim();
        let new_name = new_name.trim();
        if old_name.is_empty() || new_name.is_empty() {
            return Err(StorageError::Backup("subject name cannot be empty".into()));
        }
        let mut tx = self.pool.begin().await?;
        let result =
            sqlx::query("UPDATE subjects SET name=?1 WHERE lower(trim(name))=lower(trim(?2))")
                .bind(new_name)
                .bind(old_name)
                .execute(&mut *tx)
                .await?;
        if result.rows_affected() == 0 {
            tx.rollback().await?;
            return Err(StorageError::Backup(format!(
                "subject '{old_name}' was not found"
            )));
        }
        for table in [
            "events",
            "room_subject_limits",
            "teacher_subject_limits",
            "subject_time_windows",
        ] {
            let query =
                format!("UPDATE {table} SET area=?1 WHERE lower(trim(area))=lower(trim(?2))");
            sqlx::query(&query)
                .bind(new_name)
                .bind(old_name)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn delete_subject(&self, name: &str) -> StorageResult<()> {
        let mut tx = self.pool.begin().await?;
        let subject_id: Option<String> =
            sqlx::query_scalar("SELECT id FROM subjects WHERE lower(trim(name))=lower(trim(?1))")
                .bind(name.trim())
                .fetch_optional(&mut *tx)
                .await?;
        let Some(subject_id) = subject_id else {
            tx.rollback().await?;
            return Ok(());
        };
        sqlx::query("DELETE FROM subjects WHERE id=?1")
            .bind(subject_id)
            .execute(&mut *tx)
            .await?;
        for table in [
            "room_subject_limits",
            "teacher_subject_limits",
            "subject_time_windows",
        ] {
            let query = format!("DELETE FROM {table} WHERE lower(trim(area))=lower(trim(?1))");
            sqlx::query(&query)
                .bind(name.trim())
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query("UPDATE events SET area=COALESCE((SELECT s.name FROM event_subjects es JOIN subjects s ON s.id=es.subject_id WHERE es.event_id=events.id ORDER BY es.position LIMIT 1),'') WHERE lower(trim(area))=lower(trim(?1))")
            .bind(name.trim())
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn save_room(&self, room: &Room) -> StorageResult<()> {
        sqlx::query("INSERT INTO rooms(id,name,capacity,parent_room_id,display_order) VALUES (?1,?2,?3,?4,(SELECT COUNT(*) FROM rooms)) ON CONFLICT(id) DO UPDATE SET name=excluded.name,capacity=excluded.capacity,parent_room_id=excluded.parent_room_id")
            .bind(&room.id).bind(&room.name).bind(room.capacity.map(|v| v as i64)).bind(&room.parent_room_id)
            .execute(&self.pool).await?;
        Ok(())
    }

    pub async fn delete_room(&self, id: &str) -> StorageResult<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE rooms SET parent_room_id=NULL WHERE parent_room_id=?1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE events SET room_id=NULL WHERE room_id=?1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM rooms WHERE id=?1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_events(&self) -> StorageResult<Vec<Event>> {
        let rows = sqlx::query("SELECT id,title,day_index,start_time,end_time,area,room_id,primary_teacher_id,color,class_size FROM events ORDER BY day_index,start_time,end_time")
            .fetch_all(&self.pool).await?;
        let mut events = Vec::new();
        for row in rows {
            let id: String = row.try_get("id")?;
            let teacher_ids = sqlx::query(
                "SELECT teacher_id FROM event_teachers WHERE event_id=?1 ORDER BY position",
            )
            .bind(&id)
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .filter_map(|row| row.try_get("teacher_id").ok())
            .collect();
            let primary: Option<String> = row.try_get("primary_teacher_id")?;
            let mut subjects: Vec<String> = sqlx::query(
                "SELECT s.name FROM event_subjects es JOIN subjects s ON s.id=es.subject_id WHERE es.event_id=?1 ORDER BY es.position,s.name",
            )
            .bind(&id)
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .filter_map(|row| row.try_get("name").ok())
            .collect();
            let area: String = row.try_get("area")?;
            if subjects.is_empty() && !area.trim().is_empty() {
                subjects.push(area.clone());
            }
            events.push(Event {
                id,
                title: row.try_get("title")?,
                day_index: row.try_get::<i64, _>("day_index").unwrap_or(0) as u32,
                start: row.try_get("start_time")?,
                end: row.try_get("end_time")?,
                teacher_id: primary.clone(),
                teacher_ids,
                area,
                subjects,
                room_id: row.try_get("room_id")?,
                color: row.try_get("color")?,
                class_size: row
                    .try_get::<Option<i64>, _>("class_size")
                    .ok()
                    .flatten()
                    .map(|v| v as u32),
            });
        }
        Ok(events)
    }

    pub async fn save_event(&self, event: &Event) -> StorageResult<()> {
        let mut tx = self.pool.begin().await?;
        let primary = event
            .teacher_id
            .clone()
            .filter(|id| !id.is_empty())
            .or_else(|| event.teacher_ids.first().cloned());
        let subjects = event_subject_names(event);
        let area = subjects.first().copied().unwrap_or_default();
        sqlx::query("INSERT INTO events(id,title,day_index,start_time,end_time,area,room_id,primary_teacher_id,color,class_size) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10) ON CONFLICT(id) DO UPDATE SET title=excluded.title,day_index=excluded.day_index,start_time=excluded.start_time,end_time=excluded.end_time,area=excluded.area,room_id=excluded.room_id,primary_teacher_id=excluded.primary_teacher_id,color=excluded.color,class_size=excluded.class_size")
            .bind(&event.id).bind(&event.title).bind(event.day_index as i64).bind(&event.start).bind(&event.end)
            .bind(area).bind(&event.room_id).bind(&primary).bind(&event.color)
            .bind(event.class_size.map(|v| v as i64)).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM event_subjects WHERE event_id=?1")
            .bind(&event.id)
            .execute(&mut *tx)
            .await?;
        for (position, subject) in subjects.iter().enumerate() {
            let subject = subject.trim();
            if subject.is_empty() {
                continue;
            }
            let subject_id = format!("subject-{}", normalize_subject(subject));
            sqlx::query("INSERT OR IGNORE INTO subjects(id,name) VALUES (?1,?2)")
                .bind(&subject_id)
                .bind(subject)
                .execute(&mut *tx)
                .await?;
            let subject_id: String = sqlx::query_scalar(
                "SELECT id FROM subjects WHERE lower(trim(name))=lower(trim(?1))",
            )
            .bind(subject)
            .fetch_one(&mut *tx)
            .await?;
            sqlx::query("INSERT OR IGNORE INTO event_subjects(event_id,subject_id,position) VALUES (?1,?2,?3)")
                .bind(&event.id)
                .bind(&subject_id)
                .bind(position as i64)
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query("DELETE FROM event_teachers WHERE event_id=?1")
            .bind(&event.id)
            .execute(&mut *tx)
            .await?;
        let mut ids = HashSet::new();
        if let Some(primary_id) = &primary {
            ids.insert(primary_id.clone());
            sqlx::query("INSERT OR IGNORE INTO event_teachers(event_id,teacher_id,position,is_primary) VALUES (?1,?2,0,1)")
                .bind(&event.id).bind(primary_id).execute(&mut *tx).await?;
        }
        for (position, teacher_id) in event.teacher_ids.iter().enumerate() {
            if teacher_id.is_empty() || ids.contains(teacher_id) {
                continue;
            }
            ids.insert(teacher_id.clone());
            sqlx::query("INSERT OR IGNORE INTO event_teachers(event_id,teacher_id,position,is_primary) VALUES (?1,?2,?3,0)")
                .bind(&event.id).bind(teacher_id).bind(position as i64).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn delete_event(&self, id: &str) -> StorageResult<()> {
        sqlx::query("DELETE FROM events WHERE id=?1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn list_breaks(&self) -> StorageResult<Vec<Break>> {
        let rows = sqlx::query("SELECT id,day_index,start_time,end_time,label,color FROM breaks")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| Break {
                id: row.try_get("id").unwrap_or_default(),
                day_index: row.try_get::<i64, _>("day_index").unwrap_or(0) as u32,
                start: row.try_get("start_time").unwrap_or_default(),
                end: row.try_get("end_time").unwrap_or_default(),
                label: row.try_get("label").unwrap_or_else(|_| "Break".into()),
                color: row.try_get("color").unwrap_or_else(|_| "#EDEFF2".into()),
            })
            .collect())
    }

    pub async fn save_break(&self, day_break: &Break) -> StorageResult<()> {
        sqlx::query("INSERT INTO breaks(id,day_index,start_time,end_time,label,color) VALUES (?1,?2,?3,?4,?5,?6) ON CONFLICT(id) DO UPDATE SET day_index=excluded.day_index,start_time=excluded.start_time,end_time=excluded.end_time,label=excluded.label,color=excluded.color")
            .bind(&day_break.id).bind(day_break.day_index as i64).bind(&day_break.start).bind(&day_break.end).bind(&day_break.label).bind(&day_break.color)
            .execute(&self.pool).await?;
        Ok(())
    }

    pub async fn delete_break(&self, id: &str) -> StorageResult<()> {
        sqlx::query("DELETE FROM breaks WHERE id=?1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn list_room_limits(&self) -> StorageResult<Vec<RoomSubjectLimit>> {
        let rows = sqlx::query("SELECT room_id,area,max_per_week FROM room_subject_limits")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| RoomSubjectLimit {
                room_id: row.try_get("room_id").unwrap_or_default(),
                area: row.try_get("area").unwrap_or_default(),
                max_per_week: row.try_get::<i64, _>("max_per_week").unwrap_or(0) as u32,
            })
            .collect())
    }

    pub async fn save_room_limit(&self, limit: &RoomSubjectLimit) -> StorageResult<()> {
        let id = format!(
            "room-limit:{}:{}",
            limit.room_id,
            normalize_subject(&limit.area)
        );
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM room_subject_limits WHERE room_id=?1 AND lower(trim(area))=lower(trim(?2))")
            .bind(&limit.room_id).bind(&limit.area).execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO room_subject_limits(id,room_id,area,max_per_week) VALUES (?1,?2,?3,?4)",
        )
        .bind(id)
        .bind(&limit.room_id)
        .bind(&limit.area)
        .bind(limit.max_per_week as i64)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_teacher_limits(&self) -> StorageResult<Vec<TeacherSubjectLimit>> {
        let rows = sqlx::query("SELECT teacher_id,area,max_per_week FROM teacher_subject_limits")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| TeacherSubjectLimit {
                teacher_id: row.try_get("teacher_id").unwrap_or_default(),
                area: row.try_get("area").unwrap_or_default(),
                max_per_week: row.try_get::<i64, _>("max_per_week").unwrap_or(0) as u32,
            })
            .collect())
    }

    pub async fn save_teacher_limit(&self, limit: &TeacherSubjectLimit) -> StorageResult<()> {
        let id = format!(
            "teacher-limit:{}:{}",
            limit.teacher_id,
            normalize_subject(&limit.area)
        );
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM teacher_subject_limits WHERE teacher_id=?1 AND lower(trim(area))=lower(trim(?2))")
            .bind(&limit.teacher_id).bind(&limit.area).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO teacher_subject_limits(id,teacher_id,area,max_per_week) VALUES (?1,?2,?3,?4)")
            .bind(id).bind(&limit.teacher_id).bind(&limit.area).bind(limit.max_per_week as i64)
            .execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_subjects(&self) -> StorageResult<Vec<String>> {
        let rows = sqlx::query("SELECT name FROM subjects ORDER BY display_order,name")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .filter_map(|row| row.try_get("name").ok())
            .collect())
    }

    pub async fn get_setting<T: serde::de::DeserializeOwned>(
        &self,
        key: &str,
    ) -> StorageResult<Option<T>> {
        let row = sqlx::query("SELECT value_json FROM app_settings WHERE setting_key=?1")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        match row {
            Some(row) => Ok(Some(serde_json::from_str(
                &row.try_get::<String, _>("value_json")?,
            )?)),
            None => Ok(None),
        }
    }

    pub async fn set_setting<T: serde::Serialize>(
        &self,
        key: &str,
        value: &T,
    ) -> StorageResult<()> {
        let json = serde_json::to_string(value)?;
        sqlx::query("INSERT INTO app_settings(setting_key,value_json,updated_at) VALUES (?1,?2,CURRENT_TIMESTAMP) ON CONFLICT(setting_key) DO UPDATE SET value_json=excluded.value_json,updated_at=CURRENT_TIMESTAMP")
            .bind(key).bind(json).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn save_local_profile(&self, name: &str, email: &str) -> StorageResult<()> {
        sqlx::query("INSERT INTO local_profile(id,name,email,password_hash,created_at) VALUES (1,?1,?2,'',COALESCE((SELECT created_at FROM local_profile WHERE id=1),CURRENT_TIMESTAMP)) ON CONFLICT(id) DO UPDATE SET name=excluded.name,email=excluded.email")
            .bind(name).bind(email).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn get_local_profile(&self) -> StorageResult<Option<LocalProfile>> {
        let row = sqlx::query("SELECT name,email,created_at FROM local_profile WHERE id=1")
            .fetch_optional(&self.pool)
            .await?;
        if let Some(row) = row {
            Ok(Some(LocalProfile {
                name: row.try_get("name")?,
                email: row.try_get("email")?,
                password: None,
                created_at: row.try_get("created_at")?,
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn get_time_constraints(
        &self,
    ) -> StorageResult<(Vec<TeacherUnavailability>, Vec<SubjectWindow>)> {
        let rows = sqlx::query(
            "SELECT id,teacher_id,day_index,start_time,end_time,note FROM teacher_unavailability",
        )
        .fetch_all(&self.pool)
        .await?;
        let unavailable = rows
            .into_iter()
            .map(|row| TeacherUnavailability {
                id: row.try_get("id").unwrap_or_default(),
                teacher_id: row.try_get("teacher_id").unwrap_or_default(),
                day_index: row.try_get::<i64, _>("day_index").unwrap_or(0) as u32,
                start: row.try_get("start_time").unwrap_or_default(),
                end: row.try_get("end_time").unwrap_or_default(),
                note: row.try_get("note").ok(),
            })
            .collect();
        let rows = sqlx::query(
            "SELECT id,area,day_index,start_time,end_time,mode,note FROM subject_time_windows",
        )
        .fetch_all(&self.pool)
        .await?;
        let windows = rows
            .into_iter()
            .map(|row| SubjectWindow {
                id: row.try_get("id").unwrap_or_default(),
                area: row.try_get("area").unwrap_or_default(),
                day_index: row.try_get::<i64, _>("day_index").unwrap_or(0) as u32,
                start: row.try_get("start_time").unwrap_or_default(),
                end: row.try_get("end_time").unwrap_or_default(),
                mode: if row.try_get::<String, _>("mode").unwrap_or_default() == "forbid" {
                    WindowMode::Forbid
                } else {
                    WindowMode::Allow
                },
                note: row.try_get("note").ok(),
            })
            .collect();
        Ok((unavailable, windows))
    }

    pub async fn save_time_constraints(
        &self,
        unavailable: &[TeacherUnavailability],
        windows: &[SubjectWindow],
    ) -> StorageResult<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM teacher_unavailability")
            .execute(&mut *tx)
            .await?;
        for rule in unavailable {
            sqlx::query("INSERT INTO teacher_unavailability(id,teacher_id,day_index,start_time,end_time,note) VALUES (?1,?2,?3,?4,?5,?6)")
                .bind(&rule.id).bind(&rule.teacher_id).bind(rule.day_index as i64).bind(&rule.start).bind(&rule.end).bind(&rule.note)
                .execute(&mut *tx).await?;
        }
        sqlx::query("DELETE FROM subject_time_windows")
            .execute(&mut *tx)
            .await?;
        for rule in windows {
            sqlx::query("INSERT INTO subject_time_windows(id,area,day_index,start_time,end_time,mode,note) VALUES (?1,?2,?3,?4,?5,?6,?7)")
                .bind(&rule.id).bind(&rule.area).bind(rule.day_index as i64).bind(&rule.start).bind(&rule.end)
                .bind(if rule.mode == WindowMode::Allow {"allow"} else {"forbid"}).bind(&rule.note)
                .execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn export_backup(&self) -> StorageResult<AppSnapshot> {
        let (teacher_unavailability, subject_windows) = self.get_time_constraints().await?;
        Ok(AppSnapshot {
            format_version: 2,
            exported_at: Some(chrono::Utc::now()),
            local_profile: self.get_local_profile().await?,
            teachers: self.list_teachers().await?,
            rooms: self.list_rooms().await?,
            events: self.list_events().await?,
            breaks: self.list_breaks().await?,
            constraints: self.list_room_limits().await?,
            teacher_constraints: self.list_teacher_limits().await?,
            subjects: self.list_subjects().await?,
            teacher_unavailability,
            subject_windows,
            timetable_config: self.get_setting("tt_config_v2").await?,
            theme_options: self.get_setting("themeOptions").await?,
            limits_enabled: self.get_setting("limitsEnabled").await?,
            free_slots_enabled: self.get_setting("freeSlotsEnabled").await?,
            export_options: self.get_setting("exportOptions").await?,
            branding: self.get_setting("branding").await?,
            filters: Some(BackupFilters {
                teacher_filter: self
                    .get_setting::<Option<String>>("teacherFilter")
                    .await?
                    .unwrap_or_default(),
                rooms_filter: self.get_setting("roomsFilter").await?.unwrap_or_default(),
                subject_filter: self.get_setting("subjectFilter").await?.unwrap_or_default(),
            }),
            preset: self.get_setting("tt_preset").await?,
        })
    }

    pub async fn import_backup(&self, snapshot: &AppSnapshot) -> StorageResult<Vec<String>> {
        if snapshot.format_version > 2 {
            return Err(StorageError::Backup(format!(
                "unsupported backup format version {}",
                snapshot.format_version
            )));
        }
        let mut warnings = Vec::new();
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM event_teachers")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM events").execute(&mut *tx).await?;
        sqlx::query("DELETE FROM breaks").execute(&mut *tx).await?;
        sqlx::query("DELETE FROM room_subject_limits")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM teacher_subject_limits")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM teacher_unavailability")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM subject_time_windows")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM teacher_subjects")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM subjects")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM teachers")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM rooms").execute(&mut *tx).await?;
        for (position, teacher) in snapshot.teachers.iter().enumerate() {
            sqlx::query("INSERT INTO teachers(id,name,color,display_order) VALUES (?1,?2,?3,?4)")
                .bind(&teacher.id)
                .bind(&teacher.name)
                .bind(&teacher.color)
                .bind(position as i64)
                .execute(&mut *tx)
                .await?;
            for (subject_position, area) in teacher.areas.iter().enumerate() {
                let subject_id = format!("subject-{}", area.trim().to_lowercase());
                if area.trim().is_empty() {
                    warnings.push(format!(
                        "Skipped empty subject for teacher {}",
                        teacher.name
                    ));
                    continue;
                }
                sqlx::query(
                    "INSERT OR IGNORE INTO subjects(id,name,display_order) VALUES (?1,?2,?3)",
                )
                .bind(&subject_id)
                .bind(area.trim())
                .bind(subject_position as i64)
                .execute(&mut *tx)
                .await?;
                sqlx::query("INSERT OR IGNORE INTO teacher_subjects(teacher_id,subject_id,position) VALUES (?1,?2,?3)")
                    .bind(&teacher.id).bind(&subject_id).bind(subject_position as i64).execute(&mut *tx).await?;
            }
        }
        for (position, room) in snapshot.rooms.iter().enumerate() {
            if room.name.trim().is_empty() {
                warnings.push("Skipped room with empty name".into());
                continue;
            }
            sqlx::query("INSERT INTO rooms(id,name,capacity,parent_room_id,display_order) VALUES (?1,?2,?3,?4,?5)")
                .bind(&room.id)
                .bind(room.name.trim())
                .bind(room.capacity.map(|v| v as i64))
                .bind(&room.parent_room_id)
                .bind(position as i64)
                .execute(&mut *tx)
                .await?;
        }
        let catalog_subjects = snapshot
            .subjects
            .iter()
            .cloned()
            .chain(
                snapshot
                    .teachers
                    .iter()
                    .flat_map(|teacher| teacher.areas.iter().cloned()),
            )
            .chain(
                snapshot
                    .events
                    .iter()
                    .flat_map(|event| event_subject_names(event).into_iter().map(str::to_string)),
            )
            .chain(snapshot.constraints.iter().map(|limit| limit.area.clone()))
            .chain(
                snapshot
                    .teacher_constraints
                    .iter()
                    .map(|limit| limit.area.clone()),
            )
            .chain(
                snapshot
                    .subject_windows
                    .iter()
                    .map(|window| window.area.clone()),
            );
        for (position, subject) in catalog_subjects.enumerate() {
            let name = subject.trim();
            if name.is_empty() {
                continue;
            }
            let id = format!("subject-{}", name.to_lowercase());
            sqlx::query("INSERT OR IGNORE INTO subjects(id,name,display_order) VALUES (?1,?2,?3)")
                .bind(id)
                .bind(name)
                .bind(position as i64)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;

        for event in &snapshot.events {
            if to_minutes(&event.start).is_none() || to_minutes(&event.end).is_none() {
                warnings.push(format!(
                    "Skipped event '{}' with malformed time",
                    event.title
                ));
                continue;
            }
            if let Err(error) = self.save_event(event).await {
                warnings.push(format!("Skipped event '{}': {}", event.title, error));
            }
        }
        for day_break in &snapshot.breaks {
            if let Err(error) = self.save_break(day_break).await {
                warnings.push(format!("Skipped break '{}': {}", day_break.label, error));
            }
        }
        for limit in &snapshot.constraints {
            let _ = self.save_room_limit(limit).await;
        }
        for limit in &snapshot.teacher_constraints {
            let _ = self.save_teacher_limit(limit).await;
        }
        self.save_time_constraints(&snapshot.teacher_unavailability, &snapshot.subject_windows)
            .await?;
        if let Some(config) = &snapshot.timetable_config {
            self.set_setting("tt_config_v2", config).await?;
        }
        if let Some(theme) = &snapshot.theme_options {
            self.set_setting("themeOptions", theme).await?;
        }
        if let Some(limits) = &snapshot.limits_enabled {
            self.set_setting("limitsEnabled", limits).await?;
        }
        if let Some(free) = snapshot.free_slots_enabled {
            self.set_setting("freeSlotsEnabled", &free).await?;
        }
        if let Some(export) = &snapshot.export_options {
            self.set_setting("exportOptions", export).await?;
        }
        if let Some(branding) = &snapshot.branding {
            self.set_setting("branding", branding).await?;
        }
        if let Some(filters) = &snapshot.filters {
            self.set_setting("teacherFilter", &filters.teacher_filter)
                .await?;
            self.set_setting("roomsFilter", &filters.rooms_filter)
                .await?;
            self.set_setting("subjectFilter", &filters.subject_filter)
                .await?;
        }
        if let Some(preset) = &snapshot.preset {
            self.set_setting("tt_preset", preset).await?;
        }
        if let Some(profile) = &snapshot.local_profile {
            self.save_local_profile(&profile.name, &profile.email)
                .await?;
        }
        Ok(warnings)
    }
}

fn database_path() -> StorageResult<PathBuf> {
    let base = directories::ProjectDirs::from("com", "Timetable", "Timetable")
        .map(|dirs| dirs.data_dir().to_path_buf())
        .unwrap_or_else(|| std::env::temp_dir().join("Timetable"));
    Ok(base.join("timetable.db"))
}
