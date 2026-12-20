# Desk Cat

A real kitten that sits on your Windows taskbar and keeps you company while you focus.

- Sits or lies down on the taskbar and meows now and then; clicks pass through everywhere except the cat.
- Click the cat: it meows (or hops, if lying down) and a menu opens with **Pet**, **Play** and the focus timer.
- **Pet**: a hand strokes the kitten's head, it leans into it, purrs and hearts float up. Stroking the cat with the mouse does the same.
- **Play**: the kitten rolls over on its back.
- Focus: a 25 or 50 minute session, or a 5 minute break.
- Strolls along the taskbar now and then, and turns round at the edge of the screen.
- Naps now and then: it stretches out and sleeps with little "z"s floating up. Click it to wake it.
- **Close browser** (Windows): the cat jumps onto the top edge of the browser window in front, walks along it to the close button, meows and closes it, then walks back. It asks the browser to close the way its own X button does, so the browser can still ask about open tabs and brings them back next time. It never does this on its own: only from the menu, the tray, or at the start of a focus session if "Close the browser when focus starts" is ticked in the tray.
- **Fetch my file**: like in the reel, the cat opens your work file (or folder) and pulls its window in from the right edge of the screen to the middle. Choose the file the first time (or with "Choose the file to fetch…" / "…or choose a folder…" in the tray), or drop any file or folder onto the cat. Programs and scripts are never opened. On macOS moving another app's window needs Accessibility permission (System Settings › Privacy & Security › Accessibility › Desk Cat); without it the file just opens.
- **Walk** (menu or tray) sends the cat for a stroll right away.
- `DESKCAT_DEMO=walk,fetch:/path/to/file` runs those actions on start and logs to stderr, for trying things without clicking.
- While you focus, the kitten lies down and watches the timer. When the session ends it rolls over, a chime plays and it tells you to take a break.
- Drag the cat to move it. The tray icon has the same timer options, plus pet, play, size, sound on/off, hide/show, "put back in the corner" and quit.
- Meow and purr sounds are synthesized with Web Audio (the source videos are silent).
- Turkish or English, following the system language.

Built with [Tauri 2](https://tauri.app), which uses the system web view instead of bundling a browser, so the app stays small (the cat clips are about 5 MB).

## Layout

| Path | What |
|---|---|
| `src/` | The page in the window: `index.html`, `style.css`, `main.js`, and the cat clips in `src/clips/` |
| `src-tauri/` | Rust side: window placement, click-through, tray menu |
| `assets/source/` | Original green-screen videos and their license (`SOURCES.md`) |
| `scripts/build-clips.sh` | Turns the source videos into transparent loops (needs ffmpeg) |

## Clips

`scripts/build-clips.sh` keys out the green screen and writes two versions of each clip:

- `.webm` (VP9 with alpha): what Windows plays (WebView2).
- `.mov` (HEVC with alpha): what macOS plays (WKWebView), for local testing. Building these needs a Mac.

To change which part of a video is used, edit the `CLIPS` table at the top of the script and run `npm run clips`.

## Run and build

```bash
npm install
npm run dev        # run locally (macOS or Windows)
npm run build      # build installers for the OS you are on
```

Windows installers can also be built without a Windows PC: push this folder to GitHub and run the **Windows build** workflow (`.github/workflows/windows.yml`). The `.exe` and `.msi` appear as a downloadable artifact of the run.

The installers are not code-signed, so Windows SmartScreen will warn on first install ("More info" → "Run anyway") until a signing certificate is added.

Preview the page in any Chromium browser: serve `src/` and open `http://localhost:PORT/?webm`.
