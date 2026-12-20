// Desk Cat front end: picks which kitten clip plays, runs the focus timer
// and tells the Rust side where the mouse should be caught.
const tauri = window.__TAURI__;
const invoke = (cmd, args) => (tauri ? tauri.core.invoke(cmd, args) : Promise.resolve());

// ---------- text ----------
const STRINGS = {
  tr: {
    title: "Odaklanalım mı?",
    f25: "25 dk",
    f50: "50 dk",
    b5: "5 dk mola",
    pause: "Duraklat",
    resume: "Devam",
    stop: "Bitir",
    focus: "Odak",
    break: "Mola",
    doneFocus: "Harika iş! Biraz mola ver.",
    doneBreak: "Mola bitti, hadi devam!",
    stopped: "Tamam, sonra devam ederiz.",
    hello: "Miyav! Bana tıkla.",
  },
  en: {
    title: "Shall we focus?",
    f25: "25 min",
    f50: "50 min",
    b5: "5 min break",
    pause: "Pause",
    resume: "Resume",
    stop: "Stop",
    focus: "Focus",
    break: "Break",
    doneFocus: "Great job! Take a break.",
    doneBreak: "Break's over, let's go!",
    stopped: "Okay, later then.",
    hello: "Meow! Click me.",
  },
};
const lang = (navigator.language || "en").toLowerCase().startsWith("tr") ? "tr" : "en";
const t = (key) => STRINGS[lang][key];
document.documentElement.lang = lang;
document.querySelectorAll("[data-i18n]").forEach((el) => (el.textContent = t(el.dataset.i18n)));

// ---------- clips ----------
// Native pixel sizes of the encoded clips (see scripts/build-clips.sh).
const CLIPS = {
  sit: { w: 440, h: 360, loop: true },
  rest: { w: 544, h: 304, loop: true },
  watch: { w: 620, h: 270, loop: true },
  play: { w: 720, h: 230, loop: false },
};
const SIZES = { small: 0.32, medium: 0.42, large: 0.55 };
// WebView2 (Windows) plays VP9 with alpha; WKWebView (macOS) needs HEVC with alpha.
// ("?webm" forces WebM, for previewing the Windows look in a Chromium browser.)
const ext = /Mac OS X|Macintosh/.test(navigator.userAgent) && !location.search.includes("webm") ? "mov" : "webm";

const videos = {};
document.querySelectorAll("#cat video").forEach((v) => {
  const name = v.dataset.clip;
  v.src = `clips/${name}.${ext}`;
  v.loop = CLIPS[name].loop;
  v.muted = true;
  videos[name] = v;
});

let size = localStorage.getItem("size") || "medium";
function applySize() {
  const k = SIZES[size] || SIZES.medium;
  for (const [name, v] of Object.entries(videos)) {
    v.style.width = `${Math.round(CLIPS[name].w * k)}px`;
    v.style.height = `${Math.round(CLIPS[name].h * k)}px`;
  }
}
applySize();

let current = null;
function show(name) {
  if (current === name) return;
  const next = videos[name];
  next.currentTime = 0;
  // Swap only once the new clip has a frame, so the cat never blinks out.
  const swap = () => {
    for (const v of Object.values(videos)) {
      if (v !== next) {
        v.classList.remove("on");
        v.pause();
      }
    }
    next.classList.add("on");
  };
  next.play().then(swap, swap);
  current = name;
}

videos.play.addEventListener("ended", () => idle());

// Idle: sit most of the time, lie down now and then.
let idleTimer = null;
function idle() {
  clearTimeout(idleTimer);
  if (session) return;
  show(current === "sit" && Math.random() < 0.5 ? "rest" : "sit");
  idleTimer = setTimeout(idle, 20000 + Math.random() * 25000);
}

// ---------- timer ----------
const $ = (id) => document.getElementById(id);
const timerEl = $("timer");
let session = null; // { kind: "focus"|"break", endAt, remaining, paused }

function start(spec) {
  const [kind, minutes] = spec.split(":");
  session = { kind, endAt: Date.now() + Number(minutes) * 60000, remaining: 0, paused: false };
  clearTimeout(idleTimer);
  show(kind === "focus" ? "watch" : "rest");
  $("timer-label").textContent = t(kind);
  timerEl.classList.remove("hidden", "paused");
  $("pause").textContent = t("pause");
  hidePanel();
  hideBubble();
  tick();
}

function stop(message) {
  session = null;
  timerEl.classList.add("hidden");
  hidePanel();
  if (message) say(message);
  idle();
}

function togglePause() {
  if (!session) return;
  if (session.paused) {
    session.endAt = Date.now() + session.remaining;
    session.paused = false;
  } else {
    session.remaining = session.endAt - Date.now();
    session.paused = true;
  }
  timerEl.classList.toggle("paused", session.paused);
  $("pause").textContent = t(session.paused ? "resume" : "pause");
}

function tick() {
  if (!session) return;
  const left = session.paused ? session.remaining : session.endAt - Date.now();
  if (left <= 0) {
    const kind = session.kind;
    session = null;
    timerEl.classList.add("hidden");
    chime();
    say(t(kind === "focus" ? "doneFocus" : "doneBreak"), 8000);
    show("play"); // celebrates once, then goes back to idle
    return;
  }
  const s = Math.ceil(left / 1000);
  $("timer-time").textContent = `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
}
setInterval(tick, 250);

function chime() {
  try {
    const ctx = new AudioContext();
    [659.25, 880].forEach((freq, i) => {
      const o = ctx.createOscillator();
      const g = ctx.createGain();
      o.type = "sine";
      o.frequency.value = freq;
      const t0 = ctx.currentTime + i * 0.18;
      g.gain.setValueAtTime(0, t0);
      g.gain.linearRampToValueAtTime(0.18, t0 + 0.02);
      g.gain.exponentialRampToValueAtTime(0.001, t0 + 0.9);
      o.connect(g).connect(ctx.destination);
      o.start(t0);
      o.stop(t0 + 1);
    });
  } catch (_) {}
}

// ---------- panel & bubble ----------
const panel = $("panel");
let panelTimer = null;
function showPanel() {
  $("panel-idle").classList.toggle("hidden", !!session);
  $("panel-running").classList.toggle("hidden", !session);
  panel.classList.remove("hidden");
  hideBubble();
  armPanelTimeout();
}
function hidePanel() {
  panel.classList.add("hidden");
  clearTimeout(panelTimer);
}
function armPanelTimeout() {
  clearTimeout(panelTimer);
  panelTimer = setTimeout(hidePanel, 7000);
}
panel.addEventListener("mousemove", armPanelTimeout);
panel.querySelectorAll("[data-start]").forEach((b) => b.addEventListener("click", () => start(b.dataset.start)));
$("pause").addEventListener("click", () => {
  togglePause();
  armPanelTimeout();
});
$("stop").addEventListener("click", () => stop(t("stopped")));
timerEl.addEventListener("click", () => (panel.classList.contains("hidden") ? showPanel() : hidePanel()));
document.addEventListener("keydown", (e) => e.key === "Escape" && hidePanel());

const bubble = $("bubble");
let bubbleTimer = null;
function say(text, ms = 4000) {
  bubble.textContent = text;
  bubble.classList.remove("hidden");
  clearTimeout(bubbleTimer);
  bubbleTimer = setTimeout(hideBubble, ms);
}
function hideBubble() {
  bubble.classList.add("hidden");
}

// ---------- click vs drag on the cat ----------
const cat = $("cat");
let down = null;
cat.addEventListener("mousedown", (e) => {
  if (e.button !== 0) return;
  down = { x: e.screenX, y: e.screenY };
});
window.addEventListener("mousemove", (e) => {
  if (!down) return;
  if (Math.abs(e.screenX - down.x) + Math.abs(e.screenY - down.y) > 4) {
    down = null;
    hidePanel();
    tauri?.window.getCurrentWindow().startDragging();
  }
});
window.addEventListener("mouseup", () => {
  if (!down) return;
  down = null;
  panel.classList.contains("hidden") ? showPanel() : hidePanel();
});

// ---------- tray menu ----------
tauri?.event.listen("tray", ({ payload }) => {
  if (payload.startsWith("focus:") || payload.startsWith("break:")) start(payload);
  else if (payload === "stop") stop(t("stopped"));
  else if (payload.startsWith("size:")) {
    size = payload.slice(5);
    localStorage.setItem("size", size);
    applySize();
  }
});

// ---------- tell Rust where clicks should land ----------
let lastRects = "";
function reportHitRects() {
  const rects = [];
  const visibleCat = Object.values(videos).find((v) => v.classList.contains("on"));
  for (const el of [visibleCat, timerEl, panel, bubble]) {
    if (!el || el.classList.contains("hidden")) continue;
    const r = el.getBoundingClientRect();
    if (r.width && r.height) rects.push({ x: r.x, y: r.y, w: r.width, h: r.height });
  }
  const key = JSON.stringify(rects);
  if (key !== lastRects) {
    lastRects = key;
    invoke("set_hit_rects", { rects });
  }
}
setInterval(reportHitRects, 150);

// ---------- go ----------
idle();
if (!localStorage.getItem("greeted")) {
  localStorage.setItem("greeted", "1");
  setTimeout(() => say(t("hello"), 6000), 1200);
}
