#!/bin/sh
# Boots the ISO in QEMU without a window, waits for the session, and takes a
# screenshot of the first screen and of every panel page. Fails if auto-login
# never happens or the first screen stays blank.
#
# Usage: tests/boot-test.sh karakulak.iso [output-dir]
# Needs: qemu-system-x86_64, xorriso, socat, python3
#
# karakulak-tour, in the live system, leads: it opens a page, then connects
# to 10.0.2.100:7000, which QEMU hands to tests/tour-screenshot.sh, and waits
# until the screenshot is taken before opening the next one.
set -e

iso=$(realpath "$1")
out=$(realpath "${2:-boot-test}")
mkdir -p "$out"
work=$(mktemp -d)

# Boot the live system's kernel directly, so no boot menu is in the way and
# the console goes to a log file.
xorriso -osirrox on -indev "$iso" -extract /live/vmlinuz "$work/vmlinuz" -extract /live/initrd.img "$work/initrd.img" \
	>/dev/null 2>&1

kvm=""
[ -w /dev/kvm ] && kvm="-enable-kvm -cpu host"

# shellcheck disable=SC2086 # $kvm holds several arguments
qemu-system-x86_64 $kvm -m 4G -smp 2 \
	-kernel "$work/vmlinuz" -initrd "$work/initrd.img" \
	-append "boot=live components username=karakulak hostname=karakulak console=ttyS0 systemd.journald.forward_to_console=1 karakulak.tour" \
	-cdrom "$iso" \
	-device virtio-vga -display none \
	-nic user,model=virtio-net-pci,guestfwd=tcp:10.0.2.100:7000-cmd:"$(realpath "$(dirname "$0")")/tour-screenshot.sh $work $out" \
	-serial file:"$out/console.log" \
	-monitor unix:"$work/monitor.sock",server,nowait \
	-daemonize -pidfile "$work/qemu.pid"

stop() {
	kill "$(cat "$work/qemu.pid")" 2>/dev/null || true
	rm -rf "$work"
}
trap stop EXIT

# The journal is forwarded to the serial console, so the log shows the
# auto-login on tty1 and the compositor's own messages.
wait_for() {
	echo "Waiting for: $2"
	deadline=$(($(date +%s) + $1))
	until grep -a -q "$3" "$out/console.log" 2>/dev/null; do
		if [ "$(date +%s)" -gt "$deadline" ]; then
			echo "Gave up. End of the console log:"
			tail -60 "$out/console.log"
			exit 1
		fi
		sleep 5
	done
}

# Like wait_for, but only warns: for checks that need extension versions
# Mozilla has not signed yet.
expect() {
	echo "Expecting: $2"
	deadline=$(($(date +%s) + $1))
	until grep -a -q "$3" "$out/console.log" 2>/dev/null; do
		if [ "$(date +%s)" -gt "$deadline" ]; then
			echo "WARNING: not seen: $2"
			return 0
		fi
		sleep 5
	done
	echo "Seen: $2"
}

wait_for 300 "auto-login" "New session .* of user karakulak"
wait_for 120 "the compositor to light up a screen" "screen connected"

# The panel extension starts karakulakd for notifications: proof that the
# signed extension, native messaging and karakulakd all work.
expect 120 "Karakulak's panel extension talking to karakulakd" "karakulakd: watching system events"

# karakulak-tour takes the screenshots: the first screen, then every page.
wait_for 900 "the tour of the panel pages" "karakulak-tour.*done"
cat "$out/tour.log"
# The first screen must show something; an empty page only warns.
if ! grep -qx "screen: shown" "$out/tour.log"; then
	echo "The first screen stayed blank"
	exit 1
fi
for page in newtab popup files terminal tasks settings help shortcuts report install; do
	grep -qx "page-$page: shown" "$out/tour.log" || echo "WARNING: the $page page looks empty or was not taken"
done
