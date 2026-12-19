//! Settings page (settings.html): one section at a time, picked from the
//! menu on the left (or settings.html#section); the search box narrows the
//! menu down.

use leptos::prelude::*;
use serde::Deserialize;

use karakulak_browser::{call, object, t, turkish};
use leptos::task::spawn_local;

use crate::run;
use crate::ui::{Toasts, icon, look, notice, set_look};
use wasm_bindgen::JsCast;

#[derive(Clone, Deserialize)]
struct Screen {
    id: String,
    name: String,
    current: Option<(i32, i32, i32)>,
    scale: f64,
    modes: Vec<(i32, i32, i32)>,
}

fn mode_text((w, h, mhz): (i32, i32, i32)) -> String {
    format!("{w} × {h}, {} Hz", (mhz as f64 / 1000.0).round())
}

#[component]
fn ScreenSettings(screen: Screen, screens: RwSignal<Vec<Screen>>, on_error: WriteSignal<String>) -> impl IntoView {
    let id = screen.id.clone();
    let apply = move |mode: (i32, i32, i32), scale: f64| {
        let args = vec![
            ("id", id.clone().into()),
            ("width", mode.0.into()),
            ("height", mode.1.into()),
            ("refresh", mode.2.into()),
            ("scale", scale.into()),
        ];
        run::<Vec<Screen>>("set-screen", args, on_error, move |s| screens.set(s.unwrap_or_default()));
    };
    let current = screen.current.unwrap_or_default();
    let scale = screen.scale;
    let scales = [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0];
    let modes = screen.modes.clone();
    let apply_mode = apply.clone();

    let options = screen
        .modes
        .iter()
        .enumerate()
        .map(|(i, mode)| {
            view! { <option value=i.to_string() selected=*mode == current>{mode_text(*mode)}</option> }
        })
        .collect_view();

    view! {
        <section class="card">
            <h2>{screen.name}</h2>
            <label>
                {t("Çözünürlük", "Resolution")}
                <select on:change=move |ev| {
                    if let Some(mode) = event_target_value(&ev).parse::<usize>().ok().and_then(|i| modes.get(i)) {
                        apply_mode(*mode, scale);
                    }
                }>{options}</select>
            </label>
            <label>
                {t("Ölçek", "Scale")}
                <select on:change=move |ev| {
                    if let Ok(scale) = event_target_value(&ev).parse::<f64>() {
                        apply(current, scale);
                    }
                }>
                    {scales.map(|s| {
                        view! { <option value=s.to_string() selected=(s - scale).abs() < 0.01>{format!("%{}", (s * 100.0) as u32)}</option> }
                    })}
                </select>
            </label>
        </section>
    }
}

#[derive(Clone, Deserialize)]
struct Regional {
    language: String,
    layout: String,
    variant: String,
    timezone: String,
    timezones: Vec<String>,
}

#[derive(Clone, Deserialize)]
struct Updates {
    pending: u32,
    state: String,
}

#[derive(Clone, Deserialize)]
struct Firewall {
    on: bool,
}

const LANGUAGES: [(&str, &str); 2] = [("tr_TR.UTF-8", "Türkçe"), ("en_US.UTF-8", "English")];
const KEYBOARDS: [(&str, &str, &str); 6] = [
    ("tr", "", "Türkçe Q"),
    ("tr", "f", "Türkçe F"),
    ("us", "", "English (US)"),
    ("gb", "", "English (UK)"),
    ("de", "", "Deutsch"),
    ("fr", "", "Français"),
];
#[derive(Clone, Deserialize)]
pub struct SoundDevice {
    pub id: String,
    pub name: String,
    pub default: bool,
    pub level: f64,
}

#[derive(Clone, Deserialize)]
pub struct SoundDevices {
    pub outputs: Vec<SoundDevice>,
    pub inputs: Vec<SoundDevice>,
}

/// A `<select>` of sound devices; picking one makes it the default.
pub fn device_select(
    devices: Vec<SoundDevice>,
    cmd: &'static str,
    on_error: WriteSignal<String>,
    update: impl Fn(Option<SoundDevices>) + Copy + 'static,
) -> impl IntoView {
    view! {
        <select on:change=move |ev| {
            run::<SoundDevices>(cmd, vec![("id", event_target_value(&ev).into())], on_error, update);
        }>
            {devices
                .into_iter()
                .map(|d| view! { <option value=d.id.clone() selected=d.default>{d.name}</option> })
                .collect_view()}
        </select>
    }
}

#[component]
fn SoundSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let devices = RwSignal::new(None::<SoundDevices>);
    let update = move |d: Option<SoundDevices>| devices.set(d);
    run::<SoundDevices>("sound-devices", vec![], on_error, update);
    move || {
        devices.get().map(|d| {
            let mic_level = d.inputs.iter().find(|i| i.default).map_or(0.0, |i| i.level);
            view! {
                <section class="card">
                    <label>{t("Çıkış", "Output")} {device_select(d.outputs, "set-sound-output", on_error, update)}</label>
                    <label>{t("Mikrofon", "Microphone")} {device_select(d.inputs, "set-sound-input", on_error, update)}</label>
                    <label>
                        {t("Mikrofon seviyesi", "Microphone level")}
                        <input
                            type="range"
                            min="0"
                            max="100"
                            prop:value=((mic_level * 100.0).round() as u32).to_string()
                            on:change=move |ev| {
                                let level = event_target_value(&ev).parse::<f64>().unwrap_or(0.0) / 100.0;
                                run::<SoundDevices>("set-mic-level", vec![("level", level.into())], on_error, update);
                            }
                        />
                    </label>
                </section>
            }
        })
    }
}

#[derive(Clone, Deserialize)]
struct Backup {
    name: String,
    path: String,
}

#[derive(Clone, Deserialize)]
struct Disk {
    name: String,
    mounted: Option<String>,
}

#[derive(Clone, Deserialize)]
struct Saved {
    path: String,
}

#[derive(Clone, Deserialize)]
struct Place {
    path: String,
}

#[component]
fn BackupSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let backups = RwSignal::new(Vec::<Backup>::new());
    let disks = RwSignal::new(Vec::<Disk>::new());
    let home = RwSignal::new(None::<String>);
    let message = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let refresh = move || {
        run::<Vec<Backup>>("backups", vec![], on_error, move |b| backups.set(b.unwrap_or_default()));
        run::<Vec<Disk>>("usb-list", vec![], on_error, move |d| disks.set(d.unwrap_or_default()));
    };
    refresh();
    run::<Vec<Place>>("files-places", vec![], on_error, move |p| home.set(p.and_then(|p| p.first().map(|h| h.path.clone()))));

    let save_to = move |folder: String| {
        busy.set(true);
        message.set(t("Yedekleniyor…", "Backing up…").into());
        run::<Saved>("backup", vec![("folder", folder.into())], on_error, move |saved| {
            busy.set(false);
            message.set(saved.map(|s| format!("{} {}", t("Kaydedildi:", "Saved:"), s.path)).unwrap_or_default());
            refresh();
        });
    };
    let restore = move |path: String| {
        run::<()>("restore", vec![("path", path.into())], on_error, move |_| {
            message.set(
                t(
                    "Bir sonraki girişte geri yüklenecek ve şu anki profilin yerine geçecek.",
                    "It will be restored at the next login, replacing the current profile.",
                )
                .into(),
            )
        });
    };

    view! {
        <section class="card">
            <p class="hint">
                {t(
                    "Yer imleri, şifreler, geçmiş ve Karakulak ayarları tek dosyada.",
                    "Bookmarks, passwords, history and Karakulak settings in one file.",
                )}
            </p>
            {move || home.get().map(|path| {
                view! {
                    <label>
                        {t("Ev klasörüne yedekle", "Back up to the home folder")}
                        <button prop:disabled=move || busy.get() on:click=move |_| save_to(path.clone())>{t("Yedekle", "Back up")}</button>
                    </label>
                }
            })}
            {move || {
                disks.get()
                    .into_iter()
                    .filter_map(|d| d.mounted.map(|m| (d.name, m)))
                    .map(|(name, mount)| {
                        view! {
                            <label>
                                {format!("{} {name}", t("USB:", "USB:"))}
                                <button prop:disabled=move || busy.get() on:click=move |_| save_to(mount.clone())>{t("Yedekle", "Back up")}</button>
                            </label>
                        }
                    })
                    .collect_view()
            }}
            {move || {
                backups.get()
                    .into_iter()
                    .map(|b| {
                        let path = b.path.clone();
                        view! {
                            <label>
                                <span>{b.name} <small class="hint">{b.path.clone()}</small></span>
                                <button on:click=move |_| restore(path.clone())>{t("Geri yükle", "Restore")}</button>
                            </label>
                        }
                    })
                    .collect_view()
            }}
            <p class="hint">{message}</p>
        </section>
    }
}

#[derive(Clone, Deserialize)]
struct Accessibility {
    high_contrast: bool,
}

#[component]
fn AccessibilitySettings(on_error: WriteSignal<String>) -> impl IntoView {
    let a11y = RwSignal::new(None::<Accessibility>);
    run::<Accessibility>("accessibility", vec![], on_error, move |a| a11y.set(a));
    let screens = RwSignal::new(Vec::<Screen>::new());
    run::<Vec<Screen>>("screens", vec![], on_error, move |s| screens.set(s.unwrap_or_default()));

    // Larger text: the same scale on every screen.
    let set_text_size = move |ev: leptos::ev::Event| {
        let Ok(scale) = event_target_value(&ev).parse::<f64>() else { return };
        for screen in screens.get_untracked() {
            let (w, h, r) = screen.current.unwrap_or_default();
            let args = vec![
                ("id", screen.id.clone().into()),
                ("width", w.into()),
                ("height", h.into()),
                ("refresh", r.into()),
                ("scale", scale.into()),
            ];
            run::<Vec<Screen>>("set-screen", args, on_error, move |s| screens.set(s.unwrap_or_default()));
        }
    };
    let current_scale = move || screens.get().first().map_or(1.0, |s| s.scale);

    view! {
        <section class="card">
            <label>
                {t("Yazı ve simge boyutu", "Text and icon size")}
                <select on:change=set_text_size>
                    {[1.0, 1.25, 1.5, 2.0].map(|s| {
                        view! { <option value=s.to_string() selected=move || (current_scale() - s).abs() < 0.01>{format!("%{}", (s * 100.0) as u32)}</option> }
                    })}
                </select>
            </label>
            <label>
                <span>
                    {t("Karakulak sayfalarında yazı boyutu", "Text size on Karakulak's pages")}
                    <small class="hint">{t("Ayarlar, Dosyalar, panel... Siteler için Ctrl + artı.", "Settings, Files, the panel... For websites, Ctrl + plus.")}</small>
                </span>
                <select on:change=move |ev| {
                    let value = event_target_value(&ev);
                    set_look("text", (!value.is_empty()).then_some(value.as_str()));
                }>
                    {[("", "Normal", "Normal"), ("large", "Büyük", "Large"), ("larger", "Daha büyük", "Larger")].map(|(code, tr, en)| {
                        view! { <option value=code selected=look("text").unwrap_or_default() == code>{t(tr, en)}</option> }
                    })}
                </select>
            </label>
            <label>
                <span>
                    {t("Hareketi azalt", "Reduce motion")}
                    <small class="hint">{t("Kayan ve solan geçişler kapanır.", "Sliding and fading transitions stop.")}</small>
                </span>
                <input
                    type="checkbox"
                    prop:checked=look("motion").is_some()
                    on:change=move |ev| set_look("motion", event_target_checked(&ev).then_some("reduce"))
                />
            </label>
            <label>
                <span>
                    {t("Yüksek kontrast", "High contrast")}
                    <small class="hint">{t("Bir sonraki girişte uygulanır.", "Applies at the next login.")}</small>
                </span>
                <input
                    type="checkbox"
                    prop:checked=move || a11y.get().is_some_and(|a| a.high_contrast)
                    on:change=move |_| {
                        let on = !a11y.get_untracked().is_some_and(|a| a.high_contrast);
                        run::<Accessibility>("set-high-contrast", vec![("on", on.into())], on_error, move |a| a11y.set(a));
                    }
                />
            </label>
        </section>
    }
}

#[derive(Clone, Deserialize)]
struct Tor {
    on: bool,
    ready: bool,
}

/// Firefox's own proxy setting: Tor's SOCKS port, names resolved through Tor.
async fn set_firefox_proxy(tor: bool) -> Result<(), String> {
    if tor {
        let value = object(&[
            ("proxyType", "manual".into()),
            ("socks", "127.0.0.1:9050".into()),
            ("socksVersion", 5.into()),
            ("proxyDNS", true.into()),
        ]);
        call("proxy.settings.set", &[object(&[("value", value)])]).await?;
    } else {
        call("proxy.settings.clear", &[object(&[])]).await?;
    }
    Ok(())
}

#[component]
fn TorSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let tor = RwSignal::new(None::<Tor>);
    let refresh = move || run::<Tor>("tor", vec![], on_error, move |s| tor.set(s));
    refresh();
    // Tor takes a while to connect the first time.
    set_interval(
        move || {
            if tor.get_untracked().is_some_and(|s| s.on && !s.ready) {
                refresh();
            }
        },
        std::time::Duration::from_secs(3),
    );
    let toggle = move |_| {
        let on = !tor.get_untracked().is_some_and(|s| s.on);
        run::<Tor>("set-tor", vec![("on", on.into())], on_error, move |s| {
            tor.set(s);
            spawn_local(async move {
                if let Err(e) = set_firefox_proxy(on).await {
                    on_error.set(crate::error_message(&e));
                }
            });
        });
    };
    let status = move || match tor.get() {
        Some(s) if s.on && s.ready => t("Tor'a bağlı.", "Connected to Tor."),
        Some(s) if s.on => t("Tor'a bağlanıyor…", "Connecting to Tor…"),
        _ => t("Kapalı.", "Off."),
    };
    view! {
        <section class="card">
            <label>
                <span>{t("Tor ile gezin", "Browse through Tor")} <small class="hint">{status}</small></span>
                <input type="checkbox" prop:checked=move || tor.get().is_some_and(|s| s.on) on:change=toggle />
            </label>
            <p class="hint">
                {t(
                    "Firefox'un trafiği Tor ağından geçer, siteler gerçek adresini görmez. Tor Browser kadar anonim değildir: tarayıcının parmak izi yine ayırt edilebilir. En güçlü koruma için gizlilik seviyesini Paranoyak yap.",
                    "Firefox's traffic goes through the Tor network, so sites do not see your real address. It is not as anonymous as Tor Browser: the browser's fingerprint can still stand out. For the strongest protection, set the privacy level to Paranoid.",
                )}
            </p>
        </section>
    }
}

#[derive(Clone, Deserialize)]
pub struct Vpn {
    pub id: String,
    pub name: String,
    pub active: bool,
}

/// Reads the chosen file as text: `(file name, contents)`.
async fn read_chosen_file(ev: &leptos::ev::Event) -> Option<(String, String)> {
    use wasm_bindgen::JsCast;
    let input = ev.target()?;
    let file = js_sys::Reflect::get(&karakulak_browser::get(&input, "files"), &0.into()).ok()?;
    let name = karakulak_browser::get(&file, "name").as_string()?;
    let text: js_sys::Function = karakulak_browser::get(&file, "text").dyn_into().ok()?;
    let promise: js_sys::Promise = text.call0(&file).ok()?.dyn_into().ok()?;
    let contents = wasm_bindgen_futures::JsFuture::from(promise).await.ok()?.as_string()?;
    Some((name, contents))
}

#[component]
fn VpnSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let vpns = RwSignal::new(Vec::<Vpn>::new());
    let update = move |v: Option<Vec<Vpn>>| vpns.set(v.unwrap_or_default());
    run::<Vec<Vpn>>("vpn-list", vec![], on_error, update);
    let add = move |ev: leptos::ev::Event| {
        spawn_local(async move {
            if let Some((name, config)) = read_chosen_file(&ev).await {
                run::<Vec<Vpn>>("vpn-import", vec![("name", name.into()), ("config", config.into())], on_error, update);
            }
        });
    };
    view! {
        <section class="card">
            {move || {
                vpns.get()
                    .into_iter()
                    .map(|vpn| {
                        let id = vpn.id.clone();
                        view! {
                            <label>
                                <span>{vpn.name} <small class="hint">{if vpn.active { t("Bağlı", "Connected") } else { t("Kapalı", "Off") }}</small></span>
                                <button class="danger" on:click={move |_| run::<Vec<Vpn>>("vpn-remove", vec![("id", id.clone().into())], on_error, update)}>
                                    {t("Sil", "Remove")}
                                </button>
                            </label>
                        }
                    })
                    .collect_view()
            }}
            <label>
                {t("WireGuard dosyası ekle", "Add a WireGuard file")}
                <input type="file" accept=".conf" on:change=add />
            </label>
            <p class="hint">{t("VPN sağlayıcının (Mullvad, Proton...) verdiği .conf dosyasını seç. Panelden açıp kapatabilirsin.", "Choose the .conf file from your VPN provider (Mullvad, Proton...). Switch it on and off in the panel.")}</p>
        </section>
    }
}

#[derive(Clone, Deserialize)]
struct ScreenBrightness {
    id: String,
    name: String,
    method: String,
    software: bool,
}

#[component]
fn BrightnessSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let screens = RwSignal::new(Vec::<ScreenBrightness>::new());
    let update = move |s: Option<Vec<ScreenBrightness>>| screens.set(s.unwrap_or_default());
    run::<Vec<ScreenBrightness>>("brightness", vec![], on_error, update);
    move || {
        screens
            .get()
            .into_iter()
            .map(|screen| {
                let how = match screen.method.as_str() {
                    "backlight" => t("ekranın ışığı", "the screen's backlight"),
                    "ddc" => t("monitörün kendi ayarı", "the monitor's own setting"),
                    _ => t("görüntü karartılarak", "darkening the picture"),
                };
                let id = screen.id.clone();
                let software = screen.software;
                view! {
                    <section class="card">
                        <label>
                            <span>
                                {format!("{}: {}", screen.name, t("parlaklığı görüntüyle ayarla", "set brightness on the picture"))}
                                <small class="hint">
                                    {if turkish() {
                                        format!("Parlaklık tuşları ekranı değiştirmiyorsa aç. Şu an değişen: {how}.")
                                    } else {
                                        format!("Turn on if the brightness keys do not change this screen. Now changing: {how}.")
                                    }}
                                </small>
                            </span>
                            <input
                                type="checkbox"
                                prop:checked=software
                                on:change={move |_| {
                                    let args = vec![("id", id.clone().into()), ("on", (!software).into())];
                                    run::<Vec<ScreenBrightness>>("set-software-brightness", args, on_error, update)
                                }}
                            />
                        </label>
                    </section>
                }
            })
            .collect_view()
    }
}

#[derive(Clone, Deserialize)]
struct Night {
    mode: String,
}

const NIGHT: [(&str, &str, &str); 3] = [
    ("off", "Kapalı", "Off"),
    ("evening", "Akşamları (20:00 - 07:00)", "In the evening (20:00 - 07:00)"),
    ("on", "Her zaman", "Always"),
];

/// Recommended extensions: privacy-respecting, from addons.mozilla.org.
const EXTENSIONS: [(&str, &str, &str, &str); 5] = [
    ("uBlock Origin", "Reklam ve izleyici engelleyici", "Blocks ads and trackers", "https://addons.mozilla.org/firefox/addon/ublock-origin/"),
    ("Bitwarden", "Açık kaynak şifre yöneticisi", "Open source password manager", "https://addons.mozilla.org/firefox/addon/bitwarden-password-manager/"),
    ("Firefox Multi-Account Containers", "Siteleri birbirinden ayrı kutularda aç", "Keeps sites apart in separate containers", "https://addons.mozilla.org/firefox/addon/multi-account-containers/"),
    ("Dark Reader", "Her siteyi koyu temada göster", "Shows every site in a dark theme", "https://addons.mozilla.org/firefox/addon/darkreader/"),
    ("SponsorBlock", "YouTube videolarındaki sponsor kısımlarını atla", "Skips sponsored parts of YouTube videos", "https://addons.mozilla.org/firefox/addon/sponsorblock/"),
];

const PRIVACY: [(&str, &str, &str); 3] = [
    ("standard", "Standart", "Standard"),
    ("strict", "Sıkı", "Strict"),
    ("paranoid", "Paranoyak", "Paranoid"),
];

#[component]
fn RegionSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let regional = RwSignal::new(None::<Regional>);
    let update = move |r: Option<Regional>| regional.set(r);
    run::<Regional>("regional", vec![], on_error, update);

    move || {
        regional.get().map(|r| {
            // localed keeps two layouts comma separated: "tr,us" and "f,".
            let layouts: Vec<&str> = r.layout.split(',').collect();
            let variants: Vec<&str> = r.variant.split(',').collect();
            let keyboard = |i: usize| {
                let (layout, variant) = (layouts.get(i)?, variants.get(i).unwrap_or(&""));
                KEYBOARDS.iter().position(|(l, v, _)| l == layout && v == variant)
            };
            let (first, second) = (keyboard(0), keyboard(1));
            let set_keyboards = move |first: Option<usize>, second: Option<usize>| {
                let chosen: Vec<_> = [first, second].into_iter().flatten().filter_map(|i| KEYBOARDS.get(i)).collect();
                let layout = chosen.iter().map(|k| k.0).collect::<Vec<_>>().join(",");
                let variant = chosen.iter().map(|k| k.1).collect::<Vec<_>>().join(",");
                let args = vec![("layout", layout.into()), ("variant", variant.into())];
                run::<Regional>("set-keyboard", args, on_error, update);
            };
            view! {
                <section class="card">
                    <label>
                        {t("Dil", "Language")}
                        <select on:change=move |ev| {
                            let args = vec![("language", event_target_value(&ev).into())];
                            run::<Regional>("set-language", args, on_error, update);
                        }>
                            {LANGUAGES.map(|(code, name)| view! { <option value=code selected=r.language == code>{name}</option> })}
                        </select>
                    </label>
                    <p class="hint">{t("Dil değişikliği bir sonraki girişte uygulanır.", "A new language applies at the next login.")}</p>
                    <label>
                        {t("Klavye", "Keyboard")}
                        <select on:change=move |ev| {
                            set_keyboards(event_target_value(&ev).parse::<usize>().ok(), second);
                        }>
                            {KEYBOARDS
                                .iter()
                                .enumerate()
                                .map(|(i, (_, _, name))| view! { <option value=i.to_string() selected=first == Some(i)>{*name}</option> })
                                .collect_view()}
                        </select>
                    </label>
                    <label>
                        {t("İkinci klavye (Super+Boşluk ile geçilir)", "Second keyboard (switch with Super+Space)")}
                        <select on:change=move |ev| {
                            set_keyboards(first, event_target_value(&ev).parse::<usize>().ok());
                        }>
                            <option value="" selected=second.is_none()>{t("Yok", "None")}</option>
                            {KEYBOARDS
                                .iter()
                                .enumerate()
                                .map(|(i, (_, _, name))| view! { <option value=i.to_string() selected=second == Some(i)>{*name}</option> })
                                .collect_view()}
                        </select>
                    </label>
                    <label>
                        {t("Saat dilimi", "Time zone")}
                        <select on:change=move |ev| {
                            let args = vec![("timezone", event_target_value(&ev).into())];
                            run::<Regional>("set-timezone", args, on_error, update);
                        }>
                            {r.timezones
                                .iter()
                                .map(|zone| view! { <option value=zone.clone() selected=*zone == r.timezone>{zone.clone()}</option> })
                                .collect_view()}
                        </select>
                    </label>
                </section>
            }
        })
    }
}

/// The level lives in the welcome extension, which applies it.
async fn privacy_message(message: wasm_bindgen::JsValue) -> Result<wasm_bindgen::JsValue, String> {
    call("runtime.sendMessage", &["welcome@karakulak".into(), message]).await
}

#[component]
fn PrivacySettings(on_error: WriteSignal<String>) -> impl IntoView {
    let level = RwSignal::new(None::<String>);
    spawn_local(async move {
        if let Ok(current) = privacy_message(object(&[("get", true.into())])).await {
            level.set(current.as_string());
        }
    });
    let change = move |ev: leptos::ev::Event| {
        let chosen = event_target_value(&ev);
        spawn_local(async move {
            match privacy_message(object(&[("level", chosen.clone().into())])).await {
                Ok(_) => level.set(Some(chosen)),
                Err(e) => on_error.set(crate::error_message(&e)),
            }
        });
    };
    view! {
        <section class="card">
            <label>
                {t("Gizlilik seviyesi", "Privacy level")}
                <select on:change=change>
                    {PRIVACY.map(|(code, tr, en)| {
                        view! { <option value=code selected=move || level.get().as_deref() == Some(code)>{t(tr, en)}</option> }
                    })}
                </select>
            </label>
            <p class="hint">
                {t(
                    "Standart: izleyiciler engellenir, siteler bozulmaz. Sıkı: daha az iz, bazı siteler düzgün çalışmayabilir. Paranoyak: en az iz, çoğu sitede giriş yapmak zorlaşır. Telemetri her seviyede kapalı.",
                    "Standard: trackers are blocked, sites keep working. Strict: fewer traces, some sites may break. Paranoid: the fewest traces, logging in gets harder on many sites. Telemetry is off at every level.",
                )}
            </p>
        </section>
    }
}

#[component]
fn SystemSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let updates = RwSignal::new(None::<Updates>);
    let firewall = RwSignal::new(None::<Firewall>);
    let refresh = move || run::<Updates>("updates", vec![], on_error, move |u| updates.set(u));
    refresh();
    run::<Firewall>("firewall", vec![], on_error, move |f| firewall.set(f));

    // While an update runs, check every few seconds.
    set_interval(
        move || {
            if updates.get_untracked().is_some_and(|u| u.state == "activating") {
                refresh();
            }
        },
        std::time::Duration::from_secs(3),
    );

    let update_text = move || match updates.get() {
        Some(u) if u.state == "activating" => t("Güncelleniyor…", "Updating…").to_string(),
        Some(u) if u.state == "failed" => t("Son güncelleme başarısız oldu.", "The last update failed.").to_string(),
        Some(u) if u.pending == 0 => t("Sistem güncel.", "The system is up to date.").to_string(),
        Some(u) => format!("{} {}", u.pending, t("güncelleme bekliyor.", "updates waiting.")),
        None => String::new(),
    };

    view! {
        <section class="card">
            <label>
                <span>t("Güncellemeler", "Updates") <small class="hint">{update_text}</small></span>
                <button
                    prop:disabled=move || updates.get().is_some_and(|u| u.state == "activating")
                    on:click={move |_| run::<Updates>("update-now", vec![], on_error, move |u| updates.set(u))}
                >
                    {t("Şimdi güncelle", "Update now")}
                </button>
            </label>
            <p class="hint">{t("Güvenlik güncellemeleri her gün kendiliğinden kurulur.", "Security updates install themselves every day.")}</p>
        </section>
        <section class="card">
            <label>
                {t("Güvenlik duvarı", "Firewall")}
                <input
                    type="checkbox"
                    prop:checked=move || firewall.get().is_some_and(|f| f.on)
                    on:change=move |_| {
                        let on = !firewall.get_untracked().is_some_and(|f| f.on);
                        run::<Firewall>("set-firewall", vec![("on", on.into())], on_error, move |f| firewall.set(f));
                    }
                />
            </label>
            <p class="hint">{t("Açıkken dışarıdan bu bilgisayara bağlantı kurulamaz. Kapatmak yeniden başlatana kadar geçerlidir.", "While on, nothing can connect to this computer from outside. Turning it off lasts until the next restart.")}</p>
        </section>
        <section class="card">
            <label>
                {t("Yazıcılar", "Printers")}
                <button on:click=move |_| {
                    spawn_local(async move {
                        let _ = call("tabs.create", &[object(&[("url", "http://localhost:631/".into())])]).await;
                    });
                }>{t("Yazıcı ayarlarını aç", "Open printer settings")}</button>
            </label>
            <p class="hint">{t("Ağdaki ve USB'deki çoğu yazıcı sürücü kurmadan çalışır.", "Most network and USB printers work without installing drivers.")}</p>
        </section>
    }
}

#[component]
fn NightLight(on_error: WriteSignal<String>) -> impl IntoView {
    let mode = RwSignal::new(None::<String>);
    run::<Night>("night-light", vec![], on_error, move |n| mode.set(n.map(|n| n.mode)));
    view! {
        <section class="card">
            <label>
                {t("Gece ışığı", "Night light")}
                <select on:change=move |ev| {
                    let args = vec![("mode", event_target_value(&ev).into())];
                    run::<Night>("night-light", args, on_error, move |n| mode.set(n.map(|n| n.mode)));
                }>
                    {NIGHT.map(|(code, tr, en)| {
                        view! { <option value=code selected=move || mode.get().as_deref() == Some(code)>{t(tr, en)}</option> }
                    })}
                </select>
            </label>
            <p class="hint">{t("Ekranı sarıya kaydırır, akşamları gözü daha az yorar.", "Shifts the screen towards yellow, easier on the eyes in the evening.")}</p>
        </section>
    }
}

#[component]
fn Extensions() -> impl IntoView {
    view! {
        <section class="card">
            {EXTENSIONS.map(|(name, about_tr, about_en, url)| {
                let about = t(about_tr, about_en);
                view! {
                    <label>
                        <span>{name} <small class="hint">{about}</small></span>
                        <button on:click=move |_| {
                            spawn_local(async move {
                                let _ = call("tabs.create", &[object(&[("url", url.into())])]).await;
                            });
                        }>{t("Firefox'a ekle", "Add to Firefox")}</button>
                    </label>
                }
            })}
            <p class="hint">{t("Mozilla'nın eklenti mağazasında açılır, kurmak için orada \"Firefox'a ekle\"ye bas.", "Opens in Mozilla's add-on store; press \"Add to Firefox\" there.")}</p>
        </section>
    }
}

/// Firefox's own colours for websites follow the theme chosen here.
async fn set_content_scheme(theme: &str) {
    let value = match theme {
        "light" => "light",
        "dark" => "dark",
        _ => "system",
    };
    let _ = call("browserSettings.overrideContentColorScheme.set", &[object(&[("value", value.into())])]).await;
}

const ACCENTS: [(&str, &str, &str, &str); 6] = [
    ("", "Turuncu", "Orange", "#b5651d"),
    ("blue", "Mavi", "Blue", "#2f6fdd"),
    ("green", "Yeşil", "Green", "#2e8559"),
    ("purple", "Mor", "Purple", "#7a4fcf"),
    ("pink", "Pembe", "Pink", "#c23f78"),
    ("slate", "Gri", "Grey", "#56657a"),
];

#[component]
fn AppearanceSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let theme = RwSignal::new(look("theme").unwrap_or_default());
    let accent = RwSignal::new(look("accent").unwrap_or_default());
    let clock = RwSignal::new(karakulak_browser::pref("karakulak-clock").unwrap_or_else(|| "24".into()));
    let pick_theme = move |value: &'static str| {
        theme.set(value.to_string());
        set_look("theme", (!value.is_empty()).then_some(value));
        spawn_local(set_content_scheme(value));
    };
    view! {
        <section class="card">
            <h2>{t("Tema", "Theme")}</h2>
            <div class="choices" role="radiogroup">
                {[("", "Sistemle aynı", "Same as system", "theme-auto"), ("light", "Açık", "Light", "theme-light"), ("dark", "Koyu", "Dark", "theme-dark")]
                    .map(|(code, tr, en, class)| view! {
                        <button class="choice" role="radio" aria-checked=move || (theme.get() == code).to_string() on:click=move |_| pick_theme(code)>
                            <span class=format!("swatch {class}")></span>
                            {t(tr, en)}
                        </button>
                    })}
            </div>
            <p class="hint">{t("Karakulak'ın sayfaları ve sitelerin koyu/açık görünümü buna uyar.", "Karakulak's pages and the light/dark look of websites follow this.")}</p>
        </section>
        <section class="card">
            <h2>{t("Vurgu rengi", "Accent colour")}</h2>
            <div class="accents" role="radiogroup">
                {ACCENTS.map(|(code, tr, en, colour)| view! {
                    <button
                        class="accent"
                        role="radio"
                        title=t(tr, en)
                        aria-label=t(tr, en)
                        aria-checked=move || (accent.get() == code).to_string()
                        style=format!("--swatch: {colour}")
                        on:click=move |_| {
                            accent.set(code.to_string());
                            set_look("accent", (!code.is_empty()).then_some(code));
                        }
                    >
                        <Show when=move || accent.get() == code>{icon("check")}</Show>
                    </button>
                })}
            </div>
        </section>
        <section class="card">
            <label>
                {t("Saat biçimi", "Clock")}
                <select on:change=move |ev| {
                    let value = event_target_value(&ev);
                    karakulak_browser::set_pref("karakulak-clock", (value == "12").then_some("12"));
                    clock.set(value);
                }>
                    <option value="24" selected=move || clock.get() != "12">"14:30"</option>
                    <option value="12" selected=move || clock.get() == "12">"2:30 PM"</option>
                </select>
            </label>
        </section>
        <NightLight on_error />
    }
}

#[derive(Clone, Copy, Deserialize)]
struct Pointer {
    speed: f64,
    natural: bool,
    tap: bool,
}

#[component]
fn PointerSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let pointer = RwSignal::new(None::<Pointer>);
    run::<Pointer>("pointer", vec![], on_error, move |p| pointer.set(p));
    let save = move |change: &dyn Fn(&mut Pointer)| {
        let Some(mut p) = pointer.get_untracked() else { return };
        change(&mut p);
        let args = vec![("speed", p.speed.into()), ("natural", p.natural.into()), ("tap", p.tap.into())];
        run::<Pointer>("set-pointer", args, on_error, move |p| pointer.set(p));
    };
    move || {
        pointer.get().map(|p| {
            view! {
                <section class="card">
                    <label>
                        {t("İmleç hızı", "Pointer speed")}
                        <span class="range-with-ends">
                            <small>{t("Yavaş", "Slow")}</small>
                            <input
                                type="range"
                                min="-100"
                                max="100"
                                step="10"
                                prop:value=((p.speed * 100.0).round() as i32).to_string()
                                on:change=move |ev| {
                                    let speed = event_target_value(&ev).parse::<f64>().unwrap_or(0.0) / 100.0;
                                    save(&|p| p.speed = speed)
                                }
                            />
                            <small>{t("Hızlı", "Fast")}</small>
                        </span>
                    </label>
                </section>
                <h2 class="group">{t("Dokunmatik yüzey", "Touchpad")}</h2>
                <section class="card">
                    <label>
                        <span>
                            {t("Dokunarak tıkla", "Tap to click")}
                            <small class="hint">{t("Hafif bir dokunuş tıklama sayılır.", "A light tap counts as a click.")}</small>
                        </span>
                        <input type="checkbox" prop:checked=p.tap on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            save(&|p| p.tap = on)
                        } />
                    </label>
                    <label>
                        <span>
                            {t("Doğal kaydırma", "Natural scrolling")}
                            <small class="hint">{t("Sayfa parmaklarla birlikte gider, telefondaki gibi.", "The page moves with your fingers, as on a phone.")}</small>
                        </span>
                        <input type="checkbox" prop:checked=p.natural on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            save(&|p| p.natural = on)
                        } />
                    </label>
                </section>
            }
        })
    }
}

#[derive(Clone, Deserialize)]
struct Account {
    encrypted: bool,
}

#[component]
fn AccountSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let account = RwSignal::new(None::<Account>);
    run::<Account>("account", vec![], on_error, move |a| account.set(a));
    let old = RwSignal::new(String::new());
    let new = RwSignal::new(String::new());
    let again = RwSignal::new(String::new());
    let show = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let problem = move || {
        let (n, a) = (new.get(), again.get());
        if n.is_empty() {
            None
        } else if n.chars().count() < 4 {
            Some(t("Yeni şifre en az 4 karakter olmalı.", "The new password needs at least 4 characters."))
        } else if !a.is_empty() && a != n {
            Some(t("İki yeni şifre aynı değil.", "The two new passwords differ."))
        } else {
            None
        }
    };
    let ready = move || !old.get().is_empty() && !new.get().is_empty() && new.get() == again.get() && problem().is_none();
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if !ready() {
            return;
        }
        busy.set(true);
        let args = vec![("old", old.get_untracked().into()), ("new", new.get_untracked().into())];
        spawn_local(async move {
            match crate::send::<()>("change-password", &args).await {
                Ok(_) => {
                    old.set(String::new());
                    new.set(String::new());
                    again.set(String::new());
                    notice(t("Şifre değişti", "Password changed"));
                }
                Err(e) => on_error.set(crate::error_message(&e)),
            }
            busy.set(false);
        });
    };
    let kind = move || if show.get() { "text" } else { "password" };
    view! {
        <form class="card" on:submit=submit>
            <h2>{t("Şifreyi değiştir", "Change password")}</h2>
            <p class="hint">
                {move || if account.get().is_some_and(|a| a.encrypted) {
                    t(
                        "Kilit ekranı, yönetici işleri ve diskin kilidi için aynı şifre: üçü birden değişir.",
                        "One password for the lock screen, admin tasks and the disk lock: all three change.",
                    )
                } else {
                    t("Kilit ekranı ve yönetici işleri için kullanılır.", "Used for the lock screen and admin tasks.")
                }}
            </p>
            <label>
                {t("Şu anki şifre", "Current password")}
                <input type=kind autocomplete="current-password" bind:value=old />
            </label>
            <label>
                {t("Yeni şifre", "New password")}
                <input type=kind autocomplete="new-password" bind:value=new />
            </label>
            <label>
                {t("Yeni şifre (tekrar)", "New password (again)")}
                <input type=kind autocomplete="new-password" bind:value=again />
            </label>
            <p class="hint warn">{move || problem().unwrap_or_default()}</p>
            <div class="row-end">
                <label class="inline">
                    <input type="checkbox" bind:checked=show />
                    {t("Şifreleri göster", "Show passwords")}
                </label>
                <button type="submit" class="primary" prop:disabled=move || !ready() || busy.get()>
                    {move || if busy.get() { t("Değiştiriliyor…", "Changing…") } else { t("Şifreyi değiştir", "Change password") }}
                </button>
            </div>
        </form>
        <Show when=move || account.get().is_some_and(|a| a.encrypted)>
            <section class="card">
                <p class="with-icon">{icon("shield")}{t("Disk şifreli: bilgisayar çalınsa bile dosyaların okunamaz.", "The disk is encrypted: your files cannot be read even if the computer is stolen.")}</p>
            </section>
        </Show>
    }
}

#[derive(Clone, Deserialize)]
struct Usage {
    used: u64,
    total: u64,
}

#[derive(Clone, Deserialize)]
struct About {
    version: String,
    system: Option<String>,
    kernel: Option<String>,
    computer: Option<String>,
    cpu: Option<String>,
    cores: Option<u32>,
    memory: Option<u64>,
    disk: Option<Usage>,
    firefox: Option<String>,
}

fn gb(bytes: u64) -> String {
    format!("{:.0} GB", bytes as f64 / 1e9)
}

#[component]
fn AboutSettings(on_error: WriteSignal<String>) -> impl IntoView {
    let about = RwSignal::new(None::<About>);
    run::<About>("about", vec![], on_error, move |a| about.set(a));
    let updates = RwSignal::new(None::<Updates>);
    run::<Updates>("updates", vec![], on_error, move |u| updates.set(u));
    let update_text = move || match updates.get() {
        Some(u) if u.state == "activating" => Some(t("Güncelleniyor…", "Updating…").to_string()),
        Some(u) if u.state == "failed" => Some(t("Son güncelleme başarısız oldu", "The last update failed").to_string()),
        Some(u) if u.pending == 0 => Some(t("Güncel", "Up to date").to_string()),
        Some(u) => Some(if turkish() { format!("{} güncelleme bekliyor", u.pending) } else { format!("{} updates waiting", u.pending) }),
        None => None,
    };
    let copy = move |_| {
        let Some(a) = about.get_untracked() else { return };
        let text = [
            Some(format!("Karakulak {}", a.version)),
            a.computer.clone(),
            a.cpu.clone(),
            a.memory.map(gb),
            a.system.clone(),
            a.kernel.map(|k| format!("Linux {k}")),
            a.firefox.map(|f| format!("Firefox {f}")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n");
        spawn_local(async move {
            let clipboard = karakulak_browser::get(&karakulak_browser::get(&window(), "navigator"), "clipboard");
            if let Ok(write) = karakulak_browser::get(&clipboard, "writeText").dyn_into::<js_sys::Function>()
                && let Ok(promise) = write.call1(&clipboard, &text.into())
                && let Ok(promise) = promise.dyn_into::<js_sys::Promise>()
            {
                let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                notice(t("Kopyalandı", "Copied"));
            }
        });
    };
    let row = |label: &'static str, value: Option<String>| {
        value.map(|v| view! { <tr><td>{label}</td><td>{v}</td></tr> })
    };
    move || {
        about.get().map(|a| {
            view! {
                <section class="card about">
                    <div class="about-head">
                        <img src="logo.svg" alt="" width="56" height="56" />
                        <div>
                            <h2>"Karakulak"</h2>
                            <p class="hint">{format!("{} {}", t("Sürüm", "Version"), a.version)}</p>
                        </div>
                    </div>
                    <table class="keys">
                        {row(t("Bilgisayar", "Computer"), a.computer.clone())}
                        {row(t("İşlemci", "Processor"), a.cpu.clone().map(|c| match a.cores {
                            Some(n) => format!("{c} ({n} {})", t("çekirdek", "cores")),
                            None => c,
                        }))}
                        {row(t("Bellek", "Memory"), a.memory.map(gb))}
                        {row(t("Disk", "Disk"), a.disk.clone().map(|d| if turkish() {
                            format!("{} / {} dolu", gb(d.used), gb(d.total))
                        } else {
                            format!("{} of {} used", gb(d.used), gb(d.total))
                        }))}
                        {row("Firefox", a.firefox.clone())}
                        {move || update_text().map(|text| view! {
                            <tr><td>{t("Güncellemeler", "Updates")}</td><td><a href="#system">{text}</a></td></tr>
                        })}
                        {row(t("Temel sistem", "Base system"), a.system.clone())}
                        {row(t("Çekirdek", "Kernel"), a.kernel.clone())}
                    </table>
                    <div class="row-end">
                        <button on:click=copy>{icon("copy")}{t("Bilgileri kopyala", "Copy details")}</button>
                        <a class="button" href="report.html">{icon("alert")}{t("Sorun bildir", "Report a problem")}</a>
                    </div>
                </section>
                <section class="card">
                    <p class="hint">
                        {t(
                            "Karakulak özgür yazılımdır (GPL-3.0). Kaynak kodu: ",
                            "Karakulak is free software (GPL-3.0). Source code: ",
                        )}
                        <a href="https://github.com/onurbaydas/karakulak" target="_blank">"github.com/onurbaydas/karakulak"</a>
                    </p>
                </section>
            }
        })
    }
}

/// The sections in the menu: id (also the #hash), icon, title, and words a
/// search should find them by.
const SECTIONS: [(&str, &str, &str, &str, &str); 12] = [
    ("appearance", "palette", "Görünüm", "Appearance", "tema koyu açık renk saat gece ışığı theme dark light colour color accent clock night"),
    ("screens", "monitor", "Ekranlar", "Screens", "çözünürlük ölçek parlaklık monitör resolution scale brightness monitor display"),
    ("sound", "volume", "Ses", "Sound", "hoparlör kulaklık mikrofon speaker headphones microphone audio"),
    ("pointer", "mouse", "Fare ve dokunmatik yüzey", "Mouse and touchpad", "imleç hız dokunarak tıkla kaydırma touchpad pointer speed tap scroll"),
    ("keyboard", "keyboard", "Klavye ve dil", "Keyboard and language", "dil klavye düzen saat dilimi türkçe language layout time zone region"),
    ("accessibility", "accessibility", "Erişilebilirlik", "Accessibility", "yazı boyutu büyük kontrast hareket text size large contrast motion"),
    ("privacy", "shield", "Gizlilik ve güvenlik", "Privacy and security", "gizlilik tor güvenlik duvarı izleyici privacy firewall tracker"),
    ("vpn", "vpn", "VPN", "VPN", "wireguard mullvad proton vpn"),
    ("account", "user", "Hesap", "Account", "şifre parola disk şifreleme password encryption"),
    ("backup", "backup", "Yedekleme", "Backup", "yedek geri yükle usb backup restore"),
    ("system", "settings", "Sistem", "System", "güncelleme yazıcı eklenti update printer extension add-on"),
    ("about", "info", "Hakkında", "About", "sürüm bilgisayar işlemci bellek version computer processor memory"),
];

fn section_from_hash() -> &'static str {
    let hash = window().location().hash().unwrap_or_default();
    let hash = hash.trim_start_matches('#');
    SECTIONS.iter().find(|s| s.0 == hash).map_or(SECTIONS[0].0, |s| s.0)
}

#[component]
pub fn Settings() -> impl IntoView {
    let (error, set_error) = signal(String::new());
    let section = RwSignal::new(section_from_hash());
    let query = RwSignal::new(String::new());
    let _hash = window_event_listener(leptos::ev::hashchange, move |_| section.set(section_from_hash()));
    let screens = RwSignal::new(Vec::<Screen>::new());
    run::<Vec<Screen>>("screens", vec![], set_error, move |s| screens.set(s.unwrap_or_default()));

    let matches = move |(_, _, tr, en, words): &(&str, &str, &str, &str, &str)| {
        let q = query.get().to_lowercase();
        q.is_empty() || [tr, en, words].iter().any(|w| w.to_lowercase().contains(q.trim()))
    };
    let pick = move |id: &'static str| {
        section.set(id);
        let _ = window().location().set_hash(id);
    };

    let title = move || SECTIONS.iter().find(|s| s.0 == section.get()).map(|s| t(s.2, s.3)).unwrap_or_default();
    let body = move || match section.get() {
        "appearance" => view! { <AppearanceSettings on_error=set_error /> }.into_any(),
        "screens" => view! {
            {move || {
                screens
                    .get()
                    .into_iter()
                    .map(|screen| view! { <ScreenSettings screen screens on_error=set_error /> })
                    .collect_view()
            }}
            <h2 class="group">{t("Parlaklık", "Brightness")}</h2>
            <BrightnessSettings on_error=set_error />
        }
        .into_any(),
        "sound" => view! { <SoundSettings on_error=set_error /> }.into_any(),
        "pointer" => view! { <PointerSettings on_error=set_error /> }.into_any(),
        "keyboard" => view! {
            <RegionSettings on_error=set_error />
            <p class="hint"><a href="shortcuts.html">{t("Klavye kısayolları (Super + /)", "Keyboard shortcuts (Super + /)")}</a></p>
        }
        .into_any(),
        "accessibility" => view! { <AccessibilitySettings on_error=set_error /> }.into_any(),
        "privacy" => view! {
            <PrivacySettings on_error=set_error />
            <h2 class="group">"Tor"</h2>
            <TorSettings on_error=set_error />
        }
        .into_any(),
        "vpn" => view! { <VpnSettings on_error=set_error /> }.into_any(),
        "account" => view! { <AccountSettings on_error=set_error /> }.into_any(),
        "backup" => view! { <BackupSettings on_error=set_error /> }.into_any(),
        "system" => view! {
            <SystemSettings on_error=set_error />
            <h2 class="group">{t("Önerilen eklentiler", "Recommended extensions")}</h2>
            <Extensions />
        }
        .into_any(),
        _ => view! { <AboutSettings on_error=set_error /> }.into_any(),
    };

    view! {
        <div class="settings">
            <nav class="sections" aria-label=t("Ayar bölümleri", "Settings sections")>
                <h1>{t("Ayarlar", "Settings")}</h1>
                <label class="search">
                    {icon("search")}
                    <input
                        type="search"
                        placeholder=t("Ayar ara", "Find a setting")
                        bind:value=query
                        on:keydown=move |ev| {
                            // Enter opens the first match.
                            if ev.key() == "Enter"
                                && let Some(first) = SECTIONS.iter().find(|s| matches(s))
                            {
                                pick(first.0);
                            }
                        }
                    />
                </label>
                {SECTIONS.map(|s| {
                    let (id, icon_name, tr, en, _) = s;
                    view! {
                        <Show when=move || matches(&s)>
                            <button class="ghost section" aria-current=move || (section.get() == id).then_some("page") on:click=move |_| pick(id)>
                                {icon(icon_name)}
                                <span>{t(tr, en)}</span>
                            </button>
                        </Show>
                    }
                })}
                <Show when=move || !SECTIONS.iter().any(&matches)>
                    <p class="hint nothing">{t("Bulunamadı", "Nothing found")}</p>
                </Show>
                <div class="links">
                    <a href="help.html">{icon("help")}{t("Yardım", "Help")}</a>
                </div>
            </nav>
            <main class="section-body">
                <h1>{title}</h1>
                {body}
            </main>
            <Toasts error set_error />
        </div>
    }
}
