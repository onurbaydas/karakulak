<p align="center"><img src="docs/brand/logo.svg" width="160" alt="Karakulak logo"></p>

# Karakulak

**A Linux distribution where the browser is the operating system.**

[Türkçe](README.tr.md)

Karakulak boots straight into Firefox. There is no desktop environment: tabs are
the taskbar, and every tool (file manager, settings, system tray) is a browser
extension.

> *Karakulak* means "black ear" in Turkish. The world knows this animal by the
> name we gave it: the caracal.

<p align="center"><img src="docs/screenshots/newtab.png" alt="Karakulak's new tab page"></p>

**[Try the live demo](https://onurbaydas.github.io/karakulak/demo/)** ·
**[Download the ISO](https://github.com/onurbaydas/karakulak/releases/latest)** ·
**[Website](https://onurbaydas.github.io/karakulak/)**

## Status

Version 1.0.1: everything for daily use is there. It boots, installs to disk
(BIOS and UEFI) and updates itself; every build is tested in a virtual machine.
What changed in each version is in [CHANGELOG.md](CHANGELOG.md).

Contributions are welcome. Issues labelled
[good first issue](https://github.com/onurbaydas/karakulak/labels/good%20first%20issue)
are small, described and a good place to start.

## Screenshots

| | |
|---|---|
| ![Panel](docs/screenshots/panel.png) | ![Files](docs/screenshots/files.png) |
| ![Settings](docs/screenshots/settings.png) | ![Task manager](docs/screenshots/tasks.png) |
| ![Terminal](docs/screenshots/terminal.png) | ![Install](docs/screenshots/install.png) |

## System requirements

- 64-bit x86 (Intel or AMD), 2 cores
- 4 GB memory
- A disk of at least 10 GB (20 GB recommended)
- BIOS or UEFI

In a virtual machine, choose the virtio display adapter, and a q35 machine
for UEFI.

## Ready virtual machines

Each release also comes as a ready virtual machine, installed and tested:

- `karakulak-<version>-amd64.ova`: VirtualBox and VMware, File → Import.
  In VirtualBox keep the VMSVGA display adapter.
- `karakulak-<version>-amd64.qcow2`: QEMU/KVM, virt-manager, GNOME Boxes,
  Proxmox. Pick the virtio display adapter.

The user and password are `karakulak`; at the first start the welcome page
asks you to choose your own password.

## What's in it

- Debian (trixie) based ISO: install to disk, or try it live first
- Auto-login into Karakulak's own Wayland compositor (Rust, Smithay), Firefox
  fullscreen on every screen, locked with your password
- Firefox from Mozilla's official APT repository; a welcome page to choose a
  privacy level: standard, strict or paranoid
- Tabs as the taskbar; a panel extension for Wi-Fi, Bluetooth, sound,
  brightness, battery and power
- Files, terminal, tasks and settings as extension pages, backed by a Rust
  daemon (karakulakd) over native messaging
- Signed updates from Karakulak's own APT repository

## Building

The same steps as the `compositor`, `deb` and `iso` jobs in
[.github/workflows/build-iso.yml](.github/workflows/build-iso.yml). It needs
Debian trixie (or a trixie container) with root access and Rust
([rustup](https://rustup.rs)).

```sh
# Build tools and the compositor's libraries
sudo apt install live-build build-essential pkg-config libudev-dev libseat-dev \
  libinput-dev libgbm-dev libdisplay-info-dev libxkbcommon-dev libwayland-dev \
  libegl-dev libpam0g-dev

# karakulakd, the installer and the compositor
cargo build --release --manifest-path daemon/Cargo.toml
cargo build --release --manifest-path compositor/Cargo.toml

# The karakulak package, installed into the image (and how installed systems
# get updates). A low version, so released packages replace it.
scripts/build-deb.sh 0.0.1 config/packages.chroot

# The programs also go into the image directly
install -D -m 755 daemon/target/release/karakulakd config/includes.chroot/usr/bin/karakulakd
install -D -m 755 compositor/target/release/karakulak-compositor config/includes.chroot/usr/bin/karakulak-compositor

lb config
sudo lb build
```

The ISO, `live-image-amd64.hybrid.iso`, ends up in the repository root. The
Firefox extensions are already in the repository, signed by Mozilla
(`config/includes.chroot/usr/share/karakulak/extensions`); building them
yourself is described in [extensions/BUILDING.md](extensions/BUILDING.md).

Every push to `main` also builds an ISO in GitHub Actions; download it from
the run's artifacts.

Try it in a virtual machine:

```sh
./vm.sh live-image-amd64.hybrid.iso
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Commits must be signed off (DCO).

## License

[GPL-3.0](LICENSE)
