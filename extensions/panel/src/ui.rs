//! Pieces every page uses: icons from icons.svg, messages in the corner,
//! a small dialog, and the look preferences (theme.css reads them from
//! attributes on <html>, boot.js sets those before the first draw).

use std::time::Duration;

use karakulak_browser::{pref, set_pref, set_root_attribute, t};
use leptos::prelude::*;

/// An icon from icons.svg.
pub fn icon(name: &'static str) -> impl IntoView {
    view! {
        <svg class="i" aria-hidden="true">
            <use_ href=format!("icons.svg#{name}") />
        </svg>
    }
}

/// An icon that changes (Wi-Fi strength, mute...).
pub fn icon_dyn(name: impl Fn() -> &'static str + Send + Sync + 'static) -> impl IntoView {
    view! {
        <svg class="i" aria-hidden="true">
            <use_ href=move || format!("icons.svg#{}", name()) />
        </svg>
    }
}

thread_local! {
    static NOTICES: RwSignal<Vec<(u32, String)>> = RwSignal::new(Vec::new());
}

/// A short message in the corner ("Saved"), gone after a few seconds.
pub fn notice(text: impl Into<String>) {
    let notices = NOTICES.with(|n| *n);
    let id = notices.with_untracked(|n| n.iter().map(|(id, _)| id + 1).max().unwrap_or(0));
    notices.update(|n| n.push((id, text.into())));
    set_timeout(move || notices.update(|n| n.retain(|(i, _)| *i != id)), Duration::from_secs(4));
}

/// The corner messages: the page's error (until closed) and notices.
#[component]
pub fn Toasts(error: ReadSignal<String>, set_error: WriteSignal<String>) -> impl IntoView {
    let notices = NOTICES.with(|n| *n);
    view! {
        <div class="toasts" aria-live="polite">
            <Show when=move || !error.get().is_empty()>
                <div class="toast error" role="alert">
                    {icon("alert")}
                    <span>{move || error.get()}</span>
                    <button class="ghost" title=t("Kapat", "Close") on:click=move |_| set_error.set(String::new())>
                        {icon("x")}
                    </button>
                </div>
            </Show>
            <For each=move || notices.get() key=|(id, _)| *id let:notice>
                <div class="toast">{icon("check")}<span>{notice.1}</span></div>
            </For>
        </div>
    }
}

/// Nothing to show: an icon and a sentence.
pub fn empty(icon_name: &'static str, text: &'static str) -> impl IntoView {
    view! {
        <div class="empty">
            <svg class="i big" aria-hidden="true"><use_ href=format!("icons.svg#{icon_name}") /></svg>
            <p>{text}</p>
        </div>
    }
}

pub fn loading() -> impl IntoView {
    view! { <div class="empty"><div class="spinner" role="status" aria-label=t("Yükleniyor", "Loading")></div></div> }
}

/// Look preferences (theme, accent, text, motion), kept in localStorage and
/// mirrored to `data-*` attributes on <html> (see boot.js and theme.css).
pub fn look(key: &str) -> Option<String> {
    pref(&format!("karakulak-{key}"))
}

pub fn set_look(key: &str, value: Option<&str>) {
    set_pref(&format!("karakulak-{key}"), value);
    set_root_attribute(&format!("data-{key}"), value);
}

/// 24-hour clock unless Settings says otherwise.
pub fn hour12() -> bool {
    pref("karakulak-clock").as_deref() == Some("12")
}

/// Do not disturb: notifications stay quiet.
pub fn quiet() -> bool {
    pref("karakulak-quiet").as_deref() == Some("on")
}

pub fn set_quiet(on: bool) {
    set_pref("karakulak-quiet", on.then_some("on"));
}

/// A question over the page with a text field, instead of the browser's
/// prompt(): `ask` holds (question, value) while it is open.
#[component]
pub fn AskDialog(
    ask: RwSignal<Option<(&'static str, String)>>,
    on_answer: impl Fn(String) + Clone + Send + Sync + 'static,
) -> impl IntoView {
    let value = RwSignal::new(String::new());
    Effect::new(move || {
        if let Some((_, v)) = ask.get() {
            value.set(v);
        }
    });
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let text = value.get_untracked();
        ask.set(None);
        if !text.trim().is_empty() {
            on_answer(text.trim().to_string());
        }
    };
    view! {
        <Show when=move || ask.get().is_some()>
            <div class="dialog-backdrop" on:click=move |_| ask.set(None)>
                <form class="dialog" on:click=|ev| ev.stop_propagation() on:submit=submit.clone()
                    on:keydown=move |ev| if ev.key() == "Escape" { ask.set(None) }>
                    <h2>{move || ask.get().map(|(q, _)| q).unwrap_or_default()}</h2>
                    <input type="text" bind:value=value autofocus
                        on:focus=|ev| {
                            use leptos::wasm_bindgen::JsCast;
                            if let Some(input) = ev.target().and_then(|t| t.dyn_into::<leptos::web_sys::HtmlInputElement>().ok()) {
                                // The name without its extension is selected, as in other file managers.
                                let text = input.value();
                                let end = text.rfind('.').filter(|i| *i > 0).unwrap_or(text.len());
                                let _ = input.set_selection_range(0, text[..end].encode_utf16().count() as u32);
                            }
                        } />
                    <div class="actions">
                        <button type="button" on:click=move |_| ask.set(None)>{t("Vazgeç", "Cancel")}</button>
                        <button type="submit" class="primary">{t("Tamam", "OK")}</button>
                    </div>
                </form>
            </div>
        </Show>
    }
}
