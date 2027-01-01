use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

pub type Result<T> = std::result::Result<T, DomainError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Teacher {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub areas: Vec<String>,
    #[serde(default = "default_primary")]
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Room {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub capacity: Option<u32>,
    #[serde(default)]
    pub parent_room_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: String,
    pub title: String,
    pub day_index: u32,
    pub start: String,
    pub end: String,
    #[serde(default)]
    pub teacher_id: Option<String>,
    #[serde(default)]
    pub teacher_ids: Vec<String>,
    #[serde(default)]
    pub area: String,
    #[serde(default)]
    pub subjects: Vec<String>,
    #[serde(default)]
    pub room_id: Option<String>,
    #[serde(default = "default_primary")]
    pub color: String,
    #[serde(default)]
    pub class_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Break {
    pub id: String,
    pub day_index: u32,
    pub start: String,
    pub end: String,
    #[serde(default = "default_break_label")]
    pub label: String,
    #[serde(default = "default_break_color")]
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RoomSubjectLimit {
    pub room_id: String,
    pub area: String,
    pub max_per_week: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TeacherSubjectLimit {
    pub teacher_id: String,
    pub area: String,
    pub max_per_week: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TeacherUnavailability {
    pub id: String,
    pub teacher_id: String,
    pub day_index: u32,
    pub start: String,
    pub end: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubjectWindow {
    pub id: String,
    pub area: String,
    pub day_index: u32,
    pub start: String,
    pub end: String,
    pub mode: WindowMode,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WindowMode {
    Allow,
    Forbid,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScheduleBlockKind {
    Lesson,
    Break,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleBlock {
    pub kind: ScheduleBlockKind,
    pub label: String,
    pub duration_min: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedScheduleBlock {
    pub block: ScheduleBlock,
    pub start_minute: u32,
    pub end_minute: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TimetableConfig {
    pub days: Vec<String>,
    pub start_hour: u32,
    pub end_hour: u32,
    pub slots_per_hour: u32,
    pub lesson_duration_min: u32,
    pub slot_durations: Option<Vec<u32>>,
    #[serde(default)]
    pub daily_template: Option<Vec<ScheduleBlock>>,
    pub day_label_col_width: u32,
    pub room_label_col_width: u32,
    pub row_height: u32,
}

impl Default for TimetableConfig {
    fn default() -> Self {
        Self {
            days: vec![
                "Mon".into(),
                "Tue".into(),
                "Wed".into(),
                "Thu".into(),
                "Fri".into(),
            ],
            start_hour: 8,
            end_hour: 16,
            slots_per_hour: 2,
            lesson_duration_min: 30,
            slot_durations: None,
            daily_template: None,
            day_label_col_width: 80,
            room_label_col_width: 120,
            row_height: 44,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThemeOptions {
    pub mode: String,
    pub primary: String,
    pub secondary: String,
    #[serde(rename = "backgroundDefault")]
    pub background_default: String,
    #[serde(rename = "backgroundPaper")]
    pub background_paper: String,
    #[serde(rename = "textPrimary")]
    pub text_primary: String,
    #[serde(rename = "textSecondary")]
    pub text_secondary: String,
    #[serde(rename = "borderRadius")]
    pub border_radius: u32,
    #[serde(rename = "typographyScale")]
    pub typography_scale: f32,
}

impl Default for ThemeOptions {
    fn default() -> Self {
        Self {
            mode: "dark".into(),
            primary: "#2D8CFF".into(),
            secondary: "#59C173".into(),
            background_default: "#0F172A".into(),
            background_paper: "#0B1220".into(),
            text_primary: "#E5E7EB".into(),
            text_secondary: "#94A3B8".into(),
            border_radius: 12,
            typography_scale: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LimitSwitches {
    #[serde(rename = "teacherLimits")]
    pub teacher_limits: bool,
    #[serde(rename = "roomLimits")]
    pub room_limits: bool,
}

impl Default for LimitSwitches {
    fn default() -> Self {
        Self {
            teacher_limits: true,
            room_limits: true,
        }
    }
}

pub struct EventValidationRules<'a> {
    pub teacher_unavailability: &'a [TeacherUnavailability],
    pub subject_windows: &'a [SubjectWindow],
    pub room_limits: &'a [RoomSubjectLimit],
    pub teacher_limits: &'a [TeacherSubjectLimit],
    pub limit_switches: &'a LimitSwitches,
}

impl<'a> EventValidationRules<'a> {
    pub fn new(
        teacher_unavailability: &'a [TeacherUnavailability],
        subject_windows: &'a [SubjectWindow],
        room_limits: &'a [RoomSubjectLimit],
        teacher_limits: &'a [TeacherSubjectLimit],
        limit_switches: &'a LimitSwitches,
    ) -> Self {
        Self {
            teacher_unavailability,
            subject_windows,
            room_limits,
            teacher_limits,
            limit_switches,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Branding {
    #[serde(rename = "schoolName")]
    pub school_name: String,
    #[serde(rename = "logoDataUrl")]
    pub logo_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExportOptions {
    #[serde(rename = "landscapeDefault")]
    pub landscape_default: bool,
    #[serde(rename = "fixedCells")]
    pub fixed_cells: bool,
    #[serde(rename = "roomSubscript")]
    pub room_subscript: bool,
    #[serde(rename = "breakShading")]
    pub break_shading: bool,
    pub compact: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            landscape_default: false,
            fixed_cells: true,
            room_subscript: true,
            break_shading: true,
            compact: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct LocalProfile {
    pub name: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    #[serde(default)]
    pub format_version: u32,
    pub exported_at: Option<DateTime<Utc>>,
    pub local_profile: Option<LocalProfile>,
    pub teachers: Vec<Teacher>,
    pub rooms: Vec<Room>,
    pub events: Vec<Event>,
    pub breaks: Vec<Break>,
    pub constraints: Vec<RoomSubjectLimit>,
    pub teacher_constraints: Vec<TeacherSubjectLimit>,
    pub subjects: Vec<String>,
    pub teacher_unavailability: Vec<TeacherUnavailability>,
    pub subject_windows: Vec<SubjectWindow>,
    pub timetable_config: Option<TimetableConfig>,
    pub theme_options: Option<ThemeOptions>,
    pub limits_enabled: Option<LimitSwitches>,
    pub free_slots_enabled: Option<bool>,
    pub export_options: Option<ExportOptions>,
    pub branding: Option<Branding>,
    pub filters: Option<BackupFilters>,
    pub preset: Option<QuickAddPreset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BackupFilters {
    #[serde(rename = "teacherFilter")]
    pub teacher_filter: Option<String>,
    #[serde(rename = "roomsFilter")]
    pub rooms_filter: Vec<String>,
    #[serde(rename = "subjectFilter")]
    pub subject_filter: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct QuickAddPreset {
    #[serde(default)]
    pub teacher_id: String,
    #[serde(default)]
    pub room_id: String,
    #[serde(default)]
    pub subject: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub code: &'static str,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeSlot {
    pub day_index: u32,
    pub start: String,
    pub end: String,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("invalid time range: {0}")]
    InvalidTimeRange(String),
    #[error("teacher conflict: {0}")]
    TeacherConflict(String),
    #[error("room conflict: {0}")]
    RoomConflict(String),
    #[error("teacher unavailability: {0}")]
    TeacherUnavailable(String),
    #[error("subject time rule: {0}")]
    SubjectTimeRule(String),
    #[error("weekly room limit: {0}")]
    RoomLimit(String),
    #[error("weekly teacher limit: {0}")]
    TeacherLimit(String),
    #[error("room capacity: {0}")]
    Capacity(String),
    #[error("invalid backup: {0}")]
    InvalidBackup(String),
}

fn default_primary() -> String {
    "#2D8CFF".into()
}
fn default_break_label() -> String {
    "Break".into()
}
fn default_break_color() -> String {
    "#EDEFF2".into()
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn to_minutes(value: &str) -> Option<u32> {
    let mut parts = value.split(':');
    let hour = parts.next()?.parse::<u32>().ok()?;
    let minute = parts.next()?.parse::<u32>().ok()?;
    if hour > 24 || minute > 59 || (hour == 24 && minute != 0) {
        return None;
    }
    Some(hour * 60 + minute)
}

pub fn intervals_overlap(a_start: &str, a_end: &str, b_start: &str, b_end: &str) -> bool {
    let (Some(a0), Some(a1), Some(b0), Some(b1)) = (
        to_minutes(a_start),
        to_minutes(a_end),
        to_minutes(b_start),
        to_minutes(b_end),
    ) else {
        return false;
    };
    a0.max(b0) < a1.min(b1)
}

pub fn normalize_subject(value: &str) -> String {
    value.trim().to_lowercase()
}

pub fn event_subject_names(event: &Event) -> Vec<&str> {
    if event.subjects.is_empty() {
        if event.area.trim().is_empty() {
            Vec::new()
        } else {
            vec![event.area.as_str()]
        }
    } else {
        event.subjects.iter().map(String::as_str).collect()
    }
}

pub fn validate_event(
    event: &Event,
    events: &[Event],
    teachers: &[Teacher],
    rooms: &[Room],
    rules: &EventValidationRules<'_>,
) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    if event.day_index >= 7 {
        issues.push(issue("day", "Day index must be between 0 and 6"));
    }
    if matches!((to_minutes(&event.start), to_minutes(&event.end)), (Some(s), Some(e)) if s >= e) {
        issues.push(issue("time", "End time must be after start time"));
    }

    for other in events {
        if other.id == event.id
            || other.day_index != event.day_index
            || !intervals_overlap(&event.start, &event.end, &other.start, &other.end)
        {
            continue;
        }
        if let Some(room_id) = &event.room_id {
            if other.room_id.as_deref() == Some(room_id.as_str()) {
                issues.push(issue(
                    "room-conflict",
                    format!("Room is already booked: {}", other.title),
                ));
            }
        }
        let event_teachers = event_teacher_ids(event);
        let other_teachers = event_teacher_ids(other);
        if event_teachers.iter().any(|id| other_teachers.contains(id)) {
            issues.push(issue(
                "teacher-conflict",
                format!("Teacher is already booked: {}", other.title),
            ));
        }
    }

    for teacher_id in event_teacher_ids(event) {
        if !teachers.iter().any(|teacher| teacher.id == teacher_id) {
            continue;
        }
        if rules.teacher_unavailability.iter().any(|rule| {
            rule.teacher_id == teacher_id
                && rule.day_index == event.day_index
                && intervals_overlap(&event.start, &event.end, &rule.start, &rule.end)
        }) {
            issues.push(issue(
                "unavailable",
                "A teacher is unavailable during this time",
            ));
        }
    }

    for subject_name in event_subject_names(event) {
        let subject = normalize_subject(subject_name);
        if subject.is_empty() {
            continue;
        }
        let matching: Vec<_> = rules
            .subject_windows
            .iter()
            .filter(|rule| {
                normalize_subject(&rule.area) == subject && rule.day_index == event.day_index
            })
            .collect();
        let allows: Vec<_> = matching
            .iter()
            .copied()
            .filter(|rule| rule.mode == WindowMode::Allow)
            .collect();
        if !allows.is_empty()
            && !allows
                .iter()
                .any(|rule| encloses(&event.start, &event.end, &rule.start, &rule.end))
        {
            issues.push(issue(
                "subject-window",
                "Event is outside the allowed subject time windows",
            ));
        }
        if matching.iter().any(|rule| {
            rule.mode == WindowMode::Forbid
                && intervals_overlap(&event.start, &event.end, &rule.start, &rule.end)
        }) {
            issues.push(issue(
                "subject-window",
                "Event overlaps a forbidden subject window",
            ));
        }
        if let Some(room_id) = &event.room_id {
            if rules.limit_switches.room_limits {
                if let Some(limit) = rules.room_limits.iter().find(|limit| {
                    limit.room_id == *room_id && normalize_subject(&limit.area) == subject
                }) {
                    let count = events
                        .iter()
                        .filter(|other| {
                            other.id != event.id
                                && other.room_id.as_deref() == Some(room_id.as_str())
                                && event_subject_names(other).iter().any(|other_subject| {
                                    normalize_subject(other_subject) == subject
                                })
                        })
                        .count() as u32;
                    if count + 1 > limit.max_per_week {
                        issues.push(issue(
                            "room-limit",
                            "Room/subject weekly limit would be exceeded",
                        ));
                    }
                }
            }
        }

        if rules.limit_switches.teacher_limits {
            for teacher_id in event_teacher_ids(event) {
                if let Some(limit) = rules.teacher_limits.iter().find(|limit| {
                    limit.teacher_id == teacher_id && normalize_subject(&limit.area) == subject
                }) {
                    let count = events
                        .iter()
                        .filter(|other| {
                            other.id != event.id
                                && event_teacher_ids(other).contains(&teacher_id)
                                && event_subject_names(other).iter().any(|other_subject| {
                                    normalize_subject(other_subject) == subject
                                })
                        })
                        .count() as u32;
                    if count + 1 > limit.max_per_week {
                        issues.push(issue(
                            "teacher-limit",
                            "Teacher/subject weekly limit would be exceeded",
                        ));
                    }
                }
            }
        }
    }
    if let Some(room_id) = &event.room_id {
        if let Some(room) = rooms.iter().find(|room| room.id == *room_id) {
            if let (Some(capacity), Some(class_size)) = (room.capacity, event.class_size) {
                if class_size > capacity {
                    issues.push(issue(
                        "capacity",
                        format!(
                            "Room capacity {} is below class size {}",
                            capacity, class_size
                        ),
                    ));
                }
            }
        }
    }
    issues
}

pub fn event_teacher_ids(event: &Event) -> Vec<String> {
    let mut ids = Vec::new();
    if let Some(primary) = &event.teacher_id {
        if !primary.is_empty() && !ids.contains(primary) {
            ids.push(primary.clone());
        }
    }
    for id in &event.teacher_ids {
        if !id.is_empty() && !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    ids
}

fn encloses(inner_start: &str, inner_end: &str, outer_start: &str, outer_end: &str) -> bool {
    match (
        to_minutes(inner_start),
        to_minutes(inner_end),
        to_minutes(outer_start),
        to_minutes(outer_end),
    ) {
        (Some(is), Some(ie), Some(os), Some(oe)) => os <= is && ie <= oe,
        _ => false,
    }
}

fn issue(code: &'static str, message: impl Into<String>) -> ValidationIssue {
    ValidationIssue {
        code,
        message: message.into(),
    }
}

pub fn suggest_free_slots(
    config: &TimetableConfig,
    event_duration_min: u32,
    event_template: &Event,
    events: &[Event],
    breaks: &[Break],
    teacher_rules: &[TeacherUnavailability],
    subject_windows: &[SubjectWindow],
) -> Vec<FreeSlot> {
    let mut suggestions = Vec::new();
    for (day_index, _day) in config.days.iter().enumerate() {
        let mut start = config.start_hour * 60;
        let end = config.end_hour * 60;
        while start + event_duration_min <= end {
            let end_min = start + event_duration_min;
            let start_time = format_minutes(start);
            let end_time = format_minutes(end_min);
            let mut candidate = event_template.clone();
            candidate.day_index = day_index as u32;
            candidate.start = start_time.clone();
            candidate.end = end_time.clone();
            let conflict = events.iter().any(|event| {
                event.day_index == candidate.day_index
                    && intervals_overlap(&candidate.start, &candidate.end, &event.start, &event.end)
            }) || breaks.iter().any(|day_break| {
                day_break.day_index == candidate.day_index
                    && intervals_overlap(
                        &candidate.start,
                        &candidate.end,
                        &day_break.start,
                        &day_break.end,
                    )
            });
            let teacher_blocked = teacher_rules.iter().any(|rule| {
                candidate.teacher_id.as_deref() == Some(rule.teacher_id.as_str())
                    && rule.day_index == candidate.day_index
                    && intervals_overlap(&candidate.start, &candidate.end, &rule.start, &rule.end)
            });
            let candidate_subjects = event_subject_names(&candidate);
            let subject_blocked = subject_windows.iter().any(|rule| {
                candidate_subjects
                    .iter()
                    .any(|subject| normalize_subject(subject) == normalize_subject(&rule.area))
                    && rule.day_index == candidate.day_index
                    && rule.mode == WindowMode::Forbid
                    && intervals_overlap(&candidate.start, &candidate.end, &rule.start, &rule.end)
            });
            let outside_allow = candidate_subjects.iter().any(|subject| {
                let allows: Vec<_> = subject_windows
                    .iter()
                    .filter(|rule| {
                        normalize_subject(&rule.area) == normalize_subject(subject)
                            && rule.day_index == candidate.day_index
                            && rule.mode == WindowMode::Allow
                    })
                    .collect();
                !allows.is_empty()
                    && !allows.iter().any(|rule| {
                        encloses(&candidate.start, &candidate.end, &rule.start, &rule.end)
                    })
            });
            if !conflict && !teacher_blocked && !subject_blocked && !outside_allow {
                suggestions.push(FreeSlot {
                    day_index: day_index as u32,
                    start: start_time,
                    end: end_time,
                });
                if suggestions.len() == 10 {
                    return suggestions;
                }
            }
            start += config
                .slot_durations
                .as_ref()
                .and_then(|durations| durations.first().copied())
                .unwrap_or(config.lesson_duration_min);
        }
    }
    suggestions
}

pub fn format_minutes(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

pub fn expand_daily_template(config: &TimetableConfig) -> Vec<TimedScheduleBlock> {
    let mut cursor = config.start_hour.min(24) * 60;
    let mut timed_blocks = Vec::new();
    for block in config.daily_template.iter().flatten() {
        let Some(end) = cursor
            .checked_add(block.duration_min)
            .filter(|end| block.duration_min > 0 && *end <= 24 * 60)
        else {
            break;
        };
        timed_blocks.push(TimedScheduleBlock {
            block: block.clone(),
            start_minute: cursor,
            end_minute: end,
        });
        cursor = end;
    }
    timed_blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(id: &str, day: u32, start: &str, end: &str) -> Event {
        Event {
            id: id.into(),
            title: id.into(),
            day_index: day,
            start: start.into(),
            end: end.into(),
            teacher_id: Some("t1".into()),
            teacher_ids: vec!["t1".into()],
            area: "Math".into(),
            subjects: vec![],
            room_id: Some("r1".into()),
            color: "#2d8cff".into(),
            class_size: Some(20),
        }
    }

    #[test]
    fn overlap_is_strict_and_adjacent_is_not_overlap() {
        assert!(intervals_overlap("09:00", "10:00", "09:30", "10:30"));
        assert!(!intervals_overlap("09:00", "10:00", "10:00", "11:00"));
    }

    #[test]
    fn validates_time_windows_for_every_selected_subject() {
        let mut candidate = event("candidate", 0, "09:00", "10:00");
        candidate.subjects = vec!["Math".into(), "Science".into()];
        let windows = vec![SubjectWindow {
            id: "science-window".into(),
            area: "Science".into(),
            day_index: 0,
            start: "09:00".into(),
            end: "10:00".into(),
            mode: WindowMode::Forbid,
            note: None,
        }];
        let switches = LimitSwitches {
            teacher_limits: false,
            room_limits: false,
        };
        let issues = validate_event(
            &candidate,
            &[],
            &[],
            &[],
            &EventValidationRules::new(&[], &windows, &[], &[], &switches),
        );

        assert!(issues.iter().any(|issue| issue.code == "subject-window"));
    }

    #[test]
    fn detects_room_teacher_and_capacity_violations() {
        let teachers = vec![Teacher {
            id: "t1".into(),
            name: "Teacher".into(),
            areas: vec!["Math".into()],
            color: "#fff".into(),
        }];
        let rooms = vec![Room {
            id: "r1".into(),
            name: "Room".into(),
            capacity: Some(10),
            parent_room_id: None,
        }];
        let existing = vec![event("existing", 0, "09:00", "10:00")];
        let candidate = event("candidate", 0, "09:30", "10:30");
        let issues = validate_event(
            &candidate,
            &existing,
            &teachers,
            &rooms,
            &EventValidationRules {
                teacher_unavailability: &[],
                subject_windows: &[],
                room_limits: &[],
                teacher_limits: &[],
                limit_switches: &LimitSwitches::default(),
            },
        );
        assert!(issues.iter().any(|issue| issue.code == "room-conflict"));
        assert!(issues.iter().any(|issue| issue.code == "teacher-conflict"));
        assert!(issues.iter().any(|issue| issue.code == "capacity"));
    }

    #[test]
    fn allow_and_forbid_windows_are_enforced() {
        let event = event("candidate", 0, "09:30", "10:30");
        let teachers = vec![Teacher {
            id: "t1".into(),
            name: "Teacher".into(),
            areas: vec![],
            color: "#fff".into(),
        }];
        let rooms = vec![Room {
            id: "r1".into(),
            name: "Room".into(),
            capacity: None,
            parent_room_id: None,
        }];
        let windows = vec![SubjectWindow {
            id: "w1".into(),
            area: "Math".into(),
            day_index: 0,
            start: "09:00".into(),
            end: "09:20".into(),
            mode: WindowMode::Allow,
            note: None,
        }];
        let issues = validate_event(
            &event,
            &[],
            &teachers,
            &rooms,
            &EventValidationRules {
                teacher_unavailability: &[],
                subject_windows: &windows,
                room_limits: &[],
                teacher_limits: &[],
                limit_switches: &LimitSwitches::default(),
            },
        );
        assert!(issues.iter().any(|issue| issue.code == "subject-window"));

        let windows = vec![SubjectWindow {
            id: "w2".into(),
            area: "Math".into(),
            day_index: 0,
            start: "10:00".into(),
            end: "11:00".into(),
            mode: WindowMode::Forbid,
            note: None,
        }];
        let issues = validate_event(
            &event,
            &[],
            &teachers,
            &rooms,
            &EventValidationRules {
                teacher_unavailability: &[],
                subject_windows: &windows,
                room_limits: &[],
                teacher_limits: &[],
                limit_switches: &LimitSwitches::default(),
            },
        );
        assert!(issues.iter().any(|issue| issue.code == "subject-window"));
    }

    #[test]
    fn teacher_unavailability_and_break_ranges_are_respected() {
        let event = event("candidate", 0, "09:30", "10:30");
        let teachers = vec![Teacher {
            id: "t1".into(),
            name: "Teacher".into(),
            areas: vec![],
            color: "#fff".into(),
        }];
        let rooms = vec![Room {
            id: "r1".into(),
            name: "Room".into(),
            capacity: None,
            parent_room_id: None,
        }];
        let unavailable = vec![TeacherUnavailability {
            id: "u1".into(),
            teacher_id: "t1".into(),
            day_index: 0,
            start: "09:45".into(),
            end: "10:15".into(),
            note: None,
        }];
        let issues = validate_event(
            &event,
            &[],
            &teachers,
            &rooms,
            &EventValidationRules {
                teacher_unavailability: &unavailable,
                subject_windows: &[],
                room_limits: &[],
                teacher_limits: &[],
                limit_switches: &LimitSwitches::default(),
            },
        );
        assert!(issues.iter().any(|issue| issue.code == "unavailable"));

        let breaks = vec![Break {
            id: "b1".into(),
            day_index: 0,
            start: "09:45".into(),
            end: "10:15".into(),
            label: "Break".into(),
            color: "#fff".into(),
        }];
        let suggestions = suggest_free_slots(
            &TimetableConfig::default(),
            30,
            &event,
            &[],
            &breaks,
            &[],
            &[],
        );
        assert!(suggestions.iter().all(|slot| !intervals_overlap(
            &slot.start,
            &slot.end,
            "09:45",
            "10:15"
        )));
    }

    #[test]
    fn weekly_limits_and_subject_normalization_are_applied() {
        let existing = vec![event("existing", 0, "08:00", "09:00")];
        let mut candidate = event("candidate", 0, "09:00", "10:00");
        candidate.area = " math ".into();
        let rooms = vec![Room {
            id: "r1".into(),
            name: "Room".into(),
            capacity: None,
            parent_room_id: None,
        }];
        let teachers = vec![Teacher {
            id: "t1".into(),
            name: "Teacher".into(),
            areas: vec![],
            color: "#fff".into(),
        }];
        let room_limits = vec![RoomSubjectLimit {
            room_id: "r1".into(),
            area: "Math".into(),
            max_per_week: 1,
        }];
        let teacher_limits = vec![TeacherSubjectLimit {
            teacher_id: "t1".into(),
            area: "Math".into(),
            max_per_week: 1,
        }];
        let mut existing = existing;
        existing[0].area = "Math".into();
        let issues = validate_event(
            &candidate,
            &existing,
            &teachers,
            &rooms,
            &EventValidationRules {
                teacher_unavailability: &[],
                subject_windows: &[],
                room_limits: &room_limits,
                teacher_limits: &teacher_limits,
                limit_switches: &LimitSwitches::default(),
            },
        );
        assert!(issues.iter().any(|issue| issue.code == "room-limit"));
        assert!(issues.iter().any(|issue| issue.code == "teacher-limit"));
    }

    #[test]
    fn custom_slot_duration_suggestions_use_configured_bounds() {
        let config = TimetableConfig {
            slot_durations: Some(vec![40, 40, 20]),
            end_hour: 10,
            ..TimetableConfig::default()
        };
        let template = event("template", 0, "08:00", "08:40");
        let slots = suggest_free_slots(&config, 40, &template, &[], &[], &[], &[]);
        assert!(!slots.is_empty());
        assert!(slots
            .iter()
            .all(|slot| to_minutes(&slot.start).is_some() && to_minutes(&slot.end).is_some()));
    }

    #[test]
    fn expands_ordered_daily_template_with_arbitrary_durations() {
        let config = TimetableConfig {
            daily_template: Some(vec![
                ScheduleBlock {
                    kind: ScheduleBlockKind::Lesson,
                    label: "Short lesson".into(),
                    duration_min: 27,
                },
                ScheduleBlock {
                    kind: ScheduleBlockKind::Break,
                    label: "Break".into(),
                    duration_min: 13,
                },
                ScheduleBlock {
                    kind: ScheduleBlockKind::Lesson,
                    label: "Double lesson".into(),
                    duration_min: 51,
                },
            ]),
            ..TimetableConfig::default()
        };
        let blocks = expand_daily_template(&config);

        assert_eq!(
            blocks
                .iter()
                .map(|block| (block.start_minute, block.end_minute))
                .collect::<Vec<_>>(),
            vec![(480, 507), (507, 520), (520, 571)]
        );
        assert_eq!(blocks[1].block.kind, ScheduleBlockKind::Break);
    }

    #[test]
    fn backup_round_trip_preserves_ids() {
        let snapshot = AppSnapshot {
            format_version: 2,
            exported_at: None,
            events: vec![event("stable-id", 2, "13:00", "15:00")],
            ..Default::default()
        };
        let json = serde_json::to_string(&snapshot).unwrap();
        let restored: AppSnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.events[0].id, "stable-id");
    }

    #[test]
    fn deleting_resource_assignment_is_represented_without_deleting_event() {
        let mut event = event("lesson", 0, "09:00", "10:00");
        event.room_id = None;
        event.teacher_id = None;
        event.teacher_ids.clear();
        assert_eq!(event.id, "lesson");
        assert!(event.room_id.is_none());
        assert!(event.teacher_id.is_none());
    }
}
