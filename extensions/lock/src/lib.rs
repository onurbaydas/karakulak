//! Lock screen page, shown by the compositor in a kiosk Firefox while the
//! session is locked. The password goes to karakulakd, which hands it to the
//! compositor; the compositor checks it with PAM and unlocks. It warns
//! about Caps Lock, shakes on a wrong password and shows the battery.

use std::time::Duration;

use karakulak_browser::{call, get, object, t};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
struct Reply {
    ok: bool,
    error: Option<String>,
}

async fn unlock(password: String) -> Result<(), String> {
    let reply = call(
        "runtime.sendNativeMessage",
        &[
            "karakulakd".into(),
            object(&[("cmd", "unlock".into()), ("password", password.into())]),
        ],
    )
    .await?;
    let reply: Reply = serde_wasm_bindgen::from_value(reply).map_err(|e| e.to_string())?;
    if reply.ok {
        Ok(())
    } else {
        Err(reply.error.unwrap_or_default())
    }
}

/// Nothing but this page may be open in the lock browser.
async fn close_other_tabs() {
    let Ok(me) = call("tabs.getCurrent", &[]).await else {
        return;
    };
    let my_id = get(&me, "id");
    let Ok(tabs) = call("tabs.query", &[object(&[])]).await else {
        return;
    };
    for tab in js_sys::Array::from(&tabs).iter() {
        let id = get(&tab, "id");
        if id != my_id {
            let _ = call("tabs.remove", &[id]).await;
        }
    }
}

fn clock() -> (String, String) {
    let now = js_sys::Date::new_0();
    let time = now.to_locale_time_string_with_options(
        karakulak_browser::locale(),
        &object(&[("hour", "2-digit".into()), ("minute", "2-digit".into())]),
    );
    let date = now.to_locale_date_string(
        karakulak_browser::locale(),
        &object(&[("weekday", "long".into()), ("day", "numeric".into()), ("month", "long".into())]),
    );
    (time.into(), date.into())
}

fn icon(name: &'static str) -> impl IntoView {
    view! { <svg class="i" aria-hidden="true"><use_ href=format!("icons.svg#{name}") /></svg> }
}

/// "76%" and whether it is charging, if there is a battery.
async fn battery() -> Option<(String, bool)> {
    let reply = call("runtime.sendNativeMessage", &["karakulakd".into(), object(&[("cmd", "battery".into())])]).await.ok()?;
    let result = get(&reply, "result");
    let capacity = get(&result, "capacity").as_f64()?;
    let charging = matches!(get(&result, "status").as_string().as_deref(), Some("Charging" | "Full"));
    let text = if karakulak_browser::turkish() { format!("%{capacity:.0}") } else { format!("{capacity:.0}%") };
    Some((text, charging))
}

#[component]
fn Lock() -> impl IntoView {
    let caps = RwSignal::new(false);
    let shake = RwSignal::new(false);
    let show = RwSignal::new(false);
    let power = RwSignal::new(None::<(String, bool)>);
    let refresh_battery = move || spawn_local(async move { power.set(battery().await) });
    refresh_battery();
    set_interval(refresh_battery, Duration::from_secs(30));
    let check_caps = move |ev: leptos::ev::KeyboardEvent| caps.set(ev.get_modifier_state("CapsLock"));
    let (time, set_time) = signal(clock());
    let password = RwSignal::new(String::new());
    let (status, set_status) = signal(String::new());
    let (checking, set_checking) = signal(false);

    set_interval(
        move || {
            set_time.set(clock());
            spawn_local(close_other_tabs());
        },
        Duration::from_secs(1),
    );

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let entered = password.get();
        password.set(String::new());
        set_checking.set(true);
        set_status.set(String::new());
        spawn_local(async move {
            if let Err(e) = unlock(entered).await {
                set_status.set(if e == "wrong password" {
                    t("Şifre yanlış.", "Wrong password.").into()
                } else {
                    format!("{}: {e}", t("Hata", "Error"))
                });
                // A short shake, as a head shakes no.
                shake.set(true);
                set_timeout(move || shake.set(false), Duration::from_millis(400));
            }
            set_checking.set(false);
        });
    };

    view! {
        <main>
            <img class="logo" src="logo.svg" alt="" />
            <time>{move || time.get().0}</time>
            <p class="date">{move || time.get().1}</p>
            <form on:submit=submit class:shake=move || shake.get()>
                <span class="field">
                    {icon("lock")}
                    <input
                        type=move || if show.get() { "text" } else { "password" }
                        placeholder={t("Şifre", "Password")}
                        aria-label={t("Şifre", "Password")}
                        autofocus
                        required
                        prop:disabled=checking
                        bind:value=password
                        on:keydown=check_caps
                        on:keyup=check_caps
                    />
                    <button type="button" class="ghost icon-button"
                        title=move || if show.get() { t("Şifreyi gizle", "Hide password") } else { t("Şifreyi göster", "Show password") }
                        on:click=move |_| show.update(|s| *s = !*s)>
                        {move || if show.get() { icon("eye-off").into_any() } else { icon("eye").into_any() }}
                    </button>
                </span>
            </form>
            <p class="status" role="alert">{status}</p>
            <Show when=move || caps.get()>
                <p class="caps">{icon("alert")}{t("Büyük harf kilidi açık", "Caps Lock is on")}</p>
            </Show>
            {move || power.get().map(|(text, charging)| view! {
                <p class="power">{icon(if charging { "battery-charging" } else { "battery" })}{text}</p>
            })}
        </main>
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    mount_to_body(Lock);
}
