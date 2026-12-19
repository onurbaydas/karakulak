//! Toolbar popup: clock, battery and power buttons. System actions go
//! through `karakulakd` (see daemon/).


#[cfg(feature = "demo")]
mod demo;
mod files;
mod help;
mod install;
mod newtab;
mod notify;
mod popup;
mod settings;
mod shortcuts;
mod tasks;
mod terminal;
mod ui;

use karakulak_browser::{call, object, t};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
struct Reply<T> {
    ok: bool,
    result: Option<T>,
    error: Option<String>,
}

#[derive(Clone, Deserialize)]
struct Level {
    level: f64,
    #[serde(default)]
    muted: bool,
}

#[derive(Clone, Deserialize)]
struct Screen {
    id: String,
    name: String,
    level: f64,
}

#[derive(Clone, Deserialize)]
struct Network {
    ssid: String,
    signal: u8,
    secure: bool,
    active: bool,
    known: bool,
}

#[derive(Clone, Deserialize)]
struct Bluetooth {
    powered: bool,
    devices: Vec<BluetoothDevice>,
}

#[derive(Clone, Deserialize)]
struct FoundDevice {
    path: String,
    name: String,
}

#[derive(Clone, Deserialize)]
struct BluetoothDevice {
    path: String,
    name: String,
    connected: bool,
}

#[derive(Clone, Deserialize)]
struct Battery {
    capacity: Option<u8>,
    status: Option<String>,
    /// Until empty or full, when the battery says.
    #[serde(default)]
    minutes: Option<u64>,
}

/// Sends a command to karakulakd and returns its result.
async fn send<T: DeserializeOwned>(cmd: &str, args: &[(&str, JsValue)]) -> Result<Option<T>, String> {
    #[cfg(feature = "demo")]
    return demo::reply(cmd, args).and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()));
    #[cfg(not(feature = "demo"))]
    return daemon_send(cmd, args).await;
}

#[cfg(not(feature = "demo"))]
async fn daemon_send<T: DeserializeOwned>(cmd: &str, args: &[(&str, JsValue)]) -> Result<Option<T>, String> {
    let mut message = vec![("cmd", JsValue::from(cmd))];
    message.extend(args.iter().cloned());
    let reply = call("runtime.sendNativeMessage", &["karakulakd".into(), object(&message)]).await?;
    let reply: Reply<T> = serde_wasm_bindgen::from_value(reply).map_err(|e| e.to_string())?;
    if reply.ok {
        Ok(reply.result)
    } else {
        Err(reply.error.unwrap_or_default())
    }
}

/// Runs a command in the background; the result goes to `done`, errors to `on_error`.
fn run<T: DeserializeOwned + 'static>(
    cmd: &'static str,
    args: Vec<(&'static str, JsValue)>,
    on_error: WriteSignal<String>,
    done: impl FnOnce(Option<T>) + 'static,
) {
    spawn_local(async move {
        match send::<T>(cmd, &args).await {
            Ok(result) => done(result),
            Err(error) => on_error.set(error_message(&error)),
        }
    });
}

/// "Hata: ..." for an error from karakulakd, in the page's language when it
/// is one people can meet; other errors are shown as they are.
fn error_message(error: &str) -> String {
    let text = match error {
        "no Wi-Fi device" => t("Wi-Fi kartı yok", "no Wi-Fi device"),
        "no Bluetooth adapter" => t("Bluetooth yok", "no Bluetooth adapter"),
        "password required" => t("Şifre gerekli", "password required"),
        "invalid password" => t("Geçersiz şifre", "invalid password"),
        "invalid user name" => t("Geçersiz kullanıcı adı", "invalid user name"),
        "invalid full name" => t("Geçersiz ad", "invalid full name"),
        "invalid computer name" => t("Geçersiz bilgisayar adı", "invalid computer name"),
        "invalid disk" => t("Geçersiz disk", "invalid disk"),
        "not available in a guest session" => t("Misafir oturumunda kullanılamaz", "not available in a guest session"),
        "not in Karakulak's compositor" => t("Karakulak'ın ekran yöneticisi çalışmıyor", "not in Karakulak's compositor"),
        "the monitor refused the brightness" => t("Monitör parlaklık ayarını kabul etmedi", "the monitor refused the brightness"),
        "the monitor does not answer" => t("Monitör cevap vermiyor", "the monitor does not answer"),
        "the installation is already running" => t("Kurulum zaten sürüyor", "the installation is already running"),
        "Karakulak is already installed" => t("Karakulak zaten kurulu", "Karakulak is already installed"),
        "not a WireGuard file" => t("Bu bir WireGuard dosyası değil", "not a WireGuard file"),
        "not a Karakulak backup" => t("Bu bir Karakulak yedeği değil", "not a Karakulak backup"),
        "too large to preview" => t("Önizlemek için çok büyük", "too large to preview"),
        "wrong password" => t("Şu anki şifre yanlış", "The current password is wrong"),
        "target is not a folder" => t("Hedef bir klasör değil", "The target is not a folder"),
        "cannot put a folder inside itself" => t("Bir klasör kendi içine konamaz", "A folder cannot go inside itself"),
        other => other,
    };
    format!("{}: {text}", t("Hata", "Error"))
}

#[derive(Deserialize)]
struct Session {
    guest: bool,
    /// Running from the ISO: offer to install.
    #[serde(default)]
    live: bool,
}

/// Opens one of the extension's pages in a new tab.
fn open_page(url: &'static str) {
    spawn_local(async move {
        let _ = call("tabs.create", &[object(&[("url", url.into())])]).await;
    });
}

#[wasm_bindgen(start)]
pub fn start() {
    // One module for the popup and the pages it opens.
    let path = window().location().pathname().unwrap_or_default();
    let title = |tr, en| document().set_title(t(tr, en));
    karakulak_browser::set_page_language();
    if path.ends_with("/files.html") {
        title("Dosyalar", "Files");
        mount_to_body(files::Files);
    } else if path.ends_with("/help.html") {
        title("Yardım", "Help");
        mount_to_body(help::Help);
    } else if path.ends_with("/report.html") {
        title("Sorun bildir", "Report a problem");
        mount_to_body(help::ReportPage);
    } else if path.ends_with("/shortcuts.html") {
        title("Kısayollar", "Keyboard shortcuts");
        mount_to_body(shortcuts::Shortcuts);
    } else if path.ends_with("/install.html") {
        title("Karakulak'ı kur", "Install Karakulak");
        mount_to_body(install::Install);
    } else if path.ends_with("/tasks.html") {
        title("Görev yöneticisi", "Task manager");
        mount_to_body(tasks::Tasks);
    } else if path.ends_with("/newtab.html") {
        title("Yeni sekme", "New tab");
        mount_to_body(newtab::NewTab);
    } else if path.ends_with("/settings.html") {
        title("Ayarlar", "Settings");
        mount_to_body(settings::Settings);
    } else if path.ends_with("/terminal.html") {
        title("Terminal", "Terminal");
        mount_to_body(terminal::Terminal);
    } else if path.ends_with("/popup.html") {
        mount_to_body(popup::Panel);
    }
    // The background page (background.js) mounts nothing.
}
