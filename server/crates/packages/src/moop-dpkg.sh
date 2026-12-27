#!/data/data/moop.phone/files/usr/bin/bash
# Called by apt instead of dpkg. Termux packages are built for a different app folder, so each
# one is repacked for ours after apt has verified its signature, then given to the real dpkg.
set -euo pipefail
export LC_ALL=C
OLD=data/data/com.termux NEW=data/data/moop.phone
W=$(mktemp -d "$TMPDIR/repack.XXXXXX"); trap 'rm -rf "$W"' EXIT
repack() {
  local d="$W/x$RANDOM$RANDOM" out="$W/$(basename "$1")"
  dpkg-deb -R "$1" "$d"
  if [ -d "$d/data/data/com.termux" ]; then mv "$d/data/data/com.termux" "$d/data/data/moop.phone"; fi
  find "$d" -type l -lname "*$OLD*" -print0 | while IFS= read -r -d '' l; do ln -sfn "$(readlink "$l" | sed "s#$OLD#$NEW#g")" "$l"; done
  { grep -rlZ --binary-files=text "$OLD" "$d" || true; } | while IFS= read -r -d '' f; do
    # write through the existing inode so mode and hardlinks survive
    sed "s#$OLD#$NEW#g" "$f" > "$W/t"; cat "$W/t" > "$f"
  done
  for m in preinst postinst prerm postrm config; do [ ! -f "$d/DEBIAN/$m" ] || chmod 755 "$d/DEBIAN/$m"; done
  # Some packages list settings files they don't contain, which only matters when building.
  if [ -f "$d/DEBIAN/conffiles" ]; then
    while IFS= read -r f; do [ ! -e "$d$f" ] || printf '%s\n' "$f"; done < "$d/DEBIAN/conffiles" > "$W/t"
    cat "$W/t" > "$d/DEBIAN/conffiles"
  fi
  dpkg-deb -Znone -b "$d" "$out" >/dev/null; rm -rf "$d"; REPLY=$out
}
args=()
for a in "$@"; do
  if [[ $a == *.deb && -f $a ]]; then repack "$a"; args+=("$REPLY")
  elif [[ -d $a ]] && compgen -G "$a/*.deb" >/dev/null; then mkdir -p "$W/r"; for f in "$a"/*.deb; do repack "$f"; mv "$REPLY" "$W/r/"; done; args+=("$W/r")
  else args+=("$a"); fi
done
dpkg "${args[@]}"
