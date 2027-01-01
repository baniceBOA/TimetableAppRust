#![allow(non_snake_case)]

use dioxus::prelude::*;
use rfd::AsyncFileDialog;
use timetable_domain::Event as TimetableEvent;
use timetable_domain::*;

#[cfg(feature = "exports")]
mod export;

#[cfg(target_arch = "wasm32")]
mod browser;

#[derive(Clone, Copy, PartialEq)]
enum View {
    Timetable,
    Teachers,
    Rooms,
    Subjects,
    Database,
    Settings,
}

#[derive(Clone, Copy, PartialEq)]
struct AppSignals {
    subjects: Signal<Vec<String>>,
    teachers: Signal<Vec<Teacher>>,
    rooms: Signal<Vec<Room>>,
    events: Signal<Vec<TimetableEvent>>,
    breaks: Signal<Vec<Break>>,
    room_limits: Signal<Vec<RoomSubjectLimit>>,
    teacher_limits: Signal<Vec<TeacherSubjectLimit>>,
    teacher_rules: Signal<Vec<TeacherUnavailability>>,
    subject_windows: Signal<Vec<SubjectWindow>>,
    config: Signal<TimetableConfig>,
    theme: Signal<ThemeOptions>,
    limits: Signal<LimitSwitches>,
    free_slots: Signal<bool>,
    room_filter: Signal<Vec<String>>,
    teacher_filter: Signal<Option<String>>,
    subject_filter: Signal<Vec<String>>,
    parked_event_ids: Signal<Vec<String>>,
}

#[derive(Clone, Copy)]
struct EventMoveSignals {
    events: Signal<Vec<TimetableEvent>>,
    teachers: Signal<Vec<Teacher>>,
    rooms: Signal<Vec<Room>>,
    room_limits: Signal<Vec<RoomSubjectLimit>>,
    teacher_limits: Signal<Vec<TeacherSubjectLimit>>,
    teacher_rules: Signal<Vec<TeacherUnavailability>>,
    subject_windows: Signal<Vec<SubjectWindow>>,
    limits: Signal<LimitSwitches>,
}

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    dioxus::launch(App);
}

fn App() -> Element {
    let mut view = use_signal(|| View::Timetable);
    let mut teachers = use_signal(Vec::<Teacher>::new);
    let mut rooms = use_signal(Vec::<Room>::new);
    let mut subjects = use_signal(Vec::<String>::new);
    let mut events = use_signal(Vec::<TimetableEvent>::new);
    let mut breaks = use_signal(Vec::<Break>::new);
    let mut room_limits = use_signal(Vec::<RoomSubjectLimit>::new);
    let mut teacher_limits = use_signal(Vec::<TeacherSubjectLimit>::new);
    let mut teacher_rules = use_signal(Vec::<TeacherUnavailability>::new);
    let mut subject_windows = use_signal(Vec::<SubjectWindow>::new);
    let mut config = use_signal(TimetableConfig::default);
    let mut theme = use_signal(ThemeOptions::default);
    let mut limits = use_signal(LimitSwitches::default);
    let mut free_slots = use_signal(|| true);
    let mut message = use_signal(String::new);
    let mut room_filter = use_signal(Vec::<String>::new);
    let mut teacher_filter = use_signal(|| None::<String>);
    let mut subject_filter = use_signal(Vec::<String>::new);
    let parked_event_ids = use_signal(Vec::<String>::new);
    let app_signals = AppSignals {
        subjects,
        teachers,
        rooms,
        events,
        breaks,
        room_limits,
        teacher_limits,
        teacher_rules,
        subject_windows,
        config,
        theme,
        limits,
        free_slots,
        room_filter,
        teacher_filter,
        subject_filter,
        parked_event_ids,
    };
    #[cfg(target_arch = "wasm32")]
    let mut browser_ready = use_signal(|| false);

    use_effect(move || {
        spawn(async move {
            #[cfg(not(target_arch = "wasm32"))]
            match timetable_storage::SqliteRepository::open().await {
                Ok(repo) => {
                    if let Err(error) = repo.initialize_defaults().await {
                        message.set(format!("Storage error: {error}"));
                        return;
                    }
                    if let Ok(value) = repo.list_teachers().await {
                        teachers.set(value);
                    }
                    if let Ok(value) = repo.list_rooms().await {
                        rooms.set(value);
                    }
                    if let Ok(value) = repo.list_subjects().await {
                        subjects.set(value);
                    }
                    if let Ok(value) = repo.list_events().await {
                        events.set(value);
                    }
                    if let Ok(value) = repo.list_breaks().await {
                        breaks.set(value);
                    }
                    if let Ok(value) = repo.list_room_limits().await {
                        room_limits.set(value);
                    }
                    if let Ok(value) = repo.list_teacher_limits().await {
                        teacher_limits.set(value);
                    }
                    if let Ok((unavailable, windows)) = repo.get_time_constraints().await {
                        teacher_rules.set(unavailable);
                        subject_windows.set(windows);
                    }
                    if let Ok(Some(value)) =
                        repo.get_setting::<TimetableConfig>("tt_config_v2").await
                    {
                        config.set(value);
                    }
                    if let Ok(Some(value)) = repo.get_setting::<ThemeOptions>("themeOptions").await
                    {
                        theme.set(value);
                    }
                    if let Ok(Some(value)) =
                        repo.get_setting::<LimitSwitches>("limitsEnabled").await
                    {
                        limits.set(value);
                    }
                    if let Ok(Some(value)) = repo.get_setting::<Vec<String>>("roomsFilter").await {
                        room_filter.set(value);
                    }
                    if let Ok(Some(value)) =
                        repo.get_setting::<Option<String>>("teacherFilter").await
                    {
                        teacher_filter.set(value);
                    }
                    if let Ok(Some(value)) = repo.get_setting::<Vec<String>>("subjectFilter").await
                    {
                        subject_filter.set(value);
                    }
                    if let Ok(Some(value)) = repo.get_setting::<bool>("freeSlotsEnabled").await {
                        free_slots.set(value);
                    }
                    message.set(format!(
                        "Loaded local database: {}",
                        timetable_storage::SqliteRepository::database_path()
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|_| "?".into())
                    ));
                }
                Err(error) => message.set(format!("Could not open SQLite database: {error}")),
            }
            #[cfg(target_arch = "wasm32")]
            {
                let snapshot = browser::load_snapshot().await;
                teachers.set(snapshot.teachers);
                rooms.set(snapshot.rooms);
                subjects.set(snapshot.subjects);
                events.set(snapshot.events);
                breaks.set(snapshot.breaks);
                room_limits.set(snapshot.room_limits);
                teacher_limits.set(snapshot.teacher_limits);
                teacher_rules.set(snapshot.teacher_unavailability);
                subject_windows.set(snapshot.subject_windows);
                config.set(snapshot.config);
                theme.set(snapshot.theme);
                limits.set(snapshot.limits);
                free_slots.set(snapshot.free_slots);
                room_filter.set(snapshot.room_filter);
                teacher_filter.set(snapshot.teacher_filter);
                subject_filter.set(snapshot.subject_filter);
                browser_ready.set(true);
                message.set("Browser state loaded from IndexedDB".into());
            }
        });
    });

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        if !*browser_ready.read() {
            return;
        }
        let snapshot = browser::BrowserSnapshot {
            subjects: subjects.read().clone(),
            teachers: teachers.read().clone(),
            rooms: rooms.read().clone(),
            events: events.read().clone(),
            breaks: breaks.read().clone(),
            room_limits: room_limits.read().clone(),
            teacher_limits: teacher_limits.read().clone(),
            teacher_unavailability: teacher_rules.read().clone(),
            subject_windows: subject_windows.read().clone(),
            config: config.read().clone(),
            theme: theme.read().clone(),
            limits: limits.read().clone(),
            free_slots: *free_slots.read(),
            room_filter: room_filter.read().clone(),
            teacher_filter: teacher_filter.read().clone(),
            subject_filter: subject_filter.read().clone(),
        };
        spawn(async move {
            if let Err(error) = browser::save_snapshot(&snapshot).await {
                tracing::warn!("Could not save browser state to IndexedDB: {error}");
            }
        });
    });

    rsx! {
        style { "{APP_CSS}" }
        div { class: "app-shell",
            aside { class: "sidebar",
                div { class: "brand",
                    div { class: "brand-mark", "T" }
                    div { strong { "Timetable" } small { "Local-first planner" } }
                }
                nav { aria_label: "Main navigation",
                    button { class: if *view.read() == View::Timetable { "nav-item active" } else { "nav-item" }, onclick: move |_| view.set(View::Timetable), "Weekly timetable" }
                    button { class: if *view.read() == View::Teachers { "nav-item active" } else { "nav-item" }, onclick: move |_| view.set(View::Teachers), "Teachers" }
                    button { class: if *view.read() == View::Rooms { "nav-item active" } else { "nav-item" }, onclick: move |_| view.set(View::Rooms), "Rooms" }
                    button { class: if *view.read() == View::Subjects { "nav-item active" } else { "nav-item" }, onclick: move |_| view.set(View::Subjects), "Subjects" }
                    button { class: if *view.read() == View::Database { "nav-item active" } else { "nav-item" }, onclick: move |_| view.set(View::Database), "Database editor" }
                    button { class: if *view.read() == View::Settings { "nav-item active" } else { "nav-item" }, onclick: move |_| view.set(View::Settings), "Settings" }
                }
            }
            main { class: "main",
                header { class: "topbar",
                    h1 { match *view.read() {
                        View::Timetable => "Weekly timetable",
                        View::Teachers => "Teachers",
                        View::Rooms => "Rooms",
                        View::Subjects => "Subjects",
                        View::Database => "Database editor",
                        View::Settings => "Settings",
                    } }
                    if !message.read().is_empty() {
                        span { class: "status", "{message}" }
                    }
                }
                section { class: "content",
                    match *view.read() {
                        View::Timetable => rsx!(TimetableView {
                            teachers: teachers,
                            rooms: rooms,
                            subjects: subjects,
                            parked_event_ids: parked_event_ids,
                            events: events,
                            breaks: breaks,
                            room_limits: room_limits,
                            teacher_limits: teacher_limits,
                            teacher_rules: teacher_rules,
                            subject_windows: subject_windows,
                            config: config,
                            limits: limits,
                            room_filter: room_filter,
                            teacher_filter: teacher_filter,
                            subject_filter: subject_filter,
                            message: message,
                            free_slots: free_slots,
                        }),
                        View::Teachers => rsx!(TeachersView {
                            teachers: teachers,
                            subjects: subjects,
                            message: message,
                        }),
                        View::Rooms => rsx!(RoomsView { rooms: rooms, events: events, message: message }),
                        View::Subjects => rsx!(SubjectsView {
                            subjects: subjects,
                            teachers: teachers,
                            events: events,
                            room_limits: room_limits,
                            teacher_limits: teacher_limits,
                            subject_windows: subject_windows,
                            subject_filter: subject_filter,
                            message: message,
                        }),
                        View::Database => rsx!(DatabaseModelsView {
                            state: app_signals,
                            message: message,
                        }),
                        View::Settings => rsx!(SettingsView {
                            config: config,
                            theme: theme,
                            limits: limits,
                            free_slots: free_slots,
                            events: events,
                            teachers: teachers,
                            rooms: rooms,
                            breaks: breaks,
                            room_limits: room_limits,
                            teacher_limits: teacher_limits,
                            teacher_rules: teacher_rules,
                            subject_windows: subject_windows,
                            message: message,
                        }),
                    }
                }
            }
        }
    }
}

#[component]
fn TimetableView(
    mut teachers: Signal<Vec<Teacher>>,
    mut rooms: Signal<Vec<Room>>,
    subjects: Signal<Vec<String>>,
    mut parked_event_ids: Signal<Vec<String>>,
    mut events: Signal<Vec<TimetableEvent>>,
    mut breaks: Signal<Vec<Break>>,
    room_limits: Signal<Vec<RoomSubjectLimit>>,
    teacher_limits: Signal<Vec<TeacherSubjectLimit>>,
    teacher_rules: Signal<Vec<TeacherUnavailability>>,
    subject_windows: Signal<Vec<SubjectWindow>>,
    config: Signal<TimetableConfig>,
    limits: Signal<LimitSwitches>,
    mut room_filter: Signal<Vec<String>>,
    mut teacher_filter: Signal<Option<String>>,
    mut subject_filter: Signal<Vec<String>>,
    mut message: Signal<String>,
    free_slots: Signal<bool>,
) -> Element {
    let move_state = EventMoveSignals {
        events,
        teachers,
        rooms,
        room_limits,
        teacher_limits,
        teacher_rules,
        subject_windows,
        limits,
    };
    let mut selected_event = use_signal(|| Option::<TimetableEvent>::None);
    let mut editor_open = use_signal(|| false);
    let mut draft = use_signal(|| TimetableEvent {
        id: new_id(),
        title: String::new(),
        day_index: 0,
        start: "08:00".into(),
        end: "08:30".into(),
        teacher_id: None,
        teacher_ids: Vec::new(),
        area: String::new(),
        subjects: Vec::new(),
        room_id: None,
        color: "#2D8CFF".into(),
        class_size: None,
    });
    let mut search = use_signal(String::new);
    let mut suggestions = use_signal(Vec::<FreeSlot>::new);
    let mut dragged_event = use_signal(|| Option::<String>::None);
    let time_slots = timetable_time_slots(&config.read(), &events.read());
    let selected_room_filter = room_filter.read().clone();
    let selected_teacher_filter = teacher_filter.read().clone();
    let selected_subject_filter = subject_filter.read().clone();
    let search_value = search.read().to_lowercase();
    let all_rooms = rooms.read().clone();
    let visible_rooms = all_rooms
        .iter()
        .filter(|room| room_in_selected_family(&room.id, &selected_room_filter, &all_rooms))
        .cloned()
        .collect::<Vec<_>>();
    let room_filter_options = all_rooms
        .iter()
        .map(|room| (room.id.clone(), room_display_name(room, &all_rooms)))
        .collect::<Vec<_>>();
    let grid_min_width = 160 + time_slots.len().max(1) * 120;
    let grid_columns = if time_slots.is_empty() {
        "160px minmax(120px, 1fr)".to_string()
    } else {
        format!("160px repeat({}, minmax(120px, 1fr))", time_slots.len())
    };
    let lesson_subject_options = if let Some(teacher_id) = draft.read().teacher_id.clone() {
        teachers
            .read()
            .iter()
            .find(|teacher| teacher.id == teacher_id)
            .map(|teacher| teacher.areas.clone())
            .unwrap_or_else(|| subjects.read().clone())
    } else {
        subjects.read().clone()
    };

    let visible_events = events
        .read()
        .iter()
        .filter(|event| {
            event_matches_filters(
                event,
                &selected_room_filter,
                &all_rooms,
                selected_teacher_filter.as_deref(),
                &selected_subject_filter,
                &search_value,
            )
        })
        .cloned()
        .collect::<Vec<_>>();

    rsx! {
        div { class: "toolbar",
            input { class: "field compact", r#type: "search", aria_label: "Search timetable",
                placeholder: "Search lessons", value: "{search}", oninput: move |e| search.set(e.value()) }
            select { class: "field compact", aria_label: "Room filter",
                value: selected_room_filter.first().cloned().unwrap_or_default(),
                onchange: move |e| {
                    let value = e.value();
                    room_filter.set(if value.is_empty() { Vec::new() } else { vec![value] });
                },
                option { value: "", "All rooms" }
                for (room_id, room_name) in room_filter_options {
                    option { value: "{room_id}", "{room_name}" }
                }
            }
            select { class: "field compact", aria_label: "Teacher filter",
                value: selected_teacher_filter.clone().unwrap_or_default(),
                onchange: move |e| {
                    let value = e.value();
                    teacher_filter.set(if value.is_empty() { None } else { Some(value) });
                },
                option { value: "", "All teachers" }
                for teacher in teachers.read().iter() { option { value: "{teacher.id}", "{teacher.name}" } }
            }
            select { class: "field compact", aria_label: "Subject filter",
                value: selected_subject_filter.first().cloned().unwrap_or_default(),
                onchange: move |e| {
                    let value = e.value();
                    subject_filter.set(if value.is_empty() { Vec::new() } else { vec![value] });
                },
                option { value: "", "All subjects" }
                for subject in subjects.read().iter() { option { value: "{subject}", "{subject}" } }
            }
            button { class: "button primary", onclick: move |_| {
                draft.set(TimetableEvent { id:new_id(), title:String::new(), day_index:0, start:"08:00".into(), end:"08:30".into(),
                    teacher_id: None, teacher_ids:Vec::new(), area:String::new(), subjects:Vec::new(), room_id:None, color:"#2D8CFF".into(), class_size:None });
                selected_event.set(None);
                suggestions.set(Vec::new());
                editor_open.set(true);
            }, "+ Add lesson" }
        }
        p { class:"database-note", "Drag lesson cards to another room, day, or time. Drop them in the temporary tray below to park them while rearranging." }
        div { class: "grid-card",
            div { class: "timetable-grid",
                style: "grid-template-columns: {grid_columns}; min-width: {grid_min_width}px;",
                div { class: "corner", "Room" }
                if time_slots.is_empty() {
                    div { class: "day-head", "No configured time slots" }
                } else {
                    for slot_time in time_slots.iter() {
                        div { class: "day-head", "{slot_time}" }
                    }
                }
                for day_index in 0..config.read().days.len() {
                    div {
                        class: "day-head",
                        style: "grid-column: 1 / -1; height: auto; min-height: 48px; display: flex; align-items: center; justify-content: flex-start; padding: 0 12px;",
                        "{config.read().days[day_index]}"
                    }
                    for room in visible_rooms.iter() {
                        div { class: "room-label", strong { "{room.name}" }
                            if let Some(capacity) = room.capacity { small { "{capacity} seats" } }
                        }
                        if time_slots.is_empty() {
                            div { class: "time-slot", "No configured time slots" }
                        }
                        for slot_time in time_slots.iter().cloned() {
                            div {
                                class: "time-slot",
                                onclick: {
                                    let room_id = room.id.clone();
                                    let start_time = slot_time.clone();
                                    let day = day_index as u32;
                                    move |_| {
                                        let start_minutes = to_minutes(&start_time).unwrap_or(480);
                                        draft.set(TimetableEvent {
                                            id:new_id(), title:String::new(), day_index:day,
                                            start:start_time.clone(),
                                            end:format_minutes(start_minutes.saturating_add(30).min(24 * 60)),
                                            teacher_id:None, teacher_ids:Vec::new(),
                                            area:String::new(), subjects:Vec::new(),
                                            room_id:Some(room_id.clone()), color:"#2D8CFF".into(), class_size:None,
                                        });
                                        selected_event.set(None);
                                        suggestions.set(Vec::new());
                                        editor_open.set(true);
                                    }
                                },
                                ondragover: move |e: DragEvent| e.prevent_default(),
                                ondrop: {
                                    let room_id = room.id.clone();
                                    let start_time = slot_time.clone();
                                    let day = day_index as u32;
                                    move |e: DragEvent| {
                                        e.prevent_default();
                                        if let Some(event_id) = drag_event_id(&e).or_else(|| dragged_event.read().clone()) {
                                            if move_event_to_grid(
                                                &event_id, day, room_id.clone(), start_time.clone(),
                                                move_state, message,
                                            ) {
                                                parked_event_ids.write().retain(|id| id != &event_id);
                                            }
                                        }
                                    }
                                },
                                for event in visible_events.iter().filter(|event| {
                                    !parked_event_ids.read().contains(&event.id)
                                        && event.day_index as usize == day_index
                                        && event.room_id.as_deref() == Some(room.id.as_str())
                                        && event.start == slot_time
                                }).cloned() {
                                    button {
                                        class:"event-card",
                                        draggable:"true",
                                        ondragstart: {
                                            let event_id = event.id.clone();
                                            move |e: DragEvent| {
                                                dragged_event.set(Some(event_id.clone()));
                                                if let Err(error) = set_drag_event_id(&e, &event_id) {
                                                    message.set(format!("Could not initialize lesson drag: {error}"));
                                                }
                                            }
                                        },
                                        ondragend: move |_| dragged_event.set(None),
                                        onclick: {
                                            let selected = event.clone();
                                            move |e: MouseEvent| {
                                                e.stop_propagation();
                                                selected_event.set(Some(selected.clone()));
                                                draft.set(selected.clone());
                                                editor_open.set(true);
                                            }
                                        },
                                        strong { "{event.title}" }
                                        small { "{event.start}–{event.end}" }
                                        small { "{event_subject_names(&event).join(\", \")}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        section { class:"parking-tray",
            div { class:"tray-heading",
                h2 { "Temporary lesson tray" }
                small { "Park lessons here while rearranging. They keep their saved timetable position until dropped back onto the grid." }
            }
            div {
                class:"tray-drop-zone",
                ondragover: move |e: DragEvent| e.prevent_default(),
                ondrop: move |e: DragEvent| {
                    e.prevent_default();
                    if let Some(event_id) = drag_event_id(&e).or_else(|| dragged_event.read().clone()) {
                        if !parked_event_ids.read().contains(&event_id) {
                            parked_event_ids.write().push(event_id);
                            message.set("Lesson parked temporarily; saved timetable unchanged".into());
                        }
                    }
                },
                if parked_event_ids.read().is_empty() {
                    div { class:"empty-state", "Drop a lesson here to park it temporarily." }
                } else {
                    for event in events.read().iter().filter(|event| parked_event_ids.read().contains(&event.id)).cloned() {
                        button {
                            class:"event-card",
                            draggable:"true",
                            ondragstart: {
                                let event_id = event.id.clone();
                                move |e: DragEvent| {
                                    dragged_event.set(Some(event_id.clone()));
                                    if let Err(error) = set_drag_event_id(&e, &event_id) {
                                        message.set(format!("Could not initialize lesson drag: {error}"));
                                    }
                                }
                            },
                            ondragend: move |_| dragged_event.set(None),
                            onclick: {
                                let selected = event.clone();
                                move |e: MouseEvent| {
                                    e.stop_propagation();
                                    selected_event.set(Some(selected.clone()));
                                    draft.set(selected.clone());
                                    editor_open.set(true);
                                }
                            },
                            strong { "{event.title}" }
                            small { "Saved at day {event.day_index + 1}, {event.start}–{event.end}" }
                        }
                    }
                }
            }
        }
        if *editor_open.read() {
            div { class: "dialog-backdrop", role: "presentation",
                div { class: "dialog", role: "dialog", aria_modal: "true", aria_label: "Lesson editor",
                    h2 { if selected_event.read().is_some() { "Edit lesson" } else { "Add lesson" } }
                    div { class: "form-grid",
                        label { "Title", input { class:"field", value:"{draft.read().title}", oninput: move |e| draft.write().title=e.value() } }
                        label { "Subjects",
                            div { class:"subject-options",
                                for subject in lesson_subject_options.iter().cloned() {
                                    label { class:"switch-row",
                                        input { r#type:"checkbox", checked:draft.read().subjects.contains(&subject) || (draft.read().subjects.is_empty() && normalize_subject(&draft.read().area) == normalize_subject(&subject)), onchange: {
                                            let subject_name = subject.clone();
                                            move |e: FormEvent| {
                                                let mut selected = draft.read().subjects.clone();
                                                if e.checked() {
                                                    if !selected.contains(&subject_name) { selected.push(subject_name.clone()); }
                                                } else {
                                                    selected.retain(|name| name != &subject_name);
                                                }
                                                let mut draft = draft.write();
                                                draft.subjects = selected;
                                                draft.area = draft.subjects.first().cloned().unwrap_or_default();
                                            }
                                        } }
                                        "{subject}"
                                    }
                                }
                                if subjects.read().is_empty() { small { "Add subjects first in Subjects." } }
                            }
                        }
                        label { "Day", input { class:"field", r#type:"number", min:"0", max:"6", value:"{draft.read().day_index}", oninput: move |e| if let Ok(v)=e.value().parse(){ draft.write().day_index=v; } } }
                        label { "Start", input { class:"field", r#type:"time", value:"{draft.read().start}", oninput: move |e| draft.write().start=e.value() } }
                        label { "End", input { class:"field", r#type:"time", value:"{draft.read().end}", oninput: move |e| draft.write().end=e.value() } }
                        label { "Teacher", select { class:"field", value:draft.read().teacher_id.clone().unwrap_or_default(), onchange: move |e| {
                            let selected = e.value();
                            let mut value = draft.read().clone();
                            value.teacher_id = (!selected.is_empty()).then_some(selected.clone());
                            if !selected.is_empty() {
                                let allowed = teachers.read().iter()
                                    .find(|teacher| teacher.id == selected)
                                    .map(|teacher| teacher.areas.clone())
                                    .unwrap_or_default();
                                value.subjects.retain(|subject| allowed.contains(subject));
                                value.area = value.subjects.first().cloned().unwrap_or_default();
                            }
                            draft.set(value);
                        },
                            option { value:"", "Unassigned" }
                            for teacher in teachers.read().iter() { option { value:"{teacher.id}", "{teacher.name}" } }
                        } }
                        label { "Room", select { class:"field", onchange: move |e| draft.write().room_id=(!e.value().is_empty()).then(||e.value()),
                            option { value:"", "Unassigned" }
                            for room in rooms.read().iter() { option { value:"{room.id}", "{room.name}" } }
                        } }
                        label { "Class size", input { class:"field", r#type:"number", value:draft.read().class_size.map(|v|v.to_string()).unwrap_or_default(), oninput: move |e| draft.write().class_size=e.value().parse().ok() } }
                    }
                    if *free_slots.read() {
                        button { class:"button", onclick: move |_| {
                            let mut template=draft.read().clone();
                            if template.title.trim().is_empty() { template.title=event_subject_names(&template).join(", "); }
                            let slots=suggest_free_slots(&config.read(), config.read().lesson_duration_min, &template, &events.read(), &breaks.read(), &teacher_rules.read(), &subject_windows.read());
                            suggestions.set(slots);
                        }, "Suggest free times" }
                    }
                    if !suggestions.read().is_empty() {
                        div { class:"suggestions",
                            for slot in suggestions.read().to_vec() {
                                button { class:"button", onclick: move |_| {
                                    draft.write().day_index=slot.day_index;
                                    draft.write().start=slot.start.clone();
                                    draft.write().end=slot.end.clone();
                                }, "Day {slot.day_index + 1} · {slot.start}–{slot.end}" }
                            }
                        }
                    }
                    if !validate_event_for_ui(
                        &draft.read(),
                        &events.read(),
                        &teachers.read(),
                        &rooms.read(),
                        &EventValidationRules::new(
                            &teacher_rules.read(),
                            &subject_windows.read(),
                            &room_limits.read(),
                            &teacher_limits.read(),
                            &limits.read(),
                        ),
                    )
                    .is_empty()
                    {
                        div { class:"validation",
                            for issue in validate_event_for_ui(
                                &draft.read(),
                                &events.read(),
                                &teachers.read(),
                                &rooms.read(),
                                &EventValidationRules::new(
                                    &teacher_rules.read(),
                                    &subject_windows.read(),
                                    &room_limits.read(),
                                    &teacher_limits.read(),
                                    &limits.read(),
                                ),
                            ) {
                                div { "{issue.message}" }
                            }
                        }
                    }
                    div { class:"dialog-actions",
                        if selected_event.read().is_some() {
                            button { class:"button danger", onclick: move |_| {
                                let id=draft.read().id.clone();
                                events.write().retain(|event|event.id!=id);
                                parked_event_ids.write().retain(|parked_id| parked_id != &id);
                                #[cfg(not(target_arch="wasm32"))] save_event_delete(&id);
                                message.set("Lesson deleted".into());
                                editor_open.set(false);
                            }, "Delete" }
                        }
                        button { class:"button", onclick: move |_| editor_open.set(false), "Cancel" }
                        button { class:"button primary", onclick: move |_| {
                            let mut value=draft.read().clone();
                            if value.subjects.is_empty() && !value.area.trim().is_empty() {
                                value.subjects.push(value.area.clone());
                            }
                            value.area=value.subjects.first().cloned().unwrap_or_default();
                            if value.title.trim().is_empty(){value.title=value.subjects.join(", ");}
                            let issues=validate_event_for_ui(
                                &value,
                                &events.read(),
                                &teachers.read(),
                                &rooms.read(),
                                &EventValidationRules::new(
                                    &teacher_rules.read(),
                                    &subject_windows.read(),
                                    &room_limits.read(),
                                    &teacher_limits.read(),
                                    &limits.read(),
                                ),
                            );
                            if issues.iter().any(|issue| matches!(issue.code,"teacher-conflict"|"room-conflict"|"unavailable"|"subject-window")) {
                                message.set(format!("Blocked: {}", issues[0].message)); return;
                            }
                            let existing_index =
                                events.read().iter().position(|event| event.id == value.id);
                            if let Some(index) = existing_index {
                                events.write()[index]=value.clone();
                            } else { events.write().push(value.clone()); }
                            #[cfg(not(target_arch="wasm32"))] save_event(&value);
                            message.set("Lesson saved".into());
                            editor_open.set(false);
                        }, "Save" }
                    }
                }
            }
        }
    }
}

#[component]
fn TeachersView(
    mut teachers: Signal<Vec<Teacher>>,
    subjects: Signal<Vec<String>>,
    mut message: Signal<String>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut selected_subjects = use_signal(Vec::<String>::new);
    let mut editing_id = use_signal(|| Option::<String>::None);
    let available_subjects = subjects.read().clone();
    rsx! {
        div { class:"toolbar",
            input { class:"field", placeholder:"Teacher name", value:"{name}", oninput: move |e| name.set(e.value()) }
            div { class:"subject-options", aria_label:"Select subjects taught",
                for subject in available_subjects.iter().cloned() {
                    label { class:"switch-row",
                        input { r#type:"checkbox", checked:selected_subjects.read().contains(&subject), onchange: {
                            let subject_name = subject.clone();
                            move |e: FormEvent| {
                                let mut selected = selected_subjects.read().clone();
                                if e.checked() {
                                    if !selected.contains(&subject_name) { selected.push(subject_name.clone()); }
                                } else {
                                    selected.retain(|name| name != &subject_name);
                                }
                                selected_subjects.set(selected);
                            }
                        } }
                        "{subject}"
                    }
                }
                if available_subjects.is_empty() {
                    small { "Add subjects first in Subjects." }
                }
            }
            button { class:"button primary", onclick: move |_| {
                let value=name.read().trim().to_string();
                if value.is_empty(){ message.set("Teacher name is required".into()); return; }
                let id = editing_id.read().clone();
                let color = {
                    let teacher_list = teachers.read();
                    id.as_ref()
                        .and_then(|id| teacher_list.iter().find(|teacher| &teacher.id == id))
                        .map(|teacher| teacher.color.clone())
                        .unwrap_or_else(|| "#2D8CFF".into())
                };
                let teacher=Teacher{id:id.unwrap_or_else(new_id),name:value,areas:selected_subjects.read().clone(),color};
                let existing_index = teachers
                    .read()
                    .iter()
                    .position(|item| item.id == teacher.id);
                if let Some(index) = existing_index {
                    teachers.write()[index]=teacher.clone();
                } else {
                    teachers.write().push(teacher.clone());
                }
                #[cfg(not(target_arch="wasm32"))] save_teacher(&teacher);
                name.set(String::new()); selected_subjects.set(Vec::new()); editing_id.set(None);
                message.set("Teacher saved".into());
            }, if editing_id.read().is_some() { "Save teacher" } else { "Add teacher" } }
        }
        div { class:"card-list",
            for teacher in teachers.read().to_vec() {
                div { class:"resource-card",
                    div { class:"avatar", style:"background:{teacher.color}", "{teacher.name.chars().next().unwrap_or('?')}" }
                    div { class:"resource-main", strong { "{teacher.name}" } small { "{teacher.areas.join(\", \")}" } }
                    button { class:"button", onclick: {
                        let teacher_to_edit = teacher.clone();
                        move |_| {
                            name.set(teacher_to_edit.name.clone());
                            selected_subjects.set(teacher_to_edit.areas.clone());
                            editing_id.set(Some(teacher_to_edit.id.clone()));
                        }
                    }, "Edit" }
                    button { class:"button danger", onclick: {
                        let teacher_to_delete = teacher.clone();
                        move |_| {
                            let id=teacher_to_delete.id.clone();
                            teachers.write().retain(|item|item.id!=id);
                            #[cfg(not(target_arch="wasm32"))] delete_teacher(&id);
                            message.set("Teacher deleted; lesson assignments were cleared".into());
                        }
                    }, "Delete" }
                }
            }
        }
        if teachers.read().is_empty() { div { class:"empty-state", "No teachers yet." } }
    }
}

#[component]
fn SubjectsView(
    mut subjects: Signal<Vec<String>>,
    mut teachers: Signal<Vec<Teacher>>,
    mut events: Signal<Vec<TimetableEvent>>,
    mut room_limits: Signal<Vec<RoomSubjectLimit>>,
    mut teacher_limits: Signal<Vec<TeacherSubjectLimit>>,
    mut subject_windows: Signal<Vec<SubjectWindow>>,
    mut subject_filter: Signal<Vec<String>>,
    mut message: Signal<String>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut editing_subject = use_signal(|| Option::<String>::None);
    rsx! {
        div { class:"toolbar",
            input { class:"field", placeholder:"Subject name", value:"{name}", oninput: move |e| name.set(e.value()) }
            button { class:"button primary", onclick: move |_| {
                let value = name.read().trim().to_string();
                if value.is_empty() {
                    message.set("Subject name is required".into());
                    return;
                }
                let old_name = editing_subject.read().clone();
                if subjects.read().iter().any(|subject| {
                    normalize_subject(subject) == normalize_subject(&value)
                        && old_name.as_deref().is_none_or(|old| normalize_subject(old) != normalize_subject(subject))
                }) {
                    message.set("That subject already exists".into());
                    return;
                }
                if let Some(old_name) = old_name {
                    for subject in subjects.write().iter_mut() {
                        if normalize_subject(subject) == normalize_subject(&old_name) { *subject = value.clone(); }
                    }
                    for teacher in teachers.write().iter_mut() {
                        for subject in &mut teacher.areas {
                            if normalize_subject(subject) == normalize_subject(&old_name) { *subject = value.clone(); }
                        }
                    }
                    for event in events.write().iter_mut() {
                        for subject in &mut event.subjects {
                            if normalize_subject(subject) == normalize_subject(&old_name) { *subject = value.clone(); }
                        }
                        if normalize_subject(&event.area) == normalize_subject(&old_name) { event.area = value.clone(); }
                    }
                    for limit in room_limits.write().iter_mut() {
                        if normalize_subject(&limit.area) == normalize_subject(&old_name) { limit.area = value.clone(); }
                    }
                    for limit in teacher_limits.write().iter_mut() {
                        if normalize_subject(&limit.area) == normalize_subject(&old_name) { limit.area = value.clone(); }
                    }
                    for window in subject_windows.write().iter_mut() {
                        if normalize_subject(&window.area) == normalize_subject(&old_name) { window.area = value.clone(); }
                    }
                    for filter in subject_filter.write().iter_mut() {
                        if normalize_subject(filter) == normalize_subject(&old_name) { *filter = value.clone(); }
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    rename_subject_storage(&old_name, &value, message);
                    message.set("Subject updated".into());
                } else {
                    subjects.write().push(value.clone());
                    #[cfg(not(target_arch = "wasm32"))]
                    save_subject(&value, message);
                    message.set("Subject added".into());
                }
                name.set(String::new());
                editing_subject.set(None);
            }, if editing_subject.read().is_some() { "Save subject" } else { "Add subject" } }
        }
        div { class:"card-list",
            for subject in subjects.read().to_vec() {
                div { class:"resource-card",
                    div { class:"room-icon", "S" }
                    div { class:"resource-main", strong { "{subject}" } }
                    button { class:"button", onclick: {
                        let subject_to_edit = subject.clone();
                        move |_| {
                            name.set(subject_to_edit.clone());
                            editing_subject.set(Some(subject_to_edit.clone()));
                        }
                    }, "Edit" }
                    button { class:"button danger", onclick: move |_| {
                        let removed = subject.clone();
                        subjects.write().retain(|item| normalize_subject(item) != normalize_subject(&removed));
                        for teacher in teachers.write().iter_mut() {
                            teacher.areas.retain(|item| normalize_subject(item) != normalize_subject(&removed));
                        }
                        for event in events.write().iter_mut() {
                            event.subjects.retain(|item| normalize_subject(item) != normalize_subject(&removed));
                            if normalize_subject(&event.area) == normalize_subject(&removed) {
                                event.area = event.subjects.first().cloned().unwrap_or_default();
                            }
                        }
                        room_limits.write().retain(|limit| normalize_subject(&limit.area) != normalize_subject(&removed));
                        teacher_limits.write().retain(|limit| normalize_subject(&limit.area) != normalize_subject(&removed));
                        subject_windows.write().retain(|window| normalize_subject(&window.area) != normalize_subject(&removed));
                        subject_filter.write().retain(|item| normalize_subject(item) != normalize_subject(&removed));
                        #[cfg(not(target_arch = "wasm32"))]
                        delete_subject(&removed, message);
                        message.set("Subject deleted; related assignments and rules were removed".into());
                    }, "Delete" }
                }
            }
        }
        if subjects.read().is_empty() { div { class:"empty-state", "No subjects yet. Add subjects before assigning them." } }
    }
}

#[component]
fn DatabaseModelsView(state: AppSignals, mut message: Signal<String>) -> Element {
    let mut snapshot_json = use_signal(String::new);
    rsx! {
        section { class:"settings-card",
            h2 { "All database models" }
            p { "Edit the complete versioned data snapshot as JSON. Invalid JSON is rejected without applying changes." }
            div { class:"button-row",
                button { class:"button", onclick: move |_| {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        spawn(async move {
                            match timetable_storage::SqliteRepository::open().await {
                                Ok(repo) => match repo.export_backup().await {
                                    Ok(snapshot) => match serde_json::to_string_pretty(&snapshot) {
                                        Ok(json) => {
                                            snapshot_json.set(json);
                                            message.set("Loaded all database models".into());
                                        }
                                        Err(error) => message.set(format!("Could not format database models: {error}")),
                                    },
                                    Err(error) => message.set(format!("Could not load database models: {error}")),
                                },
                                Err(error) => message.set(format!("Could not open database: {error}")),
                            }
                        });
                    }
                    #[cfg(target_arch = "wasm32")]
                    {
                        let snapshot = app_snapshot_from_signals(state);
                        match serde_json::to_string_pretty(&snapshot) {
                            Ok(json) => {
                                snapshot_json.set(json);
                                message.set("Loaded all database models".into());
                            }
                            Err(error) => message.set(format!("Could not format database models: {error}")),
                        }
                    }
                }, "Load current models" }
                button { class:"button primary", onclick: move |_| {
                    match serde_json::from_str::<AppSnapshot>(&snapshot_json.read()) {
                        Ok(snapshot) => apply_model_snapshot(snapshot, state, message),
                        Err(error) => message.set(format!("Invalid model JSON: {error}")),
                    }
                }, "Apply model changes" }
            }
            textarea {
                class:"field json-editor",
                aria_label:"Database models JSON",
                value:"{snapshot_json}",
                oninput: move |e| snapshot_json.set(e.value())
            }
            p { class:"database-note", "Changes affect subjects, teachers, rooms, lessons, breaks, scheduling rules, timetable settings, and filters. Keep a backup before editing." }
        }
    }
}

#[component]
fn RoomsView(
    mut rooms: Signal<Vec<Room>>,
    mut events: Signal<Vec<TimetableEvent>>,
    mut message: Signal<String>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut capacity = use_signal(String::new);
    let mut parent_room_id = use_signal(|| None::<String>);
    rsx! {
        div { class:"toolbar",
            input { class:"field", placeholder:"Room name", value:"{name}", oninput: move |e| name.set(e.value()) }
            input { class:"field", r#type:"number", min:"0", placeholder:"Capacity", value:"{capacity}", oninput: move |e| capacity.set(e.value()) }
            select {
                class:"field",
                aria_label:"Parent grade or room",
                value: parent_room_id.read().clone().unwrap_or_default(),
                onchange: move |e| {
                    let value = e.value();
                    parent_room_id.set(if value.is_empty() { None } else { Some(value) });
                },
                option { value:"", "Grade or standalone room" }
                for parent in rooms.read().iter().filter(|room| room.parent_room_id.is_none()) {
                    option { value:"{parent.id}", "Stream under {parent.name}" }
                }
            }
            button { class:"button primary", onclick: move |_| {
                let value=name.read().trim().to_string();
                if value.is_empty(){ message.set("Room name is required".into()); return; }
                let room=Room{id:new_id(),name:value,capacity:capacity.read().parse().ok(),parent_room_id:parent_room_id.read().clone()};
                rooms.write().push(room.clone());
                for event in events.write().iter_mut() {
                    if event.room_id.as_deref()==Some(room.id.as_str()) { /* preserve */ }
                }
                #[cfg(not(target_arch="wasm32"))] save_room(&room);
                name.set(String::new()); capacity.set(String::new()); parent_room_id.set(None);
                message.set("Room added".into());
            }, "Add room" }
        }
        div { class:"card-list",
            for room in rooms.read().to_vec() {
                div { class:"resource-card",
                    div { class:"room-icon", "R" }
                    div { class:"resource-main",
                        strong { "{room.name}" }
                        small {
                            if let Some(parent_id) = room.parent_room_id.as_ref() {
                                if let Some(parent) = rooms.read().iter().find(|item| item.id == *parent_id) {
                                    "Stream under {parent.name}"
                                } else {
                                    "Parent room unavailable"
                                }
                            } else {
                                "Grade or standalone room"
                            }
                        }
                        if let Some(capacity)=room.capacity { small { "{capacity} seats" } }
                        label {
                            class:"database-note",
                            "Parent grade or room"
                            select {
                                class:"field",
                                aria_label:"Parent grade or room",
                                value: room.parent_room_id.clone().unwrap_or_default(),
                                onchange: {
                                    let room_id = room.id.clone();
                                    move |e: FormEvent| {
                                        let value = e.value();
                                        let parent_id = if value.is_empty() { None } else { Some(value) };
                                        if let Some(existing) = rooms.write().iter_mut().find(|item| item.id == room_id) {
                                            existing.parent_room_id = parent_id;
                                            #[cfg(not(target_arch="wasm32"))]
                                            save_room(existing);
                                        }
                                        message.set("Room grouping updated".into());
                                    }
                                },
                                option { value:"", "No parent" }
                                for parent in rooms.read().iter().filter(|item| item.id != room.id && item.parent_room_id.is_none()) {
                                    option { value:"{parent.id}", "Stream under {parent.name}" }
                                }
                            }
                        }
                    }
                    button { class:"button danger", onclick: move |_| {
                        let id=room.id.clone();
                        for child in rooms.write().iter_mut() {
                            if child.parent_room_id.as_deref() == Some(id.as_str()) {
                                child.parent_room_id = None;
                                #[cfg(not(target_arch="wasm32"))]
                                save_room(child);
                            }
                        }
                        rooms.write().retain(|item|item.id!=id);
                        for event in events.write().iter_mut() {
                            if event.room_id.as_deref()==Some(id.as_str()) { event.room_id=None; }
                        }
                        #[cfg(not(target_arch="wasm32"))] delete_room(&id);
                        message.set("Room deleted; lessons remain with no room assignment".into());
                    }, "Delete" }
                }
            }
        }
        if rooms.read().is_empty() { div { class:"empty-state", "No rooms yet." } }
    }
}

#[component]
fn SettingsView(
    mut config: Signal<TimetableConfig>,
    mut theme: Signal<ThemeOptions>,
    mut limits: Signal<LimitSwitches>,
    mut free_slots: Signal<bool>,
    events: Signal<Vec<TimetableEvent>>,
    teachers: Signal<Vec<Teacher>>,
    rooms: Signal<Vec<Room>>,
    breaks: Signal<Vec<Break>>,
    room_limits: Signal<Vec<RoomSubjectLimit>>,
    teacher_limits: Signal<Vec<TeacherSubjectLimit>>,
    teacher_rules: Signal<Vec<TeacherUnavailability>>,
    subject_windows: Signal<Vec<SubjectWindow>>,
    mut message: Signal<String>,
) -> Element {
    let mut school_name = use_signal(|| "School Timetable".to_string());
    let mut profile_name = use_signal(String::new);
    let mut profile_email = use_signal(String::new);
    rsx! {
        div { class:"settings-grid",
            section { class:"settings-card",
                h2 { "Schedule" }
                label { "Start hour", input { class:"field", r#type:"number", min:"0", max:"23", value:"{config.read().start_hour}", oninput: move |e| if let Ok(v)=e.value().parse(){ config.write().start_hour=v; save_setting("tt_config_v2",&config.read().clone()); } } }
                label { "End hour", input { class:"field", r#type:"number", min:"1", max:"24", value:"{config.read().end_hour}", oninput: move |e| if let Ok(v)=e.value().parse(){ config.write().end_hour=v; save_setting("tt_config_v2",&config.read().clone()); } } }
                label { "Slots per hour", input { class:"field", r#type:"number", min:"1", value:"{config.read().slots_per_hour}", oninput: move |e| if let Ok(v)=e.value().parse(){ config.write().slots_per_hour=v; save_setting("tt_config_v2",&config.read().clone()); } } }
                label { "School name", input { class:"field", value:"{school_name}", oninput: move |e| school_name.set(e.value()) } }
            }
            section { class:"settings-card",
                h2 { "Theme and behavior" }
                label { class:"switch-row", input { r#type:"checkbox", checked: theme.read().mode == "dark", onchange: move |e| {
                    theme.write().mode=if e.checked(){"dark"}else{"light"}.to_string();
                    save_setting("themeOptions",&theme.read().clone());
                } } "Dark mode" }
                label { class:"switch-row", input { r#type:"checkbox", checked: *free_slots.read(), onchange: move |e| {
                    let enabled = e.checked();
                    free_slots.set(enabled);
                    save_setting("freeSlotsEnabled", &enabled);
                } } "Free-slot suggestions" }
                label { class:"switch-row", input { r#type:"checkbox", checked: limits.read().room_limits, onchange: move |e| {
                    limits.write().room_limits=e.checked(); save_setting("limitsEnabled",&limits.read().clone());
                } } "Room weekly limits" }
                label { class:"switch-row", input { r#type:"checkbox", checked: limits.read().teacher_limits, onchange: move |e| {
                    limits.write().teacher_limits=e.checked(); save_setting("limitsEnabled",&limits.read().clone());
                } } "Teacher weekly limits" }
            }
            section { class:"settings-card",
                h2 { "Local profile" }
                p { "A local profile only. It does not sign in or synchronize." }
                label { "Name", input { class:"field", value:"{profile_name}", oninput: move |e| profile_name.set(e.value()) } }
                label { "Email", input { class:"field", r#type:"email", value:"{profile_email}", oninput: move |e| profile_email.set(e.value()) } }
                button { class:"button", onclick: move |_| {
                    #[cfg(not(target_arch="wasm32"))]
                    {
                        let name=profile_name.read().clone();
                        let email=profile_email.read().clone();
                        spawn(async move {
                            if let Ok(repo)=timetable_storage::SqliteRepository::open().await {
                                match repo.save_local_profile(&name,&email).await {
                                    Ok(_) => message.set("Local profile saved".into()),
                                    Err(error) => message.set(format!("Could not save profile: {error}")),
                                }
                            }
                        });
                    }
                    #[cfg(target_arch="wasm32")]
                    message.set("Local profile saved in browser session".into());
                }, "Save profile" }
            }
            section { class:"settings-card",
                h2 { "Local data" }
                p { "Create a versioned JSON backup or restore a legacy/current snapshot." }
                div { class:"button-row",
                    button { class:"button", onclick: move |_| {
                        spawn(async move {
                            #[cfg(not(target_arch="wasm32"))]
                            match timetable_storage::SqliteRepository::open().await {
                                Ok(repo) => match repo.export_backup().await {
                                    Ok(snapshot) => if let Some(handle)=AsyncFileDialog::new().set_file_name("timetable_backup.json").save_file().await {
                                        match handle.write(serde_json::to_string_pretty(&snapshot).unwrap_or_default().as_bytes()).await {
                                            Ok(_) => message.set("Backup exported".into()),
                                            Err(error) => message.set(format!("Backup export failed: {error}")),
                                        }
                                    },
                                    Err(error) => message.set(format!("Backup export failed: {error}")),
                                },
                                Err(error) => message.set(format!("Could not open database: {error}")),
                            }
                        });
                    }, "Export backup" }
                    button { class:"button", onclick: move |_| {
                        spawn(async move {
                            #[cfg(not(target_arch="wasm32"))]
                            if let Some(handle)=AsyncFileDialog::new().add_filter("JSON",&["json"]).pick_file().await {
                                let bytes = handle.read().await;
                                match serde_json::from_slice::<AppSnapshot>(&bytes) {
                                    Ok(snapshot) => match timetable_storage::SqliteRepository::open().await {
                                        Ok(repo) => match repo.import_backup(&snapshot).await {
                                            Ok(warnings) => if warnings.is_empty(){ message.set("Backup restored".into()) } else { message.set(format!("Backup restored with warnings: {}", warnings.join("; "))) },
                                            Err(error) => message.set(format!("Restore failed: {error}")),
                                        },
                                        Err(error) => message.set(format!("Could not open database: {error}")),
                                            },
                                    Err(error) => message.set(format!("Invalid backup: {error}")),
                                }
                            }
                        });
                    }, "Restore backup" }
                    button { class:"button", onclick: move |_| export_report(events.read().clone(), teachers.read().clone(), rooms.read().clone(), breaks.read().clone(), message), "Export PDF" }
                    button { class:"button", onclick: move |_| export_docx_report(events.read().clone(), teachers.read().clone(), rooms.read().clone(), message), "Export DOCX" }
                }
                p { class:"database-note", "Desktop database: Windows application data folder / Timetable / timetable.db" }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn app_snapshot_from_signals(state: AppSignals) -> AppSnapshot {
    AppSnapshot {
        format_version: 2,
        subjects: state.subjects.read().clone(),
        teachers: state.teachers.read().clone(),
        rooms: state.rooms.read().clone(),
        events: state.events.read().clone(),
        breaks: state.breaks.read().clone(),
        constraints: state.room_limits.read().clone(),
        teacher_constraints: state.teacher_limits.read().clone(),
        teacher_unavailability: state.teacher_rules.read().clone(),
        subject_windows: state.subject_windows.read().clone(),
        timetable_config: Some(state.config.read().clone()),
        theme_options: Some(state.theme.read().clone()),
        limits_enabled: Some(state.limits.read().clone()),
        free_slots_enabled: Some(*state.free_slots.read()),
        filters: Some(BackupFilters {
            teacher_filter: state.teacher_filter.read().clone(),
            rooms_filter: state.room_filter.read().clone(),
            subject_filter: state.subject_filter.read().clone(),
        }),
        ..AppSnapshot::default()
    }
}

fn apply_model_snapshot(mut snapshot: AppSnapshot, state: AppSignals, mut message: Signal<String>) {
    let referenced_subjects: Vec<String> = snapshot
        .teachers
        .iter()
        .flat_map(|teacher| teacher.areas.iter().cloned())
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
        )
        .filter(|subject| !subject.trim().is_empty())
        .collect();
    for subject in referenced_subjects {
        if !snapshot
            .subjects
            .iter()
            .any(|existing| normalize_subject(existing) == normalize_subject(&subject))
        {
            snapshot.subjects.push(subject);
        }
    }
    if let Err(error) = validate_model_snapshot(&snapshot) {
        message.set(format!("Model changes were not applied: {error}"));
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    spawn(async move {
        match timetable_storage::SqliteRepository::open().await {
            Ok(repo) => match repo.import_backup(&snapshot).await {
                Ok(warnings) => {
                    apply_model_snapshot_to_signals(snapshot, state);
                    if warnings.is_empty() {
                        message.set("All database models were updated".into());
                    } else {
                        message.set(format!(
                            "Models updated with warnings: {}",
                            warnings.join("; ")
                        ));
                    }
                }
                Err(error) => message.set(format!("Could not apply model changes: {error}")),
            },
            Err(error) => message.set(format!("Could not open database: {error}")),
        }
    });
    #[cfg(target_arch = "wasm32")]
    {
        apply_model_snapshot_to_signals(snapshot, state);
        message.set("All database models were updated".into());
    }
}

fn validate_model_snapshot(snapshot: &AppSnapshot) -> std::result::Result<(), String> {
    if snapshot.format_version > 2 {
        return Err(format!(
            "unsupported snapshot version {}",
            snapshot.format_version
        ));
    }
    let subject_names: std::collections::HashSet<String> = snapshot
        .subjects
        .iter()
        .map(|subject| normalize_subject(subject))
        .collect();
    if subject_names.len() != snapshot.subjects.len()
        || snapshot
            .subjects
            .iter()
            .any(|subject| subject.trim().is_empty())
    {
        return Err("subject names must be non-empty and unique".into());
    }
    let teacher_ids: std::collections::HashSet<&str> = snapshot
        .teachers
        .iter()
        .map(|teacher| teacher.id.as_str())
        .collect();
    let room_ids: std::collections::HashSet<&str> =
        snapshot.rooms.iter().map(|room| room.id.as_str()).collect();
    if teacher_ids.len() != snapshot.teachers.len()
        || snapshot.teachers.iter().any(|teacher| {
            teacher.id.trim().is_empty()
                || teacher.name.trim().is_empty()
                || teacher
                    .areas
                    .iter()
                    .any(|subject| !subject_names.contains(&normalize_subject(subject)))
        })
    {
        return Err("teacher IDs, names, and subject assignments must be valid and unique".into());
    }
    if room_ids.len() != snapshot.rooms.len()
        || snapshot
            .rooms
            .iter()
            .any(|room| {
                room.id.trim().is_empty()
                    || room.name.trim().is_empty()
                    || room.parent_room_id.as_deref().is_some_and(|parent_id| {
                        parent_id == room.id || !room_ids.contains(parent_id)
                    })
            })
    {
        return Err("room IDs, names, and parent references must be valid and unique".into());
    }
    for room in &snapshot.rooms {
        let mut ancestor_ids = std::collections::HashSet::from([room.id.as_str()]);
        let mut parent_id = room.parent_room_id.as_deref();
        while let Some(id) = parent_id {
            if !ancestor_ids.insert(id) {
                return Err(format!("room '{}' has a cyclic parent relationship", room.name));
            }
            parent_id = snapshot
                .rooms
                .iter()
                .find(|candidate| candidate.id == id)
                .and_then(|parent| parent.parent_room_id.as_deref());
        }
    }
    let mut event_ids = std::collections::HashSet::new();
    for event in &snapshot.events {
        let start = to_minutes(&event.start);
        let end = to_minutes(&event.end);
        if event.id.trim().is_empty()
            || !event_ids.insert(event.id.as_str())
            || event.day_index >= 7
            || !matches!((start, end), (Some(start), Some(end)) if start < end)
        {
            return Err(format!(
                "lesson '{}' has an invalid ID, day, or time range",
                event.title
            ));
        }
        if event
            .room_id
            .as_deref()
            .is_some_and(|room_id| !room_ids.contains(room_id))
            || event_teacher_ids(event)
                .iter()
                .any(|teacher_id| !teacher_ids.contains(teacher_id.as_str()))
        {
            return Err(format!(
                "lesson '{}' references a missing room or teacher",
                event.title
            ));
        }
        if event_subject_names(event)
            .iter()
            .any(|subject| !subject_names.contains(&normalize_subject(subject)))
        {
            return Err(format!(
                "lesson '{}' references an unknown subject",
                event.title
            ));
        }
    }
    let mut break_ids = std::collections::HashSet::new();
    for day_break in &snapshot.breaks {
        if day_break.id.trim().is_empty()
            || !break_ids.insert(day_break.id.as_str())
            || day_break.day_index >= 7
            || !matches!((to_minutes(&day_break.start), to_minutes(&day_break.end)), (Some(start), Some(end)) if start < end)
        {
            return Err(format!(
                "break '{}' has an invalid ID, day, or time range",
                day_break.label
            ));
        }
    }
    if snapshot.constraints.iter().any(|limit| {
        !room_ids.contains(limit.room_id.as_str())
            || !subject_names.contains(&normalize_subject(&limit.area))
    }) || snapshot.teacher_constraints.iter().any(|limit| {
        !teacher_ids.contains(limit.teacher_id.as_str())
            || !subject_names.contains(&normalize_subject(&limit.area))
    }) || snapshot
        .teacher_unavailability
        .iter()
        .any(|rule| !teacher_ids.contains(rule.teacher_id.as_str()))
    {
        return Err("a scheduling rule references a missing room or teacher".into());
    }
    let mut unavailability_ids = std::collections::HashSet::new();
    if snapshot.teacher_unavailability.iter().any(|rule| {
        rule.id.trim().is_empty()
            || !unavailability_ids.insert(rule.id.as_str())
            || rule.day_index >= 7
            || !matches!((to_minutes(&rule.start), to_minutes(&rule.end)), (Some(start), Some(end)) if start < end)
    }) {
        return Err("teacher availability has an invalid ID, day, or time range".into());
    }
    let mut subject_window_ids = std::collections::HashSet::new();
    if snapshot.subject_windows.iter().any(|window| {
        window.id.trim().is_empty()
            || !subject_window_ids.insert(window.id.as_str())
            || window.day_index >= 7
            || !matches!((to_minutes(&window.start), to_minutes(&window.end)), (Some(start), Some(end)) if start < end)
            || !subject_names.contains(&normalize_subject(&window.area))
    }) {
        return Err("a subject time window has an invalid ID, subject, day, or time range".into());
    }
    Ok(())
}

fn apply_model_snapshot_to_signals(snapshot: AppSnapshot, mut state: AppSignals) {
    state.parked_event_ids.set(Vec::new());
    state.subjects.set(snapshot.subjects);
    state.teachers.set(snapshot.teachers);
    state.rooms.set(snapshot.rooms);
    state.events.set(snapshot.events);
    state.breaks.set(snapshot.breaks);
    state.room_limits.set(snapshot.constraints);
    state.teacher_limits.set(snapshot.teacher_constraints);
    state.teacher_rules.set(snapshot.teacher_unavailability);
    state.subject_windows.set(snapshot.subject_windows);
    if let Some(value) = snapshot.timetable_config {
        state.config.set(value);
    }
    if let Some(value) = snapshot.theme_options {
        state.theme.set(value);
    }
    if let Some(value) = snapshot.limits_enabled {
        state.limits.set(value);
    }
    if let Some(value) = snapshot.free_slots_enabled {
        state.free_slots.set(value);
    }
    if let Some(filters) = snapshot.filters {
        state.teacher_filter.set(filters.teacher_filter);
        state.room_filter.set(filters.rooms_filter);
        state.subject_filter.set(filters.subject_filter);
    }
}

fn timetable_time_slots(config: &TimetableConfig, events: &[TimetableEvent]) -> Vec<String> {
    let start = config.start_hour.min(24) * 60;
    let end = config.end_hour.min(24) * 60;
    let step = (60 / config.slots_per_hour.max(1)).max(1) as usize;
    let mut time_slots: Vec<String> = (start..end).step_by(step).map(format_minutes).collect();
    time_slots.extend(events.iter().map(|event| event.start.clone()));
    time_slots.sort_by_key(|time| to_minutes(time).unwrap_or(u32::MAX));
    time_slots.dedup();
    time_slots
}

fn event_matches_filters(
    event: &TimetableEvent,
    room_filter: &[String],
    rooms: &[Room],
    teacher_filter: Option<&str>,
    subject_filter: &[String],
    search: &str,
) -> bool {
    (room_filter.is_empty()
        || event
            .room_id
            .as_ref()
            .is_some_and(|room_id| room_in_selected_family(room_id, room_filter, rooms)))
        && teacher_filter.is_none_or(|teacher_id| {
            event.teacher_id.as_deref() == Some(teacher_id)
                || event.teacher_ids.iter().any(|id| id == teacher_id)
        })
        && (subject_filter.is_empty()
            || subject_filter.iter().any(|subject| {
                event_subject_names(event).iter().any(|event_subject| {
                    normalize_subject(subject) == normalize_subject(event_subject)
                })
            }))
        && (search.is_empty()
            || event.title.to_lowercase().contains(search)
            || event.area.to_lowercase().contains(search)
            || event_subject_names(event)
                .iter()
                .any(|subject| subject.to_lowercase().contains(search)))
}

fn room_in_selected_family(room_id: &str, room_filter: &[String], rooms: &[Room]) -> bool {
    if room_filter.is_empty() {
        return true;
    }

    let mut current_id = Some(room_id);
    for _ in 0..=rooms.len() {
        let Some(id) = current_id else {
            break;
        };
        if room_filter.iter().any(|selected_id| selected_id == id) {
            return true;
        }
        current_id = rooms
            .iter()
            .find(|room| room.id == id)
            .and_then(|room| room.parent_room_id.as_deref());
    }
    false
}

fn room_display_name(room: &Room, rooms: &[Room]) -> String {
    let mut names = vec![room.name.as_str()];
    let mut parent_id = room.parent_room_id.as_deref();
    for _ in 0..rooms.len() {
        let Some(parent) = parent_id.and_then(|id| rooms.iter().find(|room| room.id == id)) else {
            break;
        };
        names.push(&parent.name);
        parent_id = parent.parent_room_id.as_deref();
    }
    names.reverse();
    names.join(" / ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timetable_filters_match_room_teacher_and_subject_together() {
        let event = TimetableEvent {
            id: "lesson-1".into(),
            title: "Science".into(),
            room_id: Some("stream-a".into()),
            teacher_id: None,
            teacher_ids: vec!["teacher-1".into(), "teacher-2".into()],
            subjects: vec!["Biology".into()],
            ..TimetableEvent::default()
        };
        let rooms = vec![
            Room {
                id: "grade-10".into(),
                name: "Grade 10".into(),
                capacity: None,
                parent_room_id: None,
            },
            Room {
                id: "stream-a".into(),
                name: "Stream A".into(),
                capacity: None,
                parent_room_id: Some("grade-10".into()),
            },
            Room {
                id: "grade-11".into(),
                name: "Grade 11".into(),
                capacity: None,
                parent_room_id: None,
            },
        ];

        assert!(event_matches_filters(
            &event,
            &["grade-10".into()],
            &rooms,
            Some("teacher-2"),
            &["biology".into()],
            "sci",
        ));
        assert!(!event_matches_filters(
            &event,
            &["grade-11".into()],
            &rooms,
            Some("teacher-2"),
            &["biology".into()],
            "sci",
        ));
        assert!(!event_matches_filters(
            &event,
            &["grade-10".into()],
            &rooms,
            Some("teacher-3"),
            &["biology".into()],
            "sci",
        ));
    }

    #[test]
    fn teacher_filter_includes_legacy_single_teacher_assignment() {
        let event = TimetableEvent {
            teacher_id: Some("teacher-1".into()),
            ..TimetableEvent::default()
        };

        assert!(event_matches_filters(
            &event,
            &[],
            &[],
            Some("teacher-1"),
            &[],
            ""
        ));
        assert!(!event_matches_filters(
            &event,
            &[],
            &[],
            Some("teacher-2"),
            &[],
            ""
        ));
    }
}

#[cfg(target_arch = "wasm32")]
fn set_drag_event_id(
    event: &DragEvent,
    event_id: &str,
) -> std::result::Result<(), String> {
    let Some(transfer) = event
        .data
        .downcast::<web_sys::DragEvent>()
        .and_then(web_sys::DragEvent::data_transfer)
    else {
        return Ok(());
    };
    transfer
        .set_data("text/plain", event_id)
        .map_err(|error| format!("{error:?}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn set_drag_event_id(_: &DragEvent, _: &str) -> std::result::Result<(), String> {
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn drag_event_id(event: &DragEvent) -> Option<String> {
    event
        .data
        .downcast::<web_sys::DragEvent>()?
        .data_transfer()?
        .get_data("text/plain")
        .ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn drag_event_id(_: &DragEvent) -> Option<String> {
    None
}

fn move_event_to_grid(
    event_id: &str,
    day_index: u32,
    room_id: String,
    start: String,
    mut state: EventMoveSignals,
    mut message: Signal<String>,
) -> bool {
    let Some(mut candidate) = state
        .events
        .read()
        .iter()
        .find(|event| event.id == event_id)
        .cloned()
    else {
        message.set("Could not move lesson: it no longer exists".into());
        return false;
    };
    let Some(old_start) = to_minutes(&candidate.start) else {
        message.set("Could not move lesson: its saved start time is invalid".into());
        return false;
    };
    let Some(old_end) = to_minutes(&candidate.end) else {
        message.set("Could not move lesson: its saved end time is invalid".into());
        return false;
    };
    if old_end <= old_start {
        message.set("Could not move lesson: its saved time range is invalid".into());
        return false;
    }
    let Some(new_start) = to_minutes(&start) else {
        message.set("Could not move lesson: target time is invalid".into());
        return false;
    };
    let Some(new_end) = new_start
        .checked_add(old_end.saturating_sub(old_start))
        .filter(|end| *end <= 24 * 60)
    else {
        message.set("Could not move lesson past midnight".into());
        return false;
    };
    candidate.day_index = day_index;
    candidate.room_id = Some(room_id);
    candidate.start = start;
    candidate.end = format_minutes(new_end);

    let issues = {
        let event_list = state.events.read();
        let teacher_list = state.teachers.read();
        let room_list = state.rooms.read();
        let teacher_rule_list = state.teacher_rules.read();
        let subject_window_list = state.subject_windows.read();
        let room_limit_list = state.room_limits.read();
        let teacher_limit_list = state.teacher_limits.read();
        let limit_switches = state.limits.read();
        validate_event(
            &candidate,
            &event_list,
            &teacher_list,
            &room_list,
            &EventValidationRules::new(
                &teacher_rule_list,
                &subject_window_list,
                &room_limit_list,
                &teacher_limit_list,
                &limit_switches,
            ),
        )
    };
    if let Some(issue) = issues.iter().find(|issue| {
        matches!(
            issue.code,
            "teacher-conflict" | "room-conflict" | "unavailable" | "subject-window"
        )
    }) {
        message.set(format!("Lesson was not moved: {}", issue.message));
        return false;
    }

    let Some(index) = state
        .events
        .read()
        .iter()
        .position(|event| event.id == candidate.id)
    else {
        message.set("Could not move lesson: it no longer exists".into());
        return false;
    };
    state.events.write()[index] = candidate.clone();
    #[cfg(not(target_arch = "wasm32"))]
    save_event(&candidate);
    message.set("Lesson moved".into());
    true
}

fn validate_event_for_ui(
    event: &TimetableEvent,
    events: &[TimetableEvent],
    teachers: &[Teacher],
    rooms: &[Room],
    rules: &EventValidationRules<'_>,
) -> Vec<ValidationIssue> {
    validate_event(event, events, teachers, rooms, rules)
}

#[cfg(not(target_arch = "wasm32"))]
fn save_event(value: &TimetableEvent) {
    let value = value.clone();
    spawn(async move {
        if let Ok(repo) = timetable_storage::SqliteRepository::open().await {
            let _ = repo.save_event(&value).await;
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn save_event_delete(id: &str) {
    let id = id.to_string();
    spawn(async move {
        if let Ok(repo) = timetable_storage::SqliteRepository::open().await {
            let _ = repo.delete_event(&id).await;
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn save_teacher(value: &Teacher) {
    let value = value.clone();
    spawn(async move {
        if let Ok(repo) = timetable_storage::SqliteRepository::open().await {
            let _ = repo.save_teacher(&value).await;
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn delete_teacher(id: &str) {
    let id = id.to_string();
    spawn(async move {
        if let Ok(repo) = timetable_storage::SqliteRepository::open().await {
            let _ = repo.delete_teacher(&id).await;
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn save_room(value: &Room) {
    let value = value.clone();
    spawn(async move {
        if let Ok(repo) = timetable_storage::SqliteRepository::open().await {
            let _ = repo.save_room(&value).await;
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn delete_room(id: &str) {
    let id = id.to_string();
    spawn(async move {
        if let Ok(repo) = timetable_storage::SqliteRepository::open().await {
            let _ = repo.delete_room(&id).await;
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn save_subject(name: &str, mut message: Signal<String>) {
    let name = name.to_string();
    spawn(async move {
        match timetable_storage::SqliteRepository::open().await {
            Ok(repo) => match repo.save_subject(&name).await {
                Ok(()) => message.set("Subject saved to the local database".into()),
                Err(error) => message.set(format!("Could not save subject: {error}")),
            },
            Err(error) => message.set(format!("Could not open database: {error}")),
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn rename_subject_storage(old_name: &str, new_name: &str, mut message: Signal<String>) {
    let old_name = old_name.to_string();
    let new_name = new_name.to_string();
    spawn(async move {
        match timetable_storage::SqliteRepository::open().await {
            Ok(repo) => match repo.rename_subject(&old_name, &new_name).await {
                Ok(()) => message.set("Subject changes saved to the local database".into()),
                Err(error) => message.set(format!("Could not rename subject: {error}")),
            },
            Err(error) => message.set(format!("Could not open database: {error}")),
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn delete_subject(name: &str, mut message: Signal<String>) {
    let name = name.to_string();
    spawn(async move {
        match timetable_storage::SqliteRepository::open().await {
            Ok(repo) => match repo.delete_subject(&name).await {
                Ok(()) => message.set("Subject deleted from the local database".into()),
                Err(error) => message.set(format!("Could not delete subject: {error}")),
            },
            Err(error) => message.set(format!("Could not open database: {error}")),
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn save_setting<T: serde::Serialize>(key: &str, value: &T) {
    let key = key.to_string();
    let value = serde_json::to_string(value).unwrap_or_default();
    spawn(async move {
        if let Ok(repo) = timetable_storage::SqliteRepository::open().await {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&value) {
                let _ = repo.set_setting(&key, &value).await;
            }
        }
    });
}

#[cfg(target_arch = "wasm32")]
fn save_setting<T: serde::Serialize>(_key: &str, _value: &T) {}

fn export_report(
    events: Vec<TimetableEvent>,
    teachers: Vec<Teacher>,
    rooms: Vec<Room>,
    breaks: Vec<Break>,
    mut message: Signal<String>,
) {
    #[cfg(feature = "exports")]
    spawn(async move {
        if let Some(handle) = AsyncFileDialog::new()
            .set_file_name("timetable.pdf")
            .save_file()
            .await
        {
            match export::write_pdf(handle.path(), &events, &teachers, &rooms, &breaks) {
                Ok(_) => message.set("PDF exported".into()),
                Err(error) => message.set(format!("PDF export failed: {error}")),
            }
        }
    });
    #[cfg(not(feature = "exports"))]
    message.set("PDF export is unavailable in this build".into());
}

fn export_docx_report(
    events: Vec<TimetableEvent>,
    teachers: Vec<Teacher>,
    rooms: Vec<Room>,
    mut message: Signal<String>,
) {
    #[cfg(feature = "exports")]
    spawn(async move {
        if let Some(handle) = AsyncFileDialog::new()
            .set_file_name("timetable.docx")
            .save_file()
            .await
        {
            match export::write_docx(handle.path(), &events, &teachers, &rooms) {
                Ok(_) => message.set("DOCX exported".into()),
                Err(error) => message.set(format!("DOCX export failed: {error}")),
            }
        }
    });
    #[cfg(not(feature = "exports"))]
    message.set("DOCX export is unavailable in this build".into());
}

const APP_CSS: &str = r#"
:root{color-scheme:dark;font-family:Inter,Segoe UI,sans-serif}*{box-sizing:border-box}body{margin:0;background:#0f172a;color:#e5e7eb}.app-shell{min-height:100vh;display:grid;grid-template-columns:240px 1fr}.sidebar{background:#0b1220;border-right:1px solid #26324a;padding:20px 12px}.brand{display:flex;align-items:center;gap:10px;margin:0 8px 24px}.brand-mark{width:38px;height:38px;border-radius:12px;background:#2d8cff;display:grid;place-items:center;font-weight:800}.brand small{display:block;color:#94a3b8;margin-top:2px}.sidebar nav{display:flex;flex-direction:column;gap:6px}.nav-item{border:0;background:transparent;color:#94a3b8;text-align:left;padding:12px 14px;border-radius:10px;cursor:pointer}.nav-item:hover,.nav-item:focus-visible{background:#172033;color:#fff}.nav-item.active{background:#18375f;color:#fff}.main{min-width:0}.topbar{height:72px;border-bottom:1px solid #26324a;display:flex;align-items:center;justify-content:space-between;padding:0 24px}.topbar h1{font-size:22px;margin:0}.status{font-size:12px;color:#94a3b8;max-width:46vw;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.content{padding:20px}.toolbar,.button-row{display:flex;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:16px}.field{height:40px;border:1px solid #344159;border-radius:8px;background:#111c31;color:#e5e7eb;padding:8px 10px}.field.compact{min-width:150px}.field:focus{outline:2px solid #2d8cff;border-color:transparent}.button{min-height:38px;border:1px solid #344159;border-radius:9px;background:#172033;color:#e5e7eb;padding:8px 12px;cursor:pointer}.button:hover,.button:focus-visible{border-color:#2d8cff}.button.primary{background:#2d8cff;border-color:#2d8cff;color:#fff}.button.danger{color:#ffb4ab}.grid-card{overflow:auto;border:1px solid #26324a;border-radius:12px;background:#111b2d}.timetable-grid{display:grid;grid-template-columns:120px repeat(5,minmax(150px,1fr));min-width:870px}.corner,.day-head,.room-label,.slot{border-right:1px solid #26324a;border-bottom:1px solid #26324a}.corner,.day-head{height:48px}.day-head{display:grid;place-items:center;font-weight:700}.room-label{min-height:96px;padding:10px}.room-label small{display:block;color:#94a3b8;margin-top:4px}.slot{min-height:96px;padding:6px}.slot:hover{background:#172033}.event-card{width:100%;border:1px solid #3d78b7;border-radius:8px;background:#1b3658;color:#fff;text-align:left;padding:8px;margin-bottom:4px;cursor:pointer}.event-card small{display:block;color:#bdd7f4;margin-top:3px}.dialog-backdrop{position:fixed;inset:0;background:rgba(2,6,23,.72);display:grid;place-items:center;padding:20px;z-index:20}.dialog{width:min(680px,100%);max-height:90vh;overflow:auto;background:#111b2d;border:1px solid #344159;border-radius:16px;padding:20px;box-shadow:0 24px 64px rgba(0,0,0,.45)}.dialog h2{margin-top:0}.form-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}.form-grid label{display:flex;flex-direction:column;gap:6px;font-size:13px;color:#94a3b8}.suggestions{display:flex;flex-wrap:wrap;gap:6px;margin:12px 0}.validation{border:1px solid #7a3d36;background:#351d20;color:#ffb4ab;border-radius:8px;padding:8px;margin-top:12px}.dialog-actions{display:flex;justify-content:flex-end;gap:8px;margin-top:18px}.card-list{display:grid;gap:8px}.resource-card{display:grid;grid-template-columns:42px 1fr auto;align-items:center;gap:12px;background:#111b2d;border:1px solid #26324a;border-radius:12px;padding:10px}.avatar,.room-icon{width:40px;height:40px;border-radius:12px;display:grid;place-items:center;font-weight:800}.avatar{background:#2d8cff}.room-icon{background:#26324a}.resource-main small{display:block;color:#94a3b8;margin-top:3px}.empty-state{border:1px dashed #344159;border-radius:12px;padding:40px;text-align:center;color:#94a3b8}.settings-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:12px}.settings-card{background:#111b2d;border:1px solid #26324a;border-radius:12px;padding:16px}.settings-card label:not(.switch-row){display:flex;flex-direction:column;gap:6px;margin-bottom:10px;color:#94a3b8}.switch-row{display:flex;align-items:center;gap:8px;margin:10px 0}.database-note{color:#94a3b8;font-size:12px}.subject-options{display:flex;flex-wrap:wrap;gap:6px;max-width:100%}.subject-options .switch-row{background:#172033;border:1px solid #344159;border-radius:8px;padding:4px 8px;margin:0}.day-track{min-width:0}.time-slot{min-height:64px;padding:4px;border-bottom:1px solid #26324a;border-right:1px solid #26324a}.time-slot:hover,.time-slot:focus-within{background:#172033}.time-label{display:block;color:#64748b;font-size:10px;margin-bottom:3px}.parking-tray{margin-top:16px;background:#111b2d;border:1px solid #26324a;border-radius:12px;padding:14px}.tray-heading h2{margin:0 0 4px;font-size:17px}.tray-heading small{display:block;color:#94a3b8;margin-bottom:12px}.tray-drop-zone{min-height:80px;border:1px dashed #475569;border-radius:10px;padding:8px;display:flex;flex-wrap:wrap;gap:8px}.tray-drop-zone .empty-state{flex:1;padding:20px}.json-editor{width:100%;min-height:55vh;font-family:Consolas,monospace;font-size:12px;line-height:1.45;resize:vertical;white-space:pre}
@media(max-width:800px){.app-shell{grid-template-columns:1fr}.sidebar{position:sticky;top:0;z-index:10;padding:8px}.brand{display:none}.sidebar nav{flex-direction:row;overflow:auto}.nav-item{white-space:nowrap}.topbar{height:auto;min-height:64px;padding:12px 16px}.status{display:none}.content{padding:12px}.form-grid{grid-template-columns:1fr}}
"#;
