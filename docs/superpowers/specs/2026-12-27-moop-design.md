# Moop: a mobile desktop served from your phone

Moop = **Mo**bile deskt**op**. The wordmark expands into "Mobile desktop" when the phone app starts and when the browser desktop loads. The app ID must be **exactly 10 characters** (`moop.phone`); see Native tools.

## Context

Use the connected phone as a development machine. Turn on an app, open the phone's address in any browser on the same network, and get a fast, minimal desktop with VS Code, a file explorer, terminals, Python/Java and a system monitor.

**Your decisions**
- V1 is coding only: no Android app streaming or phone-screen mirroring.
- Elevated access comes through Wireless debugging. No root.
- Each new browser is approved on the phone.
- Desktop with movable windows; light and dark modes.
- Setup installs only Python, Git and VS Code (plus the Node it needs). Java is added later with `pkg install openjdk-21`.
- Browser first, monitor projection second.
- Server in Rust. Code and folders follow SOLID principles.

**My assumption:** native tools, no Debian. You questioned Debian but didn't answer the follow-up on trade-offs. The cost is that some VS Code extensions and pip packages that ship only desktop-Linux binaries won't work.

**Checked on the phone and package repositories**
- Redmi Note 9 Pro Max, Android 12 / MIUI 14, arm64, 5.5 GB RAM (nearly full at the time), 35 GB free, 866 Mbps Wi-Fi.
- Native builds exist for Python 3.14, JDK 17/21/25, Node 24 and Git (Termux repo), and code-server 4.151 (community TUR repo).
- The installed Play Store Termux declares no `RUN_COMMAND` permission, so our app can't drive it. Moop must be self-contained.
- No video over USB-C, per compatibility lists. Miracast services are present.

## Architecture

**Everything runs on the phone**: the app, server, VS Code, terminals and your files. The PC is only used to build and install the app; afterwards any computer just needs a browser.

```
Browser ──HTTPS/WebSocket──> moop server (one Rust binary, inside the APK)
                               ├─ desktop UI (embedded static files)
                               ├─ files API, terminals (PTY), monitor stream
                               └─ proxy /code/ ──unix socket──> code-server
Android app (Kotlin) ──stdin/stdout JSON──> starts/stops server, approves browsers
adb over localhost ──> `moop monitor` as shell user (full process stats)
```

| Unit | Responsibility |
|---|---|
| `android/` | One screen: on/off, address, pending and approved browsers, setup progress, permissions. Foreground service with wake and Wi-Fi locks. Kotlin with platform Views. |
| `server/` | Rust: tokio, axum, rustls. A workspace of small crates; see Code structure. |
| `web/` | Svelte 5 + Vite + TypeScript. Window manager, taskbar, and lazy-loaded Files, Terminal, Monitor, VS Code and Settings. |

**Why Rust:** no garbage-collector pauses and low memory use, which matters on this phone. It won't make VS Code, Python or Java faster, since those are separate programs. Most perceived speed comes from streaming, lazy loading and a small UI.

**Native tools**
- Termux packages hard-code `/data/data/com.termux`. A 10-character app ID gives a path of the same length, so it can be replaced byte for byte without breaking binaries.
- First run downloads the Termux bootstrap (checksum pinned in the APK), then extracts and patches it.
- Apt calls a small `dpkg` wrapper that unpacks each verified `.deb` (`dpkg-deb -R`), patches paths, contents and symlinks, repacks it and runs the real dpkg. `pkg install` then works normally.
- I found no published precedent for this, so it is tested first.
- **Fallback:** Termux's `proot` maps the original path. Still no Debian, but file-heavy work is slower.
- `targetSdk 28` is required to run downloaded programs. Fine for sideloading, but rules out the Play Store.

**Security**
- An unknown browser sees a 6-digit code. The phone shows the same code with Approve/Deny. Approval sets a random `HttpOnly; Secure; SameSite=Strict` token, stored hashed and revocable in the app.
- Every API, WebSocket and proxied route requires the token; WebSockets also check Origin. Pending requests are rate-limited.
- code-server listens only on a private unix socket, so other phone apps can't reach it.
- HTTPS uses a per-phone certificate authority, name-constrained to private IP ranges. The certificate is reissued when the IP changes.
- Clicking through the browser warning is enough for most use. **VS Code previews and extension pages need the CA certificate installed on the computer**; Settings offers the download and steps.

**Elevated access**
- `adb` from the `android-tools` package pairs with the phone's own Wireless debugging, once, from the app.
- It is used for full CPU/process stats, force-stopping apps, and raising Android 12's 32-child-process limit, which can otherwise kill language servers.
- The app tries to re-enable Wireless debugging after a reboot. MIUI may block this; then you switch it on by hand.
- Without it everything still works, but Monitor shows only Moop's own processes, memory, storage and battery.

## Code structure

```
android/app/src/main/java/moop/phone/
  ui/  service/  server/  pairing/  setup/
server/crates/
  core/       domain types and traits only; no I/O or framework code
  auth/  tls/  files/  terminal/  monitor/  editor/  packages/
  http/       routes and WebSockets; depends on core traits
  app/        main: reads config, wires implementations together
web/src/
  shell/      windows, taskbar, theme
  apps/       files/ terminal/ monitor/ editor/ settings/
  api/        typed clients; the only code that talks to the server
  ui/         shared controls
docs/
```

| Principle | How it applies here |
|---|---|
| Single responsibility | One feature per crate or folder; HTTP handlers only translate requests, logic lives in the feature crate. |
| Open/closed | A new desktop app is a new folder plus one registry entry; the shell doesn't change. |
| Liskov substitution | Basic and elevated process sources pass the same contract tests. |
| Interface segregation | Small traits (`FileReader`, `FileWriter`, `ProcessSource`, `TokenStore`), not one large service. |
| Dependency inversion | Feature crates and `http` depend on `core` traits; only `app` knows the concrete types. |

Traits are added only where there are two implementations or a test needs a substitute, so the structure doesn't become boilerplate.

## What v1 does

- **Files:** Home and Phone storage, list/grid, breadcrumbs, multi-select, copy/move/rename/delete, drag-and-drop upload, download (folders as zip), image/text preview, Open in VS Code, Open terminal here. Projects live in Home, because phone storage can't run programs or hold symlinks.
- **Terminal:** tabs; sessions survive closing the browser and reattach with scrollback.
- **Run:** `.py` and `.java` files run in a terminal from Files. If Java is missing, it offers the install command.
- **VS Code:** code-server with the Open VSX store. Starts on first open; stops after an idle period with no clients to free memory.
- **App drawer:** every app and the phone's folders, with search. Opened from the dock.
- **Full screen:** the green window button gives one app the computer's whole screen; the bars return at the top edge. The menu bar button does the same for the whole desktop.
- **Monitor:** CPU per core, memory/swap, storage, network, temperature, battery, sortable processes with End process (confirmed). Samples only while open.

**Visual design:** flat neutral surfaces, 1px borders, small radii, one muted accent, compact type, a real icon set. The front window's title bar and sidebar, the menu bar, dock, menus and notifications are blurred glass over the wallpaper (requested 2026-12-27); content stays solid. No glow, emoji or decorative cards. Follows the system theme with a manual override, and VS Code matches. Motion under 150 ms, respecting reduced-motion. Drag to edges to snap; layout is restored on reload.

**Targets (measured on this phone)**
- Desktop usable in under 1 s on LAN; shell JS under 60 KB gzipped, excluding terminal and VS Code
- Terminal echo under 30 ms median
- 5,000-file folder shown in under 300 ms
- Server under 15 MB RAM when idle

VS Code itself needs several hundred MB, and Java's language server considerably more. On this phone, expect small and medium projects to be comfortable and large Java ones not.

- **Browser** (added on request): real Chromium from Termux's x11 repository, as an ordinary program with its own profile, so Google sign-in, extensions and bookmarks work as usual. It draws on a private TigerVNC display, reached through a unix socket and passed on to noVNC in the page over a WebSocket. PulseAudio records its sound for a second WebSocket. One viewer at a time; it stops 15 minutes after the window closes, or at once when its last tab closes. Installed separately (about 1.4 GB). Android offers no Chromium sandbox here, so a page that exploits a Chromium bug would gain Moop's own access. This replaced a WebView that Google refused to let people sign in from.

## Build order

0. **Prove the risky parts on the phone** before building UI, and report back:
   - patched bootstrap runs; `pkg install python git` works
   - code-server starts, extension host works (may need the documented "report platform as linux" shim), Python extension installs
   - self-pairing over Wireless debugging, elevated stats, process limit
   - memory use with VS Code open

   If path patching fails, switch to the `proot` fallback. If code-server fails both ways, I stop and discuss it with you.
1. **Foundation:** Android app, Rust server, TLS, pairing, empty desktop with window manager and themes.
2. **Files and Terminal**
3. **VS Code and Run**
4. **Monitor and elevated access**
5. **Hardening:** reconnects, IP change, reboot, MIUI battery settings, performance targets, accessibility.

At the start: `git init`, save this design to `docs/superpowers/specs/2026-12-27-moop-design.md`, and write the detailed task plan. Rust must be installed on the PC (`rustup` with the GNU Windows toolchain, which avoids Visual Studio, plus the `aarch64-linux-android` target and `cargo-ndk`); the Android SDK, NDK and Node are already there. Installing on the phone uses `adb install`; MIUI may ask you to allow it. The existing Termux app is untouched.

## Later: monitor projection (separate design)

- Your HDMI monitor would need a Miracast HDMI dongle. **Don't buy one yet.**
- First test on a simulated second display whether MIUI lets installed browsers and apps open in windows there. That needs no hardware.
- If it works, the phone shows this same desktop UI on that display, with a Bluetooth keyboard and mouse. V1 prepares for this only by keeping the UI independent of browser-only features.

## Verification

- **Rust tests:** path handling, pairing/revocation, unauthenticated access refused on every route, certificate reissue, `.deb` patching with a fixture package.
- **Web tests:** window manager (snap, focus, restore) and file-list behaviour.
- **On the phone, end to end via Chrome on this PC:**
  1. Fresh install → setup → open address → approve on phone → desktop appears.
  2. Upload a folder, edit a `.py` in VS Code, run it, see output.
  3. `pkg install openjdk-21`, then run a `.java` file.
  4. Close the browser mid-command, reopen, session is intact.
  5. Compare Monitor with `adb shell top`; end a test process.
  6. Revoke the browser → access stops immediately, including open terminals.
  7. Reboot the phone and toggle Wi-Fi → service recovers, or the app says exactly what to switch on.
  8. Leave the screen off for 30 minutes with VS Code connected → still running.
- Measure each target and report the actual numbers. Check light and dark by screenshot at 1366×768 and 1920×1080.
