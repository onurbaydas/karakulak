# 0016. Ready virtual machine images

- Status: accepted
- Date: 2026-12-19

## Context

Trying Karakulak in a virtual machine meant booting the ISO and installing
it first. Most people who try a new system do it in VirtualBox, VMware,
virt-manager or Proxmox, and expect an image they can import and start.

## Decision

Each release carries two images, made by CI from the ISO:

- an OVA (OVF 1.0 with a streamOptimized VMDK): SATA disk, e1000 network,
  2 processors, 4 GB, BIOS boot; VirtualBox and VMware import it;
- a qcow2 (zstd compressed) for QEMU/KVM based tools.

They are not built separately: `tests/disk-install-test.sh … bios vm` does
the same unattended install as the other install tests (user and password
`karakulak`), copies the disk before its first start, starts the installed
system and checks the screen, and only then turns the copy into the images
(`scripts/build-vm-images.sh`). So every image is an install that was
shown to work, and every copy starts fresh: its own machine id, the welcome
page.

The password everyone knows must not stay. The installer leaves
`~/.config/karakulak/change-password`; while it is there, the welcome page
asks for a new password first, and changing the password removes it.

BIOS, not UEFI: VirtualBox and VMware create BIOS machines by default and
an OVA cannot reliably ask for UEFI in both.

The images take about 20 minutes, so CI makes them on version tags and when
started by hand, not on every push. Each is about 1.7 GB, under GitHub's
2 GiB limit for release files.

## Consequences

- Releases have two more files to download; SHA256SUMS covers them.
- The images are only as up to date as the release; updates come in
  through the normal updates afterwards.
- In VirtualBox the display adapter must stay VMSVGA (the default for
  Debian); the old VBoxVGA has no driver the compositor can use.
