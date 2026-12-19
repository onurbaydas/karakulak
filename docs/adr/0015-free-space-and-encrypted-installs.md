# 0015. Installing next to other systems, encrypted disks, no debian-installer

- Status: accepted
- Date: 2026-12-19

## Context

The install page (ADR 0014) only erased whole disks. Installing next to
Windows, or on an encrypted disk, still meant debian-installer's text
screens in the boot menu, which nothing tested and which failed at "Install
the GRUB boot loader" (#22).

A full partition editor (resizing, moving, choosing mount points) is a lot
of code, and shrinking someone else's file system is the riskiest thing an
installer does. Windows can shrink its own partition safely (Disk
Management, "Shrink Volume"), and people installing next to it are usually
told to do that first anyway.

## Decision

The install page offers two choices on top of the disk:

- **Where:** the whole disk, or its largest free (unpartitioned) area. In
  the free area the installer only adds partitions (`sfdisk --append`);
  existing ones are never written to. On UEFI an EFI partition that is
  already there is shared, otherwise one is made. GRUB's menu then shows
  for 5 seconds with the other systems in it (`os-prober`), and the
  firmware's fallback loader (`EFI/BOOT`) is left to whoever owns it.
- **Encrypt:** the system partition is LUKS2 with the user's password, and a
  separate 1 GiB `/boot` stays readable for GRUB. The password is asked
  while starting, on the Plymouth screen, in the keyboard layout chosen in
  Settings (`KEYMAP=y` in the initramfs).

The page shows each disk's free space (from `lsblk`, as the live user); the
installer works it out again as root from `sfdisk --json`. Both use
`daemon/src/free_space.rs`.

debian-installer leaves the ISO (`--debian-installer none`), with its
preseed.

## Consequences

- Everything from the first boot to the installed system happens in the
  browser.
- No resizing: without free space, people shrink a partition with the other
  system's own tools first. The page says so.
- One password for the disk and the user; changing the user's password
  later does not change the disk's (`cryptsetup luksChangeKey`).
- No manual partitions, no separate /home, no LVM.
- `tests/disk-install-test.sh` also installs next to an EFI partition and
  another system's data (which must come out byte for byte the same) and
  to an encrypted disk (typing the password while starting), on every
  build.
- Supersedes the debian-installer part of ADR 0006.
