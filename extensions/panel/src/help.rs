//! Help (help.html) and problem report (report.html) pages.

use karakulak_browser::t;
use leptos::prelude::*;
use serde::Deserialize;

use crate::run;
use crate::ui::icon;

/// (icon, Turkish title, English title, Turkish text, English text)
const TOPICS: [(&str, &str, &str, &str, &str); 12] = [
    (
        "grid",
        "Panel",
        "Panel",
        "Araç çubuğundaki Karakulak simgesi. Saate tıklayınca takvim açılır. Wi-Fi, Bluetooth, Rahatsız etme ve Gece ışığı tek dokunuşla açılıp kapanır; oktan ağ ve cihaz listesi açılır. Dosyalar, Terminal, Görevler ve Ayarlar da buradan.",
        "The Karakulak icon in the toolbar. Click the clock for a calendar. Wi-Fi, Bluetooth, Do not disturb and Night light switch with one click; the arrow opens the list of networks or devices. Files, Terminal, Tasks and Settings open from here too.",
    ),
    (
        "monitor",
        "Pencereler ve ekranlar",
        "Windows and screens",
        "Her ekranda bir Firefox penceresi açılır. Super + ok tuşlarıyla pencereleri yan yana dizebilirsin; bütün kısayollar için Super + /. Çözünürlük ve ölçek Ayarlar → Ekranlar'da.",
        "Each screen gets a Firefox window. Arrange windows side by side with Super + arrow keys; Super + / lists every shortcut. Resolution and scale are in Settings → Screens.",
    ),
    (
        "video",
        "Görüntülü görüşme",
        "Video calls",
        "Meet, Zoom, Discord gibi sitelerde kamera, mikrofon ve ekran paylaşımı çalışır. Mikrofon ve hoparlör Ayarlar → Ses'ten seçilir.",
        "Camera, microphone and screen sharing work on sites like Meet, Zoom or Discord. Pick the microphone and speakers in Settings → Sound.",
    ),
    (
        "folder",
        "Dosyalar",
        "Files",
        "Çift tıklayınca dosya Firefox'ta açılır: PDF, resim, video, metin. Sağ tık menüsü, sürükle bırak ve Ctrl+C / Ctrl+V çalışır. Silinenler Çöp kutusuna gider, oradan geri yüklenir. USB bellek takınca solda görünür; çıkarmadan önce yanındaki çıkar düğmesine bas.",
        "Double-click a file to open it in Firefox: PDF, images, video, text. Right click, drag and drop and Ctrl+C / Ctrl+V work. Deleted files go to the Trash and can be restored from there. A USB stick shows up on the left; press the eject button next to it before pulling it out.",
    ),
    (
        "puzzle",
        "Programlar",
        "Programs",
        "Karakulak'ta programlar Firefox eklentileri ve web uygulamalarıdır. Ayarlar → Sistem'deki önerilen eklentilerle başla; Mozilla'nın eklenti mağazasında binlercesi var.",
        "In Karakulak, programs are Firefox extensions and web apps. Start with the recommended extensions in Settings → System; Mozilla's add-on store has thousands more.",
    ),
    (
        "terminal",
        "Terminal",
        "Terminal",
        "Panelden açılır. Ctrl + Shift + C kopyalar, Ctrl + Shift + V yapıştırır; Ctrl + artı / eksi yazıyı büyütür, fare tekerleği eski çıktıya kaydırır. Yönetici işleri için sudo, şifren gerekir.",
        "Opens from the panel. Ctrl + Shift + C copies, Ctrl + Shift + V pastes; Ctrl + plus / minus changes the text size and the mouse wheel scrolls back through output. For admin tasks use sudo with your password.",
    ),
    (
        "shield",
        "Gizlilik",
        "Privacy",
        "Gizlilik seviyesi ve Tor Ayarlar → Gizlilik ve güvenlik'te, VPN kendi bölümünde. Telemetri hep kapalı. Wi-Fi ağları bilgisayarını tanıyamaz: her ağa farklı bir adres gider.",
        "The privacy level and Tor are in Settings → Privacy and security, VPN has its own section. Telemetry is always off. Wi-Fi networks cannot recognize this computer: each sees a different address.",
    ),
    (
        "lock",
        "Kilit, şifre ve misafir",
        "Lock, password and guest",
        "Panelden Kilitle; uyurken ve boşta kalınca da kilitlenir. Şifreyi Ayarlar → Hesap'tan değiştirirsin. Başkası kısa süre kullanacaksa Misafir: iz bırakmaz, bitince her şey silinir.",
        "Lock from the panel; it also locks when sleeping or idle. Change the password in Settings → Account. For someone else, briefly: Guest. It leaves no trace and everything is deleted at the end.",
    ),
    (
        "bell-off",
        "Bildirimler",
        "Notifications",
        "USB takılınca, indirme ve güncelleme bitince haber verilir; bildirime tıklayınca ilgili sayfa açılır. Paneldeki Rahatsız etme hepsini susturur, yalnız pil azaldı uyarısı gelir.",
        "You are told when a USB stick is plugged in and when a download or an update finishes; clicking a notification opens the page it is about. Do not disturb in the panel silences them all, except a low battery.",
    ),
    (
        "backup",
        "Güncellemeler ve yedek",
        "Updates and backup",
        "Güvenlik güncellemeleri kendiliğinden kurulur; Ayarlar → Sistem'de Şimdi güncelle de var. Yer imleri ve şifreler için Ayarlar → Yedekleme'den USB'ye yedek al.",
        "Security updates install themselves; Settings → System also has Update now. Back up bookmarks and passwords to a USB stick in Settings → Backup.",
    ),
    (
        "install",
        "Bilgisayara kurmak",
        "Installing",
        "USB'den çalışırken panelde Karakulak'ı kur düğmesi çıkar. Bütün diske ya da Windows gibi başka bir sistemin yanına, boş alana kurabilirsin; istersen disk şifrelenir.",
        "When running from USB, the panel shows an Install Karakulak button. Install on the whole disk or next to another system such as Windows, in free space; the disk can be encrypted if you like.",
    ),
    (
        "alert",
        "Bir şey bozulursa",
        "If something breaks",
        "Ctrl + Alt + Backspace oturumu kapatır ve yeniden başlatır. Bir program takılırsa Görevler'den kapat. Sorun sürerse Sorun bildir sayfasında bir rapor oluşturup GitHub'da paylaş.",
        "Ctrl + Alt + Backspace ends the session and starts it again. If a program hangs, quit it from Tasks. If the problem stays, create a report on the Report a problem page and share it on GitHub.",
    ),
];

/// (Turkish, English) lines of the system requirements, as in the README.
const REQUIREMENTS: [(&str, &str); 5] = [
    ("64 bit x86 işlemci (Intel ya da AMD), 2 çekirdek", "64-bit x86 processor (Intel or AMD), 2 cores"),
    ("4 GB bellek", "4 GB of memory"),
    ("En az 10 GB disk (20 GB önerilir)", "A disk of at least 10 GB (20 GB recommended)"),
    ("BIOS ya da UEFI", "BIOS or UEFI"),
    (
        "Sanal makinede: virtio ekran kartı; UEFI için q35 makine tipi",
        "In a virtual machine: the virtio display adapter; a q35 machine for UEFI",
    ),
];

#[component]
pub fn Help() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let shown = move |texts: &[&str]| {
        let q = query.get().to_lowercase();
        let q = q.trim();
        q.is_empty() || texts.iter().any(|text| text.to_lowercase().contains(q))
    };
    let none_shown = move || {
        !TOPICS.iter().any(|(_, a, b, c, d)| shown(&[a, b, c, d]))
            && !shown(&[t("Sistem gereksinimleri", "System requirements")])
    };
    view! {
        <main class="page">
            <h1>{t("Yardım", "Help")}</h1>
            <label class="search">
                {icon("search")}
                <input type="search" placeholder=t("Yardımda ara", "Search help") autofocus bind:value=query />
            </label>
            {TOPICS.map(|(icon_name, tr_title, en_title, tr_text, en_text)| {
                view! {
                    <Show when=move || shown(&[tr_title, en_title, tr_text, en_text])>
                        <section class="card topic">
                            <span class="topic-icon">{icon(icon_name)}</span>
                            <div>
                                <h2>{t(tr_title, en_title)}</h2>
                                <p>{t(tr_text, en_text)}</p>
                            </div>
                        </section>
                    </Show>
                }
            })}
            <Show when=move || shown(&[t("Sistem gereksinimleri", "System requirements"), "ram bellek memory disk cpu işlemci uefi bios vm"])>
                <section class="card topic">
                    <span class="topic-icon">{icon("cpu")}</span>
                    <div>
                        <h2>{t("Sistem gereksinimleri", "System requirements")}</h2>
                        <ul>{REQUIREMENTS.map(|(tr, en)| view! { <li>{t(tr, en)}</li> })}</ul>
                    </div>
                </section>
            </Show>
            <Show when=none_shown>
                {crate::ui::empty("search", t("Bulunamadı. Başka bir kelime dene.", "Nothing found. Try another word."))}
            </Show>
            <nav class="row-links">
                <a class="button" href="shortcuts.html">{icon("keyboard")}{t("Klavye kısayolları", "Keyboard shortcuts")}</a>
                <a class="button" href="report.html">{icon("alert")}{t("Sorun bildir", "Report a problem")}</a>
                <a class="button" href="settings.html">{icon("settings")}{t("Ayarlar", "Settings")}</a>
            </nav>
        </main>
    }
}

#[derive(Clone, Deserialize)]
struct Report {
    path: String,
    text: String,
}

#[component]
pub fn ReportPage() -> impl IntoView {
    let (error, set_error) = signal(String::new());
    let report = RwSignal::new(None::<Report>);
    let busy = RwSignal::new(false);
    let create = move |_| {
        busy.set(true);
        run::<Report>("report", vec![], set_error, move |r| {
            busy.set(false);
            report.set(r);
        });
    };
    view! {
        <main class="page">
            <h1>{t("Sorun bildir", "Report a problem")}</h1>
            <p>
                {t(
                    "Rapor; Karakulak sürümünü, donanımı ve ekran yöneticisinin son kayıtlarını tek bir dosyada toplar. Hiçbir şey kendiliğinden gönderilmez: okuyup istersen GitHub'daki sorun kaydına eklersin.",
                    "The report collects the Karakulak version, the hardware and the compositor's recent log in one file. Nothing is sent by itself: read it, then attach it to an issue on GitHub if you like.",
                )}
            </p>
            <button class="primary" prop:disabled=move || busy.get() on:click=create>
                {move || if busy.get() { view! { <span class="spinner small"></span> }.into_any() } else { icon("document").into_any() }}
                {t("Rapor oluştur", "Create report")}
            </button>
            <crate::ui::Toasts error set_error />
            {move || report.get().map(|r| view! {
                <p>{t("Kaydedildi:", "Saved:")} " " <code>{r.path}</code></p>
                <p>
                    <a href="https://github.com/onurbaydas/karakulak/issues/new?template=bug_report.md" target="_blank">
                        {t("GitHub'da sorun kaydı aç", "Open an issue on GitHub")}
                    </a>
                </p>
                <pre class="report">{r.text}</pre>
            })}
        </main>
    }
}
