#!/bin/sh
# Installs the ISO to a virtual disk the way the install page does
# (karakulakd --install, started by the kernel option karakulak.install-test),
# then boots the disk alone and takes a screenshot. Fails if the installer
# fails or the installed system shows no user interface.
#
#   whole    the whole, empty disk
#   free     the free space next to an EFI partition and another system's,
#            which must come out unchanged
#   encrypt  the whole disk, encrypted; the password is typed while starting
#   vm       the whole disk with user and password karakulak; once the
#            installed system has started, scripts/build-vm-images.sh turns
#            the disk as it was before that start into the VM images
#            (VERSION names them, "dev" if unset)
#
# Usage: tests/disk-install-test.sh karakulak.iso [output-dir] [bios|uefi] [whole|free|encrypt|vm]
# Needs: qemu-system-x86_64, xorriso, socat, python3, sfdisk, mkfs.fat (vm: qemu-img); for UEFI the
# OVMF firmware (OVMF_CODE and OVMF_VARS set its files, Ubuntu's by default)
set -e

iso=$(realpath "$1")
out=$(realpath "${2:-boot-test}")
firmware="${3:-bios}"
variant="${4:-whole}"
name="$firmware-$variant"
mkdir -p "$out"
work=$(mktemp -d)

# UEFI: the same firmware variables for both boots, so the boot entry the
# installer adds is there when the disk starts.
uefi=""
if [ "$firmware" = uefi ]; then
	cp "${OVMF_VARS:-/usr/share/OVMF/OVMF_VARS_4M.fd}" "$work/vars.fd"
	# q35: OVMF does not bring up the older i440fx board's CD drive.
	uefi="-machine q35 -drive if=pflash,format=raw,readonly=on,file=${OVMF_CODE:-/usr/share/OVMF/OVMF_CODE_4M.fd} -drive if=pflash,format=raw,file=$work/vars.fd"
fi

xorriso -osirrox on -indev "$iso" -extract /live/vmlinuz "$work/vmlinuz" -extract /live/initrd.img "$work/initrd.img" \
	>/dev/null 2>&1
# Raw, so the free test can lay out "another system" with sfdisk beforehand.
truncate -s 30G "$work/disk.img"
option=karakulak.install-test
if [ "$variant" = free ]; then
	option=karakulak.install-test=free
	# An EFI partition and 12 GiB of someone else's data (a known pattern).
	printf 'label: gpt\nstart=2048, size=1048576, type=U\nstart=1050624, size=25165824, type=EBD0A0A2-B9E5-4433-87C0-68B6B72699C7\n' |
		sfdisk -q "$work/disk.img"
	mkfs.fat -F 32 -C "$work/efi.img" 524288 >/dev/null
	dd if="$work/efi.img" of="$work/disk.img" bs=512 seek=2048 conv=notrunc status=none
	python3 -c "import sys; sys.stdout.buffer.write(bytes(range(256)) * 4096 * 16)" >"$work/pattern"
	dd if="$work/pattern" of="$work/disk.img" bs=512 seek=1050624 conv=notrunc status=none
	sfdisk -d "$work/disk.img" | grep '^/' >"$work/before.txt"
elif [ "$variant" = encrypt ]; then
	option=karakulak.install-test=encrypt
elif [ "$variant" = vm ]; then
	option=karakulak.install-test=vm
fi

kvm=""
[ -w /dev/kvm ] && kvm="-enable-kvm -cpu host"

stop() {
	[ -f "$work/qemu.pid" ] && kill "$(cat "$work/qemu.pid")" 2>/dev/null || true
	rm -rf "$work"
}
trap stop EXIT

# shellcheck disable=SC2086 # $kvm and $uefi hold several arguments
qemu-system-x86_64 $kvm $uefi -m 4G -smp 2 \
	-kernel "$work/vmlinuz" -initrd "$work/initrd.img" \
	-append "boot=live components username=karakulak hostname=karakulak console=ttyS0 systemd.journald.forward_to_console=1 $option" \
	-cdrom "$iso" \
	-drive file="$work/disk.img",format=raw,if=virtio \
	-device virtio-vga -display none \
	-nic user,model=virtio-net-pci \
	-serial file:"$out/install-$name-console.log" \
	-daemonize -pidfile "$work/qemu.pid"

log="$out/install-$name-console.log"
echo "Installing ($firmware, $variant)..."
deadline=$(($(date +%s) + 1200))
until grep -a -q "Karakulak is installed" "$log"; do
	if grep -a -q "karakulak-install.*failed" "$log" ||
		[ "$(date +%s)" -gt "$deadline" ]; then
		echo "The installation failed. End of the console log:"
		grep -a "karakulak-install" "$log" | tail -30
		exit 1
	fi
	sleep 5
done
echo "Installed"
kill "$(cat "$work/qemu.pid")"
sleep 3

if [ "$variant" = free ]; then
	sfdisk -d "$work/disk.img" | grep '^/' >"$work/after.txt"
	if [ "$(grep -cxF -f "$work/before.txt" "$work/after.txt")" != 2 ]; then
		echo "The other partitions changed:"
		cat "$work/before.txt" "$work/after.txt"
		exit 1
	fi
	if ! dd if="$work/disk.img" bs=512 skip=1050624 count=$(($(stat -c %s "$work/pattern") / 512)) status=none |
		cmp -s - "$work/pattern"; then
		echo "The other system's data changed"
		exit 1
	fi
	echo "The other partitions are unchanged"
fi

# The images are made from the disk before its first start, so every
# copy starts fresh (its own machine id, the welcome page).
[ "$variant" = vm ] && cp --sparse=always "$work/disk.img" "$work/image.img"

# The installed system alone: no ISO, booting from the disk with GRUB.
# shellcheck disable=SC2086
# The network traffic is kept: the first packet comes from the installed
# system's NetworkManager, after the encrypted disk is open. The firmware
# must not send any: OVMF has its own virtio-net driver and may try a
# network boot (DHCP) before the disk's, so the card is an e1000 without
# its boot ROM, which only Linux can drive.
qemu-system-x86_64 $kvm $uefi -m 4G -smp 2 \
	-drive file="$work/disk.img",format=raw,if=virtio \
	-device virtio-vga -display none \
	-netdev user,id=net -device e1000,netdev=net,romfile= \
	-object filter-dump,id=dump,netdev=net,file="$work/net.pcap" \
	-monitor unix:"$work/monitor.sock",server,nowait \
	-daemonize -pidfile "$work/qemu.pid"

monitor() {
	echo "$1" | socat - UNIX-CONNECT:"$work/monitor.sock" >/dev/null
}

if [ "$variant" = encrypt ]; then
	# Typed a few times, in case the prompt was not up yet (a wrong try is
	# asked again).
	for wait in 40 30 30; do
		sleep "$wait"
		[ "$(stat -c %s "$work/net.pcap" 2>/dev/null || echo 0)" -gt 24 ] && break
		echo "Typing the disk password"
		for key in d e n e m e ret; do
			monitor "sendkey $key"
		done
	done
fi

# The installed system shows the lock screen (a Firefox page) at start:
# wait until the screen shows a user interface that holds still (the boot
# splash keeps moving), at most 400 seconds.
echo "Waiting for the installed system to start..."
check="$(dirname "$0")/check_screen.py"
deadline=$(($(date +%s) + 400))
sleep 30
while [ "$(date +%s)" -lt "$deadline" ]; do
	monitor "screendump $work/now.ppm"
	sleep 2
	if [ -f "$work/before.ppm" ] &&
		python3 "$check" "$work/now.ppm" "$work/now.png" "$work/before.ppm" >/dev/null; then
		break
	fi
	mv "$work/now.ppm" "$work/before.ppm"
	sleep 8
done
# Let the page finish drawing, then the screenshot for people to look at.
sleep 5
monitor "screendump $work/installed.ppm"
sleep 2
python3 "$check" "$work/installed.ppm" "$out/installed-$name.png"
echo "Started after $((400 - deadline + $(date +%s))) seconds"
# A 24-byte pcap is only its header: the system never got as far as the network.
if [ "$(stat -c %s "$work/net.pcap")" -le 24 ]; then
	echo "The installed system did not start (no network traffic)"
	exit 1
fi

if [ "$variant" = vm ]; then
	"$(dirname "$0")/../scripts/build-vm-images.sh" "$work/image.img" "$out" "${VERSION:-dev}"
fi
