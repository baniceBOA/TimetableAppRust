use js_sys::Promise;
use serde::{Deserialize, Serialize};
use timetable_domain::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{IdbDatabase, IdbRequest, Window};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct BrowserSnapshot {
    #[serde(default)]
    pub subjects: Vec<String>,
    pub teachers: Vec<Teacher>,
    pub rooms: Vec<Room>,
    pub events: Vec<Event>,
    pub breaks: Vec<Break>,
    pub room_limits: Vec<RoomSubjectLimit>,
    pub teacher_limits: Vec<TeacherSubjectLimit>,
    pub teacher_unavailability: Vec<TeacherUnavailability>,
    pub subject_windows: Vec<SubjectWindow>,
    pub config: TimetableConfig,
    pub theme: ThemeOptions,
    pub limits: LimitSwitches,
    pub free_slots: bool,
    pub room_filter: Vec<String>,
    #[serde(default)]
    pub teacher_filter: Option<String>,
    pub subject_filter: Vec<String>,
}

pub async fn load_snapshot() -> BrowserSnapshot {
    let mut snapshot = match open_database().await {
        Ok(database) => match get_value(&database, "app").await {
            Ok(Some(value)) => serde_json::from_str::<BrowserSnapshot>(&value)
                .ok()
                .unwrap_or_else(migrate_legacy_local_storage),
            Ok(None) => migrate_legacy_local_storage(),
            Err(error) => {
                tracing::warn!("Could not read IndexedDB state: {error}");
                migrate_legacy_local_storage()
            }
        },
        Err(error) => {
            tracing::warn!("Could not open IndexedDB: {error}");
            migrate_legacy_local_storage()
        }
    };
    if snapshot.subjects.is_empty() {
        let mut subjects = std::collections::BTreeSet::new();
        for teacher in &snapshot.teachers {
            subjects.extend(
                teacher
                    .areas
                    .iter()
                    .map(|subject| subject.trim().to_string()),
            );
        }
        for event in &snapshot.events {
            subjects.extend(event_subject_names(event).into_iter().map(str::to_string));
        }
        subjects.remove("");
        snapshot.subjects = subjects.into_iter().collect();
    }
    snapshot
}

pub async fn save_snapshot(snapshot: &BrowserSnapshot) -> Result<(), String> {
    let database = open_database().await?;
    let json = serde_json::to_string(snapshot).map_err(|error| error.to_string())?;
    set_value(&database, "app", &json).await
}

fn browser_window() -> Result<Window, String> {
    web_sys::window().ok_or_else(|| "Browser window is unavailable".to_string())
}

async fn open_database() -> Result<IdbDatabase, String> {
    let window = browser_window()?;
    let factory = window
        .indexed_db()
        .map_err(|error| js_error(error.as_ref(), "Could not access IndexedDB"))?
        .ok_or_else(|| "IndexedDB is unavailable".to_string())?;

    let promise = Promise::new(&mut |resolve, reject| {
        let request = match factory.open("timetable-app", 1) {
            Ok(request) => request,
            Err(error) => {
                reject
                    .call1(
                        &JsValue::NULL,
                        &js_error(error.as_ref(), "Could not open database"),
                    )
                    .ok();
                return;
            }
        };

        let upgrade_request = request.clone();
        let on_upgrade = Closure::<dyn FnMut()>::new(move || {
            if let Ok(database) = upgrade_request.result().and_then(|value| {
                value
                    .dyn_into::<IdbDatabase>()
                    .map_err(|_| js_sys::Error::new("Unexpected database result").into())
            }) {
                let _ = database.create_object_store("state");
            }
        });
        request.set_onupgradeneeded(Some(on_upgrade.as_ref().unchecked_ref()));
        on_upgrade.forget();

        let success_request = request.clone();
        let resolve_success = resolve.clone();
        let reject_success = reject.clone();
        let on_success = Closure::<dyn FnMut()>::new(move || {
            match success_request.result().and_then(|value| {
                value
                    .dyn_into::<IdbDatabase>()
                    .map_err(|_| js_sys::Error::new("Unexpected database result").into())
            }) {
                Ok(database) => {
                    resolve_success.call1(&JsValue::NULL, &database).ok();
                }
                Err(error) => {
                    reject_success.call1(&JsValue::NULL, &error).ok();
                }
            }
        });
        request.set_onsuccess(Some(on_success.as_ref().unchecked_ref()));
        on_success.forget();

        let reject_error = reject.clone();
        let on_error = Closure::<dyn FnMut()>::new(move || {
            reject_error
                .call1(
                    &JsValue::NULL,
                    &JsValue::from_str("Could not open IndexedDB"),
                )
                .ok();
        });
        request.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        on_error.forget();
    });

    let value = JsFuture::from(promise)
        .await
        .map_err(|error| js_error(error.as_ref(), "IndexedDB open failed"))?;
    value
        .dyn_into::<IdbDatabase>()
        .map_err(|_| "IndexedDB returned an invalid database".to_string())
}

async fn get_value(database: &IdbDatabase, key: &str) -> Result<Option<String>, String> {
    let transaction = database
        .transaction_with_str("state")
        .map_err(|error| js_error(error.as_ref(), "Could not start IndexedDB transaction"))?;
    let store = transaction
        .object_store("state")
        .map_err(|error| js_error(error.as_ref(), "Could not open state store"))?;
    let request: IdbRequest = store
        .get(&JsValue::from_str(key))
        .map_err(|error| js_error(error.as_ref(), "Could not read IndexedDB state"))?;
    let promise = promise_from_request(request)?;
    let value = JsFuture::from(promise)
        .await
        .map_err(|error| js_error(error.as_ref(), "IndexedDB read failed"))?;
    if value.is_undefined() || value.is_null() {
        Ok(None)
    } else {
        value
            .as_string()
            .map(Some)
            .ok_or_else(|| "IndexedDB state was not a JSON string".to_string())
    }
}

async fn set_value(database: &IdbDatabase, key: &str, value: &str) -> Result<(), String> {
    let transaction = database
        .transaction_with_str("state")
        .map_err(|error| js_error(error.as_ref(), "Could not start IndexedDB transaction"))?;
    let store = transaction
        .object_store("state")
        .map_err(|error| js_error(error.as_ref(), "Could not open state store"))?;
    let request = store
        .put_with_key(&JsValue::from_str(value), &JsValue::from_str(key))
        .map_err(|error| js_error(error.as_ref(), "Could not write IndexedDB state"))?;
    JsFuture::from(promise_from_request(request)?)
        .await
        .map_err(|error| js_error(error.as_ref(), "IndexedDB write failed"))?;
    Ok(())
}

fn promise_from_request(request: IdbRequest) -> Result<Promise, String> {
    let promise = Promise::new(&mut |resolve, reject| {
        let success_request = request.clone();
        let on_success = Closure::<dyn FnMut()>::new(move || match success_request.result() {
            Ok(value) => {
                resolve.call1(&JsValue::NULL, &value).ok();
            }
            Err(error) => {
                reject
                    .call1(
                        &JsValue::NULL,
                        &js_error(error.as_ref(), "IndexedDB request failed"),
                    )
                    .ok();
            }
        });
        request.set_onsuccess(Some(on_success.as_ref().unchecked_ref()));
        on_success.forget();

        let on_error = Closure::<dyn FnMut()>::new(move || {
            reject
                .call1(
                    &JsValue::NULL,
                    &JsValue::from_str("IndexedDB request failed"),
                )
                .ok();
        });
        request.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        on_error.forget();
    });
    Ok(promise)
}

fn js_error(value: &JsValue, fallback: &str) -> JsValue {
    if value.is_null() || value.is_undefined() {
        JsValue::from_str(fallback)
    } else if let Some(message) = Reflect_get_string(value, "message") {
        JsValue::from_str(&message)
    } else {
        JsValue::from_str(fallback)
    }
}

fn Reflect_get_string(value: &JsValue, key: &str) -> Option<String> {
    js_sys::Reflect::get(value, &JsValue::from_str(key))
        .ok()
        .and_then(|value| value.as_string())
}

fn migrate_legacy_local_storage() -> BrowserSnapshot {
    let mut snapshot = BrowserSnapshot {
        teachers: vec![
            Teacher {
                id: "t-1".into(),
                name: "Ms. Ahmed".into(),
                areas: vec!["Mathematics".into(), "Physics".into()],
                color: "#59c173".into(),
            },
            Teacher {
                id: "t-2".into(),
                name: "Mr. Kamau".into(),
                areas: vec!["English".into(), "Literature".into()],
                color: "#2d8cff".into(),
            },
            Teacher {
                id: "t-3".into(),
                name: "Mrs. Otieno".into(),
                areas: vec!["Chemistry".into(), "Biology".into()],
                color: "#f953c6".into(),
            },
        ],
        rooms: vec![
            Room {
                id: "r-1".into(),
                name: "Room A2".into(),
                capacity: Some(40),
                parent_room_id: None,
            },
            Room {
                id: "r-2".into(),
                name: "Lab 2".into(),
                capacity: Some(25),
                parent_room_id: None,
            },
            Room {
                id: "r-3".into(),
                name: "Hall 1".into(),
                capacity: Some(120),
                parent_room_id: None,
            },
        ],
        events: vec![
            Event {
                id: "sample-algebra".into(),
                title: "Grade 8 Algebra".into(),
                day_index: 0,
                start: "09:00".into(),
                end: "10:30".into(),
                teacher_id: Some("t-1".into()),
                teacher_ids: vec!["t-1".into()],
                area: "Mathematics".into(),
                subjects: vec!["Mathematics".into()],
                room_id: Some("r-1".into()),
                color: "#59c173".into(),
                class_size: None,
            },
            Event {
                id: "sample-biology".into(),
                title: "Biology Lab".into(),
                day_index: 2,
                start: "13:00".into(),
                end: "15:00".into(),
                teacher_id: Some("t-3".into()),
                teacher_ids: vec!["t-3".into()],
                area: "Biology".into(),
                subjects: vec!["Biology".into()],
                room_id: Some("r-2".into()),
                color: "#f953c6".into(),
                class_size: None,
            },
        ],
        subjects: vec![
            "Mathematics".into(),
            "Physics".into(),
            "English".into(),
            "Literature".into(),
            "Chemistry".into(),
            "Biology".into(),
        ],
        ..BrowserSnapshot::default()
    };
    snapshot.config = TimetableConfig::default();

    let Some(window) = web_sys::window() else {
        return snapshot;
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return snapshot;
    };

    if let Ok(Some(value)) = storage.get_item("teachers") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.teachers = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("rooms") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.rooms = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("events") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.events = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("breaks") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.breaks = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("constraints") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.room_limits = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("teacherConstraints") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.teacher_limits = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("timeConstraints") {
        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&value) {
            if let Ok(unavailable) = serde_json::from_value(parsed["teacherUnavailable"].clone()) {
                snapshot.teacher_unavailability = unavailable;
            }
            if let Ok(windows) = serde_json::from_value(parsed["subjectWindows"].clone()) {
                snapshot.subject_windows = windows;
            }
        }
    }
    if let Ok(Some(value)) = storage.get_item("tt_config_v2") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.config = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("themeOptions") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.theme = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("limitsEnabled") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.limits = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("freeSlotsEnabled") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.free_slots = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("roomsFilter") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.room_filter = parsed;
        }
    }
    if let Ok(Some(value)) = storage.get_item("subjectFilter") {
        if let Ok(parsed) = serde_json::from_str(&value) {
            snapshot.subject_filter = parsed;
        }
    }

    snapshot
}
