# Karakulak Roadmap

[Türkçe](ROADMAP.md)

Rule: everything happens inside Firefox. No user interface outside the browser.

A stage is finished when its "Done when" items have been tried on a real
machine or in a virtual machine.

## v0.1 — It boots

- [x] Debian based ISO: try it live or install it to disk
- [x] Automatic login at start, Firefox full screen
- [x] Privacy level choice on the welcome page
- [x] License, contributing guide, CI

Done when: the ISO boots in a virtual machine, installs, the installed system
starts with Firefox, and the chosen privacy level is applied.

## v0.2 — Control the computer

Extensions cannot touch the computer. A small program written in Rust
(`karakulakd`) sits in between. Firefox runs it through native messaging, and
the extensions send it commands.

- [x] `karakulakd`: a Rust program that takes commands from Firefox and answers
- [x] System panel extension: an icon in the toolbar
  - [x] Shut down, restart, sleep
  - [x] Clock and date
  - [x] Battery status
  - [x] Volume up/down
  - [x] Wi-Fi list and connecting
  - [x] Bluetooth: on/off, connect to paired devices
  - [x] Bluetooth: search for and pair new devices (devices that ask for no code)
  - [x] Screen brightness: laptop screens and external monitors with DDC/CI
- [x] Lock screen: locks at start, before sleep and with "Lock" in the panel.
  While locked, the compositor hides every window and shows only the lock
  page (a kiosk Firefox with an empty profile). The compositor checks the
  password with PAM.
- [x] Sleep when the lid closes (systemd-logind does this by default)
- [x] Our own Rust compositor (Smithay), replacing cage. Needed for:
  - [x] The lock screen (above)
  - [x] The basics: opens Firefox to fill the screen (for now as a window
    inside another desktop, `./dev.sh session`)
  - [x] Brightness: the compositor darkens the picture, works on every screen
  - [x] Running on real screens without a desktop (DRM/KMS, several graphics
    cards); replaced cage in the ISO
  - [x] A separate Firefox window on each screen (an empty screen asks Firefox
    for a new window)
  - [x] Brightness: hardware first, otherwise the graphics card's colour table
    (gamma)

Done when: you can connect to Wi-Fi from the panel and shut the computer down.
After sleep the password is asked. With two monitors each screen gets its own
Firefox. Everything is tried in Firefox on our own computer first, then goes
into the ISO.

## v0.3 — Files

- [x] File manager ("Files" in the panel): browse folders, open a file in
  Firefox, new folder, rename, copy, move, move to the trash
- [x] A USB stick shows up when plugged in, mounts when clicked, and "Eject"
  removes it safely
- [x] The Downloads folder ready on the left
- [x] Terminal ("Terminal" in the panel): the shell runs in a real PTY in
  `karakulakd`, the screen is drawn by `vt100` (Rust, WebAssembly); colours,
  cursor, Ctrl+Shift+C/V
- [x] Monitor settings ("Settings" in the panel): resolution and scale,
  remembered per monitor

Done when: you can copy a file from USB into the home folder and open it in
Firefox. You can run a command in the Terminal tab.

## v0.4 — Look

- [x] Window layout: several Firefox windows side by side on one screen
  (Super+←/→ half screen, Super+↑ full screen, Super+Shift+←/→ to another
  screen, Alt+Tab between windows, drag a tab out to an edge to snap)
- [x] New tab and home page: clock, search, most visited sites
- [x] Theme: Firefox's bars at the bottom, tabs like a taskbar, Karakulak's
  colours
- [x] Logo (docs/brand/logo.svg) and boot splash (Plymouth, with the disk
  password screen)

Done when: every screen from boot to the desktop looks like Karakulak's.

## v0.5 — Settings

- [x] Settings page: language, keyboard, time zone, privacy level (a polkit
  rule, passwordless only for these settings)
- [x] Updates: security updates every day on their own, "Update now"
- [x] Firewall (nftables): no incoming connections, on/off in Settings
- [x] Printers: CUPS, driverless printers; the CUPS page from Settings

Done when: you can update the system and change its settings without opening
a terminal.

## v0.6 — Everyday use and testing

- [x] `./vm.sh`: opens the ISO in a virtual machine with one command
- [x] An automatic boot test for every ISO on GitHub (with a screenshot)
- [x] Volume and brightness keys
- [x] Touchpad: tap to click, natural scrolling
- [x] When idle the screen dims and locks (not while a video plays); after a
  long idle time the screen turns off (DPMS)
- [x] Low battery warning, sleep at the critical level
- [x] Screenshot with Print Screen (into the Pictures folder)
- [x] Night light
- [x] A small indicator on screen when volume or brightness changes
- [x] Recommended extensions page (like uBlock Origin, installed with one click)

Done when: the ISO boots in a virtual machine and the automatic test passes;
on a laptop the keys, the touchpad and the battery warning work.

## v0.7 — Privacy and hardware

- [x] Brightness through hardware first (backlight, DDC/CI), otherwise gamma;
  an idle screen really turns off (#1, to be tried on real hardware)
- [x] Locked for sure before going to sleep (#2)
- [x] A different MAC address per Wi-Fi network; the computer's name is not
  sent to the network
- [x] WireGuard VPN: load a file in Settings, on/off from the panel
- [x] Choice of sound device, microphone level
- [x] Fractional scale (125%, 150%, 175%...), sharp drawing
  (fractional-scale, viewporter)
- [x] English interface (Turkish or English, following the browser's language)
- [x] Screen magnifier (Super+plus/minus, Super+0 turns it off), around the
  pointer
- [x] Bluetooth devices that ask for a code (the code is shown in the panel)

## v0.8 — Control and privacy

- [x] Task manager: processor, memory, disk; running programs, quitting them
- [x] Notifications: USB, updates, battery, downloads
- [x] Shortcuts page (Super+/)
- [x] Search and image preview in the file manager
- [x] Guest session: leaves no trace, everything is deleted on logout
- [x] Browsing through Tor (on/off in Settings)
- [x] Backup: settings and the Firefox profile to USB, and restoring them

## v0.9 — Getting ready for release

- [x] Security review: dependency scanning (cargo audit) in every build, a
  review of karakulakd and the permission rules (docs/security-review.md)
- [x] Faster extension signing: the source code and build instructions go to
  Mozilla, versions go up once per release
- [x] Karakulak's own APT repository: installed systems get updates (ADR 0012)
- [x] GitHub Releases: ISO, SHA256, signature, list of changes (with the
  version tag)
- [x] Report a problem page: gathers the logs into one file, sends nothing
- [x] Help page (user guide in Turkish and English)
- [x] Accessibility: high contrast, large text
- [x] A smaller ISO: recommended packages are not installed, the needed ones
  are listed explicitly; laptop Wi-Fi and sound firmware added

## v0.9.1 — Maintenance

- [x] Package install test in CI: clashing files are caught in minutes,
  before the ISO
- [x] The boot test also checks that the panel extension talks to karakulakd
  (a warning until the new panel is signed, required after that)
- [x] Screenshots of every page in every build (v0.9.3)
- [x] Updating outdated tools (GitHub actions, wasm-pack)
- [x] CHANGELOG.md

## v0.9.2 — Everyday use 2

- [x] Screen sharing (Meet, Zoom, Discord): the compositor hands the picture
  to xdg-desktop-portal, Firefox takes it from there (ADR 0013).
- [x] Middle click paste (selected text)
- [x] Power mode: Performance / Balanced / Power saver (power-profiles-daemon)
- [x] Two keyboard layouts: switch with Super+Space, the panel shows which one
  is on
- [x] Moving to zbus 6 (#3)

## v0.9.3 — Screenshots

- [x] The boot test opens every panel page in turn and takes a screenshot of
  each (in the build's `boot-test` files)

## v0.9.4 — Tidying up

- [x] Screen sharing shares the screen the pointer is on (the screen where you
  clicked "Share"), no longer always the first one
- [x] The README describes the current state (cage and the v0.1 scope are gone)

## v0.9.5 — Installing in the browser

- [x] Install page ("Install Karakulak" in the panel and on the new tab of
  the live system): disk, name, user name, password, the computer's name
  (ADR 0014)
- [x] Language, keyboard, time zone and Wi-Fi networks carry over from the
  live system as they are
- [x] BIOS and UEFI, Secure Boot included
- [x] Automatic install to a virtual disk in every build, and a boot test of
  the installed system
- [x] Installing next to other systems and an encrypted disk (in v1.0, ADR 0015)

## v0.9.7 — Release candidate

- [x] Firefox opens in the system's language (Turkish by default)
- [x] Automatic install test with both BIOS and UEFI
- [x] The boot test's page screenshots really show the pages
- [x] First release (v0.9.7): signed panel, install page, ISO on GitHub

## v1.0 — First release

- [x] Installing entirely inside the browser: next to other systems (in the
  disk's free space) and on an encrypted disk; Debian's installer is gone
  from the boot menu (ADR 0015)
- [x] Security: known vulnerabilities in dependencies fixed (serde_json, url)
- [ ] Testing on real hardware
- [x] First official release (v1.0.0): ISO, OVA and qcow2 on GitHub
- [ ] Announcement

## v1.0.1 — Maintenance

- [x] The new panel, welcome and lock pages, signed (1.0.0 shipped the old extensions)
- [x] The 10 GB minimum in one place; the install page reads it from
  karakulakd (#13)
- [x] The README's build steps match the CI (#15)
- [x] English roadmap (#16)
- [x] CI: Rust builds are cached, shell scripts go through shellcheck (#18, #19)
- [x] The test leads the boot test's tour: every screenshot shows its own
  page (#20)
- [x] The install test does not wait a fixed 150 seconds; it waits for the
  screen to settle (#21)

## v1.0 — Quality: 50 items

Goal: every page looks good, makes sense on the first try, and works with the
keyboard too.

**Shared design**

- [x] 1. A shared style sheet (`theme.css`): colours, type, spacing, buttons,
  fields, cards; every page speaks the same language
- [x] 2. An icon set (one SVG file); icons instead of emoji on the pages
- [x] 3. Keyboard focus visible on every button; buttons big enough to touch
- [x] 4. Message box: errors and messages like "Saved" appear in the corner
  and go away on their own
- [x] 5. Empty and loading views (empty folder, no devices...)
- [x] 6. The page language is right, Firefox's "Translate this page?" box
  does not appear (#5, #6)
- [x] 7. Every page has its own icon and title in the tab
- [x] 8. Smooth transitions; no motion at all when "reduce motion" is chosen

**Panel**

- [x] 9. Quick setting tiles: Wi-Fi, Bluetooth, Do not disturb, Night light
- [x] 10. Apps in a grid with icons: Files, Terminal, Tasks, Settings
- [x] 11. Power buttons with icons and confirmation; the confirmation text is
  right in English too
- [x] 12. Battery icon, percentage and time left
- [x] 13. "Screen", "Screen 2" instead of the monitor model under brightness
- [x] 14. Wi-Fi: signal and lock icons, the connected network on top, forget
  a network
- [x] 15. Do not disturb: notifications go quiet
- [x] 16. Sound: the slider fades when muted, a simple output device choice
- [x] 17. Calendar: a month view when you click the date

**New tab and first start**

- [x] 18. Frequently visited sites on the new tab, with their icons
- [x] 19. A greeting on the new tab ("Good morning") and Files/Settings
  shortcuts
- [x] 20. The welcome page step by step: language, Wi-Fi, privacy, done
- [x] 21. Privacy levels as cards, with what changes written plainly

**Files**

- [x] 22. The sidebar with icons and in the page's language ("Home" in
  English, not "Ev"), the Trash there too
- [x] 23. A clickable path bar
- [x] 24. Grid view (images as thumbnails) and list view
- [x] 25. Right click menu
- [x] 26. Keyboard: Enter, Backspace, Delete, F2, Ctrl+C/X/V/A, arrows
- [x] 27. Drag and drop into a folder to move
- [x] 28. Trash: restore, empty the trash
- [x] 29. Icons by file type; sorting by name, size and date
- [x] 30. Names typed in the page instead of the browser's pop-up boxes
- [x] 31. The USB stick's name in the page's language, its size right

**Tasks and terminal**

- [x] 32. Firefox is one row, program names are not cut (#8, #9)
- [x] 33. Sorting and search
- [x] 34. "Force quit" asks first
- [x] 35. Terminal text size with Ctrl+plus/minus, remembered
- [x] 36. Terminal colours that fit Karakulak, light and dark

**Settings**

- [x] 37. Sections in a menu on the left; a search box for settings
- [x] 38. About: version, processor, memory, disk, update status
- [x] 39. Changing the password (on an encrypted disk the disk password
  changes too)
- [x] 40. Plain words: technical text like "dim in software" made clear
- [x] 41. Mouse and touchpad: speed, natural scrolling, tap to click
- [x] 42. Clock: 24 hour or 12 hour
- [x] 43. Appearance: light, dark or as the system; accent colour choice

**Lock and install**

- [x] 44. Lock screen: Caps Lock warning, a shake on a wrong password,
  battery status
- [x] 45. Install step by step: Where → Disk → You → Summary
- [x] 46. Show/hide password and password strength (#11)
- [x] 47. A summary and restart when the install finishes

**Distribution and maintenance**

- [x] 48. Ready virtual machine images: OVA (VirtualBox, VMware) and qcow2
  (Proxmox, QEMU); you choose your own password at the first start
- [x] 49. `karakulakd --version`, the installer's log in the problem report
  (#14, #23)
- [x] 50. Help up to date, searchable, with the system requirements (#17)
