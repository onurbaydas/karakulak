//! Installer page (install.html), on the live system: pick a disk (all of it,
//! or its free space next to other systems), a name and a password, and
//! whether to encrypt; karakulakd's root installer does the rest. Language,
//! keyboard and time zone are carried over from Settings.

use std::time::Duration;

use karakulak_browser::{t, turkish};
use leptos::prelude::*;
use serde::Deserialize;

use crate::ui::{Toasts, icon, icon_dyn};
use crate::{Battery, run};

/// karakulak-install refuses smaller disks.

#[derive(Clone, Deserialize)]
struct Disk {
    name: String,
    model: String,
    size: f64,
    /// The largest unpartitioned area.
    #[serde(default)]
    free: f64,
    usb: bool,
}

#[derive(Clone, Deserialize)]
struct Status {
    step: String,
    progress: f64,
    state: String,
    error: Option<String>,
}

#[derive(Clone, Deserialize)]
struct Info {
    live: bool,
    /// The smallest disk or free area the installer takes (bytes).
    min_size: f64,
    disks: Vec<Disk>,
    status: Option<Status>,
}

/// "Ayşe Yılmaz" -> "ayse": a valid user name from the first name.
fn user_name(full_name: &str) -> String {
    let name: String = full_name
        .split_whitespace()
        .next()
        .unwrap_or("")
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ç' => 'c',
            'ğ' => 'g',
            'ı' | 'i' => 'i',
            'ö' => 'o',
            'ş' => 's',
            'ü' => 'u',
            c => c,
        })
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        .collect();
    name.trim_start_matches(|c: char| c.is_ascii_digit()).to_string()
}

/// The same rule as karakulak-install: lowercase letters, digits and dashes,
/// starting with a letter.
fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// 0 (weak) to 3 (strong): length and kinds of characters.
fn strength(password: &str) -> u8 {
    let kinds = [
        password.chars().any(|c| c.is_lowercase()),
        password.chars().any(|c| c.is_uppercase()),
        password.chars().any(|c| c.is_ascii_digit()),
        password.chars().any(|c| !c.is_alphanumeric()),
    ]
    .iter()
    .filter(|k| **k)
    .count();
    let length = password.chars().count();
    match (length, kinds) {
        (0..=5, _) => 0,
        (6..=9, 0..=2) => 1,
        (6..=9, _) | (10..=13, 0..=2) => 2,
        _ => 3,
    }
}

const STEPS: [(&str, &str, &str); 4] = [
    ("partition", "Disk hazırlanıyor", "Preparing the disk"),
    ("copy", "Sistem kopyalanıyor", "Copying the system"),
    ("configure", "Ayarlar yapılıyor", "Setting up"),
    ("bootloader", "Açılış ayarlanıyor", "Setting up booting"),
];

fn step_text(step: &str) -> &'static str {
    match step {
        "partition" => t("Disk hazırlanıyor", "Preparing the disk"),
        "copy" => t("Sistem kopyalanıyor", "Copying the system"),
        "configure" => t("Ayarlar yapılıyor", "Setting up"),
        "bootloader" => t("Açılış ayarlanıyor", "Setting up booting"),
        _ => t("Başlıyor", "Starting"),
    }
}

#[component]
pub fn Install() -> impl IntoView {
    let (error, set_error) = signal(String::new());
    let info = RwSignal::new(None::<Info>);
    let refresh = move || run::<Info>("install-info", vec![], set_error, move |i| info.set(i));
    refresh();
    // Follows the installer while it runs.
    set_interval(
        move || {
            if info.get_untracked().and_then(|i| i.status).is_some_and(|s| s.state == "running") {
                refresh();
            }
        },
        Duration::from_secs(2),
    );

    // Copying takes minutes; an empty battery halfway leaves no working system.
    let on_battery = RwSignal::new(false);
    let (_, ignore_error) = signal(String::new());
    let check_battery = move || {
        run::<Battery>("battery", vec![], ignore_error, move |b| {
            on_battery.set(b.is_some_and(|b| b.status.as_deref() == Some("Discharging")));
        })
    };
    check_battery();
    set_interval(check_battery, Duration::from_secs(10));

    let disk = RwSignal::new(String::new());
    let full_name = RwSignal::new(String::new());
    let user = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let repeat = RwSignal::new(String::new());
    let hostname = RwSignal::new("karakulak".to_string());
    let erase = RwSignal::new(false);
    // Next to other systems, in the disk's free space, instead of all of it.
    let free_space = RwSignal::new(false);
    let encrypt = RwSignal::new(false);

    // The form in three pages: where, you, check and install.
    let page = RwSignal::new(0usize);
    let show_password = RwSignal::new(false);
    let where_problem = move || disk.get().is_empty().then(|| t("Bir disk seç.", "Choose a disk."));
    let you_problem = move || {
        if full_name.get().trim().is_empty() {
            Some(t("Adını yaz.", "Enter your name."))
        } else if !valid_name(&user.get()) {
            Some(t("Kullanıcı adı küçük harf ve rakam olmalı.", "The user name takes lowercase letters and digits."))
        } else if password.get().is_empty() {
            Some(t("Bir şifre seç.", "Choose a password."))
        } else if password.get() != repeat.get() {
            Some(t("Şifreler aynı değil.", "The passwords differ."))
        } else if !valid_name(&hostname.get()) {
            Some(t("Bilgisayarın adı küçük harf, rakam ve tire olmalı.", "The computer name takes lowercase letters, digits and dashes."))
        } else {
            None
        }
    };
    let problem = move || {
        if let Some(p) = where_problem().or_else(you_problem) {
            Some(p)
        } else if !erase.get() {
            Some(if free_space.get() {
                t("Onayla.", "Confirm.")
            } else {
                t("Diskin silineceğini onayla.", "Confirm that the disk will be erased.")
            })
        } else {
            None
        }
    };

    let start = move |_| {
        let args = vec![
            ("disk", disk.get_untracked().into()),
            ("fullname", full_name.get_untracked().trim().into()),
            ("user", user.get_untracked().into()),
            ("password", password.get_untracked().into()),
            ("hostname", hostname.get_untracked().into()),
            ("free_space", free_space.get_untracked().into()),
            ("encrypt", encrypt.get_untracked().into()),
        ];
        run::<Info>("install-start", args, set_error, move |i| info.set(i));
    };

    let form = move |disks: Vec<Disk>, min: f64| {
        let gb = format!("{:.0} GB", min / 1e9);
        let disk_list = disks.clone()
            .into_iter()
            .map(|d| {
                let name = d.name.clone();
                let gb = gb.clone();
                let (size, free) = (d.size, d.free);
                let big_enough = move || if free_space.get() { free >= min } else { size >= min };
                let label = format!(
                    "{} {} ({:.0} GB{})",
                    d.name,
                    d.model,
                    d.size / 1e9,
                    if d.usb { ", USB" } else { "" }
                );
                let room = move || {
                    if !free_space.get() {
                        (size < min).then(|| if turkish() { format!("{gb}'tan küçük") } else { format!("Smaller than {gb}") })
                    } else if free < min {
                        Some(if turkish() { format!("{gb} boş alan yok") } else { format!("No {gb} of free space") })
                    } else {
                        Some(format!("{:.0} GB {}", free / 1e9, t("boş", "free")))
                    }
                };
                view! {
                    <label>
                        <span>
                            {label}
                            {move || room().map(|text| view! { <small class="hint">{text}</small> })}
                        </span>
                        <input
                            type="radio"
                            name="disk"
                            disabled=move || !big_enough()
                            prop:checked=move || disk.get() == name
                            on:change={
                                let name = d.name.clone();
                                move |_| disk.set(name.clone())
                            }
                        />
                    </label>
                }
            })
            .collect_view();
        let chosen_disk = {
            let disks = disks.clone();
            move || disks.iter().find(|d| d.name == disk.get()).map(|d| format!("{} ({:.0} GB)", d.model, d.size / 1e9))
        };
        let pages = [t("Nereye", "Where"), t("Sen", "You"), t("Kur", "Install")];
        let steps = pages
            .iter()
            .enumerate()
            .map(|(i, name)| {
                view! {
                    <li class:current=move || page.get() == i class:done={move || page.get() > i}>
                        <span class="dot">{move || if page.get() > i { icon("check").into_any() } else { (i + 1).to_string().into_any() }}</span>
                        {*name}
                    </li>
                }
            })
            .collect_view();
        let kind = move || if show_password.get() { "text" } else { "password" };
        let meter = move || {
            let pw = password.get();
            (!pw.is_empty()).then(|| {
                let level = strength(&pw);
                let (text, class) = match level {
                    0 => (t("Çok zayıf", "Very weak"), "weak"),
                    1 => (t("Zayıf", "Weak"), "weak"),
                    2 => (t("İdare eder", "Fair"), "fair"),
                    _ => (t("Güçlü", "Strong"), "strong"),
                };
                view! {
                    <div class=format!("strength {class}")>
                        <div class="bars">{(0..4).map(|b| view! { <span class:on=b <= level></span> }).collect_view()}</div>
                        <small>{text}</small>
                    </div>
                }
            })
        };
        view! {
            <ol class="steps">{steps}</ol>
            <div class="wizard-page" class:hidden=move || page.get() != 0>
            <section class="card">
                <h2>{t("Nereye", "Where")}</h2>
                <label>
                    <span>
                        {t("Bütün disk", "The whole disk")}
                        <small class="hint">{t("Diskteki her şey silinir.", "Everything on it is erased.")}</small>
                    </span>
                    <input type="radio" name="where" prop:checked=move || !free_space.get()
                        on:change=move |_| { free_space.set(false); disk.set(String::new()); } />
                </label>
                <label>
                    <span>
                        {t("Boş alan, diğer sistemlerin yanına", "Free space, next to other systems")}
                        <small class="hint">{t("Windows gibi başka bir sistem varsa. Açılışta hangisinin başlayacağını seçersin.", "If another system such as Windows is there. You choose which one starts when the computer starts.")}</small>
                    </span>
                    <input type="radio" name="where" prop:checked=move || free_space.get()
                        on:change=move |_| { free_space.set(true); disk.set(String::new()); } />
                </label>
                <Show when=move || free_space.get()>
                    <p class="hint">{t(
                        "Diskteki bölümlere dokunulmaz. Yer yoksa önce Windows'ta Disk Yönetimi'nden bir bölümü küçült.",
                        "Partitions on the disk stay as they are. Without room, first shrink a partition in Windows' Disk Management.",
                    )}</p>
                </Show>
            </section>
            <section class="card">
                <h2>{t("Disk", "Disk")}</h2>
                {disk_list}
                <label>
                    <span>
                        {t("Diski şifrele", "Encrypt the disk")}
                        <small class="hint">{t(
                            "Bilgisayar çalınsa bile dosyalar okunamaz. Açılışta aynı şifre sorulur; şifreyi unutursan dosyalara ulaşılamaz.",
                            "Files cannot be read even if the computer is stolen. The same password is asked for while starting; without it, the files cannot be read.",
                        )}</small>
                    </span>
                    <input type="checkbox" bind:checked=encrypt />
                </label>
            </section>
            </div>
            <div class="wizard-page" class:hidden=move || page.get() != 1>
            <section class="card">
                <h2>{t("Sen", "You")}</h2>
                <label>
                    {t("Adın", "Your name")}
                    <input
                        type="text"
                        autofocus
                        prop:value=move || full_name.get()
                        on:input=move |ev| {
                            let value = event_target_value(&ev);
                            // The user name follows the name until it is edited.
                            if user.get_untracked() == user_name(&full_name.get_untracked()) {
                                user.set(user_name(&value));
                            }
                            full_name.set(value);
                        }
                    />
                </label>
                <label>
                    {t("Kullanıcı adı", "User name")}
                    <input type="text" bind:value=user />
                </label>
                <label>
                    {t("Şifre", "Password")}
                    <span class="password-field">
                        <input type=kind autocomplete="new-password" bind:value=password />
                        <button type="button" class="ghost icon-button"
                            title=move || if show_password.get() { t("Şifreyi gizle", "Hide password") } else { t("Şifreyi göster", "Show password") }
                            aria-pressed=move || show_password.get().to_string()
                            on:click=move |_| show_password.update(|s| *s = !*s)>
                            {icon_dyn(move || if show_password.get() { "eye-off" } else { "eye" })}
                        </button>
                    </span>
                </label>
                {meter}
                <label>
                    {t("Şifre (tekrar)", "Password (again)")}
                    <span class="password-field">
                        <input type=kind autocomplete="new-password" bind:value=repeat />
                        <span class="icon-button match">
                            {move || (!repeat.get().is_empty() && repeat.get() == password.get()).then(|| icon("check"))}
                        </span>
                    </span>
                </label>
                <label>
                    <span>
                        {t("Bilgisayarın adı", "Computer name")}
                        <small class="hint">{t("Ağdaki diğer cihazlar bu adı görür.", "Other devices on the network see this name.")}</small>
                    </span>
                    <input type="text" bind:value=hostname />
                </label>
                <p class="hint">
                    {t(
                        "Dil, klavye, saat dilimi ve Wi-Fi ağları şu anki ayarlardan alınır. ",
                        "Language, keyboard, time zone and Wi-Fi networks are taken from the current settings. ",
                    )}
                    <a href="settings.html">{t("Ayarlar", "Settings")}</a>
                </p>
            </section>
            </div>
            <div class="wizard-page" class:hidden=move || page.get() != 2>
            <section class="card">
                <h2>{t("Kontrol et", "Check")}</h2>
                <table class="keys summary">
                    <tr><td>{t("Disk", "Disk")}</td><td>{chosen_disk.clone()}</td></tr>
                    <tr><td>{t("Nereye", "Where")}</td><td>{move || if free_space.get() { t("Boş alana, diğer sistemlerin yanına", "Into the free space, next to other systems") } else { t("Bütün diske", "The whole disk") }}</td></tr>
                    <tr><td>{t("Şifreleme", "Encryption")}</td><td>{move || if encrypt.get() { t("Açık", "On") } else { t("Kapalı", "Off") }}</td></tr>
                    <tr><td>{t("Kullanıcı", "User")}</td><td>{move || format!("{} ({})", full_name.get().trim(), user.get())}</td></tr>
                    <tr><td>{t("Bilgisayarın adı", "Computer name")}</td><td>{move || hostname.get()}</td></tr>
                </table>
            </section>
            <section class="card" class:warning=move || !free_space.get()>
                <label>
                    <span class="confirm-text">
                        {move || {
                            let name = disk.get();
                            if free_space.get() {
                                t(
                                    "Boş alana kurulacak. Yine de önce önemli dosyalarını yedekle.",
                                    "It goes into the free space. Still, back up important files first.",
                                )
                                .to_string()
                            } else {
                                format!("{} {name}", t("Bu diskteki her şeyin silineceğini anladım:", "I understand that everything on this disk is erased:"))
                            }
                        }}
                    </span>
                    <input type="checkbox" bind:checked=erase />
                </label>
                <Show when=move || on_battery.get()>
                    <p class="hint warn-line">{icon("plug")}{t("Kurmadan önce şarj aletini tak.", "Plug in the charger before installing.")}</p>
                </Show>
            </section>
            </div>
            <p class="hint problem">{move || match page.get() {
                0 => where_problem(),
                1 => you_problem(),
                _ => None,
            }.unwrap_or("")}</p>
            <div class="wizard-buttons">
                <Show when={move || page.get() > 0}>
                    <button on:click=move |_| page.update(|p| *p -= 1)>{icon("arrow-left")}{t("Geri", "Back")}</button>
                </Show>
                <span class="spacer"></span>
                <Show
                    when=move || page.get() == 2
                    fallback=move || view! {
                        <button class="primary"
                            prop:disabled=move || if page.get() == 0 { where_problem().is_some() } else { you_problem().is_some() }
                            on:click=move |_| page.update(|p| *p += 1)>
                            {t("İleri", "Next")}{icon("chevron-right")}
                        </button>
                    }
                >
                    <button class="primary" class:danger=move || !free_space.get() prop:disabled=move || problem().is_some() on:click=start>
                        {icon("install")}{t("Kur", "Install")}
                    </button>
                </Show>
            </div>
        }
        .into_any()
    };

    let progress = |s: Status| {
        let width = format!("width: {:.0}%", (s.progress * 100.0).clamp(0.0, 100.0));
        let now = STEPS.iter().position(|(id, ..)| *id == s.step).unwrap_or(0);
        let list = STEPS
            .iter()
            .enumerate()
            .map(|(i, (_, tr, en))| {
                let state = if i < now { "done" } else if i == now { "current" } else { "" };
                view! {
                    <li class=state>
                        {match state {
                            "done" => icon("check").into_any(),
                            "current" => view! { <span class="spinner small"></span> }.into_any(),
                            _ => view! { <span class="dot-empty"></span> }.into_any(),
                        }}
                        {t(tr, en)}
                    </li>
                }
            })
            .collect_view();
        view! {
            <section class="card">
                <h2>{step_text(&s.step)}</h2>
                <div class="track"><div class="fill" style=width></div></div>
                <ul class="install-steps">{list}</ul>
                <p class="hint">{t(
                    "Bilgisayarı kapatma. Birkaç dakika sürer; bu arada sayfaları gezebilirsin.",
                    "Do not turn the computer off. This takes a few minutes; you can keep browsing meanwhile.",
                )}</p>
            </section>
        }
        .into_any()
    };

    let finished = move || {
        view! {
            <section class="card">
                <div class="done-mark">{icon("check")}</div>
                <h2>{t("Karakulak kuruldu", "Karakulak is installed")}</h2>
                <p>{t(
                    "Yeniden başlat, açılırken USB belleği ya da diski çıkar.",
                    "Restart, and remove the USB stick or disc while it starts.",
                )}</p>
                <button class="primary" on:click={move |_| run::<()>("reboot", vec![], set_error, |_| {})}>{icon("restart")}{t("Yeniden başlat", "Restart")}</button>
            </section>
        }
        .into_any()
    };

    view! {
        <main class="page">
            <h1>{t("Karakulak'ı kur", "Install Karakulak")}</h1>
            <Toasts error set_error />
            {move || {
                let i = info.get()?;
                if !i.live {
                    return Some(view! { <p>{t("Karakulak bu bilgisayarda zaten kurulu.", "Karakulak is already installed on this computer.")}</p> }.into_any());
                }
                Some(match i.status {
                    Some(s) if s.state == "running" => progress(s),
                    Some(s) if s.state == "done" => finished(),
                    Some(s) => {
                        let message = format!("{}: {}", t("Kurulum olmadı", "The installation failed"), s.error.unwrap_or_default());
                        view! {
                            <p class="failed">{icon("alert")}{message}</p>
                            <p class="hint">
                                {t("Kaydın tamamı için ", "For the full log, run ")}
                                <a href="terminal.html">{t("Terminal", "Terminal")}</a>
                                {t("'de şunu çalıştır: ", ": ")}
                                <code>"journalctl -u karakulak-install"</code>
                            </p>
                            {form(i.disks, i.min_size)}
                        }
                        .into_any()
                    }
                    None => form(i.disks, i.min_size),
                })
            }}
        </main>
    }
}
