# Changelog

What changed in each version, for people using Karakulak. The roadmap with
what is still to come is in [ROADMAP.en.md](ROADMAP.en.md) (in Turkish:
[ROADMAP.md](ROADMAP.md)).

## Unreleased

- Files lists only drives that hold a filesystem: an empty floppy drive
  (every QEMU virtual machine has one) showed up as "USB stick, 0 GB".

## 1.0.1: The new pages, signed

- 1.0.0 carried the old signed extensions by mistake (Mozilla had refused
  the uploads), and its Files page showed an error. 1.0.1 has the new
  panel, welcome and lock pages from 1.0.0's list.
- The install page reads the smallest disk size from the installer, so the
  two can no longer disagree.
- The README's build steps now give the same ISO as GitHub Actions.
- The roadmap in English.
- Tests: the boot test takes each page's screenshot when the page is shown;
  the install test waits for the installed system instead of a fixed time;
  shell scripts are checked with shellcheck; Rust builds are cached.
- Tests: the encrypted install test really types the disk password again
  (the firmware's network traffic had made it skip that step).

## 1.0.0: First release

- A new look for every page: light or dark (or as the system), an accent
  colour, icons instead of emoji, messages in the corner, larger text and
  less motion when wanted (Settings → Appearance, Accessibility).
- Panel: quick switches for Wi-Fi, Bluetooth, Do not disturb and Night
  light; a calendar under the clock; battery time left; signal and lock
  icons on Wi-Fi networks, forget a network, show the Wi-Fi password; restart
  and shut down ask first.
- Files: icon and list views with thumbnails, a clickable path, sorting,
  right click, drag and drop, keyboard shortcuts, the trash with restore and
  empty; names in the page's language.
- Task manager: Firefox is one row, system programs are listed apart,
  search and sorting; force quit asks first.
- Settings: a menu with search; new sections for appearance, mouse and
  touchpad, account (change the password, also the disk's when it is
  encrypted) and about this computer.
- Welcome page step by step: keyboard, the internet, privacy level.
- Lock screen: Caps Lock warning, battery, show the password.
- Install page in three steps, with show password and a strength meter.
- Help can be searched and lists the system requirements.
- Notifications stay quiet under Do not disturb and open the right page.
- Terminal colours follow the theme; the mouse wheel scrolls back.
- Ready virtual machines: an OVA for VirtualBox and VMware and a qcow2 for
  QEMU/KVM and Proxmox; the first start asks for your own password.
- Install next to other systems: the install page can use a disk's free
  space and leaves its partitions alone; the boot menu then lists the other
  systems too.
- Encrypted disk: one tick on the install page; the password is asked while
  the computer starts.
- Debian's text installer is gone from the boot menu; installing happens
  only in the browser.
- The install page no longer lists floppy drives or disks you cannot write
  to, asks you to plug in the charger when the laptop runs on battery, and
  says where the full log is when installing fails.
- The panel shows Karakulak's error messages in Turkish too.
- Security fixes in libraries karakulakd and the extensions use (serde_json,
  url).
- Closing the last tab no longer leaves an empty screen: Firefox (and the
  panel with it) opens again.
- No Wi-Fi section, and no "no Wi-Fi device" error, on computers without Wi-Fi.

## 0.9.7: Release candidate

- Firefox speaks the system's language (Turkish by default) instead of always
  English, and no longer offers to translate Turkish pages.
- Every build installs to a virtual disk with both BIOS and UEFI.
- The boot test's page screenshots show the pages (Firefox was not reached).

## 0.9.5: Installing in the browser

- "Install Karakulak" in the panel and on the new tab page of the live system:
  choose a disk, your name and a password. Language, keyboard, time zone and
  Wi-Fi networks carry over. BIOS and UEFI, with Secure Boot.
- The whole disk is used; installing next to another system still goes
  through Debian's installer in the boot menu.
- Every build installs to a virtual disk and boots the result.

## 0.9.4: Tidying up

- Screen sharing shares the screen under the pointer (where you clicked
  "Share"), not always the first one.
- The README describes Karakulak as it is now.

## 0.9.3: Screenshots

- The boot test opens every panel page (new tab, panel, files, terminal,
  tasks, settings, help, shortcuts, problem report) and keeps a screenshot of
  each in the build's `boot-test` files.

## 0.9.2: Everyday use

- Screen sharing on video call sites (Meet, Zoom, Discord) through
  xdg-desktop-portal-wlr; the first screen is shared for now.
- Middle-click pastes the selected text.
- Power mode in the panel: Performance, Balanced, Power saver.
- A second keyboard layout in Settings; Super+Space switches, the panel shows
  which one is on.
- D-Bus through zbus 6 (zbus 5's parts were unmaintained).

## 0.9.1

- CI installs the package on Debian before building the ISO, so clashing files
  fail within minutes.
- The boot test checks that the panel extension talks to karakulakd.
- Extensions are signed only for releases (Mozilla rate-limits uploads).
- Firewall rules moved to `/etc/karakulak/nftables.conf`; automatic update
  settings to `52karakulak-auto-upgrades` (both clashed with Debian's files).
- GitHub Actions updated to their current versions.

## 0.9.0: Release readiness

- Updates for installed systems: the `karakulak` package and a signed APT
  repository at <https://onurbaydas.github.io/karakulak/apt>.
- Releases carry the ISO, `SHA256SUMS` and its signature.
- Dependency audit on every build; DDC/CI no longer pulls in a vulnerable
  YAML parser. See [docs/security-review.md](docs/security-review.md).
- Help page, problem report (a local file, nothing is sent), text size and
  high contrast.
- Smaller image; Intel Wi-Fi, Realtek, Atheros and laptop sound firmware added.

## 0.8.0: Control and privacy

- Task manager, notifications (USB, updates, battery, downloads), keyboard
  shortcuts page (Super+/), file search and image preview.
- Guest session: an empty Firefox in memory, deleted at the end.
- Browse through Tor; backup and restore of the Firefox profile and settings.

## 0.7.0: Privacy and hardware

- Brightness through the backlight or the monitor (DDC/CI) first, GPU gamma
  otherwise; screens power off when idle; locking before sleep is guaranteed.
- Per-network random Wi-Fi addresses, WireGuard VPN, sound device selection,
  fractional scaling, English interface, magnifier, Bluetooth pairing codes.

## 0.6.0: Daily use and testing

- `vm.sh`, a boot test in CI, volume and brightness keys, touchpad tapping,
  idle dimming and locking, low battery warning, screenshots, night light,
  recommended extensions.

## 0.5.0: Settings

- Language, keyboard, time zone, privacy level, updates, firewall, printers.

## 0.4.0: Look

- Windows side by side (Super+arrows), theme with the tab bar at the bottom,
  new tab page, logo and boot splash.

## 0.3.0: Files

- File manager with USB sticks, terminal, screen resolution and scale.

## 0.2.0: Controlling the computer

- karakulakd, the system panel, Karakulak's own Rust compositor with a lock
  screen and one Firefox window per screen.

## 0.1.0: It boots

- Debian-based ISO, installable or live, that starts straight into Firefox;
  first-run privacy choice.
