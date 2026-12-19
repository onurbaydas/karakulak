//! Keyboard shortcuts page (shortcuts.html), opened with Super+/.

use karakulak_browser::t;
use leptos::prelude::*;

/// (keys, Turkish, English)
const KARAKULAK: [(&str, &str, &str); 14] = [
    ("Super + ←  /  →", "Pencereyi ekranın sol / sağ yarısına al", "Window to the left / right half"),
    ("Super + ↑", "Pencere ekranı kaplasın", "Window fills the screen"),
    ("Super + Shift + ←  /  →", "Pencereyi diğer ekrana taşı", "Move the window to another screen"),
    ("Alt + Tab", "Aynı ekrandaki pencereler arasında geç", "Next window on this screen"),
    ("Super + +  /  −", "Büyüteç: yakınlaştır / uzaklaştır", "Magnifier: zoom in / out"),
    ("Super + 0", "Büyüteci kapat", "Magnifier off"),
    ("Super + /", "Bu sayfa", "This page"),
    ("Super + Boşluk", "Diğer klavye düzenine geç", "Switch to the other keyboard layout"),
    ("Orta tık", "Seçili metni yapıştır", "Paste the selected text"),
    ("Print Screen", "Ekran görüntüsü (Resimler klasörüne)", "Screenshot (to the Pictures folder)"),
    ("🔊 🔉 🔇", "Ses tuşları", "Volume keys"),
    ("☀", "Parlaklık tuşları", "Brightness keys"),
    ("Ctrl + Alt + F1 … F12", "Başka bir terminale geç", "Switch to another terminal"),
    ("Ctrl + Alt + Backspace", "Acil çıkış: oturumu kapat", "Emergency exit: end the session"),
];

const FIREFOX: [(&str, &str, &str); 8] = [
    ("Ctrl + T", "Yeni sekme", "New tab"),
    ("Ctrl + W", "Sekmeyi kapat", "Close tab"),
    ("Ctrl + Shift + T", "Kapanan sekmeyi geri aç", "Reopen closed tab"),
    ("Ctrl + Tab", "Sonraki sekme", "Next tab"),
    ("Ctrl + L", "Adres çubuğuna git", "Go to the address bar"),
    ("Ctrl + N", "Yeni pencere", "New window"),
    ("Ctrl + Shift + P", "Gizli pencere", "Private window"),
    ("F11", "Tam ekran", "Full screen"),
];

const FILES: [(&str, &str, &str); 8] = [
    ("Enter", "Aç", "Open"),
    ("F2", "Yeniden adlandır", "Rename"),
    ("Delete", "Çöpe at", "Move to trash"),
    ("Ctrl + C  /  X  /  V", "Kopyala / kes / yapıştır", "Copy / cut / paste"),
    ("Ctrl + A", "Hepsini seç", "Select all"),
    ("Ctrl + F", "Ara", "Search"),
    ("Ctrl + H", "Gizli dosyaları göster", "Show hidden files"),
    ("Alt + ←  /  Alt + ↑", "Geri / üst klasör", "Back / parent folder"),
];

const TERMINAL: [(&str, &str, &str); 3] = [
    ("Ctrl + Shift + C  /  V", "Kopyala / yapıştır", "Copy / paste"),
    ("Ctrl + +  /  −  /  0", "Yazı boyutu", "Text size"),
    ("🖱", "Fare tekerleği: eski çıktıya kaydır", "Mouse wheel: scroll back through output"),
];

fn table(rows: &'static [(&'static str, &'static str, &'static str)]) -> impl IntoView {
    view! {
        <section class="card">
            <table class="keys">
                {rows
                    .iter()
                    .map(|(keys, tr, en)| view! { <tr><td><kbd>{*keys}</kbd></td><td>{t(tr, en)}</td></tr> })
                    .collect_view()}
            </table>
        </section>
    }
}

#[component]
pub fn Shortcuts() -> impl IntoView {
    view! {
        <main class="page">
            <h1>{t("Kısayollar", "Keyboard shortcuts")}</h1>
            <h2 class="group">"Karakulak"</h2>
            {table(&KARAKULAK)}
            <h2 class="group">"Firefox"</h2>
            {table(&FIREFOX)}
            <h2 class="group">{t("Dosyalar", "Files")}</h2>
            {table(&FILES)}
            <h2 class="group">"Terminal"</h2>
            {table(&TERMINAL)}
        </main>
    }
}
