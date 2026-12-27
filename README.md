# Moop

**Mo**bile deskt**op**: turn an Android phone into a coding desktop you open in any browser.

Switch on the app, open the phone's address on a computer on the same Wi-Fi, and you get a full desktop with VS Code, a terminal, files, a real Chromium browser and a system monitor. Everything runs on the phone, without root. The computer only needs a browser.

![VS Code and a terminal running Python in Moop](docs/images/desktop.jpg)

## What you get

- **VS Code**: the real editor, through [code-server](https://github.com/coder/code-server), with extensions from Open VSX.
- **Terminal**: tabs, and sessions that keep running when you close the page. Python and Git are included, and `pkg install` adds more, such as `openjdk-21` for Java.
- **Files**: Moop's own Home folder and the phone's photos, videos and downloads. Preview files, or drag them to and from your computer.
- **Browser**: Chromium with tabs, extensions and sound, running on the phone.
- **Monitor**: load and clock speed for each core, memory, battery, network, storage and Moop's processes.
- **A proper desktop**: movable and snapping windows, full screen, an app drawer, light and dark modes, wallpapers and adjustable glass.

| Files and Monitor, dark mode | Chromium |
|---|---|
| ![Files and Monitor in dark mode](docs/images/monitor.jpg) | ![Chromium showing Wikipedia](docs/images/browser.jpg) |

![The app drawer](docs/images/apps.jpg)

## Status

Moop is an early version. It has been tested on one phone: a Redmi Note 9 Pro Max with Android 12 and 6 GB of memory. Expect rough edges on others.

**You need**
- A 64-bit ARM phone with Android 10 or newer
- About 700 MB free for Python, Git and VS Code, and 1.4 GB more for Chromium
- A current browser on a computer on the same network

## Install

There is no ready-made download yet, so build it first (see [Build](#build)). Then turn on USB debugging on the phone, connect it, and run:

```sh
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
```

1. Open Moop on the phone and turn on **Desktop**.
2. Open the address it shows, such as `https://192.168.1.50:8443`, in a browser on your computer.
3. The browser warns about the certificate, because your phone made it itself. Continue past the warning, or [install the certificate](#certificate).
4. Check that the code on the computer matches the one on the phone, then tap **Approve**.
5. Install the developer tools from the notification centre, and Chromium from the Browser window.

Moop needs `targetSdk 28` to run the programs it installs, so it can't be published on Google Play.

### Certificate

Without it, most things work, but some VS Code previews and extension pages don't. **Settings → Certificate** in Moop has the download and the steps for each system. On Windows, choose the **Trusted Root Certification Authorities** store yourself. The automatic choice puts it in the wrong place.

### If programs stop by themselves

Android 12 and newer may stop an app's programs once there are more than 32, which many browser tabs plus VS Code can reach. On Android 12 you can raise the limit from a computer:

```sh
adb shell device_config put activity_manager max_phantom_processes 256
```

This applies to every app on the phone, and Android may reset it. To undo it:

```sh
adb shell device_config delete activity_manager max_phantom_processes
```

## Security

Moop gives a browser control of a terminal and your phone's files, so it is careful about who gets in:

- Each new browser must be approved on the phone, and can be removed there at any time.
- All traffic is encrypted. The phone's certificate authority can only vouch for private network addresses.
- VS Code and Chromium listen on private sockets, never on the network.

Know the limits too:

- **Use it only on networks you trust, and never expose it to the internet.** It has had no independent security review.
- **Chromium runs without its sandbox**, which isn't available inside an Android app. A website that exploits a Chromium bug could reach Moop's files and your phone's storage.
- Programs you run in Moop have the same access as Moop itself.

## How it works

```
Computer's browser ── HTTPS and WebSockets ──> Moop server (Rust, inside the app)
                                                 ├─ desktop interface, files, terminals, monitor
                                                 ├─ VS Code     (code-server, private socket)
                                                 └─ Chromium    (private VNC display and sound)
Android app (Kotlin) ── starts the server, approves browsers, reports the battery
```

The developer tools are [Termux](https://termux.dev) packages. They are built for Termux's own folder, `/data/data/com.termux`, so Moop rewrites that path while installing them. This works because `moop.phone` has exactly as many characters as `com.termux`. **If you change the app ID, keep it at 10 characters.**

| Folder | Contents |
|---|---|
| `android/` | The phone app: Kotlin, one screen and a background service |
| `server/` | The server: a Rust workspace with one small crate per feature |
| `web/` | The desktop: Svelte 5 and TypeScript, one folder per app |
| `scripts/` | Build and test scripts |
| `docs/` | Design notes and pictures |

To add an app to the desktop, create a folder in `web/src/apps/` and add one entry to `web/src/shell/registry.ts`.

## Build

You need the Android SDK with an NDK, a JDK that runs the Android Gradle plugin 9, Node.js 22 or newer, and Rust with the Android target. On Windows, run the scripts in Git Bash.

```sh
rustup target add aarch64-linux-android
export ANDROID_HOME=/path/to/Android/Sdk
bash scripts/build.sh
```

The first build also downloads the Termux base system and checks it against a pinned checksum.

### Tests

```sh
cd web && npm run check && npm test   # the interface
bash scripts/test-server.sh           # from the main folder: the server, on a connected phone
```

## Known limits

- If the phone's address changes, browsers have to be approved again.
- Moop doesn't start by itself after the phone restarts.
- Only one computer at a time can use the Browser window.
- Android hides other apps' processes, so Monitor lists only Moop's.
- Python packages and VS Code extensions that only ship desktop Linux programs won't work.

## Built with

[Termux](https://github.com/termux/termux-packages) and the [Termux User Repository](https://github.com/termux-user-repository/tur), [code-server](https://github.com/coder/code-server), [Chromium](https://www.chromium.org), [TigerVNC](https://tigervnc.org), [noVNC](https://novnc.com), [xterm.js](https://xtermjs.org), [Svelte](https://svelte.dev), [axum](https://github.com/tokio-rs/axum) and [Lucide](https://lucide.dev) icons. Each has its own licence.

Moop isn't affiliated with Google, Microsoft or the Termux project. The page in the Chromium picture is from [Wikipedia](https://en.wikipedia.org/wiki/Solar_System), CC BY-SA 4.0.
