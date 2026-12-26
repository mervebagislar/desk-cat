# Desk Cat 🐾

🇬🇧 English · [🇹🇷 Türkçe](README.tr.md)

A real kitten that lives on your desktop. In the corner of your screen it lies curled up with its eyes open, breathing; now and then it gets up to wash a paw, meow, stroll around or doze off. It keeps you company while you work. It times your focus sessions, and if you ask it to, it closes your browser, or opens a work file and pulls its window onto your screen.

Works on **macOS** and **Windows**. The app's interface is in Turkish.

![Desk Cat: sitting, walking, playing, lying down, sleeping](docs/poses.png)

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/panel.png" width="200" alt="The panel that opens when you click the cat"><br><sub>The panel that opens when you click the cat</sub></td>
    <td align="center"><img src="docs/screenshots/focus.png" width="200" alt="Focus timer"><br><sub>Focus timer</sub></td>
    <td align="center"><img src="docs/screenshots/pet.png" width="200" alt="Petting the cat"><br><sub>Pet</sub></td>
    <td align="center"><img src="docs/screenshots/sleep.png" width="200" alt="Sleeping cat"><br><sub>Sleep</sub></td>
  </tr>
</table>

## Download

The latest version is on the **[Releases](../../releases/latest)** page:

| System | File |
|---|---|
| macOS (Apple Silicon: M1 and later) | `Desk-Cat-…-mac.dmg` |
| Windows 10 / 11 (64-bit) | `Desk-Cat-…-windows-setup.exe` (or `.msi`) |

### Installing on macOS

1. Open the `.dmg` and drag **Desk Cat** into **Applications**.
2. On first launch macOS may say the developer cannot be verified: in **System Settings → Privacy & Security**, scroll to the bottom and click **Open Anyway**.
3. The cat appears in the bottom right of the screen; its menu is the cat icon in the menu bar.
4. **Fetch a file** and **Close the browser** touch other apps' windows, so they ask for permission once: turn on **Desk Cat** in **System Settings → Privacy & Security → Accessibility**.

### Installing on Windows

1. Run `…-windows-setup.exe`. It does not need administrator rights.
2. The installer is unsigned, so Windows shows **"Windows protected your PC"**. Click the small **More info** link under the text, then **Run anyway**.
   - If it will not open at all, right-click the file → **Properties** → at the bottom tick **Unblock** → **OK**, then run it again.
3. The cat appears above the taskbar, bottom right. Its menu is among the icons next to the clock (it may be hidden inside the **^** arrow).

## What it does

Click the cat and it meows and opens a panel. The same options are in the menu bar icon (next to the clock on Windows).

| | |
|---|---|
| **Pet** | The cat sits up, looks around, purrs, and hearts float up. You can also pet it by moving the mouse back and forth over it. |
| **Play** | It rears up on its hind legs, bats the air with a paw, then pounces. |
| **Walk** | It gets up and strolls along the bottom of the screen, turns round at the edge, then sits down the way cats do and lies down again. |
| **Sleep** | "I'm going to sleep, don't disturb me." It yawns, curls up and closes its eyes. Click it to wake it. |
| **Close browser** | It climbs to the top of the front browser window, walks to the close button (the red button top left on Mac, the ✕ top right on Windows), presses it with a paw and walks back. |
| **Fetch file** | Asks which file you want (or a folder, via **Fetch folder…** in the menu), opens it and pulls its window in from the right edge of the screen. Drop a file onto the cat and it fetches that one directly. |
| **Focus** | Set the length yourself: **−** / **+** in steps of 5 minutes, or type a number (1–240 min), then **Start**. It remembers your last choice. During focus the cat lies calmly; when time is up a bell rings, it meows and cheers. There is also a **5 min break**. |
| **Name** | Give the cat a name with the **✎** in the panel title. |

When idle, the cat lies curled up with its eyes open and breathes. By itself it also gets up now and then to wash a paw, meow, take a short stroll or doze off.

**Other menu options:** 25 / 50 min focus, stop, *Close the browser when focus starts*, size (small / medium / large), sound on / off, hide / show the cat, put it back in the corner, quit.

**To move the cat**, drag it. Clicks anywhere outside the cat go through to the window behind, so it never gets in your way.

### Safety notes

- The cat **never closes your browser on its own**; only when you ask, or when *Close the browser when focus starts* is ticked and a focus session begins. It presses the window's own close button, so the browser can still ask about open tabs and bring them back next time.
- **Fetch file** opens documents and folders; it **never opens** programs or scripts (`.exe`, `.app`, `.sh`, `.bat`, `.ps1` …).

## Development

Built with [Tauri 2](https://tauri.app): instead of bundling a browser it uses the system web view, which keeps the app small.

| Path | What |
|---|---|
| `src/` | The page in the window: `index.html`, `style.css`, `main.js`; cat clips in `src/clips/`, meow sounds in `src/sounds/` |
| `src-tauri/` | The Rust side: window placement, click-through, the menu, finding and closing the browser (`browser.rs`), pulling windows in (`grab.rs`) |
| `assets/source/`, `assets/ai/` | Source list and licences (`assets/source/SOURCES.md`), and the AI-generated videos. The raw Pixabay videos are not in the repo because of their licence; download them from the links in `SOURCES.md` to rebuild the old clips. |
| `scripts/build-clips.sh` | Removes the green screen and produces the transparent clips (needs ffmpeg) |
| `scripts/mac-install.sh` | Signs the Mac app with a fixed certificate, installs it and makes the `.dmg` |

```bash
npm install
npm run dev                      # run locally
npx tauri build --bundles app    # build the Mac app
./scripts/mac-install.sh         # sign, install to /Applications, make the .dmg in dist-mac/
```

- **Windows installers** can be built without a Windows computer: on GitHub go to **Actions → Windows build → Run workflow** (or push a `v*` tag). The `.exe` and `.msi` can be downloaded when the run finishes.
- **Why the Mac signature matters:** unsigned (ad-hoc) builds get a new fingerprint every build, and macOS forgets the Accessibility permission. `mac-install.sh` signs with the same certificate every time, so the permission survives updates. Set the `DESKCAT_IDENTITY` environment variable to use a different certificate.
- **Clips:** `scripts/build-clips.sh` makes two versions of each clip: `.webm` (VP9 + alpha) for Windows and `.mov` (HEVC + alpha, can only be made on a Mac) for macOS. Which seconds of each source are used is in the `CLIPS` table at the top of the script.
- **Preview the page in a browser:** serve the `src/` folder and open `http://localhost:PORT/?webm` in a Chromium-based browser.
- **Try it without clicking:** `DESKCAT_DEMO=walk,sleep,perch_test` runs those menu actions in order at launch and prints a log to the terminal (`perch_test` walks to the browser's close button but does not press it). On macOS, browser-closing trials are logged to `~/Library/Logs/Desk Cat/desk-cat.log`.

## Credits

- The cat: green-screen videos generated with AI from a reference photo of a cat (sitting, walking, paw washing, lying down, playing, sleeping; Higgsfield). The green screen is removed with `scripts/build-clips.sh`. The videos are in `assets/ai/`.
- The meow sound: taken from an earlier AI-generated walking video. The sources of the Pixabay videos used in the first version are listed in `assets/source/SOURCES.md`; they are no longer used.
