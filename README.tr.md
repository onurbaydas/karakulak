<p align="center"><img src="docs/brand/logo.svg" width="160" alt="Karakulak logosu"></p>

# Karakulak

**Tarayıcının işletim sistemi olduğu bir Linux dağıtımı.**

[English](README.md)

Karakulak açılır açılmaz Firefox'a düşer. Masaüstü ortamı yoktur: sekmeler görev
çubuğudur, her araç (dosya yöneticisi, ayarlar, sistem tepsisi) bir tarayıcı
eklentisidir.

> *Karakulak*, Türkçede "kara kulak" demek. Dünya bu hayvanı bizim verdiğimiz
> adla tanır: caracal.

<p align="center"><img src="docs/screenshots/newtab.png" alt="Karakulak'ın yeni sekme sayfası"></p>

**[Canlı demoyu dene](https://onurbaydas.github.io/karakulak/demo/)** ·
**[ISO'yu indir](https://github.com/onurbaydas/karakulak/releases/latest)** ·
**[Web sitesi](https://onurbaydas.github.io/karakulak/)**

## Durum

Sürüm 1.0.0: günlük kullanım için gereken her şey var. Açılıyor, diske
kuruluyor (BIOS ve UEFI) ve kendini güncelliyor. Her derleme sanal makinede
test ediliyor. Her sürümde neyin değiştiği [CHANGELOG.md](CHANGELOG.md)
dosyasında.

Katkıya açık.
[good first issue](https://github.com/onurbaydas/karakulak/labels/good%20first%20issue)
etiketli işler küçük, ne yapılacağı yazılı ve başlamak için iyi bir yer.

## Ekran görüntüleri

| | |
|---|---|
| ![Panel](docs/screenshots/panel.png) | ![Dosyalar](docs/screenshots/files.png) |
| ![Ayarlar](docs/screenshots/settings.png) | ![Görev yöneticisi](docs/screenshots/tasks.png) |
| ![Terminal](docs/screenshots/terminal.png) | ![Kurulum](docs/screenshots/install.png) |

## Sistem gereksinimleri

- 64 bit x86 (Intel ya da AMD), 2 çekirdek
- 4 GB bellek
- En az 10 GB disk (20 GB önerilir)
- BIOS ya da UEFI

Sanal makinede ekran kartı olarak virtio'yu, UEFI için q35 makine tipini seç.

## Hazır sanal makineler

Her sürüm kurulmuş ve denenmiş bir sanal makine olarak da gelir:

- `karakulak-<sürüm>-amd64.ova`: VirtualBox ve VMware, Dosya → İçe aktar.
  VirtualBox'ta ekran kartı VMSVGA kalsın.
- `karakulak-<sürüm>-amd64.qcow2`: QEMU/KVM, virt-manager, GNOME Kutular,
  Proxmox. Ekran kartı olarak virtio'yu seç.

Kullanıcı adı ve şifre `karakulak`; ilk açılışta hoş geldin sayfası kendi
şifreni seçmeni ister.

## İçinde neler var

- Debian (trixie) tabanlı ISO: diske kurulur, istersen önce canlı denenir
- Otomatik giriş, ardından Karakulak'ın kendi Wayland ekran yöneticisi (Rust,
  Smithay); her ekranda tam ekran Firefox, şifreyle kilitlenir
- Firefox, Mozilla'nın resmi APT deposundan; hoş geldin sayfasında gizlilik
  seviyesi seçimi: standart, sıkı ya da paranoyak
- Sekmeler görev çubuğu; Wi-Fi, Bluetooth, ses, parlaklık, pil ve güç için
  panel eklentisi
- Dosyalar, terminal, görevler ve ayarlar eklenti sayfası; arkalarında native
  messaging ile konuşan Rust daemon'u (karakulakd)
- Karakulak'ın kendi imzalı APT deposundan güncellemeler

## Derleme

Adımlar [.github/workflows/build-iso.yml](.github/workflows/build-iso.yml)
dosyasındaki `compositor`, `deb` ve `iso` işleriyle aynı. Root erişimi olan
bir Debian trixie (ya da trixie container'ı) ve Rust ([rustup](https://rustup.rs))
gerekir.

```sh
# Derleme araçları ve ekran yöneticisinin kütüphaneleri
sudo apt install live-build build-essential pkg-config libudev-dev libseat-dev \
  libinput-dev libgbm-dev libdisplay-info-dev libxkbcommon-dev libwayland-dev \
  libegl-dev libpam0g-dev

# karakulakd, kurulum programı ve ekran yöneticisi
cargo build --release --manifest-path daemon/Cargo.toml
cargo build --release --manifest-path compositor/Cargo.toml

# karakulak paketi: imaja kurulur, kurulu sistemler güncellemeleri bununla
# alır. Sürüm numarası düşük, yayınlanan paketler bunun yerini alsın diye.
scripts/build-deb.sh 0.0.1 config/packages.chroot

# Programlar imaja doğrudan da girer
install -D -m 755 daemon/target/release/karakulakd config/includes.chroot/usr/bin/karakulakd
install -D -m 755 compositor/target/release/karakulak-compositor config/includes.chroot/usr/bin/karakulak-compositor

lb config
sudo lb build
```

ISO (`live-image-amd64.hybrid.iso`) reponun kök dizinine düşer. Firefox
eklentileri Mozilla'nın imzasıyla zaten repoda
(`config/includes.chroot/usr/share/karakulak/extensions`). Kendin derlemek
istersen adımlar [extensions/BUILDING.md](extensions/BUILDING.md) dosyasında.

`main` dalına yapılan her push GitHub Actions'ta da ISO üretir. ISO'yu ilgili
çalıştırmanın artifact'lerinden indirebilirsin.

Sanal makinede denemek için:

```sh
./vm.sh live-image-amd64.hybrid.iso
```

## Katkı

[CONTRIBUTING.md](CONTRIBUTING.md) dosyasına bak. Commit'ler imzalı (DCO) olmalı.

## Lisans

[GPL-3.0](LICENSE)
