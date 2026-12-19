//! New tab and home page (newtab.html): a greeting, clock, search, the most
//! visited sites with their icons, and the way to Files and Settings.

use std::time::Duration;

use karakulak_browser::{call, get, object, t};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::ui::icon;

#[derive(Clone)]
struct Site {
    url: String,
    title: String,
    favicon: Option<String>,
}

fn clock() -> (String, String) {
    let now = js_sys::Date::new_0();
    let time = now.to_locale_time_string_with_options(
        karakulak_browser::locale(),
        &object(&[("hour", "2-digit".into()), ("minute", "2-digit".into()), ("hour12", crate::ui::hour12().into())]),
    );
    let date = now.to_locale_date_string(
        karakulak_browser::locale(),
        &object(&[("weekday", "long".into()), ("day", "numeric".into()), ("month", "long".into())]),
    );
    (time.into(), date.into())
}

fn greeting() -> &'static str {
    match js_sys::Date::new_0().get_hours() {
        5..=11 => t("Günaydın", "Good morning"),
        12..=17 => t("İyi günler", "Good afternoon"),
        18..=22 => t("İyi akşamlar", "Good evening"),
        _ => t("İyi geceler", "Good night"),
    }
}

/// "www.example.com" from a URL, for tiles without a title.
fn host(url: &str) -> String {
    url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or(url).to_string()
}

#[component]
pub fn NewTab() -> impl IntoView {
    let (time, set_time) = signal(clock());
    set_interval(move || set_time.set(clock()), Duration::from_secs(1));

    let sites = RwSignal::new(Vec::<Site>::new());
    spawn_local(async move {
        let Ok(top) = call("topSites.get", &[object(&[("limit", 8.into()), ("includeFavicon", true.into())])]).await else {
            return;
        };
        let list = js_sys::Array::from(&top)
            .iter()
            .filter_map(|site| {
                let url = get(&site, "url").as_string()?;
                let title = get(&site, "title").as_string().filter(|t| !t.is_empty()).unwrap_or_else(|| host(&url));
                let favicon = get(&site, "favicon").as_string();
                Some(Site { url, title, favicon })
            })
            .collect();
        sites.set(list);
    });

    // On the live system: a way to the installer.
    let live = RwSignal::new(false);
    spawn_local(async move {
        if let Ok(Some(session)) = crate::send::<crate::Session>("session", &[]).await {
            live.set(session.live);
        }
    });

    let query = RwSignal::new(String::new());
    let search = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let text = query.get();
        if text.trim().is_empty() {
            return;
        }
        spawn_local(async move {
            let _ = call("search.query", &[object(&[("text", text.into()), ("disposition", "CURRENT_TAB".into())])]).await;
        });
    };

    view! {
        <main class="newtab">
            <p class="greeting">{greeting()}</p>
            <time>{move || time.get().0}</time>
            <p class="date">{move || time.get().1}</p>
            <form class="search-box" on:submit=search>
                <label class="search">
                    {icon("search")}
                    <input type="search" placeholder={t("Ara ya da adres yaz", "Search or type an address")} autofocus bind:value=query />
                </label>
            </form>
            <nav class="sites" aria-label=t("Sık ziyaret edilenler", "Most visited")>
                <For each=move || sites.get() key=|s| s.url.clone() let:site>
                    <a href=site.url.clone() title=site.url.clone()>
                        <span class="letter">
                            {match site.favicon.clone() {
                                Some(src) => view! { <img src=src alt="" width="28" height="28" /> }.into_any(),
                                None => site.title.chars().next().unwrap_or('?').to_uppercase().to_string().into_any(),
                            }}
                        </span>
                        <span class="title">{site.title.clone()}</span>
                    </a>
                </For>
            </nav>
            <nav class="shortcuts">
                <a href="files.html">{icon("folder")}{t("Dosyalar", "Files")}</a>
                <a href="settings.html">{icon("settings")}{t("Ayarlar", "Settings")}</a>
                <a href="help.html">{icon("help")}{t("Yardım", "Help")}</a>
            </nav>
            <Show when=move || live.get()>
                <a class="install button primary" href="install.html">{icon("install")}{t("Karakulak'ı bu bilgisayara kur", "Install Karakulak on this computer")}</a>
            </Show>
        </main>
    }
}
