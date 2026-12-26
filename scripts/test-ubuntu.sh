#!/usr/bin/env bash
# Exercise the installed package on private X11 and Wayland displays.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
cleanup() {
    for pid in ${app:-} ${compositor:-}; do
        kill "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
    done
    rm -rf -- "$work"
}
trap cleanup EXIT
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/config"
export LIBGL_ALWAYS_SOFTWARE=1
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET
paperbak encode demo/julia.png --no-encrypt -o "$work/sample.pdf"
test -s "$work/sample.pdf"
test -x /usr/lib/paperbak/paperbak-render
# rfd loads libdbus at runtime, so launching the main window alone won't catch a missing library.
python3 -c 'import ctypes; ctypes.CDLL("libdbus-1.so.3")'
desktop-file-validate /usr/share/applications/PaperBak.desktop
xvfb-run -a -s "-screen 0 1280x900x24" bash -ec '
    paperbak-gui --input demo/julia.png &
    app=$!
    trap "kill $app 2>/dev/null || true" EXIT
    timeout 30 xdotool search --sync --onlyvisible --name "^PaperBak$"
    sleep 1
    kill -0 "$app"
'
weston --backend=headless-backend.so --socket=paperbak-test --idle-time=0 \
    --width=1280 --height=900 --no-config --log="$work/weston.log" &
compositor=$!
export WAYLAND_DISPLAY=paperbak-test
for i in {1..150}; do
    [[ -S "$work/$WAYLAND_DISPLAY" ]] && break
    sleep 0.1
done
if [[ ! -S "$work/$WAYLAND_DISPLAY" ]]; then cat "$work/weston.log"; exit 1; fi
WAYLAND_DEBUG=client paperbak-gui --input demo/julia.png 2>"$work/client.log" &
app=$!
for i in {1..300}; do
    if grep -Eq 'wl_surface[@#][0-9]+\.attach\(wl_buffer' "$work/client.log"; then
        sleep 1
        kill -0 "$app"
        echo 'PaperBak rendered on Wayland and opened on X11'
        exit 0
    fi
    kill -0 "$app" 2>/dev/null || break
    sleep 0.1
done
tail -n 25 "$work/client.log"
exit 1
