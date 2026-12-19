#!/bin/sh
# Run by QEMU for each connection from karakulak-tour in the boot test: reads
# a page's name, takes a screenshot of the screen, then answers "ok" so the
# tour opens the next page. Results go to tour.log in the output folder.
#
# Usage: tests/tour-screenshot.sh <work dir with monitor.sock> <output dir>
read -r page || exit 0
case "$page" in
'' | *[!a-z]*) exit 0 ;;
screen) name=screen ;;
*) name="page-$page" ;;
esac
echo "screendump $1/$name.ppm" | socat - UNIX-CONNECT:"$1/monitor.sock" >/dev/null
sleep 2
if python3 "$(dirname "$0")/check_screen.py" "$1/$name.ppm" "$2/$name.png" >>"$2/tour.log" 2>&1; then
	echo "$name: shown" >>"$2/tour.log"
else
	echo "$name: looks empty" >>"$2/tour.log"
fi
echo ok
