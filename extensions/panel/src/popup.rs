//! The toolbar popup: clock and calendar, battery, quick settings (Wi-Fi,
//! Bluetooth, do not disturb, night light), sound and brightness, apps and
//! power. System actions go through karakulakd (see daemon/).

use std::time::Duration;

use karakulak_browser::{call, object, t, turkish};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use wasm_bindgen::prelude::*;

use crate::ui::{Toasts, icon, icon_dyn};
use crate::{
    Battery, Bluetooth, FoundDevice, Level, Network, Reply, Screen, Session, error_message, open_page, run, send,
    settings,
};

fn clock() -> (String, String) {
    let now = js_sys::Date::new_0();
    let time = now.to_locale_time_string_with_options(
        karakulak_browser::locale(),
        &object(&[
            ("hour", "2-digit".into()),
            ("minute", "2-digit".into()),
            ("hour12", crate::ui::hour12().into()),
        ]),
    );
    let date = now.to_locale_date_string(
        karakulak_browser::locale(),
        &object(&[("weekday", "long".into()), ("day", "numeric".into()), ("month", "long".into())]),
    );
    (time.into(), date.into())
}

/// "2 h 15 min" / "2 sa 15 dk".
fn duration_text(minutes: u64) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    match (h, turkish()) {
        (0, true) => format!("{m} dk"),
        (0, false) => format!("{m} min"),
        (_, true) => format!("{h} sa {m} dk"),
        (_, false) => format!("{h} h {m} min"),
    }
}

#[component]
fn BatteryStatus(on_error: WriteSignal<String>) -> impl IntoView {
    let battery = RwSignal::new(None::<Battery>);
    let refresh = move || run::<Battery>("battery", vec![], on_error, move |b| battery.set(b));
    refresh();
    set_interval(refresh, Duration::from_secs(30));
    move || {
        battery.get().map(|b| {
            let charging = matches!(b.status.as_deref(), Some("Charging") | Some("Full"));
            let percent = b.capacity.map(|c| if turkish() { format!("%{c}") } else { format!("{c}%") }).unwrap_or_default();
            let detail = match (b.status.as_deref(), b.minutes) {
                (Some("Discharging"), Some(m)) => format!("{} {}", duration_text(m), t("kaldı", "left")),
                (Some("Charging"), Some(m)) => format!("{} {}", t("Dolmasına", "Full in"), duration_text(m)),
                (Some("Charging"), None) => t("Şarj oluyor", "Charging").to_string(),
                (Some("Full"), _) => t("Dolu", "Full").to_string(),
                (Some("Not charging"), _) => t("Prize takılı", "Plugged in").to_string(),
                _ => String::new(),
            };
            let low = b.capacity.is_some_and(|c| c <= 15) && !charging;
            view! {
                <div class="battery" class:low=low>
                    {icon(if charging { "battery-charging" } else { "battery" })}
                    <span>{percent}</span>
                    <small>{detail}</small>
                </div>
            }
        })
    }
}

/// The month around today, Monday first.
#[component]
fn Calendar() -> impl IntoView {
    let today = js_sys::Date::new_0();
    let (year, month, day) = (today.get_full_year() as i32, today.get_month() as i32, today.get_date() as i32);
    let shown = RwSignal::new((year, month));
    let step = move |by: i32| {
        shown.update(|(y, m)| {
            let total = *y * 12 + *m + by;
            *y = total.div_euclid(12);
            *m = total.rem_euclid(12);
        })
    };
    let title = move || {
        let (y, m) = shown.get();
        let date = js_sys::Date::new_with_year_month_day(y as u32, m, 1);
        String::from(date.to_locale_date_string(
            karakulak_browser::locale(),
            &object(&[("month", "long".into()), ("year", "numeric".into())]),
        ))
    };
    // Mon..Sun names from 2024-01-01, a Monday.
    let weekdays = (0..7)
        .map(|i| {
            let date = js_sys::Date::new_with_year_month_day(2024, 0, 1 + i);
            String::from(date.to_locale_date_string(karakulak_browser::locale(), &object(&[("weekday", "narrow".into())])))
        })
        .map(|name| view! { <span class="weekday">{name}</span> })
        .collect_view();
    let days = move || {
        let (y, m) = shown.get();
        let first = js_sys::Date::new_with_year_month_day(y as u32, m, 1);
        let lead = (first.get_day() + 6) % 7;
        let count = js_sys::Date::new_with_year_month_day(y as u32, m + 1, 0).get_date();
        (0..lead)
            .map(|_| view! { <span></span> }.into_any())
            .chain((1..=count).map(|d| {
                let is_today = (y, m, d as i32) == (year, month, day);
                view! { <span class="day" class:today=is_today>{d}</span> }.into_any()
            }))
            .collect_view()
    };
    view! {
        <section class="calendar">
            <header>
                <button class="ghost icon-button" title=t("Önceki ay", "Previous month") on:click=move |_| step(-1)>{icon("chevron-left")}</button>
                <strong>{title}</strong>
                <button class="ghost icon-button" title=t("Sonraki ay", "Next month") on:click=move |_| step(1)>{icon("chevron-right")}</button>
            </header>
            <div class="month">{weekdays}{days}</div>
        </section>
    }
}

/// Which list under the tiles is open.
#[derive(Clone, Copy, PartialEq)]
enum Open {
    Nothing,
    Wifi,
    Bluetooth,
}

#[derive(Clone, Deserialize)]
struct Radio {
    enabled: bool,
}

#[derive(Clone, Deserialize)]
struct Night {
    mode: String,
}

/// A quick setting: the main part switches it, the arrow (if any) opens its list.
fn tile(
    name: &'static str,
    icon_name: impl Fn() -> &'static str + Send + Sync + 'static,
    on: impl Fn() -> bool + Send + Sync + Copy + 'static,
    detail: impl Fn() -> String + Send + Sync + 'static,
    toggle: impl Fn() + Send + Sync + 'static,
    more: Option<(Open, RwSignal<Open>)>,
) -> impl IntoView {
    view! {
        <div class="tile" class:on=on>
            <button class="tile-main" aria-pressed=move || on().to_string() on:click=move |_| toggle()>
                {icon_dyn(icon_name)}
                <span class="tile-text">
                    <strong>{name}</strong>
                    <small>{detail}</small>
                </span>
            </button>
            {more.map(|(which, open)| {
                view! {
                    <button
                        class="tile-more"
                        title=t("Ayrıntılar", "Details")
                        aria-expanded=move || (open.get() == which).to_string()
                        on:click=move |_| open.update(|o| *o = if *o == which { Open::Nothing } else { which })
                    >
                        {icon("chevron-right")}
                    </button>
                }
            })}
        </div>
    }
}

#[component]
fn Tiles(on_error: WriteSignal<String>, open: RwSignal<Open>) -> impl IntoView {
    let radio = RwSignal::new(None::<Radio>);
    let networks = RwSignal::new(Vec::<Network>::new());
    let bluetooth = RwSignal::new(None::<Bluetooth>);
    let night = RwSignal::new(None::<String>);
    let quiet = RwSignal::new(crate::ui::quiet());

    spawn_local(async move {
        if let Ok(r) = send::<Radio>("wifi-radio", &[]).await {
            radio.set(r);
        }
    });
    let refresh_networks = move || {
        spawn_local(async move {
            if let Ok(n) = send::<Vec<Network>>("wifi-list", &[]).await {
                networks.set(n.unwrap_or_default());
            }
        })
    };
    refresh_networks();
    set_interval(refresh_networks, Duration::from_secs(5));
    spawn_local(async move {
        if let Ok(b) = send::<Bluetooth>("bluetooth", &[]).await {
            bluetooth.set(b);
        }
    });
    spawn_local(async move {
        if let Ok(n) = send::<Night>("night-light", &[]).await {
            night.set(n.map(|n| n.mode));
        }
    });

    let wifi_on = move || radio.get().is_some_and(|r| r.enabled);
    let wifi_detail = move || {
        if !wifi_on() {
            return t("Kapalı", "Off").to_string();
        }
        networks
            .get()
            .into_iter()
            .find(|n| n.active)
            .map(|n| n.ssid)
            .unwrap_or_else(|| t("Bağlı değil", "Not connected").to_string())
    };
    let wifi_icon = move || {
        if !wifi_on() {
            return "wifi-off";
        }
        match networks.get().into_iter().find(|n| n.active).map(|n| n.signal) {
            Some(s) if s >= 70 => "wifi",
            Some(s) if s >= 45 => "wifi-3",
            Some(s) if s >= 20 => "wifi-2",
            Some(_) => "wifi-1",
            None => "wifi",
        }
    };
    let toggle_wifi = move || {
        let on = !wifi_on();
        run::<Radio>("set-wifi-radio", vec![("on", on.into())], on_error, move |r| {
            radio.set(r);
            refresh_networks();
        });
    };

    let bt_on = move || bluetooth.get().is_some_and(|b| b.powered);
    let bt_detail = move || match bluetooth.get() {
        Some(b) if b.powered => b
            .devices
            .iter()
            .find(|d| d.connected)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| t("Açık", "On").to_string()),
        _ => t("Kapalı", "Off").to_string(),
    };
    let toggle_bt = move || {
        let on = !bt_on();
        run::<Bluetooth>("bluetooth-power", vec![("on", on.into())], on_error, move |b| bluetooth.set(b));
    };

    let night_on = move || night.get().is_some_and(|m| m != "off");
    let toggle_night = move || {
        let mode = if night_on() { "off" } else { "on" };
        run::<Night>("night-light", vec![("mode", mode.into())], on_error, move |n| night.set(n.map(|n| n.mode)));
    };
    let night_detail = move || match night.get().as_deref() {
        Some("evening") => t("Akşamları", "In the evening").to_string(),
        Some("on") => t("Açık", "On").to_string(),
        _ => t("Kapalı", "Off").to_string(),
    };

    let toggle_quiet = move || {
        let on = !quiet.get_untracked();
        crate::ui::set_quiet(on);
        quiet.set(on);
    };

    view! {
        <section class="tiles">
            <Show when=move || radio.get().is_some()>
                {tile("Wi-Fi", wifi_icon, wifi_on, wifi_detail, toggle_wifi, Some((Open::Wifi, open)))}
            </Show>
            <Show when=move || bluetooth.get().is_some()>
                {tile("Bluetooth", || "bluetooth", bt_on, bt_detail, toggle_bt, Some((Open::Bluetooth, open)))}
            </Show>
            {tile(
                t("Rahatsız etme", "Do not disturb"),
                move || if quiet.get() { "bell-off" } else { "bell" },
                move || quiet.get(),
                move || if quiet.get() { t("Bildirimler sessiz", "Notifications quiet").to_string() } else { t("Kapalı", "Off").to_string() },
                toggle_quiet,
                None,
            )}
            <Show when=move || night.get().is_some()>
                {tile(t("Gece ışığı", "Night light"), || "sunset", night_on, night_detail, toggle_night, None)}
            </Show>
        </section>
        <Show when=move || open.get() == Open::Wifi && wifi_on()>
            <WifiList on_error networks refresh=refresh_networks />
        </Show>
        <Show when=move || open.get() == Open::Bluetooth && bt_on()>
            <BluetoothList on_error bluetooth />
        </Show>
    }
}

fn signal_icon(signal: u8) -> &'static str {
    match signal {
        70.. => "wifi",
        45.. => "wifi-3",
        20.. => "wifi-2",
        _ => "wifi-1",
    }
}

#[component]
fn WifiList(
    on_error: WriteSignal<String>,
    networks: RwSignal<Vec<Network>>,
    refresh: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let selected = RwSignal::new(None::<String>);
    let password = RwSignal::new(String::new());
    let show_password = RwSignal::new(false);
    let connecting = RwSignal::new(None::<String>);
    let failed = RwSignal::new(false);

    // Didn't connect: ask for the password, which replaces the saved one.
    let ask_password = move |ssid: String| {
        connecting.set(None);
        failed.set(true);
        selected.set(Some(ssid));
    };

    let connect = move |ssid: String| {
        let args = vec![("ssid", ssid.clone().into()), ("password", password.get().into())];
        password.set(String::new());
        selected.set(None);
        failed.set(false);
        connecting.set(Some(ssid.clone()));
        spawn_local(async move {
            if send::<()>("wifi-connect", &args).await.is_err() {
                ask_password(ssid);
                return;
            }
            // NetworkManager connects in the background; check after a moment.
            set_timeout(
                move || {
                    run::<Vec<Network>>("wifi-list", vec![], on_error, move |n| {
                        let n = n.unwrap_or_default();
                        let connected = n.iter().any(|net| net.ssid == ssid && net.active);
                        networks.set(n);
                        if connected {
                            connecting.set(None);
                            crate::ui::notice(t("Bağlandı", "Connected"));
                        } else {
                            ask_password(ssid);
                        }
                    })
                },
                Duration::from_secs(6),
            );
        });
    };
    let forget = move |ssid: String| {
        run::<Vec<Network>>("wifi-forget", vec![("ssid", ssid.into())], on_error, move |n| {
            networks.set(n.unwrap_or_default());
            refresh();
        });
    };

    view! {
        <section class="sheet" aria-label="Wi-Fi">
            <Show when=move || networks.get().is_empty()>
                <p class="hint sheet-empty">{t("Ağ aranıyor…", "Looking for networks…")}</p>
            </Show>
            <ul class="list">
                // Key on the state too, so a row redraws when it connects.
                <For each=move || networks.get() key=|n| (n.ssid.clone(), n.active, n.known, n.signal / 25) let:network>
                    {
                        let ssid = network.ssid.clone();
                        let is_selected = {
                            let ssid = ssid.clone();
                            move || selected.get().as_deref() == Some(ssid.as_str())
                        };
                        let status = {
                            let ssid = ssid.clone();
                            move || {
                                if network.active {
                                    t("Bağlı", "Connected").to_string()
                                } else if connecting.get().as_deref() == Some(ssid.as_str()) {
                                    t("Bağlanıyor…", "Connecting…").to_string()
                                } else if network.known {
                                    t("Kayıtlı", "Saved").to_string()
                                } else {
                                    String::new()
                                }
                            }
                        };
                        let pick = {
                            let ssid = ssid.clone();
                            move |_| {
                                if network.active {
                                    return;
                                }
                                if network.secure && !network.known {
                                    selected.update(|s| *s = if s.as_deref() == Some(ssid.as_str()) { None } else { Some(ssid.clone()) });
                                } else {
                                    connect(ssid.clone());
                                }
                            }
                        };
                        let forget_ssid = ssid.clone();
                        view! {
                            <li>
                                <div class="item" class:active=network.active>
                                    <button class="item-main" on:click=pick>
                                        {icon(signal_icon(network.signal))}
                                        <span class="name">{network.ssid.clone()}</span>
                                        {network.secure.then(|| view! { <span class="lock" title=t("Şifreli", "Secured")>{icon("lock")}</span> })}
                                        <small>{status}</small>
                                    </button>
                                    {network.known.then(|| view! {
                                        <button class="ghost icon-button" title=t("Bu ağı unut", "Forget this network")
                                            on:click=move |_| forget(forget_ssid.clone())>{icon("x")}</button>
                                    })}
                                </div>
                                <Show when=is_selected.clone()>
                                    <Show when=move || failed.get()>
                                        <p class="hint warn">{t("Bağlanamadı. Şifreyi kontrol et.", "Could not connect. Check the password.")}</p>
                                    </Show>
                                    <form class="password" on:submit={
                                        let ssid = ssid.clone();
                                        move |ev| {
                                            ev.prevent_default();
                                            connect(ssid.clone());
                                        }
                                    }>
                                        <input
                                            type=move || if show_password.get() { "text" } else { "password" }
                                            placeholder=t("Şifre", "Password")
                                            autofocus
                                            required
                                            bind:value=password
                                        />
                                        <button type="button" class="ghost icon-button"
                                            title=move || if show_password.get() { t("Gizle", "Hide") } else { t("Göster", "Show") }
                                            on:click=move |_| show_password.update(|s| *s = !*s)>
                                            {icon_dyn(move || if show_password.get() { "eye-off" } else { "eye" })}
                                        </button>
                                        <button type="submit" class="primary">{t("Bağlan", "Connect")}</button>
                                    </form>
                                </Show>
                            </li>
                        }
                    }
                </For>
            </ul>
        </section>
    }
}

/// Pairs over a long-lived native port, so the codes BlueZ asks for can be
/// shown while pairing runs; `done` gets the final reply.
fn pair_over_port(
    path: String,
    on_code: impl Fn(String) + 'static,
    done: impl FnOnce(Result<Option<Bluetooth>, String>) + 'static,
) {
    use std::{cell::RefCell, rc::Rc};
    use wasm_bindgen::{JsCast, prelude::Closure};
    let done = Rc::new(RefCell::new(Some(done)));
    spawn_local(async move {
        let port = match call("runtime.connectNative", &["karakulakd".into()]).await {
            Ok(port) => port,
            Err(e) => {
                if let Some(done) = done.borrow_mut().take() {
                    done(Err(e));
                }
                return;
            }
        };
        let port_for_reply = port.clone();
        let listener = Closure::<dyn FnMut(JsValue)>::new(move |msg: JsValue| {
            if karakulak_browser::get(&msg, "event").as_string().as_deref() == Some("bluetooth-code") {
                if let Some(c) = karakulak_browser::get(&msg, "code").as_string() {
                    on_code(c);
                }
                return;
            }
            let reply = serde_wasm_bindgen::from_value::<Reply<Bluetooth>>(msg)
                .map_err(|e| e.to_string())
                .and_then(|r| if r.ok { Ok(r.result) } else { Err(r.error.unwrap_or_default()) });
            if let Some(done) = done.borrow_mut().take() {
                done(reply);
            }
            if let Ok(disconnect) = karakulak_browser::get(&port_for_reply, "disconnect").dyn_into::<js_sys::Function>() {
                let _ = disconnect.call0(&port_for_reply);
            }
        });
        let on_message = karakulak_browser::get(&port, "onMessage");
        if let Ok(add) = karakulak_browser::get(&on_message, "addListener").dyn_into::<js_sys::Function>() {
            let _ = add.call1(&on_message, listener.as_ref());
        }
        listener.forget();
        if let Ok(post) = karakulak_browser::get(&port, "postMessage").dyn_into::<js_sys::Function>() {
            let _ = post.call1(&port, &object(&[("cmd", "bluetooth-pair".into()), ("path", path.into())]));
        }
    });
}

#[component]
fn BluetoothList(on_error: WriteSignal<String>, bluetooth: RwSignal<Option<Bluetooth>>) -> impl IntoView {
    let found = RwSignal::new(Vec::<FoundDevice>::new());
    let scanning = RwSignal::new(false);
    let pairing = RwSignal::new(None::<String>);
    // A code the device being paired wants typed or confirmed.
    let code = RwSignal::new(None::<String>);
    let update = move |b| bluetooth.set(b);

    let scan = move |_| {
        scanning.set(true);
        found.set(Vec::new());
        run::<Vec<FoundDevice>>("bluetooth-scan", vec![], on_error, move |f| {
            found.set(f.unwrap_or_default());
            scanning.set(false);
        });
    };

    let paired_devices = move || {
        bluetooth.get().map(|b| {
            b.devices
                .into_iter()
                .map(|device| {
                    let (cmd, label) = if device.connected {
                        ("bluetooth-disconnect", t("Bağlı", "Connected"))
                    } else {
                        ("bluetooth-connect", t("Bağlan", "Connect"))
                    };
                    let path = device.path.clone();
                    view! {
                        <li>
                            <div class="item" class:active=device.connected>
                                <button
                                    class="item-main"
                                    title=if device.connected { t("Bağlantıyı kes", "Disconnect") } else { t("Bağlan", "Connect") }
                                    on:click={move |_| run::<Bluetooth>(cmd, vec![("path", path.clone().into())], on_error, update)}
                                >
                                    {icon("bluetooth")}
                                    <span class="name">{device.name}</span>
                                    <small>{label}</small>
                                </button>
                            </div>
                        </li>
                    }
                })
                .collect_view()
        })
    };

    let new_devices = move || {
        found
            .get()
            .into_iter()
            .map(|device| {
                let path = device.path.clone();
                let is_pairing = {
                    let path = path.clone();
                    move || pairing.get().as_deref() == Some(path.as_str())
                };
                let pair = move |_| {
                    pairing.set(Some(path.clone()));
                    code.set(None);
                    let done_path = path.clone();
                    pair_over_port(path.clone(), move |c| code.set(Some(c)), move |result| {
                        match result {
                            Ok(b) => {
                                update(b);
                                crate::ui::notice(t("Eşleşti", "Paired"));
                            }
                            Err(e) => on_error.set(error_message(&e)),
                        }
                        found.update(|f| f.retain(|d| d.path != done_path));
                        pairing.set(None);
                        code.set(None);
                    });
                };
                view! {
                    <li>
                        <div class="item">
                            <button class="item-main" on:click=pair>
                                {icon("plus")}
                                <span class="name">{device.name}</span>
                                <small>{let is_pairing = is_pairing.clone(); move || if is_pairing() { t("Eşleştiriliyor…", "Pairing…") } else { t("Eşleştir", "Pair") }}</small>
                            </button>
                        </div>
                        <Show when={
                            let is_pairing = is_pairing.clone();
                            move || is_pairing() && code.get().is_some()
                        }>
                            <p class="hint code">
                                {move || {
                                    let c = code.get().unwrap_or_default();
                                    if turkish() {
                                        format!("Cihazda {c} yazıp Enter'a bas, ya da kodun aynı olduğunu onayla.")
                                    } else {
                                        format!("Type {c} on the device and press Enter, or confirm the code matches.")
                                    }
                                }}
                            </p>
                        </Show>
                    </li>
                }
            })
            .collect_view()
    };

    view! {
        <section class="sheet" aria-label="Bluetooth">
            <ul class="list">{paired_devices}{new_devices}</ul>
            <button class="ghost wide" prop:disabled=move || scanning.get() on:click=scan>
                {move || if scanning.get() {
                    view! { <span class="spinner small"></span>{t("Aranıyor…", "Searching…")} }.into_any()
                } else {
                    view! { {icon("search")}{t("Yeni cihaz ara", "Find new devices")} }.into_any()
                }}
            </button>
        </section>
    }
}

/// A 0-100 slider for a 0.0-1.0 level.
fn percent(level: f64) -> String {
    ((level * 100.0).round() as u32).to_string()
}

fn slider_level(ev: &leptos::ev::Event) -> JsValue {
    (event_target_value(ev).parse::<f64>().unwrap_or(0.0) / 100.0).into()
}

#[component]
fn Volume(on_error: WriteSignal<String>) -> impl IntoView {
    let volume = RwSignal::new(None::<Level>);
    run::<Level>("volume", vec![], on_error, move |v| volume.set(v));
    let devices = RwSignal::new(None::<settings::SoundDevices>);
    let update = move |d: Option<settings::SoundDevices>| {
        devices.set(d);
        run::<Level>("volume", vec![], on_error, move |v| volume.set(v));
    };
    run::<settings::SoundDevices>("sound-devices", vec![], on_error, move |d| devices.set(d));
    let output_select = move || {
        devices
            .get()
            .filter(|d| d.outputs.len() > 1)
            .map(|d| view! { <div class="device">{settings::device_select(d.outputs, "set-sound-output", on_error, update)}</div> })
    };

    move || {
        volume.get().map(|v| {
            view! {
                <div class="slider" class:muted=v.muted>
                    <button
                        class="ghost icon-button"
                        title=if v.muted { t("Sesi aç", "Unmute") } else { t("Sessize al", "Mute") }
                        on:click={move |_| run::<Level>("toggle-mute", vec![], on_error, move |v| volume.set(v))}
                    >
                        {icon(if v.muted { "volume-x" } else { "volume" })}
                    </button>
                    <input
                        type="range"
                        min="0"
                        max="100"
                        aria-label=t("Ses", "Volume")
                        prop:value=percent(v.level)
                        on:change=move |ev| {
                            let level = slider_level(&ev);
                            run::<Level>("set-volume", vec![("level", level)], on_error, move |v| volume.set(v))
                        }
                    />
                </div>
                {output_select}
            }
        })
    }
}

#[component]
fn Brightness(on_error: WriteSignal<String>) -> impl IntoView {
    let screens = RwSignal::new(Vec::<Screen>::new());
    let update = move |s: Option<Vec<Screen>>| screens.set(s.unwrap_or_default());
    run::<Vec<Screen>>("brightness", vec![], on_error, update);

    move || {
        let list = screens.get();
        let several = list.len() > 1;
        list.into_iter()
            .enumerate()
            .map(|(i, screen)| {
                let id = screen.id.clone();
                // "Screen 2" means more than "DEL U2720Q"; the model is in the tooltip.
                let label = if several { format!("{} {}", t("Ekran", "Screen"), i + 1) } else { t("Parlaklık", "Brightness").to_string() };
                view! {
                    <div class="slider" title=screen.name.clone()>
                        <span class="icon-button">{icon("sun")}</span>
                        <label class="slider-label">
                            {several.then(|| view! { <small>{label.clone()}</small> })}
                            <input
                                type="range"
                                min="0"
                                max="100"
                                aria-label=label
                                prop:value=percent(screen.level)
                                on:change=move |ev| {
                                    let args = vec![("id", id.clone().into()), ("level", slider_level(&ev))];
                                    run::<Vec<Screen>>("set-brightness", args, on_error, update)
                                }
                            />
                        </label>
                    </div>
                }
            })
            .collect_view()
    }
}

#[derive(Clone, Deserialize)]
struct PowerProfile {
    active: String,
    available: Vec<String>,
}

const POWER_PROFILES: [(&str, &str, &str); 3] = [
    ("power-saver", "Tasarruf", "Saver"),
    ("balanced", "Dengeli", "Balanced"),
    ("performance", "Performans", "Performance"),
];

#[component]
fn PowerMode(on_error: WriteSignal<String>) -> impl IntoView {
    let profile = RwSignal::new(None::<PowerProfile>);
    // Without power-profiles-daemon there are simply no buttons.
    spawn_local(async move {
        if let Ok(p) = send::<PowerProfile>("power-profile", &[]).await {
            profile.set(p);
        }
    });
    move || {
        profile.get().map(|p| {
            let buttons = POWER_PROFILES
                .iter()
                .filter(|(id, ..)| p.available.iter().any(|a| a == id))
                .map(|&(id, tr, en)| {
                    view! {
                        <button
                            aria-pressed=(p.active == id).to_string()
                            on:click={move |_| run::<PowerProfile>("set-power-profile", vec![("profile", id.into())], on_error, move |p| profile.set(p))}
                        >
                            {t(tr, en)}
                        </button>
                    }
                })
                .collect_view();
            view! { <section class="segmented" role="group" aria-label=t("Güç modu", "Power mode")>{buttons}</section> }
        })
    }
}

/// VPN switches; hidden until a VPN is added in Settings.
#[component]
fn Vpns(on_error: WriteSignal<String>) -> impl IntoView {
    use settings::Vpn;
    let vpns = RwSignal::new(Vec::<Vpn>::new());
    let update = move |v: Option<Vec<Vpn>>| vpns.set(v.unwrap_or_default());
    run::<Vec<Vpn>>("vpn-list", vec![], on_error, update);
    move || {
        vpns.get()
            .into_iter()
            .map(|vpn| {
                let id = vpn.id.clone();
                let active = vpn.active;
                view! {
                    <label class="switch-row">
                        {icon("vpn")}
                        <span>{vpn.name}</span>
                        <input
                            type="checkbox"
                            prop:checked=active
                            on:change={move |_| run::<Vec<Vpn>>("vpn-set", vec![("id", id.clone().into()), ("on", (!active).into())], on_error, update)}
                        />
                    </label>
                }
            })
            .collect_view()
    }
}

#[derive(Clone, Deserialize)]
struct Layouts {
    layouts: Vec<String>,
    current: usize,
}

/// Which keyboard layout is on, when there are two; a click switches.
#[component]
fn KeyboardLayout(on_error: WriteSignal<String>) -> impl IntoView {
    let layouts = RwSignal::new(None::<Layouts>);
    spawn_local(async move {
        if let Ok(l) = send::<Layouts>("keyboard-layout", &[]).await {
            layouts.set(l);
        }
    });
    move || {
        layouts.get().filter(|l| l.layouts.len() > 1).map(|l| {
            let name = l.layouts.get(l.current).cloned().unwrap_or_default().to_uppercase();
            view! {
                <button
                    class="ghost chip"
                    title=t("Klavye düzeni (Super+Boşluk)", "Keyboard layout (Super+Space)")
                    on:click={move |_| run::<Layouts>("next-layout", vec![], on_error, move |l| layouts.set(l))}
                >
                    {icon("keyboard")}{name}
                </button>
            }
        })
    }
}

fn app(icon_name: &'static str, label: &'static str, page: &'static str) -> impl IntoView {
    view! {
        <button class="app" on:click=move |_| open_page(page)>
            <span class="app-icon">{icon(icon_name)}</span>
            <span>{label}</span>
        </button>
    }
}

#[component]
pub fn Panel() -> impl IntoView {
    let (time, set_time) = signal(clock());
    let (error, set_error) = signal(String::new());
    let calendar = RwSignal::new(false);
    let open = RwSignal::new(Open::Nothing);
    // Restart and shut down ask once more.
    let confirm = RwSignal::new(None::<(&'static str, &'static str)>);

    set_interval(move || set_time.set(clock()), Duration::from_secs(1));
    // A guest session gets the basics only.
    let guest = RwSignal::new(false);
    let live = RwSignal::new(false);
    run::<Session>("session", vec![], set_error, move |s| {
        guest.set(s.as_ref().is_some_and(|s| s.guest));
        live.set(s.is_some_and(|s| s.live));
    });

    let power = move |icon_name: &'static str, label: &'static str, cmd: &'static str, ask: bool| {
        view! {
            <button
                class="ghost icon-button"
                title=label
                aria-label=label
                on:click=move |_| {
                    if ask {
                        confirm.set(Some((cmd, label)));
                    } else {
                        run::<()>(cmd, vec![], set_error, |_| {});
                    }
                }
            >
                {icon(icon_name)}
            </button>
        }
    };

    view! {
        <header class="top">
            <button class="when ghost" aria-expanded=move || calendar.get().to_string() title=t("Takvim", "Calendar")
                on:click=move |_| calendar.update(|c| *c = !*c)>
                <time class="clock">{move || time.get().0}</time>
                <span class="date">{move || time.get().1}</span>
            </button>
            <div class="status">
                <KeyboardLayout on_error=set_error />
                <BatteryStatus on_error=set_error />
            </div>
        </header>
        <Show when=move || calendar.get()>
            <Calendar />
        </Show>
        <Tiles on_error=set_error open />
        <section class="sliders">
            <Volume on_error=set_error />
            <Brightness on_error=set_error />
        </section>
        <Show when=move || !guest.get()>
            <PowerMode on_error=set_error />
            <Vpns on_error=set_error />
        </Show>
        <Show when=move || live.get()>
            <button class="primary wide install" on:click=move |_| open_page("install.html")>
                {icon("install")}{t("Karakulak'ı bu bilgisayara kur", "Install Karakulak on this computer")}
            </button>
        </Show>
        <Show
            when=move || !guest.get()
            fallback=move || view! {
                <button class="wide" on:click={move |_| run::<()>("guest-end", vec![], set_error, |_| {})}>
                    {icon("guest")}{t("Misafir oturumunu bitir", "End guest session")}
                </button>
            }
        >
            <nav class="apps">
                {app("folder", t("Dosyalar", "Files"), "files.html")}
                {app("terminal", "Terminal", "terminal.html")}
                {app("activity", t("Görevler", "Tasks"), "tasks.html")}
                {app("settings", t("Ayarlar", "Settings"), "settings.html")}
            </nav>
        </Show>
        <footer class="power">
            <Show when=move || !guest.get()>
                <button class="ghost chip" title=t("Başkası kısa süre kullanacaksa: iz bırakmaz", "For someone else, briefly: leaves no trace")
                    on:click={move |_| run::<()>("guest-start", vec![], set_error, |_| {})}>
                    {icon("guest")}{t("Misafir", "Guest")}
                </button>
            </Show>
            <span class="spacer"></span>
            {power("lock", t("Kilitle", "Lock"), "lock", false)}
            {power("sleep", t("Uyku", "Sleep"), "suspend", false)}
            {power("restart", t("Yeniden başlat", "Restart"), "reboot", true)}
            {power("power", t("Kapat", "Shut down"), "poweroff", true)}
        </footer>
        <Show when=move || confirm.get().is_some()>
            <div class="confirm" role="alertdialog">
                <span>{move || {
                    match confirm.get().map(|(cmd, _)| cmd) {
                        Some("reboot") => t("Bilgisayar yeniden başlatılsın mı?", "Restart the computer?"),
                        _ => t("Bilgisayar kapatılsın mı?", "Shut down the computer?"),
                    }
                }}</span>
                <button on:click=move |_| confirm.set(None)>{t("Vazgeç", "Cancel")}</button>
                <button class="danger primary" on:click=move |_| {
                    if let Some((cmd, _)) = confirm.get_untracked() {
                        confirm.set(None);
                        run::<()>(cmd, vec![], set_error, |_| {});
                    }
                }>{move || confirm.get().map(|(_, label)| label).unwrap_or_default()}</button>
            </div>
        </Show>
        <Toasts error set_error />
    }
}
