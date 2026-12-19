//! First-run welcome page, step by step: keyboard, a new password on the
//! virtual machine images, the internet, and a privacy level, which is
//! applied through `browser.privacy`. Telemetry is off at every level via
//! policy.

use karakulak_browser::{call, get, object, t};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::prelude::*;

/// A setting left as `None` goes back to the Firefox default.
#[derive(Default)]
struct Level {
    tracking_protection: Option<&'static str>,
    cookies: Option<&'static str>,
    resist_fingerprinting: Option<bool>,
    webrtc: Option<bool>,
    password_saving: Option<bool>,
}

fn level(name: &str) -> Level {
    let strict = Level {
        tracking_protection: Some("always"),
        cookies: Some("reject_trackers_and_partition_foreign"),
        ..Level::default()
    };
    match name {
        "strict" => strict,
        "paranoid" => Level {
            resist_fingerprinting: Some(true),
            webrtc: Some(false),
            password_saving: Some(false),
            ..strict
        },
        _ => Level::default(),
    }
}

async fn set(setting: &str, value: Option<JsValue>) -> Result<(), String> {
    match value {
        Some(value) => call(&format!("privacy.{setting}.set"), &[object(&[("value", value)])]).await?,
        None => call(&format!("privacy.{setting}.clear"), &[object(&[])]).await?,
    };
    Ok(())
}

async fn apply(name: &'static str) -> Result<(), String> {
    let l = level(name);
    set("websites.trackingProtectionMode", l.tracking_protection.map(Into::into)).await?;
    set(
        "websites.cookieConfig",
        l.cookies.map(|b| object(&[("behavior", b.into())])),
    )
    .await?;
    set("websites.resistFingerprinting", l.resist_fingerprinting.map(Into::into)).await?;
    set("network.peerConnectionEnabled", l.webrtc.map(Into::into)).await?;
    set("services.passwordSavingEnabled", l.password_saving.map(Into::into)).await?;
    call("storage.local.set", &[object(&[("level", name.into())])]).await?;
    Ok(())
}

async fn chosen_level() -> Option<String> {
    let stored = call("storage.local.get", &["level".into()]).await.ok()?;
    get(&stored, "level").as_string()
}

/// Settings (panel extension) changes the level through background.js.
#[wasm_bindgen]
pub async fn set_level(name: String) -> Result<(), JsValue> {
    let name: &'static str = match name.as_str() {
        "standard" => "standard",
        "strict" => "strict",
        "paranoid" => "paranoid",
        _ => return Err("unknown level".into()),
    };
    apply(name).await.map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub async fn get_level() -> JsValue {
    chosen_level().await.map(JsValue::from).unwrap_or(JsValue::NULL)
}

/// Called by background.js on install and on every browser start.
#[wasm_bindgen]
pub async fn open_welcome_if_needed() -> Result<(), JsValue> {
    if chosen_level().await.is_none() {
        call("tabs.create", &[object(&[("url", "welcome.html".into())])]).await?;
    }
    Ok(())
}

/// (code, Turkish title, English title, Turkish text, English text)
const LEVELS: [(&str, &str, &str, &str, &str); 3] = [
    (
        "standard",
        "Standart",
        "Standard",
        "Firefox'un kendi ayarları. Her site sorunsuz çalışır.",
        "Firefox's own settings. Every site works.",
    ),
    (
        "strict",
        "Sıkı",
        "Strict",
        "İzleyiciler her yerde engellenir, çerezler sitelere göre ayrılır.",
        "Trackers are blocked everywhere, cookies are kept apart per site.",
    ),
    (
        "paranoid",
        "Paranoyak",
        "Paranoid",
        "Parmak izine karşı koruma açılır, WebRTC ve şifre kaydetme kapanır. Bazı siteler bozulabilir.",
        "Fingerprinting protection on, WebRTC and password saving off. Some sites may break.",
    ),
];

/// A karakulakd command; `Err` carries its error text.
async fn daemon(cmd: &str, args: &[(&str, JsValue)]) -> Result<JsValue, String> {
    let mut message = vec![("cmd", JsValue::from(cmd))];
    message.extend(args.iter().cloned());
    let reply = call("runtime.sendNativeMessage", &["karakulakd".into(), object(&message)]).await?;
    if get(&reply, "ok").as_bool() == Some(true) {
        Ok(get(&reply, "result"))
    } else {
        Err(get(&reply, "error").as_string().unwrap_or_default())
    }
}

fn icon(name: &'static str) -> impl IntoView {
    view! { <svg class="i" aria-hidden="true"><use_ href=format!("icons.svg#{name}") /></svg> }
}

const KEYBOARDS: [(&str, &str, &str); 6] = [
    ("tr", "", "Türkçe Q"),
    ("tr", "f", "Türkçe F"),
    ("us", "", "English (US)"),
    ("gb", "", "English (UK)"),
    ("de", "", "Deutsch"),
    ("fr", "", "Français"),
];

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Hello,
    Password,
    Network,
    Privacy,
    Done,
}

/// The password the virtual machine images come with; asked to change.
#[component]
fn NewPassword(done: impl Fn() + Copy + Send + Sync + 'static) -> impl IntoView {
    let new = RwSignal::new(String::new());
    let again = RwSignal::new(String::new());
    let show = RwSignal::new(false);
    let problem = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let (n, a) = (new.get_untracked(), again.get_untracked());
        if n.chars().count() < 4 {
            problem.set(t("En az 4 karakter.", "At least 4 characters.").into());
            return;
        }
        if n != a {
            problem.set(t("İki şifre aynı değil.", "The two passwords differ.").into());
            return;
        }
        busy.set(true);
        spawn_local(async move {
            match daemon("change-password", &[("old", "karakulak".into()), ("new", n.into())]).await {
                Ok(_) => done(),
                Err(e) => problem.set(e),
            }
            busy.set(false);
        });
    };
    let kind = move || if show.get() { "text" } else { "password" };
    view! {
        <form class="card" on:submit=submit>
            <p>{t(
                "Bu sanal makinenin şifresi herkesin bildiği \"karakulak\". Sadece senin bileceğin bir şifre seç: kilit ekranında ve yönetici işlerinde sorulur.",
                "This virtual machine's password is \"karakulak\", which everyone knows. Choose one only you know: the lock screen and admin tasks ask for it.",
            )}</p>
            <label>{t("Yeni şifre", "New password")}<input type=kind autofocus autocomplete="new-password" bind:value=new /></label>
            <label>{t("Yeni şifre (tekrar)", "New password (again)")}<input type=kind autocomplete="new-password" bind:value=again /></label>
            <label class="inline"><input type="checkbox" bind:checked=show />{t("Şifreyi göster", "Show password")}</label>
            <p class="problem" role="alert">{problem}</p>
            <div class="buttons">
                <span></span>
                <button type="submit" class="primary" prop:disabled=move || busy.get()>{t("Şifreyi değiştir", "Change password")}{icon("chevron-right")}</button>
            </div>
        </form>
    }
}

#[component]
fn Welcome() -> impl IntoView {
    let step = RwSignal::new(Step::Hello);
    let (chosen, set_chosen) = signal(None::<String>);
    let (status, set_status) = signal(String::new());
    spawn_local(async move { set_chosen.set(chosen_level().await) });

    // The image's known password comes first, when there is one.
    let default_password = RwSignal::new(false);
    spawn_local(async move {
        if let Ok(account) = daemon("account", &[]).await {
            default_password.set(get(&account, "default_password").as_bool() == Some(true));
        }
    });

    // Keyboard: the first layout, changed right away.
    let keyboard = RwSignal::new(None::<usize>);
    spawn_local(async move {
        if let Ok(regional) = daemon("regional", &[]).await {
            let layout = get(&regional, "layout").as_string().unwrap_or_default();
            let variant = get(&regional, "variant").as_string().unwrap_or_default();
            let first = (layout.split(',').next().unwrap_or(""), variant.split(',').next().unwrap_or(""));
            keyboard.set(KEYBOARDS.iter().position(|(l, v, _)| (*l, *v) == first));
        }
    });
    let set_keyboard = move |ev: leptos::ev::Event| {
        let Some(i) = event_target_value(&ev).parse::<usize>().ok() else { return };
        let (layout, variant, _) = KEYBOARDS[i];
        keyboard.set(Some(i));
        spawn_local(async move {
            let _ = daemon("set-keyboard", &[("layout", layout.into()), ("variant", variant.into())]).await;
        });
    };

    // Online: checked every few seconds on the network step.
    let online = RwSignal::new(false);
    let check_online = move || online.set(get(&get(&window(), "navigator"), "onLine").as_bool() == Some(true));
    check_online();
    set_interval(check_online, std::time::Duration::from_secs(2));

    let next = move || {
        step.update(|s| {
            *s = match *s {
                Step::Hello if default_password.get_untracked() => Step::Password,
                Step::Hello | Step::Password => Step::Network,
                Step::Network => Step::Privacy,
                _ => Step::Done,
            }
        })
    };
    let back = move || {
        step.update(|s| {
            *s = match *s {
                Step::Network if default_password.get_untracked() => Step::Password,
                Step::Password | Step::Network => Step::Hello,
                Step::Privacy => Step::Network,
                Step::Done => Step::Privacy,
                Step::Hello => Step::Hello,
            }
        })
    };

    let levels = LEVELS.map(|(name, title_tr, title_en, text_tr, text_en)| {
        let (title, text) = (t(title_tr, title_en), t(text_tr, text_en));
        let click = move |_| {
            spawn_local(async move {
                match apply(name).await {
                    Ok(()) => {
                        set_chosen.set(Some(name.to_string()));
                        set_status.set(String::new());
                    }
                    Err(e) => set_status.set(format!("{}: {e}", t("Ayar uygulanamadı", "Could not apply the setting"))),
                }
            })
        };
        view! {
            <button
                class="level"
                role="radio"
                aria-checked=move || (chosen.get().as_deref() == Some(name)).to_string()
                on:click=click
            >
                <span class="radio"></span>
                <span>
                    <strong>{title}</strong>
                    <small>{text}</small>
                </span>
            </button>
        }
    });

    let dots = move || {
        let order: Vec<Step> = if default_password.get() {
            vec![Step::Hello, Step::Password, Step::Network, Step::Privacy, Step::Done]
        } else {
            vec![Step::Hello, Step::Network, Step::Privacy, Step::Done]
        };
        let now = order.iter().position(|s| *s == step.get()).unwrap_or(0);
        (0..order.len()).map(|i| view! { <span class:on=i <= now></span> }).collect_view()
    };

    view! {
        <main>
            <div class="dots" aria-hidden="true">{dots}</div>
            <section class="step" class:hidden=move || step.get() != Step::Hello>
                <img class="logo" src="logo.svg" alt="" />
                <h1>{t("Karakulak'a hoş geldin", "Welcome to Karakulak")}</h1>
                <p class="lead">{t(
                    "Her şey tarayıcıda: siteler, dosyalar, ayarlar. Bir dakikada hazırlayalım.",
                    "Everything is in the browser: websites, files, settings. Let's get ready in a minute.",
                )}</p>
                <div class="card">
                    <label>
                        {t("Klavyen", "Your keyboard")}
                        <select on:change=set_keyboard>
                            <option value="" disabled selected=move || keyboard.get().is_none()>"—"</option>
                            {KEYBOARDS.iter().enumerate().map(|(i, (_, _, name))| {
                                view! { <option value=i.to_string() selected=move || keyboard.get() == Some(i)>{*name}</option> }
                            }).collect_view()}
                        </select>
                    </label>
                    <p class="hint">{t("Dil ve saat dilimi Ayarlar → Klavye ve dil'de.", "Language and time zone are in Settings → Keyboard and language.")}</p>
                </div>
                <div class="buttons">
                    <span></span>
                    <button class="primary" autofocus on:click=move |_| next()>{t("Başla", "Start")}{icon("chevron-right")}</button>
                </div>
            </section>
            <section class="step" class:hidden=move || step.get() != Step::Password>
                <h1>{t("Kendi şifreni seç", "Choose your own password")}</h1>
                <NewPassword done=next />
            </section>
            <section class="step" class:hidden=move || step.get() != Step::Network>
                <h1>{t("İnternet", "Internet")}</h1>
                <div class="card status-card" class:ok=move || online.get()>
                    {move || if online.get() {
                        view! { {icon("check")}<span>{t("Bağlısın.", "You are connected.")}</span> }.into_any()
                    } else {
                        view! {
                            {icon("wifi")}
                            <span>{t(
                                "Wi-Fi için sağ üstteki Karakulak simgesine tıkla, Wi-Fi'nin yanındaki oktan ağını seç.",
                                "For Wi-Fi, click the Karakulak icon at the top right, then pick your network from the arrow next to Wi-Fi.",
                            )}</span>
                        }.into_any()
                    }}
                </div>
                <p class="hint">{t("Kablolu bağlantı kendiliğinden çalışır.", "A cable connection works by itself.")}</p>
                <div class="buttons">
                    <button on:click=move |_| back()>{t("Geri", "Back")}</button>
                    <button class="primary" on:click=move |_| next()>
                        {move || if online.get() { t("İleri", "Next") } else { t("Şimdilik atla", "Skip for now") }}
                        {icon("chevron-right")}
                    </button>
                </div>
            </section>
            <section class="step" class:hidden=move || step.get() != Step::Privacy>
                <h1>{t("Gizlilik", "Privacy")}</h1>
                <p class="lead">{t("Ne kadar sıkı olsun? Sonra Ayarlar'dan değiştirebilirsin.", "How strict? You can change it later in Settings.")}</p>
                <div class="levels" role="radiogroup">{levels}</div>
                <p class="hint">{t("Telemetri her seviyede kapalı: Karakulak hiçbir şey göndermez.", "Telemetry is off at every level: Karakulak sends nothing.")}</p>
                <p class="problem" role="status">{status}</p>
                <div class="buttons">
                    <button on:click=move |_| back()>{t("Geri", "Back")}</button>
                    <button class="primary" prop:disabled=move || chosen.get().is_none() on:click=move |_| next()>{t("İleri", "Next")}{icon("chevron-right")}</button>
                </div>
            </section>
            <section class="step" class:hidden=move || step.get() != Step::Done>
                <div class="done-mark">{icon("check")}</div>
                <h1>{t("Hazırsın", "You are ready")}</h1>
                <ul class="tips">
                    <li>{icon("grid")}<span>{t("Sağ üstteki Karakulak simgesi: Wi-Fi, ses, pil, Dosyalar ve Ayarlar.", "The Karakulak icon at the top right: Wi-Fi, sound, battery, Files and Settings.")}</span></li>
                    <li>{icon("keyboard")}<span>{t("Super + / bütün klavye kısayollarını gösterir.", "Super + / shows every keyboard shortcut.")}</span></li>
                    <li>{icon("help")}<span>{t("Takılırsan Yardım sayfasına bak.", "If you get stuck, see the Help page.")}</span></li>
                </ul>
                <div class="buttons">
                    <button on:click=move |_| back()>{t("Geri", "Back")}</button>
                    <button class="primary" on:click=move |_| {
                        spawn_local(async move {
                            if let Ok(tab) = call("tabs.getCurrent", &[]).await {
                                let _ = call("tabs.remove", &[get(&tab, "id")]).await;
                            }
                        });
                    }>{t("Kullanmaya başla", "Start using it")}</button>
                </div>
            </section>
        </main>
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    // The same module also loads in the background page; only mount on the page.
    let path = window().location().pathname().unwrap_or_default();
    if path.ends_with("/welcome.html") {
        mount_to_body(Welcome);
    }
}
