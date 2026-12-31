#![allow(non_snake_case)]

use dioxus::prelude::*;
use rfd::AsyncFileDialog;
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
    Settings,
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
    let mut events = use_signal(Vec::<Event>::new);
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
    let mut subject_filter = use_signal(Vec::<String>::new);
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
                    if let Ok(Some(value)) = repo.get_setting::<Vec<String>>("subjectFilter").await
                    {
                        subject_filter.set(value);
                    }
                    if let Ok(Some(value)) = repo.get_setting::<bool>("freeSlotsEnabled").await {
                        free_slots.set(value);
                    }
                    message.set(format!(
                        "Loaded local database: {}",
                        repo.database_path()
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
                    button { class: if *view.read() == View::Settings { "nav-item active" } else { "nav-item" }, onclick: move |_| view.set(View::Settings), "Settings" }
                }
            }
            main { class: "main",
                header { class: "topbar",
                    h1 { match *view.read() {
                        View::Timetable => "Weekly timetable",
                        View::Teachers => "Teachers",
                        View::Rooms => "Rooms",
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
                            events: events,
                            breaks: breaks,
                            room_limits: room_limits,
                            teacher_limits: teacher_limits,
                            teacher_rules: teacher_rules,
                            subject_windows: subject_windows,
                            config: config,
                            limits: limits,
                            room_filter: room_filter,
                            subject_filter: subject_filter,
                            message: message,
                            free_slots: free_slots,
                        }),
                        View::Teachers => rsx!(TeachersView { teachers: teachers, events: events, message: message }),
                        View::Rooms => rsx!(RoomsView { rooms: rooms, events: events, message: message }),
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
    mut events: Signal<Vec<Event>>,
    mut breaks: Signal<Vec<Break>>,
    room_limits: Signal<Vec<RoomSubjectLimit>>,
    teacher_limits: Signal<Vec<TeacherSubjectLimit>>,
    teacher_rules: Signal<Vec<TeacherUnavailability>>,
    subject_windows: Signal<Vec<SubjectWindow>>,
    config: Signal<TimetableConfig>,
    limits: Signal<LimitSwitches>,
    mut room_filter: Signal<Vec<String>>,
    mut subject_filter: Signal<Vec<String>>,
    mut message: Signal<String>,
    free_slots: Signal<bool>,
) -> Element {
    let mut selected_event = use_signal(|| Option::<Event>::None);
    let mut editor_open = use_signal(|| false);
    let mut draft = use_signal(|| Event {
        id: new_id(),
        title: String::new(),
        day_index: 0,
        start: "08:00".into(),
        end: "08:30".into(),
        teacher_id: None,
        teacher_ids: Vec::new(),
        area: String::new(),
        room_id: None,
        color: "#2D8CFF".into(),
        class_size: None,
    });
    let mut search = use_signal(String::new);
    let mut suggestions = use_signal(Vec::<FreeSlot>::new);

    let visible_events = events
        .read()
        .iter()
        .filter(|event| {
            (room_filter.read().is_empty()
                || event
                    .room_id
                    .as_ref()
                    .is_some_and(|id| room_filter.read().contains(id)))
                && (subject_filter.read().is_empty()
                    || subject_filter.read().iter().any(|subject| {
                        normalize_subject(subject) == normalize_subject(&event.area)
                    }))
                && search.read().is_empty()
                || event
                    .title
                    .to_lowercase()
                    .contains(&search.read().to_lowercase())
                || event
                    .area
                    .to_lowercase()
                    .contains(&search.read().to_lowercase())
        })
        .cloned()
        .collect::<Vec<_>>();

    rsx! {
        div { class: "toolbar",
            input { class: "field compact", r#type: "search", aria_label: "Search timetable",
                placeholder: "Search lessons", value: "{search}", oninput: move |e| search.set(e.value()) }
            select { class: "field compact", aria_label: "Room filter",
                onchange: move |e| {
                    let value = e.value();
                    room_filter.set(if value.is_empty() { Vec::new() } else { vec![value] });
                }
                option { value: "", "All rooms" }
                for room in rooms.read().iter() { option { value: "{room.id}", "{room.name}" } }
            }
            select { class: "field compact", aria_label: "Subject filter",
                onchange: move |e| {
                    let value = e.value();
                    subject_filter.set(if value.is_empty() { Vec::new() } else { vec![value] });
                }
                option { value: "", "All subjects" }
                for subject in subjects_from(events.read().as_slice(), teachers.read().as_slice()) { option { value: "{subject}", "{subject}" } }
            }
            button { class: "button primary", onclick: move |_| {
                draft.set(Event { id:new_id(), title:String::new(), day_index:0, start:"08:00".into(), end:"08:30".into(),
                    teacher_id: None, teacher_ids:Vec::new(), area:String::new(), room_id:None, color:"#2D8CFF".into(), class_size:None });
                selected_event.set(None);
                suggestions.set(Vec::new());
                editor_open.set(true);
            }, "+ Add lesson" }
        }
        div { class: "grid-card",
            div { class: "timetable-grid",
                div { class: "corner" }
                for day in config.read().days.iter() { div { class: "day-head", "{day}" } }
                for room in rooms.read().iter() {
                    div { class: "room-label", strong { "{room.name}" } if let Some(capacity) = room.capacity { small { "{capacity} seats" } } }
                    for day_index in 0..config.read().days.len() {
                        div { class: "slot", onclick: move |_| {
                            draft.set(Event { id:new_id(), title:String::new(), day_index:day_index as u32, start:"08:00".into(), end:"08:30".into(),
                                teacher_id:None, teacher_ids:Vec::new(), area:String::new(), room_id:Some(room.id.clone()), color:"#2D8CFF".into(), class_size:None });
                            selected_event.set(None);
                            editor_open.set(true);
                        },
                            for event in visible_events.iter().filter(|e| e.day_index as usize == day_index && e.room_id.as_deref()==Some(room.id.as_str())) {
                                button { class: "event-card", onclick: move |_| {
                                    selected_event.set(Some(event.clone()));
                                    draft.set(event.clone());
                                    editor_open.set(true);
                                }, strong { "{event.title}" } small { "{event.start}–{event.end}" } }
                            }
                        }

                        #[component]
                        fn TeachersView(mut teachers: Signal<Vec<Teacher>>, _events: Signal<Vec<Event>>, mut message: Signal<String>) -> Element {
                            let mut name = use_signal(String::new);
                            let mut areas = use_signal(String::new);
                            rsx! {
                                div { class:"toolbar",
                                    input { class:"field", placeholder:"Teacher name", value:"{name}", oninput: move |e| name.set(e.value()) }
                                    input { class:"field", placeholder:"Subjects (comma separated)", value:"{areas}", oninput: move |e| areas.set(e.value()) }
                                    button { class:"button primary", onclick: move |_| {
                                        let value=name.read().trim().to_string();
                                        if value.is_empty(){ message.set("Teacher name is required".into()); return; }
                                        let teacher=Teacher{id:new_id(),name:value,areas:areas.read().split(',').map(|s|s.trim()).filter(|s|!s.is_empty()).map(str::to_string).collect(),color:"#2D8CFF".into()};
                                        teachers.write().push(teacher.clone());
                                        #[cfg(not(target_arch="wasm32"))] save_teacher(&teacher);
                                        name.set(String::new()); areas.set(String::new());
                                        message.set("Teacher added".into());
                                    }, "Add teacher" }
                                }
                                div { class:"card-list",
                                    for teacher in teachers.read().iter() {
                                        div { class:"resource-card",
                                            div { class:"avatar", style:"background:{teacher.color}", "{teacher.name.chars().next().unwrap_or('?')}" }
                                            div { class:"resource-main", strong { "{teacher.name}" } small { "{teacher.areas.join(\", \")}" } }
                                            button { class:"button danger", onclick: move |_| {
                                                let id=teacher.id.clone();
                                                teachers.write().retain(|item|item.id!=id);
                                                #[cfg(not(target_arch="wasm32"))] delete_teacher(&id);
                                                message.set("Teacher deleted; lesson assignments were cleared".into());
                                            }, "Delete" }
                                        }
                                    }
                                }
                                if teachers.read().is_empty() { div { class:"empty-state", "No teachers yet." } }
                            }
                        }

                        #[component]
                        fn RoomsView(mut rooms: Signal<Vec<Room>>, mut events: Signal<Vec<Event>>, mut message: Signal<String>) -> Element {
                            let mut name = use_signal(String::new);
                            let mut capacity = use_signal(String::new);
                            rsx! {
                                div { class:"toolbar",
                                    input { class:"field", placeholder:"Room name", value:"{name}", oninput: move |e| name.set(e.value()) }
                                    input { class:"field", r#type:"number", min:"0", placeholder:"Capacity", value:"{capacity}", oninput: move |e| capacity.set(e.value()) }
                                    button { class:"button primary", onclick: move |_| {
                                        let value=name.read().trim().to_string();
                                        if value.is_empty(){ message.set("Room name is required".into()); return; }
                                        let room=Room{id:new_id(),name:value,capacity:capacity.read().parse().ok()};
                                        rooms.write().push(room.clone());
                                        for event in events.write().iter_mut() {
                                            if event.room_id.as_deref()==Some(room.id.as_str()) { /* preserve */ }
                                        }
                                        #[cfg(not(target_arch="wasm32"))] save_room(&room);
                                        name.set(String::new()); capacity.set(String::new());
                                        message.set("Room added".into());
                                    }, "Add room" }
                                }
                                div { class:"card-list",
                                    for room in rooms.read().iter() {
                                        div { class:"resource-card",
                                            div { class:"room-icon", "R" }
                                            div { class:"resource-main", strong { "{room.name}" } small { if let Some(capacity)=room.capacity { "{capacity} seats" } else { "Capacity optional" } } }
                                            button { class:"button danger", onclick: move |_| {
                                                let id=room.id.clone();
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
                            events: Signal<Vec<Event>>,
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
                                        label { "Start hour"; input { class:"field", r#type:"number", min:"0", max:"23", value:"{config.read().start_hour}", oninput: move |e| if let Ok(v)=e.value().parse(){ config.write().start_hour=v; save_setting("tt_config_v2",&config.read().clone()); } } }
                                        label { "End hour"; input { class:"field", r#type:"number", min:"1", max:"24", value:"{config.read().end_hour}", oninput: move |e| if let Ok(v)=e.value().parse(){ config.write().end_hour=v; save_setting("tt_config_v2",&config.read().clone()); } } }
                                        label { "Slots per hour"; input { class:"field", r#type:"number", min:"1", value:"{config.read().slots_per_hour}", oninput: move |e| if let Ok(v)=e.value().parse(){ config.write().slots_per_hour=v; save_setting("tt_config_v2",&config.read().clone()); } } }
                                        label { "School name"; input { class:"field", value:"{school_name}", oninput: move |e| school_name.set(e.value()) } }
                                    }
                                    section { class:"settings-card",
                                        h2 { "Theme and behavior" }
                                        label { class:"switch-row", input { r#type:"checkbox", checked:"{theme.read().mode=='dark'}", onchange: move |e| {
                                            theme.write().mode=if e.checked(){"dark"}else{"light"}.to_string();
                                            save_setting("themeOptions",&theme.read().clone());
                                        } } "Dark mode" }
                                        label { class:"switch-row", input { r#type:"checkbox", checked:"{free_slots.read().clone()}", onchange: move |e| {
                                            free_slots.set(e.checked()); save_setting("freeSlotsEnabled",&free_slots.read().clone());
                                        } } "Free-slot suggestions" }
                                        label { class:"switch-row", input { r#type:"checkbox", checked:"{limits.read().room_limits}", onchange: move |e| {
                                            limits.write().room_limits=e.checked(); save_setting("limitsEnabled",&limits.read().clone());
                                        } } "Room weekly limits" }
                                        label { class:"switch-row", input { r#type:"checkbox", checked:"{limits.read().teacher_limits}", onchange: move |e| {
                                            limits.write().teacher_limits=e.checked(); save_setting("limitsEnabled",&limits.read().clone());
                                        } } "Teacher weekly limits" }
                                    }
                                    section { class:"settings-card",
                                        h2 { "Local profile" }
                                        p { "A local profile only. It does not sign in or synchronize." }
                                        label { "Name"; input { class:"field", value:"{profile_name}", oninput: move |e| profile_name.set(e.value()) } }
                                        label { "Email"; input { class:"field", r#type:"email", value:"{profile_email}", oninput: move |e| profile_email.set(e.value()) } }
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
                                                    if let Some(handle)=AsyncFileDialog::new().add_filter("JSON","json").pick_file().await {
                                                        match handle.read().await {
                                                            Ok(bytes) => match serde_json::from_slice::<AppSnapshot>(&bytes) {
                                                                Ok(snapshot) => match timetable_storage::SqliteRepository::open().await {
                                                                    Ok(repo) => match repo.import_backup(&snapshot).await {
                                                                        Ok(warnings) => if warnings.is_empty(){ message.set("Backup restored".into()) } else { message.set(format!("Backup restored with warnings: {}", warnings.join("; "))) },
                                                                        Err(error) => message.set(format!("Restore failed: {error}")),
                                                                    },
                                                                    Err(error) => message.set(format!("Could not open database: {error}")),
                                                                },
                                                                Err(error) => message.set(format!("Invalid backup: {error}")),
                                                            },
                                                            Err(error) => message.set(format!("Could not read backup: {error}")),
                                                        }
                                                    }
                                                });
                                            }, "Restore backup" }
                                            button { class:"button", onclick: move |_| export_report(events.read().clone(), teachers.read().clone(), rooms.read().clone(), breaks.read().clone(), &mut message), "Export PDF" }
                                            button { class:"button", onclick: move |_| export_docx_report(events.read().clone(), teachers.read().clone(), rooms.read().clone(), &mut message), "Export DOCX" }
                                        }
                                        p { class:"database-note", "Desktop database: Windows application data folder / Timetable / timetable.db" }
                                    }
                                }
                            }
                        }

                        fn validate_event_for_ui(
                            event: &Event, events: &[Event], teachers: &[Teacher], rooms: &[Room],
                            rules: &EventValidationRules<'_>,
                        ) -> Vec<ValidationIssue> {
                            validate_event(event, events, teachers, rooms, rules)
                        }

                        fn subjects_from(events: &[Event], teachers: &[Teacher]) -> Vec<String> {
                            let mut values=std::collections::BTreeSet::new();
                            for teacher in teachers { for area in &teacher.areas { let value=area.trim(); if !value.is_empty(){values.insert(value.to_string());} } }
                            for event in events { let value=event.area.trim(); if !value.is_empty(){values.insert(value.to_string());} }
                            values.into_iter().collect()
                        }

                        #[cfg(not(target_arch = "wasm32"))]
                        fn save_event(value: &Event) {
                            let value=value.clone();
                            spawn(async move {
                                if let Ok(repo)=timetable_storage::SqliteRepository::open().await {
                                    let _=repo.save_event(&value).await;
                                }
                            });
                        }

                        #[cfg(not(target_arch = "wasm32"))]
                        fn save_event_delete(id: &str) {
                            let id=id.to_string();
                            spawn(async move {
                                if let Ok(repo)=timetable_storage::SqliteRepository::open().await {
                                    let _=repo.delete_event(&id).await;
                                }
                            });
                        }

                        #[cfg(not(target_arch = "wasm32"))]
                        fn save_teacher(value: &Teacher) {
                            let value=value.clone();
                            spawn(async move {
                                if let Ok(repo)=timetable_storage::SqliteRepository::open().await {
                                    let _=repo.save_teacher(&value).await;
                                }
                            });
                        }

                        #[cfg(not(target_arch = "wasm32"))]
                        fn delete_teacher(id: &str) {
                            let id=id.to_string();
                            spawn(async move {
                                if let Ok(repo)=timetable_storage::SqliteRepository::open().await {
                                    let _=repo.delete_teacher(&id).await;
                                }
                            });
                        }

                        #[cfg(not(target_arch = "wasm32"))]
                        fn save_room(value: &Room) {
                            let value=value.clone();
                            spawn(async move {
                                if let Ok(repo)=timetable_storage::SqliteRepository::open().await {
                                    let _=repo.save_room(&value).await;
                                }
                            });
                        }

                        #[cfg(not(target_arch = "wasm32"))]
                        fn delete_room(id: &str) {
                            let id=id.to_string();
                            spawn(async move {
                                if let Ok(repo)=timetable_storage::SqliteRepository::open().await {
                                    let _=repo.delete_room(&id).await;
                                }
                            });
                        }

                        #[cfg(not(target_arch = "wasm32"))]
                        fn save_setting<T: serde::Serialize>(key: &str, value: &T) {
                            let key=key.to_string();
                            let value=serde_json::to_string(value).unwrap_or_default();
                            spawn(async move {
                                if let Ok(repo)=timetable_storage::SqliteRepository::open().await {
                                    if let Ok(value)=serde_json::from_str::<serde_json::Value>(&value) {
                                        let _=repo.set_setting(&key,&value).await;
                                    }
                                }
                            });
                        }

                        #[cfg(target_arch = "wasm32")]
                        fn save_setting<T: serde::Serialize>(_key: &str, _value: &T) {}

                        fn export_report(
                            events: Vec<Event>,
                            teachers: Vec<Teacher>,
                            rooms: Vec<Room>,
                            breaks: Vec<Break>,
                            message: &mut Signal<String>,
                        ) {
                            #[cfg(feature="exports")]
                            spawn(async move {
                                if let Some(handle)=AsyncFileDialog::new().set_file_name("timetable.pdf").save_file().await {
                                    match export::write_pdf(&handle.path(), &events, &teachers, &rooms, &breaks) {
                                        Ok(_) => message.set("PDF exported".into()),
                                        Err(error) => message.set(format!("PDF export failed: {error}")),
                                    }
                                }
                            });
                            #[cfg(not(feature="exports"))]
                            message.set("PDF export is unavailable in this build".into());
                        }

                        fn export_docx_report(
                            events: Vec<Event>,
                            teachers: Vec<Teacher>,
                            rooms: Vec<Room>,
                            message: &mut Signal<String>,
                        ) {
                            #[cfg(feature="exports")]
                            spawn(async move {
                                if let Some(handle)=AsyncFileDialog::new().set_file_name("timetable.docx").save_file().await {
                                    match export::write_docx(&handle.path(), &events, &teachers, &rooms) {
                                        Ok(_) => message.set("DOCX exported".into()),
                                        Err(error) => message.set(format!("DOCX export failed: {error}")),
                                    }
                                }
                            });
                            #[cfg(not(feature="exports"))]
                            message.set("DOCX export is unavailable in this build".into());
                        }

                        const APP_CSS: &str = r#"
                        :root{color-scheme:dark;font-family:Inter,Segoe UI,sans-serif}*{box-sizing:border-box}body{margin:0;background:#0f172a;color:#e5e7eb}.app-shell{min-height:100vh;display:grid;grid-template-columns:240px 1fr}.sidebar{background:#0b1220;border-right:1px solid #26324a;padding:20px 12px}.brand{display:flex;align-items:center;gap:10px;margin:0 8px 24px}.brand-mark{width:38px;height:38px;border-radius:12px;background:#2d8cff;display:grid;place-items:center;font-weight:800}.brand small{display:block;color:#94a3b8;margin-top:2px}.sidebar nav{display:flex;flex-direction:column;gap:6px}.nav-item{border:0;background:transparent;color:#94a3b8;text-align:left;padding:12px 14px;border-radius:10px;cursor:pointer}.nav-item:hover,.nav-item:focus-visible{background:#172033;color:#fff}.nav-item.active{background:#18375f;color:#fff}.main{min-width:0}.topbar{height:72px;border-bottom:1px solid #26324a;display:flex;align-items:center;justify-content:space-between;padding:0 24px}.topbar h1{font-size:22px;margin:0}.status{font-size:12px;color:#94a3b8;max-width:46vw;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.content{padding:20px}.toolbar,.button-row{display:flex;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:16px}.field{height:40px;border:1px solid #344159;border-radius:8px;background:#111c31;color:#e5e7eb;padding:8px 10px}.field.compact{min-width:150px}.field:focus{outline:2px solid #2d8cff;border-color:transparent}.button{min-height:38px;border:1px solid #344159;border-radius:9px;background:#172033;color:#e5e7eb;padding:8px 12px;cursor:pointer}.button:hover,.button:focus-visible{border-color:#2d8cff}.button.primary{background:#2d8cff;border-color:#2d8cff;color:#fff}.button.danger{color:#ffb4ab}.grid-card{overflow:auto;border:1px solid #26324a;border-radius:12px;background:#111b2d}.timetable-grid{display:grid;grid-template-columns:120px repeat(5,minmax(150px,1fr));min-width:870px}.corner,.day-head,.room-label,.slot{border-right:1px solid #26324a;border-bottom:1px solid #26324a}.corner,.day-head{height:48px}.day-head{display:grid;place-items:center;font-weight:700}.room-label{min-height:96px;padding:10px}.room-label small{display:block;color:#94a3b8;margin-top:4px}.slot{min-height:96px;padding:6px}.slot:hover{background:#172033}.event-card{width:100%;border:1px solid #3d78b7;border-radius:8px;background:#1b3658;color:#fff;text-align:left;padding:8px;margin-bottom:4px;cursor:pointer}.event-card small{display:block;color:#bdd7f4;margin-top:3px}.dialog-backdrop{position:fixed;inset:0;background:rgba(2,6,23,.72);display:grid;place-items:center;padding:20px;z-index:20}.dialog{width:min(680px,100%);max-height:90vh;overflow:auto;background:#111b2d;border:1px solid #344159;border-radius:16px;padding:20px;box-shadow:0 24px 64px rgba(0,0,0,.45)}.dialog h2{margin-top:0}.form-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}.form-grid label{display:flex;flex-direction:column;gap:6px;font-size:13px;color:#94a3b8}.suggestions{display:flex;flex-wrap:wrap;gap:6px;margin:12px 0}.validation{border:1px solid #7a3d36;background:#351d20;color:#ffb4ab;border-radius:8px;padding:8px;margin-top:12px}.dialog-actions{display:flex;justify-content:flex-end;gap:8px;margin-top:18px}.card-list{display:grid;gap:8px}.resource-card{display:grid;grid-template-columns:42px 1fr auto;align-items:center;gap:12px;background:#111b2d;border:1px solid #26324a;border-radius:12px;padding:10px}.avatar,.room-icon{width:40px;height:40px;border-radius:12px;display:grid;place-items:center;font-weight:800}.avatar{background:#2d8cff}.room-icon{background:#26324a}.resource-main small{display:block;color:#94a3b8;margin-top:3px}.empty-state{border:1px dashed #344159;border-radius:12px;padding:40px;text-align:center;color:#94a3b8}.settings-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:12px}.settings-card{background:#111b2d;border:1px solid #26324a;border-radius:12px;padding:16px}.settings-card label:not(.switch-row){display:flex;flex-direction:column;gap:6px;margin-bottom:10px;color:#94a3b8}.switch-row{display:flex;align-items:center;gap:8px;margin:10px 0}.database-note{color:#94a3b8;font-size:12px}
                        @media(max-width:800px){.app-shell{grid-template-columns:1fr}.sidebar{position:sticky;top:0;z-index:10;padding:8px}.brand{display:none}.sidebar nav{flex-direction:row;overflow:auto}.nav-item{white-space:nowrap}.topbar{height:auto;min-height:64px;padding:12px 16px}.status{display:none}.content{padding:12px}.form-grid{grid-template-columns:1fr}}
                        "#;
                    }
                }
            }
        }
        if *editor_open.read() {
            div { class: "dialog-backdrop", role: "presentation",
                div { class: "dialog", role: "dialog", aria_modal: "true", aria_label: "Lesson editor",
                    h2 { if selected_event.read().is_some() { "Edit lesson" } else { "Add lesson" } }
                    div { class: "form-grid",
                        label { "Title"; input { class:"field", value:"{draft.read().title}", oninput: move |e| draft.write().title=e.value() } }
                        label { "Subject"; input { class:"field", value:"{draft.read().area}", oninput: move |e| draft.write().area=e.value() } }
                        label { "Day"; input { class:"field", r#type:"number", min:"0", max:"6", value:"{draft.read().day_index}", oninput: move |e| if let Ok(v)=e.value().parse(){ draft.write().day_index=v; } } }
                        label { "Start"; input { class:"field", r#type:"time", value:"{draft.read().start}", oninput: move |e| draft.write().start=e.value() } }
                        label { "End"; input { class:"field", r#type:"time", value:"{draft.read().end}", oninput: move |e| draft.write().end=e.value() } }
                        label { "Teacher"; select { class:"field", onchange: move |e| draft.write().teacher_id=(!e.value().is_empty()).then(||e.value()),
                            option { value:"", "Unassigned" }
                            for teacher in teachers.read().iter() { option { value:"{teacher.id}", "{teacher.name}" } }
                        } }
                        label { "Room"; select { class:"field", onchange: move |e| draft.write().room_id=(!e.value().is_empty()).then(||e.value()),
                            option { value:"", "Unassigned" }
                            for room in rooms.read().iter() { option { value:"{room.id}", "{room.name}" } }
                        } }
                        label { "Class size"; input { class:"field", r#type:"number", value:draft.read().class_size.map(|v|v.to_string()).unwrap_or_default(), oninput: move |e| draft.write().class_size=e.value().parse().ok() } }
                    }
                    if free_slots.read().clone() {
                        button { class:"button", onclick: move |_| {
                            let mut template=draft.read().clone();
                            if template.title.trim().is_empty() { template.title=template.area.clone(); }
                            let slots=suggest_free_slots(&config.read(), config.read().lesson_duration_min, &template, &events.read(), &breaks.read(), &teacher_rules.read(), &subject_windows.read());
                            suggestions.set(slots);
                        }, "Suggest free times" }
                    }
                    if !suggestions.read().is_empty() {
                        div { class:"suggestions",
                            for slot in suggestions.read().iter() {
                                button { class:"button", onclick: move |_| {
                                    draft.write().day_index=slot.day_index;
                                    draft.write().start=slot.start.clone();
                                    draft.write().end=slot.end.clone();
                                }, "Day {} · {}–{}", slot.day_index+1, slot.start, slot.end }
                            }
                        }
                    }
                    if !validate_event_for_ui(&draft.read(), &events.read(), &teachers.read(), &rooms.read(), &EventValidationRules {
                        teacher_unavailability: &teacher_rules.read(),
                        subject_windows: &subject_windows.read(),
                        room_limits: &room_limits.read(),
                        teacher_limits: &teacher_limits.read(),
                        limit_switches: &limits.read(),
                    }).is_empty() {
                        div { class:"validation",
                            for issue in validate_event_for_ui(&draft.read(), &events.read(), &teachers.read(), &rooms.read(), &EventValidationRules {
                                teacher_unavailability: &teacher_rules.read(),
                                subject_windows: &subject_windows.read(),
                                room_limits: &room_limits.read(),
                                teacher_limits: &teacher_limits.read(),
                                limit_switches: &limits.read(),
                            }) {
                                div { "{issue.message}" }
                            }
                        }
                    }
                    div { class:"dialog-actions",
                        if selected_event.read().is_some() {
                            button { class:"button danger", onclick: move |_| {
                                let id=draft.read().id.clone();
                                events.write().retain(|event|event.id!=id);
                                #[cfg(not(target_arch="wasm32"))] save_event_delete(&id);
                                message.set("Lesson deleted".into());
                                editor_open.set(false);
                            }, "Delete" }
                        }
                        button { class:"button", onclick: move |_| editor_open.set(false), "Cancel" }
                        button { class:"button primary", onclick: move |_| {
                            let mut value=draft.read().clone();
                            if value.title.trim().is_empty(){value.title=value.area.clone();}
                            let issues=validate_event_for_ui(&value,&events.read(),&teachers.read(),&rooms.read(),&EventValidationRules {
                                teacher_unavailability: &teacher_rules.read(),
                                subject_windows: &subject_windows.read(),
                                room_limits: &room_limits.read(),
                                teacher_limits: &teacher_limits.read(),
                                limit_switches: &limits.read(),
                            });
                            if issues.iter().any(|issue| matches!(issue.code,"teacher-conflict"|"room-conflict"|"unavailable"|"subject-window")) {
                                message.set(format!("Blocked: {}", issues[0].message)); return;
                            }
                            if let Some(index)=events.read().iter().position(|event|event.id==value.id) {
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
