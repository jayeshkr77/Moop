# Runs Chromium on a display of its own, for as long as Chromium is open.
# Needs: FOLDER (private, for sockets), SCALE, HOME, TMPDIR and the tools on PATH.

# Gives each program its own process group. Otherwise a signal meant for this script would also
# take the display away from Chromium before it has saved its state.
set -m
export DISPLAY=:7 XDG_RUNTIME_DIR="$FOLDER" XDG_CONFIG_HOME="$HOME/.config" PULSE_SERVER="unix:$FOLDER/pulse.sock"
screen="$FOLDER/screen.sock"

finish() {
  trap - TERM EXIT
  # Gone first, so that whoever loses the display can tell that Chromium has closed.
  rm -f "$screen"
  [ -z "$chromium" ] || { kill "$chromium" 2>/dev/null; wait "$chromium"; }
  kill $(jobs -p) 2>/dev/null
}
trap finish TERM EXIT

# Left behind when Android stops everything at once.
rm -f "$FOLDER"/*.sock "$TMPDIR/.X7-lock" "$TMPDIR/.X11-unix/X7" "$HOME/.config/chromium/"Singleton*

# Only sockets in our private folder: nothing on the network, nothing other apps can reach.
Xvnc $DISPLAY -geometry 1280x720 -depth 24 -SecurityTypes None -rfbport -1 -rfbunixpath "$screen" \
  -nolisten tcp -nolisten local &
pulseaudio -n --daemonize=no --use-pid-file=no --exit-idle-time=-1 --log-level=error \
  -L "module-native-protocol-unix socket=$FOLDER/pulse.sock" \
  -L "module-null-sink sink_name=moop rate=48000 channels=2" \
  -L "module-simple-protocol-unix socket=$FOLDER/sound.sock source=moop.monitor record=true playback=false format=s16le rate=48000 channels=2" &

for _ in $(seq 100); do [ -S "$TMPDIR/.X11-unix/X7" ] && break; sleep 0.05; done
openbox --config-file "$FOLDER/openbox.xml" &

# Android may end programs once apps have started more than 32. So tabs share processes where they
# can, and the message bus and crash reporter, which have nobody to talk to here, stay off.
export DBUS_SESSION_BUS_ADDRESS=unix:path=/dev/null
chromium-browser --no-first-run --no-default-browser-check --password-store=basic --disable-breakpad \
  --force-device-scale-factor="$SCALE" --process-per-site --renderer-process-limit=4 &
chromium=$!
wait "$chromium"
chromium=
