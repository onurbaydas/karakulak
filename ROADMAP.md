# Karakulak Yol Haritası

[English](ROADMAP.en.md)

Kural: Her şey Firefox'un içinde. Tarayıcı dışında arayüz yok.

Her aşama, "Bitti sayılır" maddeleri gerçek bir makinede ya da sanal makinede
denenince biter.

## v0.1 — Açılıyor

- [x] Debian tabanlı ISO: canlı dene ya da diske kur
- [x] Açılışta otomatik giriş, tam ekran Firefox
- [x] Hoş geldin sayfasında gizlilik seviyesi seçimi
- [x] Lisans, katkı rehberi, CI

Bitti sayılır: ISO sanal makinede açılıyor, kurulum yapılıyor, kurulan sistem
Firefox'la açılıyor, seçilen gizlilik seviyesi uygulanıyor.

## v0.2 — Bilgisayarı kontrol et

Eklentiler bilgisayara dokunamaz. Araya Rust ile yazılmış küçük bir program
giriyor (`karakulakd`). Firefox bu programı native messaging ile çalıştırır,
eklentiler ona komut gönderir.

- [x] `karakulakd`: Firefox'tan gelen komutları alıp cevap veren Rust programı
- [x] Sistem paneli eklentisi: araç çubuğunda bir ikon
  - [x] Kapat, yeniden başlat, uyku
  - [x] Saat ve tarih
  - [x] Pil durumu
  - [x] Ses aç/kıs
  - [x] Wi-Fi listesi ve bağlanma
  - [x] Bluetooth: aç/kapat, eşleşmiş cihazlara bağlan
  - [x] Bluetooth: yeni cihaz arama ve eşleştirme (kod istemeyen cihazlar)
  - [x] Ekran parlaklığı: laptop ekranı ve DDC/CI destekli harici monitörler
- [x] Kilit ekranı: açılışta, uykudan önce ve panelden "Kilitle" ile kilitlenir.
  Kilitliyken ekran yöneticisi bütün pencereleri gizler, sadece kilit sayfasını
  (boş profilli kiosk Firefox) gösterir. Şifreyi ekran yöneticisi PAM ile
  kontrol eder.
- [x] Kapağı kapatınca uyku (systemd-logind bunu varsayılan olarak yapıyor)
- [x] Kendi Rust ekran yöneticimiz (Smithay), cage'in yerine. Bunlar için şart:
  - [x] Kilit ekranı (yukarıda)
  - [x] Temel: Firefox'u ekranı kaplayacak şekilde açar (şimdilik başka bir
    masaüstünün içinde pencere olarak, `./dev.sh session`)
  - [x] Parlaklık: ekran yöneticisi görüntüyü karartır, her ekranda çalışır
  - [x] Gerçek ekranlarda, masaüstü olmadan çalışma (DRM/KMS, birden fazla
    ekran kartı), ISO'da cage'in yerini aldı
  - [x] Her ekranda ayrı Firefox penceresi (boş ekran için Firefox'tan yeni
    pencere istenir)
  - [x] Parlaklık: önce donanım, olmazsa ekran kartının renk tablosu (gamma)

Bitti sayılır: Panelden Wi-Fi'ye bağlanıp bilgisayarı kapatabiliyorsun. Uykudan
dönünce şifre soruluyor. İki monitörde her ekranda ayrı Firefox açılıyor.
Hepsi önce kendi bilgisayarımızdaki Firefox'ta denenir, sonra ISO'ya girer.

## v0.3 — Dosyalar

- [x] Dosya yöneticisi (paneldeki "Dosyalar"): klasörleri gez, dosyayı Firefox'ta aç,
  yeni klasör, yeniden adlandır, kopyala, taşı, çöpe at
- [x] USB bellek takınca görünsün, tıklayınca bağlansın, "Çıkar" ile güvenle çıksın
- [x] İndirilenler klasörü solda hazır
- [x] Terminal (paneldeki "Terminal"): kabuk `karakulakd`'de gerçek bir PTY'de çalışır,
  ekranı `vt100` (Rust, WebAssembly) çizer; renkler, imleç, Ctrl+Shift+C/V
- [x] Monitör ayarları (paneldeki "Ayarlar"): çözünürlük ve ölçek, monitör başına
  hatırlanır

Bitti sayılır: USB'den bir dosyayı ev klasörüne kopyalayıp Firefox'ta açabiliyorsun.
Terminal sekmesinde komut çalıştırabiliyorsun.

## v0.4 — Görünüm

- [x] Pencere düzeni: bir ekranda birden fazla Firefox penceresi yan yana
  (Super+←/→ yarım ekran, Super+↑ tam ekran, Super+Shift+←/→ başka ekrana,
  Alt+Tab pencereler arası, sekme çubuğundan sürükleyip kenara bırakınca yapışma)
- [x] Yeni sekme ve ana sayfa: saat, arama, en çok ziyaret edilen siteler
- [x] Tema: Firefox'un çubukları altta, sekmeler görev çubuğu gibi, Karakulak renkleri
- [x] Logo (docs/brand/logo.svg) ve açılış ekranı (Plymouth, disk şifresi ekranıyla)

Bitti sayılır: Açılıştan masaüstüne kadar her ekran Karakulak'a ait görünüyor.

## v0.5 — Ayarlar

- [x] Ayarlar sayfası: dil, klavye, saat dilimi, gizlilik seviyesi (polkit kuralı,
  sadece bu ayarlar için şifresiz)
- [x] Güncellemeler: güvenlik güncellemeleri her gün kendiliğinden, "Şimdi güncelle"
- [x] Güvenlik duvarı (nftables): içeri bağlantı yok, Ayarlar'dan aç/kapa
- [x] Yazıcı: CUPS, sürücüsüz yazıcılar; Ayarlar'dan CUPS arayüzü

Bitti sayılır: Terminal açmadan sistemi güncelleyip ayarlarını değiştirebiliyorsun.

## v0.6 — Günlük kullanım ve test

- [x] `./vm.sh`: ISO'yu tek komutla sanal makinede açar
- [x] GitHub'da her ISO için otomatik açılış testi (ekran görüntüsüyle)
- [x] Klavyedeki ses ve parlaklık tuşları
- [x] Touchpad: dokunarak tıklama, doğal kaydırma
- [x] Boşta kalınca ekran kararır ve kilitlenir (video oynarken değil); uzun süre
  boşta kalınca ekran kapanır (DPMS)
- [x] Pil azalınca uyarı, kritik seviyede uyku
- [x] Print Screen ile ekran görüntüsü (Resimler klasörüne)
- [x] Gece ışığı
- [x] Ses ve parlaklık değişince ekranda küçük gösterge
- [x] Önerilen eklentiler sayfası (uBlock Origin gibi, tek tıkla kurulur)

Bitti sayılır: ISO sanal makinede açılıyor ve otomatik test geçiyor; laptopta
tuşlar, touchpad ve pil uyarısı çalışıyor.

## v0.7 — Gizlilik ve donanım

- [x] Parlaklık önce donanımla (ekran ışığı, DDC/CI), olmazsa gamma; boşta ekran
  gerçekten kapanır (#1, gerçek donanımda denenecek)
- [x] Uykuya geçmeden önce kesin kilit (#2)
- [x] Wi-Fi'de ağ başına farklı MAC adresi, bilgisayar adı ağa gönderilmez
- [x] WireGuard VPN: Ayarlar'dan dosya yükle, panelden aç/kapa
- [x] Ses cihazı seçimi, mikrofon seviyesi
- [x] Kesirli ölçek (%125, %150, %175...), keskin çizim (fractional-scale, viewporter)
- [x] İngilizce arayüz (tarayıcının diline göre Türkçe ya da İngilizce)
- [x] Ekran büyüteci (Super+artı/eksi, Super+0 kapatır), imlecin etrafında
- [x] Bluetooth'ta kod isteyen cihazlar (kod panelde gösterilir)

## v0.8 — Kontrol ve gizlilik

- [x] Görev yöneticisi: işlemci, bellek, disk; çalışan programlar, kapatma
- [x] Bildirimler: USB, güncelleme, pil, indirme
- [x] Kısayollar sayfası (Super+/)
- [x] Dosya yöneticisinde arama ve resim önizleme
- [x] Misafir oturumu: iz bırakmaz, çıkınca her şey silinir
- [x] Tor ile gezinme (Ayarlar'dan aç/kapa)
- [x] Yedekleme: ayarlar ve Firefox profili USB'ye, geri yükleme

## v0.9 — Sürüme hazırlık

- [x] Güvenlik denetimi: bağımlılık taraması (cargo audit) her derlemede, karakulakd ve
  yetki kurallarının gözden geçirilmesi (docs/security-review.md)
- [x] Eklenti imzalamayı hızlandırma: kaynak kodu ve derleme talimatı Mozilla'ya gidiyor,
  sürümler sürüm başına bir kez artırılıyor
- [x] Karakulak'ın kendi APT deposu: kurulu sistemler güncellemeleri alır (ADR 0012)
- [x] GitHub Releases: ISO, SHA256, imza, değişiklik listesi (sürüm etiketiyle)
- [x] Sorun bildirme sayfası: kayıtları tek dosyada toplar, hiçbir şey gönderilmez
- [x] Yardım sayfası (Türkçe ve İngilizce kullanım kılavuzu)
- [x] Erişilebilirlik: yüksek kontrast, büyük yazı
- [x] ISO boyutunu küçültme: önerilen paketler kurulmuyor, gerekenler açıkça listede;
  laptop Wi-Fi ve ses firmware'i eklendi

## v0.9.1 — Bakım

- [x] Paket kurulum testi CI'da: dosya çakışmaları ISO'dan önce, dakikalar içinde yakalanır
- [x] Açılış testi panel eklentisinin karakulakd ile konuştuğunu da kontrol eder
  (yeni panel imzalanana kadar uyarı, sonra zorunlu)
- [x] Bütün sayfaların ekran görüntüleri her derlemede (v0.9.3)
- [x] Eskiyen araçların güncellenmesi (GitHub eylemleri, wasm-pack)
- [x] CHANGELOG.md

## v0.9.2 — Günlük kullanım 2

- [x] Ekran paylaşımı (Meet, Zoom, Discord): ekran yöneticisi görüntüyü
  xdg-desktop-portal'a verir, Firefox oradan alır (ADR 0013).
- [x] Orta tıkla yapıştırma (seçili metin)
- [x] Güç modu: Performans / Dengeli / Pil tasarrufu (power-profiles-daemon)
- [x] İki klavye düzeni: Super+Boşluk ile geçilir, panelde hangisinin açık olduğu görünür
- [x] zbus 6'ya geçiş (#3)

## v0.9.3 — Ekran görüntüleri

- [x] Açılış testi panelin bütün sayfalarını sırayla açar ve her birinin ekran
  görüntüsünü alır (derlemenin `boot-test` dosyalarında)

## v0.9.4 — Toparlama

- [x] Ekran paylaşımında farenin bulunduğu ekran paylaşılır ("Paylaş"a
  tıkladığın ekran), artık hep ilk ekran değil
- [x] README güncel durumu anlatıyor (cage ve v0.1 kapsamı kalktı)

## v0.9.5 — Tarayıcıda kurulum

- [x] Kurulum sayfası (canlı sistemde panelde ve yeni sekmede "Karakulak'ı kur"):
  disk, ad, kullanıcı adı, şifre, bilgisayarın adı (ADR 0014)
- [x] Dil, klavye, saat dilimi ve Wi-Fi ağları canlı sistemden aynen geçer
- [x] BIOS ve UEFI, Secure Boot dahil
- [x] Her derlemede sanal diske otomatik kurulum ve kurulan sistemin açılış testi
- [x] Yanına kurulum ve şifreli disk (v1.0'da, ADR 0015)

## v0.9.7 — Sürüm adayı

- [x] Firefox sistemin dilinde açılıyor (varsayılan Türkçe)
- [x] Otomatik kurulum testi hem BIOS hem UEFI ile
- [x] Açılış testinin sayfa ekran görüntüleri gerçekten sayfaları gösteriyor
- [x] İlk yayın (v0.9.7): imzalı panel, kurulum sayfası, GitHub'da ISO

## v1.0 — İlk sürüm

- [x] Kurulum tamamen tarayıcının içinde: diğer sistemlerin yanına (diskteki
  boş alana) ve şifreli disk; Debian'ın kurulum ekranı açılış menüsünden
  kalktı (ADR 0015)
- [x] Güvenlik: bağımlılıklardaki bilinen açıklar kapatıldı (serde_json, url)
- [ ] Gerçek donanımda test
- [x] İlk resmi sürüm (v1.0.0): ISO, OVA ve qcow2 GitHub'da
- [ ] Duyuru

## v1.0.1 — Bakım

- [x] Yeni panel, hoş geldin ve kilit sayfaları imzalı (1.0.0 eski eklentilerle çıkmıştı)
- [x] 10 GB alt sınırı tek yerde; kurulum sayfası onu karakulakd'den okur (#13)
- [x] README'de derleme adımları CI ile aynı (#15)
- [x] Yol haritasının İngilizcesi (#16)
- [x] CI: Rust derlemeleri önbellekte, kabuk betikleri shellcheck'ten geçer (#18, #19)
- [x] Açılış testinde sırayı test belirler: her ekran görüntüsü kendi sayfasını
  gösterir (#20)
- [x] Kurulum testi sabit 150 saniye beklemez, ekranın oturmasını bekler (#21)

## v1.0 — Kalite: 50 madde

Amaç: her sayfa güzel görünsün, ilk denemede anlaşılsın, klavyeyle de
kullanılsın.

**Ortak tasarım**

- [x] 1. Ortak stil dosyası (`theme.css`): renkler, yazı, boşluklar, düğmeler,
  alanlar, kartlar; bütün sayfalar aynı dili konuşur
- [x] 2. Simge seti (tek SVG dosyası); sayfalarda emoji yerine simgeler
- [x] 3. Klavye odağı her düğmede görünür; düğmeler dokunmaya yetecek büyüklükte
- [x] 4. Bildirim kutusu: hatalar ve "Kaydedildi" gibi mesajlar köşede çıkar,
  kendiliğinden kaybolur
- [x] 5. Boş ve yükleniyor görünümleri (boş klasör, cihaz yok...)
- [x] 6. Sayfa dili doğru, Firefox'un "Bu sayfayı çevir?" kutusu çıkmaz (#5, #6)
- [x] 7. Her sayfanın sekmede kendi simgesi ve başlığı
- [x] 8. Yumuşak geçişler; "hareketi azalt" seçiliyse hiç hareket yok

**Panel**

- [x] 9. Hızlı ayar kutucukları: Wi-Fi, Bluetooth, Rahatsız etme, Gece ışığı
- [x] 10. Uygulamalar simgeli ızgarada: Dosyalar, Terminal, Görevler, Ayarlar
- [x] 11. Güç düğmeleri simgeli ve onaylı; onay metni İngilizcede de doğru
- [x] 12. Pil simgesi, yüzde ve kalan süre
- [x] 13. Parlaklıkta monitör modeli yerine "Ekran", "Ekran 2"
- [x] 14. Wi-Fi: sinyal ve kilit simgeleri, bağlı ağ en üstte, ağı unutma
- [x] 15. Rahatsız etme: bildirimler susar
- [x] 16. Ses: sessizdeyken kaydırıcı soluk, çıkış cihazı seçimi sade
- [x] 17. Takvim: tarihe tıklayınca ay görünümü

**Yeni sekme ve ilk açılış**

- [x] 18. Yeni sekmede sık girilen siteler, simgeleriyle
- [x] 19. Yeni sekmede selam ("Günaydın") ve Dosyalar/Ayarlar kısayolları
- [x] 20. Hoş geldin sayfası adım adım: dil, Wi-Fi, gizlilik, bitti
- [x] 21. Gizlilik seviyeleri kart olarak, neyin değiştiği açıkça yazılı

**Dosyalar**

- [x] 22. Kenar çubuğu simgeli ve sayfanın dilinde (İngilizcede "Ev" değil "Home"),
  Çöp de orada
- [x] 23. Tıklanabilir yol çubuğu
- [x] 24. Izgara görünümü (resimler küçük resimle) ve liste görünümü
- [x] 25. Sağ tık menüsü
- [x] 26. Klavye: Enter, Backspace, Delete, F2, Ctrl+C/X/V/A, oklar
- [x] 27. Sürükle-bırak ile klasöre taşıma
- [x] 28. Çöp: geri yükle, çöpü boşalt
- [x] 29. Dosya türüne göre simge; ad, boyut ve tarihe göre sıralama
- [x] 30. Tarayıcının açılır kutuları yerine sayfa içinde ad yazma
- [x] 31. USB belleğin adı sayfanın dilinde, boyutu doğru

**Görevler ve terminal**

- [x] 32. Firefox tek satır, program adları kesilmez (#8, #9)
- [x] 33. Sıralama ve arama
- [x] 34. "Zorla kapat" onay ister
- [x] 35. Terminalde yazı boyutu Ctrl+artı/eksi, hatırlanır
- [x] 36. Terminal renkleri Karakulak'la uyumlu, açık ve koyu

**Ayarlar**

- [x] 37. Bölümler solda bir menüde; ayar arama kutusu
- [x] 38. Hakkında: sürüm, işlemci, bellek, disk, güncelleme durumu
- [x] 39. Şifre değiştirme (şifreli diskte disk şifresi de değişir)
- [x] 40. Sade dil: "dim in software" gibi teknik yazılar anlaşılır hale
- [x] 41. Fare ve touchpad: hız, doğal kaydırma, dokunarak tıklama
- [x] 42. Saat: 24 saat ya da 12 saat
- [x] 43. Görünüm: açık, koyu ya da sisteme göre; vurgu rengi seçimi

**Kilit ve kurulum**

- [x] 44. Kilit ekranı: Caps Lock uyarısı, yanlış şifrede sallanma, pil durumu
- [x] 45. Kurulum adım adım: Nereye → Disk → Sen → Özet
- [x] 46. Şifre göster/gizle ve şifre gücü (#11)
- [x] 47. Kurulum bitince özet ve yeniden başlatma

**Dağıtım ve bakım**

- [x] 48. Hazır sanal makine imajları: OVA (VirtualBox, VMware) ve qcow2
  (Proxmox, QEMU); ilk açılışta kendi şifreni seçersin
- [x] 49. `karakulakd --version`, sorun raporunda kurulum kaydı (#14, #23)
- [x] 50. Yardım güncel, aranabilir, sistem gereksinimleriyle (#17)
