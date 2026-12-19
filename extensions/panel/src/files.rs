//! File manager page (files.html). The work is done by karakulakd; files are
//! opened in Firefox itself.
//!
//! Mouse: click selects (Ctrl adds), double click opens, right click shows a
//! menu, dragging onto a folder moves (Ctrl+drag copies).
//! Keys: Enter opens, F2 renames, Delete trashes, Ctrl+C/X/V/A, Ctrl+F
//! searches, Ctrl+H shows hidden files, Alt+Left goes back, Alt+Up goes up.

use leptos::ev;
use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen::{JsCast, JsValue};

use karakulak_browser::{pref, set_pref, t, turkish};

use crate::run;
use crate::ui::{AskDialog, Toasts, empty, icon, loading, notice};

#[derive(Clone, Deserialize)]
struct Place {
    id: String,
    path: String,
}

fn place_name(id: &str) -> &'static str {
    match id {
        "home" => t("Ev", "Home"),
        "downloads" => t("İndirilenler", "Downloads"),
        "documents" => t("Belgeler", "Documents"),
        "pictures" => t("Resimler", "Pictures"),
        "music" => t("Müzik", "Music"),
        "videos" => t("Videolar", "Videos"),
        _ => "",
    }
}

fn place_icon(id: &str) -> &'static str {
    match id {
        "home" => "home",
        "downloads" => "download",
        "documents" => "document",
        "pictures" => "image",
        "music" => "music",
        "videos" => "video",
        _ => "folder",
    }
}

#[derive(Clone, Deserialize)]
struct Disk {
    id: String,
    name: Option<String>,
    #[serde(default)]
    size: u64,
    mounted: Option<String>,
}

impl Disk {
    /// Its label, or "USB stick, 16 GB".
    fn title(&self) -> String {
        match &self.name {
            Some(name) if !name.is_empty() => name.clone(),
            _ => format!("{}, {:.0} GB", t("USB bellek", "USB stick"), self.size as f64 / 1e9),
        }
    }
}

#[derive(Clone, Deserialize)]
struct Mounted {
    path: String,
}

#[derive(Clone, Deserialize, PartialEq)]
struct Entry {
    name: String,
    path: String,
    dir: bool,
    size: u64,
    modified: Option<u64>,
}

#[derive(Clone, Deserialize)]
struct Thumbnail {
    url: String,
}

#[derive(Clone, Deserialize)]
struct Listing {
    path: String,
    parent: Option<String>,
    entries: Vec<Entry>,
    truncated: bool,
}

#[derive(Clone, Deserialize)]
struct Trashed {
    id: String,
    name: String,
    from: String,
    deleted: u64,
}

/// Paths to paste, and whether they were cut (move) or copied.
#[derive(Clone)]
struct Clipboard {
    paths: Vec<String>,
    cut: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Name,
    Size,
    Modified,
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    List,
    Grid,
}

/// A right-click menu at (x, y); `on_entry` when it was over a file.
#[derive(Clone, Copy)]
struct Menu {
    x: i32,
    y: i32,
    on_entry: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Asking {
    NewFolder,
    Rename,
}

fn size_text(size: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = size as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 { format!("{size} B") } else { format!("{value:.1} {}", UNITS[unit]) }
}

fn date_text(secs: Option<u64>) -> String {
    let Some(secs) = secs else {
        return String::new();
    };
    let date = js_sys::Date::new(&JsValue::from_f64(secs as f64 * 1000.0));
    let today = js_sys::Date::new_0().to_date_string() == date.to_date_string();
    let time = String::from(date.to_locale_time_string_with_options(
        karakulak_browser::locale(),
        &karakulak_browser::object(&[
            ("hour", "2-digit".into()),
            ("minute", "2-digit".into()),
            ("hour12", crate::ui::hour12().into()),
        ]),
    ));
    if today {
        return format!("{} {time}", t("Bugün", "Today"));
    }
    String::from(date.to_locale_date_string(
        karakulak_browser::locale(),
        &karakulak_browser::object(&[("day", "numeric".into()), ("month", "short".into()), ("year", "numeric".into())]),
    )) + " "
        + &time
}

fn extension(name: &str) -> String {
    name.rsplit_once('.').filter(|(stem, _)| !stem.is_empty()).map(|(_, e)| e.to_lowercase()).unwrap_or_default()
}

fn is_image(name: &str) -> bool {
    matches!(extension(name).as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "avif")
}

/// The icon for a file, from its extension.
fn file_icon(entry: &Entry) -> &'static str {
    if entry.dir {
        return "folder";
    }
    match extension(&entry.name).as_str() {
        _ if is_image(&entry.name) => "image",
        "pdf" => "pdf",
        "mp3" | "ogg" | "oga" | "flac" | "wav" | "m4a" | "opus" | "aac" => "music",
        "mp4" | "mkv" | "webm" | "avi" | "mov" | "ogv" => "video",
        "zip" | "tar" | "gz" | "xz" | "zst" | "7z" | "rar" | "bz2" | "deb" | "iso" => "archive",
        "rs" | "py" | "js" | "ts" | "c" | "h" | "cpp" | "go" | "sh" | "json" | "toml" | "yaml" | "yml" | "html"
        | "css" | "xml" => "code",
        "txt" | "md" | "odt" | "doc" | "docx" | "ods" | "xls" | "xlsx" | "odp" | "ppt" | "pptx" | "rtf" | "csv" => {
            "document"
        }
        _ => "file",
    }
}

fn array(paths: &[String]) -> JsValue {
    let list = js_sys::Array::new();
    for path in paths {
        list.push(&JsValue::from_str(path));
    }
    list.into()
}

fn file_name(path: &str) -> String {
    path.trim_end_matches('/').rsplit('/').next().unwrap_or_default().to_string()
}

/// Typing in a field: page shortcuts stay out of the way.
fn typing(ev: &ev::KeyboardEvent) -> bool {
    ev.target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|el| matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT"))
}

use leptos::web_sys;

#[component]
pub fn Files() -> impl IntoView {
    let (error, set_error) = signal(String::new());
    let places = RwSignal::new(Vec::<Place>::new());
    let listing = RwSignal::new(None::<Listing>);
    let history = RwSignal::new(Vec::<String>::new());
    let selected = RwSignal::new(Vec::<String>::new());
    let clipboard = RwSignal::new(None::<Clipboard>);
    let hidden = RwSignal::new(false);
    let disks = RwSignal::new(Vec::<Disk>::new());
    let sort = RwSignal::new((Sort::Name, false));
    let view_mode = RwSignal::new(if pref("karakulak-files-view").as_deref() == Some("grid") { View::Grid } else { View::List });
    let menu = RwSignal::new(None::<Menu>);
    let ask = RwSignal::new(None::<(&'static str, String)>);
    let asking = RwSignal::new(Asking::NewFolder);
    // The trash is shown instead of a folder.
    let in_trash = RwSignal::new(false);
    let trashed = RwSignal::new(Vec::<Trashed>::new());
    let trash_selected = RwSignal::new(Vec::<String>::new());
    let empty_armed = RwSignal::new(false);
    // A folder row under the pointer while dragging.
    let drop_target = RwSignal::new(None::<String>);

    // Plugged-in sticks show up by themselves.
    let refresh_disks = move || run::<Vec<Disk>>("usb-list", vec![], set_error, move |d| disks.set(d.unwrap_or_default()));
    refresh_disks();
    set_interval(refresh_disks, std::time::Duration::from_secs(3));

    let query = RwSignal::new(String::new());
    let searching = RwSignal::new(false);

    let load = move |path: String| {
        let args = vec![("path", path.into()), ("hidden", hidden.get_untracked().into())];
        run::<Listing>("files-list", args, set_error, move |l| {
            selected.set(Vec::new());
            in_trash.set(false);
            searching.set(false);
            listing.set(l);
        });
    };
    let current = move || listing.get_untracked().map(|l| l.path).unwrap_or_default();
    let go = move |path: String| {
        let here = current();
        if !here.is_empty() && here != path {
            history.update(|h| h.push(here));
        }
        load(path);
    };
    let reload = move || {
        if !in_trash.get_untracked() {
            load(current());
        }
    };

    run::<Vec<Place>>("files-places", vec![], set_error, move |p| {
        let p = p.unwrap_or_default();
        // files.html#downloads opens that place (from a notification).
        let wanted = window().location().hash().unwrap_or_default().trim_start_matches('#').to_string();
        if let Some(start) = p.iter().find(|place| place.id == wanted).or(p.first()) {
            load(start.path.clone());
        }
        places.set(p);
    });

    let open_trash = move || {
        trash_selected.set(Vec::new());
        empty_armed.set(false);
        run::<Vec<Trashed>>("trash-list", vec![], set_error, move |list| {
            trashed.set(list.unwrap_or_default());
            in_trash.set(true);
        });
    };

    let back = move || {
        let mut previous = None;
        history.update(|h| previous = h.pop());
        if let Some(path) = previous {
            load(path);
        }
    };
    let up = move || {
        if let Some(parent) = listing.get_untracked().and_then(|l| l.parent) {
            go(parent);
        }
    };
    let open_entry = move |entry: &Entry| {
        if entry.dir {
            go(entry.path.clone());
        } else {
            run::<()>("files-open", vec![("path", entry.path.clone().into())], set_error, |_| {});
        }
    };
    let entries = move || {
        let mut list = listing.get().map(|l| l.entries).unwrap_or_default();
        let (by, reverse) = sort.get();
        list.sort_by(|a, b| {
            let order = match by {
                Sort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                Sort::Size => a.size.cmp(&b.size),
                Sort::Modified => a.modified.cmp(&b.modified),
            };
            // Folders first, whichever way.
            b.dir.cmp(&a.dir).then(if reverse { order.reverse() } else { order })
        });
        list
    };
    let open_selected = move || {
        let chosen = selected.get_untracked();
        if let [path] = chosen.as_slice()
            && let Some(entry) = entries().into_iter().find(|e| &e.path == path)
        {
            open_entry(&entry);
        }
    };

    let new_folder = move || {
        asking.set(Asking::NewFolder);
        ask.set(Some((t("Yeni klasörün adı", "Name of the new folder"), t("Yeni klasör", "New folder").to_string())));
    };
    let rename = move || {
        if let [path] = selected.get_untracked().as_slice() {
            asking.set(Asking::Rename);
            ask.set(Some((t("Yeni ad", "New name"), file_name(path))));
        }
    };
    let answered = move |name: String| match asking.get_untracked() {
        Asking::NewFolder => {
            run::<()>("files-mkdir", vec![("path", current().into()), ("name", name.into())], set_error, move |_| reload())
        }
        Asking::Rename => {
            if let Some(path) = selected.get_untracked().first().cloned() {
                run::<()>("files-rename", vec![("path", path.into()), ("name", name.into())], set_error, move |_| reload())
            }
        }
    };
    let copy = move |cut: bool| {
        let paths = selected.get_untracked();
        if !paths.is_empty() {
            let count = paths.len();
            clipboard.set(Some(Clipboard { paths, cut }));
            notice(if turkish() {
                format!("{count} öğe {}", if cut { "kesildi" } else { "kopyalandı" })
            } else {
                format!("{count} item(s) {}", if cut { "cut" } else { "copied" })
            });
        }
    };
    let transfer = move |paths: Vec<String>, to: String, keep: bool| {
        let cmd = if keep { "files-copy" } else { "files-move" };
        run::<()>(cmd, vec![("paths", array(&paths)), ("to", to.into())], set_error, move |_| reload());
    };
    let paste = move || {
        let Some(clip) = clipboard.get_untracked() else {
            return;
        };
        if clip.cut {
            clipboard.set(None);
        }
        transfer(clip.paths, current(), !clip.cut);
    };
    let trash = move || {
        let selection = selected.get_untracked();
        if selection.is_empty() {
            return;
        }
        let count = selection.len();
        run::<()>("files-trash", vec![("paths", array(&selection))], set_error, move |_| {
            notice(if turkish() { format!("{count} öğe çöpe atıldı") } else { format!("{count} item(s) moved to the trash") });
            reload();
        });
    };
    let toggle_hidden = move || {
        hidden.update(|h| *h = !*h);
        reload();
    };
    let set_view = move |v: View| {
        view_mode.set(v);
        set_pref("karakulak-files-view", (v == View::Grid).then_some("grid"));
    };

    // Search below the current folder; Enter in the box starts it.
    let search_box = NodeRef::<leptos::html::Input>::new();
    let search = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let text = query.get_untracked();
        if text.trim().is_empty() {
            return;
        }
        let args = vec![("path", current().into()), ("query", text.into())];
        run::<Listing>("files-search", args, set_error, move |l| {
            selected.set(Vec::new());
            listing.set(l);
            searching.set(true);
        });
    };
    let end_search = move || {
        query.set(String::new());
        searching.set(false);
        load(current());
    };

    // Small pictures of the images in the icon view, one request at a time.
    let thumbs = RwSignal::new(std::collections::HashMap::<String, String>::new());
    Effect::new(move || {
        if view_mode.get() != View::Grid {
            return;
        }
        let wanted: Vec<String> = listing
            .get()
            .map(|l| l.entries)
            .unwrap_or_default()
            .into_iter()
            .filter(|e| !e.dir && is_image(&e.name))
            .map(|e| e.path)
            .filter(|p| !thumbs.with_untracked(|t| t.contains_key(p)))
            .take(60)
            .collect();
        leptos::task::spawn_local(async move {
            for path in wanted {
                if let Ok(Some(t)) = crate::send::<Thumbnail>("files-thumbnail", &[("path", path.clone().into())]).await {
                    thumbs.update(|m| {
                        m.insert(path, t.url);
                    });
                }
            }
        });
    });

    // A picture of the selected image.
    let preview = RwSignal::new(None::<String>);
    Effect::new(move || {
        let selection = selected.get();
        preview.set(None);
        let [path] = selection.as_slice() else { return };
        if is_image(path) {
            run::<Thumbnail>("files-thumbnail", vec![("path", path.clone().into())], set_error, move |t| {
                preview.set(t.map(|t| t.url));
            });
        }
    });

    // Keys for the whole page.
    let _keys = window_event_listener(ev::keydown, move |ev| {
        if typing(&ev) || ask.get_untracked().is_some() {
            return;
        }
        let ctrl = ev.ctrl_key() || ev.meta_key();
        let handled = match (ev.key().as_str(), ctrl, ev.alt_key()) {
            ("Escape", ..) => {
                menu.set(None);
                selected.set(Vec::new());
                true
            }
            ("f", true, _) => {
                if let Some(input) = search_box.get() {
                    let _ = input.focus();
                }
                true
            }
            _ if in_trash.get_untracked() => false,
            ("Enter", false, false) => {
                open_selected();
                true
            }
            ("ArrowDown" | "ArrowUp" | "ArrowRight" | "ArrowLeft", false, false) => {
                let key = ev.key();
                let grid = view_mode.get_untracked() == View::Grid;
                if !grid && (key == "ArrowRight" || key == "ArrowLeft") {
                    return;
                }
                let list: Vec<String> = entries().into_iter().map(|e| e.path).collect();
                if list.is_empty() {
                    return;
                }
                let now = selected.get_untracked().last().and_then(|p| list.iter().position(|x| x == p));
                let forward = key == "ArrowDown" || key == "ArrowRight";
                let next = match now {
                    None => 0,
                    Some(i) if forward => (i + 1).min(list.len() - 1),
                    Some(i) => i.saturating_sub(1),
                };
                selected.set(vec![list[next].clone()]);
                // Keep the selection in sight.
                set_timeout(
                    || {
                        if let Ok(Some(el)) = document().query_selector(".selected") {
                            el.scroll_into_view_with_bool(false);
                        }
                    },
                    std::time::Duration::from_millis(0),
                );
                true
            }
            ("F2", ..) => {
                rename();
                true
            }
            ("Delete", ..) => {
                trash();
                true
            }
            ("c", true, _) => {
                copy(false);
                true
            }
            ("x", true, _) => {
                copy(true);
                true
            }
            ("v", true, _) => {
                paste();
                true
            }
            ("a", true, _) => {
                selected.set(entries().into_iter().map(|e| e.path).collect());
                true
            }
            ("h", true, _) => {
                toggle_hidden();
                true
            }
            ("ArrowLeft", false, true) | ("Backspace", false, false) => {
                back();
                true
            }
            ("ArrowUp", false, true) => {
                up();
                true
            }
            _ => false,
        };
        if handled {
            ev.prevent_default();
        }
    });
    let _close_menu = window_event_listener(ev::click, move |_| menu.set(None));

    // Rows and tiles share the mouse handling.
    let select_click = move |path: String, ev: &ev::MouseEvent| {
        selected.update(|s| {
            if ev.ctrl_key() || ev.meta_key() {
                if let Some(i) = s.iter().position(|p| *p == path) {
                    s.remove(i);
                } else {
                    s.push(path);
                }
            } else if ev.shift_key() && !s.is_empty() {
                let list: Vec<String> = entries().into_iter().map(|e| e.path).collect();
                let from = list.iter().position(|p| Some(p) == s.last()).unwrap_or(0);
                let to = list.iter().position(|p| *p == path).unwrap_or(0);
                *s = list[from.min(to)..=from.max(to)].to_vec();
            } else {
                *s = vec![path];
            }
        });
    };
    let context_menu = move |path: Option<String>, ev: ev::MouseEvent| {
        ev.prevent_default();
        ev.stop_propagation();
        if let Some(path) = &path {
            if !selected.get_untracked().contains(path) {
                selected.set(vec![path.clone()]);
            }
        } else {
            selected.set(Vec::new());
        }
        menu.set(Some(Menu { x: ev.client_x(), y: ev.client_y(), on_entry: path.is_some() }));
    };
    let drag_start = move |path: String, ev: ev::DragEvent| {
        if !selected.get_untracked().contains(&path) {
            selected.set(vec![path.clone()]);
        }
        // Firefox starts a drag only with some data set.
        let data = karakulak_browser::get(&ev, "dataTransfer");
        if let Ok(set) = karakulak_browser::get(&data, "setData").dyn_into::<js_sys::Function>() {
            let _ = set.call2(&data, &"text/plain".into(), &selected.get_untracked().join("\n").into());
        }
    };
    let drop_on = move |folder: String, ev: ev::DragEvent| {
        ev.prevent_default();
        drop_target.set(None);
        let paths: Vec<String> = selected.get_untracked().into_iter().filter(|p| *p != folder).collect();
        if !paths.is_empty() {
            transfer(paths, folder, ev.ctrl_key());
        }
    };
    let drag_over = move |folder: String, ev: ev::DragEvent| {
        if !selected.get_untracked().contains(&folder) {
            ev.prevent_default();
            drop_target.set(Some(folder));
        }
    };

    let entry_events = move |entry: Entry| {
        let path = entry.path.clone();
        let is_selected = {
            let path = path.clone();
            move || selected.get().contains(&path)
        };
        let is_target = {
            let path = path.clone();
            move || drop_target.get().as_deref() == Some(path.as_str())
        };
        (path, is_selected, is_target, entry)
    };

    let rows = move || {
        entries()
            .into_iter()
            .map(|entry| {
                let (path, is_selected, is_target, entry) = entry_events(entry);
                let dir = entry.dir;
                let (p1, p2, p3, p4, p5) = (path.clone(), path.clone(), path.clone(), path.clone(), path.clone());
                let open = entry.clone();
                view! {
                    <tr
                        class:selected=is_selected
                        class:drop=is_target
                        draggable="true"
                        on:click=move |ev| select_click(p1.clone(), &ev)
                        on:dblclick=move |_| open_entry(&open)
                        on:contextmenu=move |ev| context_menu(Some(p2.clone()), ev)
                        on:dragstart=move |ev| drag_start(p3.clone(), ev)
                        on:dragover=move |ev| if dir { drag_over(p4.clone(), ev) }
                        on:dragleave=move |_| drop_target.set(None)
                        on:drop=move |ev| if dir { drop_on(p5.clone(), ev) }
                    >
                        <td class="name">{icon(file_icon(&entry))}<span>{entry.name.clone()}</span></td>
                        <td class="num">{if entry.dir { String::new() } else { size_text(entry.size) }}</td>
                        <td class="num date">{date_text(entry.modified)}</td>
                    </tr>
                }
            })
            .collect_view()
    };

    let tiles = move || {
        entries()
            .into_iter()
            .map(|entry| {
                let (path, is_selected, is_target, entry) = entry_events(entry);
                let dir = entry.dir;
                let (p1, p2, p3, p4, p5) = (path.clone(), path.clone(), path.clone(), path.clone(), path.clone());
                let open = entry.clone();
                view! {
                    <button
                        class="tile"
                        class:selected=is_selected
                        class:drop=is_target
                        draggable="true"
                        title=entry.name.clone()
                        on:click=move |ev| select_click(p1.clone(), &ev)
                        on:dblclick=move |_| open_entry(&open)
                        on:contextmenu=move |ev| context_menu(Some(p2.clone()), ev)
                        on:dragstart=move |ev| drag_start(p3.clone(), ev)
                        on:dragover=move |ev| if dir { drag_over(p4.clone(), ev) }
                        on:dragleave=move |_| drop_target.set(None)
                        on:drop=move |ev| if dir { drop_on(p5.clone(), ev) }
                    >
                        {
                            let thumb_path = entry.path.clone();
                            let fallback = file_icon(&entry);
                            move || match thumbs.with(|m| m.get(&thumb_path).cloned()) {
                                Some(src) => view! { <img class="thumb" src=src alt="" /> }.into_any(),
                                None => view! { <span class="tile-icon" class:folder=dir>{icon(fallback)}</span> }.into_any(),
                            }
                        }
                        <span class="tile-name">{entry.name.clone()}</span>
                    </button>
                }
            })
            .collect_view()
    };

    let sort_header = move |label: &'static str, by: Sort, class: &'static str| {
        view! {
            <th class=class>
                <button
                    class="ghost sort"
                    class:current=move || sort.get().0 == by
                    on:click=move |_| sort.update(|(s, r)| if *s == by { *r = !*r } else { *s = by; *r = by != Sort::Name })
                >
                    {label}
                    <Show when=move || sort.get().0 == by>
                        <span class="arrow" class:up=move || !sort.get().1>{icon("chevron-down")}</span>
                    </Show>
                </button>
            </th>
        }
    };

    // The path as buttons, from the nearest place ("Home › Documents › CV").
    let crumbs = move || {
        let path = listing.get().map(|l| l.path).unwrap_or_default();
        let known = places.get();
        let base = known
            .iter()
            .filter(|p| path == p.path || path.starts_with(&format!("{}/", p.path)))
            .max_by_key(|p| p.path.len())
            .map(|p| (p.path.clone(), place_name(&p.id).to_string()));
        let (start, first) = base.unwrap_or_else(|| (String::new(), "/".to_string()));
        let mut parts = vec![(if start.is_empty() { "/".to_string() } else { start.clone() }, first)];
        let mut walked = start;
        for part in path[walked.len()..].split('/').filter(|p| !p.is_empty()) {
            walked = format!("{walked}/{part}");
            parts.push((walked.clone(), part.to_string()));
        }
        let last = parts.len() - 1;
        parts
            .into_iter()
            .enumerate()
            .map(|(i, (target, name))| {
                view! {
                    {(i > 0).then(|| view! { <span class="sep">{icon("chevron-right")}</span> })}
                    <button class="ghost crumb" aria-current=(i == last).then_some("page") on:click=move |_| go(target.clone())>
                        {name}
                    </button>
                }
            })
            .collect_view()
    };

    let place_button = move |place: Place| {
        let path = place.path.clone();
        let active = {
            let path = path.clone();
            move || !in_trash.get() && listing.get().is_some_and(|l| l.path == path)
        };
        let (p1, p2, p3) = (path.clone(), path.clone(), path.clone());
        let is_target = move || drop_target.get().as_deref() == Some(p3.as_str());
        view! {
            <button
                class="ghost place"
                class:active=active
                class:drop=is_target
                on:click=move |_| go(p1.clone())
                on:dragover=move |ev| drag_over(p2.clone(), ev)
                on:dragleave=move |_| drop_target.set(None)
                on:drop=move |ev| drop_on(path.clone(), ev)
            >
                {icon(place_icon(&place.id))}
                <span>{place_name(&place.id)}</span>
            </button>
        }
    };

    let disk_row = move |disk: Disk| {
        let id = disk.id.clone();
        let title = disk.title();
        let mounted = disk.mounted.clone();
        let active = {
            let mounted = mounted.clone();
            move || !in_trash.get() && listing.get().zip(mounted.clone()).is_some_and(|(l, m)| l.path.starts_with(&m))
        };
        let open_disk = {
            let id = id.clone();
            move |_| {
                run::<Mounted>("usb-mount", vec![("id", id.clone().into())], set_error, move |m| {
                    if let Some(m) = m {
                        go(m.path);
                    }
                    refresh_disks();
                })
            }
        };
        let eject = move |_| {
            let home = places.get_untracked().first().map(|p| p.path.clone());
            run::<Vec<Disk>>("usb-eject", vec![("id", id.clone().into())], set_error, move |d| {
                disks.set(d.unwrap_or_default());
                notice(t("Çıkarılabilir", "Safe to remove"));
                if let Some(home) = home {
                    go(home);
                }
            })
        };
        view! {
            <div class="disk">
                <button class="ghost place" class:active=active on:click=open_disk>
                    {icon("usb")}
                    <span>{title}</span>
                </button>
                {mounted.is_some().then(|| view! {
                    <button class="ghost icon-button" title=t("Güvenle çıkar", "Eject safely") on:click=eject>{icon("eject")}</button>
                })}
            </div>
        }
    };

    let trash_view = move || {
        let list = trashed.get();
        if list.is_empty() {
            return empty("trash", t("Çöp kutusu boş", "The trash is empty")).into_any();
        }
        let rows = list
            .into_iter()
            .map(|item| {
                let id = item.id.clone();
                let is_selected = {
                    let id = id.clone();
                    move || trash_selected.get().contains(&id)
                };
                let pick = move |ev: ev::MouseEvent| {
                    let id = id.clone();
                    trash_selected.update(|s| {
                        if ev.ctrl_key() || ev.meta_key() {
                            if let Some(i) = s.iter().position(|p| *p == id) {
                                s.remove(i);
                            } else {
                                s.push(id);
                            }
                        } else {
                            *s = vec![id];
                        }
                    })
                };
                view! {
                    <tr class:selected=is_selected on:click=pick>
                        <td class="name">{icon("file")}<span>{item.name}</span></td>
                        <td class="from">{item.from}</td>
                        <td class="num date">{date_text(Some(item.deleted))}</td>
                    </tr>
                }
            })
            .collect_view();
        view! {
            <table class="list">
                <thead>
                    <tr>
                        <th>{t("Ad", "Name")}</th>
                        <th>{t("Eski yeri", "Was in")}</th>
                        <th class="num">{t("Silinme", "Deleted")}</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        }
        .into_any()
    };

    let restore = move || {
        let ids = trash_selected.get_untracked();
        if ids.is_empty() {
            return;
        }
        run::<Vec<Trashed>>("trash-restore", vec![("ids", array(&ids))], set_error, move |list| {
            trash_selected.set(Vec::new());
            trashed.set(list.unwrap_or_default());
            notice(t("Geri yüklendi", "Restored"));
        });
    };
    let empty_trash = move || {
        if !empty_armed.get_untracked() {
            empty_armed.set(true);
            return;
        }
        empty_armed.set(false);
        run::<Vec<Trashed>>("trash-empty", vec![], set_error, move |list| trashed.set(list.unwrap_or_default()));
    };

    let selection_text = move || {
        let n = selected.get().len();
        if turkish() { format!("{n} öğe seçili") } else { format!("{n} selected") }
    };

    view! {
        <div class="files" on:contextmenu=move |ev| context_menu(None, ev)>
            <nav class="places" aria-label=t("Yerler", "Places")>
                <For each=move || places.get() key=|p| p.path.clone() let:place>
                    {place_button(place)}
                </For>
                <button class="ghost place" class:active=move || in_trash.get() on:click=move |_| open_trash()>
                    {icon("trash")}
                    <span>{t("Çöp kutusu", "Trash")}</span>
                </button>
                <Show when=move || !disks.get().is_empty()>
                    <h2 class="group">{t("Takılı diskler", "Plugged in")}</h2>
                </Show>
                <For each=move || disks.get() key=|d| (d.id.clone(), d.mounted.clone()) let:disk>
                    {disk_row(disk)}
                </For>
            </nav>
            <main>
                <header class="bar">
                    <button class="ghost icon-button" title=t("Geri (Alt+Sol)", "Back (Alt+Left)")
                        prop:disabled=move || history.get().is_empty() on:click=move |_| back()>{icon("arrow-left")}</button>
                    <button class="ghost icon-button" title=t("Üst klasör (Alt+Yukarı)", "Parent folder (Alt+Up)")
                        prop:disabled=move || in_trash.get() || listing.get().is_none_or(|l| l.parent.is_none())
                        on:click=move |_| up()>{icon("arrow-up")}</button>
                    <nav class="crumbs" aria-label=t("Konum", "Location")>
                        {move || if in_trash.get() {
                            view! { <button class="ghost crumb" aria-current="page">{t("Çöp kutusu", "Trash")}</button> }.into_any()
                        } else if searching.get() {
                            view! {
                                <span class="searching">{move || if turkish() { format!("“{}” araması", query.get()) } else { format!("Search for “{}”", query.get()) }}</span>
                                <button class="ghost" on:click=move |_| end_search()>{icon("x")}{t("Bitir", "Done")}</button>
                            }.into_any()
                        } else {
                            crumbs().into_any()
                        }}
                    </nav>
                    <form class="search-form" on:submit=search>
                        <label class="search">
                            {icon("search")}
                            <input type="search" node_ref=search_box placeholder=t("Bu klasörde ara", "Search this folder") bind:value=query />
                        </label>
                    </form>
                    <div class="segmented" role="group" aria-label=t("Görünüm", "View")>
                        <button class="ghost icon-button" title=t("Liste", "List") aria-pressed=move || (view_mode.get() == View::List).to_string()
                            on:click=move |_| set_view(View::List)>{icon("list")}</button>
                        <button class="ghost icon-button" title=t("Simgeler", "Icons") aria-pressed=move || (view_mode.get() == View::Grid).to_string()
                            on:click=move |_| set_view(View::Grid)>{icon("grid")}</button>
                    </div>
                </header>
                <Show
                    when=move || in_trash.get()
                    fallback=move || view! {
                        <div class="actions">
                            <Show
                                when=move || !selected.get().is_empty()
                                fallback=move || view! {
                                    <button on:click=move |_| new_folder()>{icon("folder-plus")}{t("Yeni klasör", "New folder")}</button>
                                    <Show when=move || clipboard.get().is_some()>
                                        <button on:click=move |_| paste()>{icon("paste")}{t("Yapıştır", "Paste")}</button>
                                    </Show>
                                    <span class="spacer"></span>
                                    <button class="ghost" aria-pressed=move || hidden.get().to_string() title="Ctrl+H" on:click=move |_| toggle_hidden()>
                                        {move || if hidden.get() { icon("eye").into_any() } else { icon("eye-off").into_any() }}
                                        {t("Gizli dosyalar", "Hidden files")}
                                    </button>
                                }
                            >
                                <strong class="count">{selection_text}</strong>
                                <button prop:disabled=move || selected.get().len() != 1 title="F2" on:click=move |_| rename()>{icon("pencil")}{t("Yeniden adlandır", "Rename")}</button>
                                <button title="Ctrl+C" on:click=move |_| copy(false)>{icon("copy")}{t("Kopyala", "Copy")}</button>
                                <button title="Ctrl+X" on:click=move |_| copy(true)>{icon("scissors")}{t("Kes", "Cut")}</button>
                                <Show when=move || clipboard.get().is_some()>
                                    <button title="Ctrl+V" on:click=move |_| paste()>{icon("paste")}{t("Yapıştır", "Paste")}</button>
                                </Show>
                                <button class="danger" title="Delete" on:click=move |_| trash()>{icon("trash")}{t("Çöpe at", "Move to trash")}</button>
                                <span class="spacer"></span>
                                <button class="ghost icon-button" title=t("Seçimi kaldır (Esc)", "Clear selection (Esc)") on:click=move |_| selected.set(Vec::new())>{icon("x")}</button>
                            </Show>
                        </div>
                        <section class="content" on:click=move |ev| {
                            // A click on the empty space clears the selection.
                            if ev.target() == ev.current_target() {
                                selected.set(Vec::new());
                            }
                        }>
                            {move || match listing.get() {
                                None => loading().into_any(),
                                Some(l) if l.entries.is_empty() => if searching.get() {
                                    empty("search", t("Bir şey bulunamadı", "Nothing found")).into_any()
                                } else {
                                    empty("folder", t("Bu klasör boş", "This folder is empty")).into_any()
                                },
                                Some(_) if view_mode.get() == View::Grid => view! { <div class="grid">{tiles}</div> }.into_any(),
                                Some(_) => view! {
                                    <table class="list">
                                        <thead>
                                            <tr>
                                                {sort_header(t("Ad", "Name"), Sort::Name, "")}
                                                {sort_header(t("Boyut", "Size"), Sort::Size, "num")}
                                                {sort_header(t("Değiştirilme", "Modified"), Sort::Modified, "num")}
                                            </tr>
                                        </thead>
                                        <tbody>{rows}</tbody>
                                    </table>
                                }.into_any(),
                            }}
                            <Show when=move || listing.get().is_some_and(|l| l.truncated)>
                                <p class="hint note">{t("Bu klasörde çok fazla dosya var, ilk 3000 tanesi gösteriliyor.", "This folder has too many files; the first 3000 are shown.")}</p>
                            </Show>
                        </section>
                    }
                >
                    <div class="actions">
                        <button prop:disabled=move || trash_selected.get().is_empty() on:click=move |_| restore()>{icon("undo")}{t("Geri yükle", "Restore")}</button>
                        <span class="spacer"></span>
                        <button class="danger" class:armed=move || empty_armed.get() prop:disabled=move || trashed.get().is_empty()
                            on:click=move |_| empty_trash()>
                            {icon("trash")}
                            {move || if empty_armed.get() { t("Hepsi kalıcı olarak silinsin mi?", "Delete everything for good?") } else { t("Çöpü boşalt", "Empty trash") }}
                        </button>
                    </div>
                    <section class="content">{trash_view}</section>
                </Show>
                <Show when=move || preview.get().is_some()>
                    <aside class="preview">
                        <img src=move || preview.get().unwrap_or_default() alt="" />
                    </aside>
                </Show>
            </main>
            {move || menu.get().map(|m| {
                let style = format!("left: {}px; top: {}px", m.x, m.y);
                let one = selected.get_untracked().len() == 1;
                view! {
                    <div class="menu" style=style role="menu" on:click=move |_| menu.set(None)>
                        {if m.on_entry {
                            view! {
                                <button role="menuitem" prop:disabled=!one on:click=move |_| open_selected()>{icon("file")}{t("Aç", "Open")}<kbd>"Enter"</kbd></button>
                                <button role="menuitem" prop:disabled=!one on:click=move |_| rename()>{icon("pencil")}{t("Yeniden adlandır", "Rename")}<kbd>"F2"</kbd></button>
                                <hr />
                                <button role="menuitem" on:click=move |_| copy(false)>{icon("copy")}{t("Kopyala", "Copy")}<kbd>"Ctrl+C"</kbd></button>
                                <button role="menuitem" on:click=move |_| copy(true)>{icon("scissors")}{t("Kes", "Cut")}<kbd>"Ctrl+X"</kbd></button>
                                <hr />
                                <button role="menuitem" class="danger" on:click=move |_| trash()>{icon("trash")}{t("Çöpe at", "Move to trash")}<kbd>"Delete"</kbd></button>
                            }.into_any()
                        } else {
                            view! {
                                <button role="menuitem" prop:disabled=in_trash.get_untracked() on:click=move |_| new_folder()>{icon("folder-plus")}{t("Yeni klasör", "New folder")}</button>
                                <button role="menuitem" prop:disabled=clipboard.get_untracked().is_none() || in_trash.get_untracked()
                                    on:click=move |_| paste()>{icon("paste")}{t("Yapıştır", "Paste")}<kbd>"Ctrl+V"</kbd></button>
                                <hr />
                                <button role="menuitem" on:click=move |_| toggle_hidden()>{icon("eye")}
                                    {if hidden.get_untracked() { t("Gizli dosyaları sakla", "Hide hidden files") } else { t("Gizli dosyaları göster", "Show hidden files") }}
                                    <kbd>"Ctrl+H"</kbd></button>
                            }.into_any()
                        }}
                    </div>
                }
            })}
            <AskDialog ask on_answer=answered />
            <Toasts error set_error />
        </div>
    }
}
