// Desk Cat front end: picks which kitten clip plays, handles clicks, petting
// and play, runs the focus timer, and tells the Rust side where the mouse
// should be caught.
const tauri = window.__TAURI__;
const invoke = (cmd, args) => (tauri ? tauri.core.invoke(cmd, args) : Promise.resolve());

// ---------- text ----------
const STRINGS = {
  tr: {
    title: "Ne yapalım?",
    pet: "Sev",
    play: "Oyna",
    focusTitle: "Odaklan",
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
    hello: "Miyav! Bana tıkla ya da beni sev.",
    meows: ["Miyav!", "Miyaav?", "Mrrrp!", "Miyav miyav!"],
    purr: ["Mırrr...", "Mırr mırr ♥", "Bir daha!"],
    playing: ["Yakala beni!", "Hop!", "Oyun zamanı!"],
    shh: "Şşş, odaklanıyoruz.",
  },
  en: {
    title: "What shall we do?",
    pet: "Pet",
    play: "Play",
    focusTitle: "Focus",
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
    hello: "Meow! Click me or give me a pet.",
    meows: ["Meow!", "Mew?", "Mrrrp!", "Meow meow!"],
    purr: ["Purrr...", "Purr purr ♥", "Again!"],
    playing: ["Catch me!", "Boing!", "Playtime!"],
    shh: "Shh, we're focusing.",
  },
};
const lang = (navigator.language || "en").toLowerCase().startsWith("tr") ? "tr" : "en";
const t = (key) => STRINGS[lang][key];
const pick = (key) => {
  const list = t(key);
  return list[Math.floor(Math.random() * list.length)];
};
document.documentElement.lang = lang;
document.querySelectorAll("[data-i18n]").forEach((el) => (el.textContent = t(el.dataset.i18n)));

// ---------- clips ----------
// Native pixel sizes of the encoded clips (see scripts/build-clips.sh).
const CLIPS = {
  sit: { w: 440, h: 360, loop: true },
  rest: { w: 544, h: 304, loop: true },
  watch: { w: 620, h: 270, loop: true },
  play: { w: 720, h: 230, loop: false },
  meow: { w: 440, h: 360, loop: false },
  pet: { w: 440, h: 360, loop: true },
};
// Where the head is in each clip (fraction of width/height), for the petting hand.
// Measured from the clips' alpha: head centre x, top of the head y.
const HEAD = { sit: [0.264, 0.05], pet: [0.264, 0.05], meow: [0.264, 0.05], rest: [0.28, 0.05] };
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
let scale = SIZES.medium;
function applySize() {
  scale = SIZES[size] || SIZES.medium;
  for (const [name, v] of Object.entries(videos)) {
    v.style.width = `${Math.round(CLIPS[name].w * scale)}px`;
    v.style.height = `${Math.round(CLIPS[name].h * scale)}px`;
  }
}
applySize();

let current = null;
function show(name) {
  const next = videos[name];
  if (current === name && next.loop) return;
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

// One-shot clips go back to idle when they end.
videos.play.addEventListener("ended", () => idle());
videos.meow.addEventListener("ended", () => (session ? show("watch") : idle(true)));

// Idle: sit most of the time, lie down now and then, meow once in a while.
let idleTimer = null;
function idle(keepPose) {
  clearTimeout(idleTimer);
  if (session || petting) return;
  if (keepPose) show("sit");
  else {
    const r = Math.random();
    if (current === "sit" && r < 0.4) show("rest");
    else if (current === "sit" && r < 0.55) show("meow");
    else show("sit");
  }
  idleTimer = setTimeout(idle, 20000 + Math.random() * 25000);
}

// ---------- sounds (made with Web Audio, no files) ----------
let soundOn = localStorage.getItem("sound") !== "off";
let audio = null;
const ctx = () => (audio ||= new AudioContext());

function meowSound() {
  if (!soundOn) return;
  try {
    const ac = ctx();
    const t0 = ac.currentTime;
    const dur = 0.55 + Math.random() * 0.25;
    const base = 620 + Math.random() * 180;
    const osc = ac.createOscillator();
    osc.type = "sawtooth";
    osc.frequency.setValueAtTime(base * 0.8, t0);
    osc.frequency.linearRampToValueAtTime(base * 1.35, t0 + dur * 0.35);
    osc.frequency.exponentialRampToValueAtTime(base * 0.7, t0 + dur);
    // Two formants make the "mee-ow" vowel shape.
    const f1 = ac.createBiquadFilter();
    f1.type = "bandpass";
    f1.Q.value = 6;
    f1.frequency.setValueAtTime(900, t0);
    f1.frequency.linearRampToValueAtTime(1500, t0 + dur * 0.4);
    f1.frequency.linearRampToValueAtTime(800, t0 + dur);
    const f2 = ac.createBiquadFilter();
    f2.type = "bandpass";
    f2.Q.value = 8;
    f2.frequency.value = 2700;
    const g = ac.createGain();
    g.gain.setValueAtTime(0, t0);
    g.gain.linearRampToValueAtTime(0.5, t0 + 0.06);
    g.gain.setValueAtTime(0.5, t0 + dur * 0.6);
    g.gain.exponentialRampToValueAtTime(0.001, t0 + dur);
    const mix = ac.createGain();
    mix.gain.value = 0.35;
    osc.connect(f1).connect(g);
    osc.connect(f2).connect(g);
    g.connect(mix).connect(ac.destination);
    osc.start(t0);
    osc.stop(t0 + dur + 0.05);
  } catch (_) {}
}

let purrNodes = null;
function purrStart() {
  if (!soundOn || purrNodes) return;
  try {
    const ac = ctx();
    // Brown noise, low-passed, pulsed ~25 times a second like a purr.
    const len = ac.sampleRate * 2;
    const buf = ac.createBuffer(1, len, ac.sampleRate);
    const d = buf.getChannelData(0);
    let last = 0;
    for (let i = 0; i < len; i++) {
      last = (last + 0.02 * (Math.random() * 2 - 1)) / 1.02;
      d[i] = last * 3.5;
    }
    const src = ac.createBufferSource();
    src.buffer = buf;
    src.loop = true;
    const lp = ac.createBiquadFilter();
    lp.type = "lowpass";
    lp.frequency.value = 320;
    const pulse = ac.createGain();
    pulse.gain.value = 0.5;
    const lfo = ac.createOscillator();
    lfo.frequency.value = 25;
    const lfoGain = ac.createGain();
    lfoGain.gain.value = 0.5;
    lfo.connect(lfoGain).connect(pulse.gain);
    // Slow in/out breathing.
    const breath = ac.createGain();
    breath.gain.value = 0.7;
    const bl = ac.createOscillator();
    bl.frequency.value = 0.45;
    const blg = ac.createGain();
    blg.gain.value = 0.3;
    bl.connect(blg).connect(breath.gain);
    const out = ac.createGain();
    out.gain.setValueAtTime(0, ac.currentTime);
    out.gain.linearRampToValueAtTime(0.9, ac.currentTime + 0.4);
    src.connect(lp).connect(pulse).connect(breath).connect(out).connect(ac.destination);
    src.start();
    lfo.start();
    bl.start();
    purrNodes = { out, stop: () => [src, lfo, bl].forEach((n) => n.stop()) };
  } catch (_) {}
}
function purrStop() {
  if (!purrNodes) return;
  const { out, stop } = purrNodes;
  purrNodes = null;
  const now = ctx().currentTime;
  out.gain.cancelScheduledValues(now);
  out.gain.setValueAtTime(out.gain.value, now);
  out.gain.linearRampToValueAtTime(0, now + 0.4);
  setTimeout(stop, 500);
}

function chime() {
  if (!soundOn) return;
  try {
    const ac = ctx();
    [659.25, 880].forEach((freq, i) => {
      const o = ac.createOscillator();
      const g = ac.createGain();
      o.type = "sine";
      o.frequency.value = freq;
      const t0 = ac.currentTime + i * 0.18;
      g.gain.setValueAtTime(0, t0);
      g.gain.linearRampToValueAtTime(0.18, t0 + 0.02);
      g.gain.exponentialRampToValueAtTime(0.001, t0 + 0.9);
      o.connect(g).connect(ac.destination);
      o.start(t0);
      o.stop(t0 + 1);
    });
  } catch (_) {}
}

// ---------- hearts ----------
const fx = document.getElementById("fx");
function heart(x, y) {
  const h = document.createElement("span");
  h.className = "heart";
  h.textContent = "♥";
  h.style.left = `${x - 8}px`;
  h.style.top = `${y - 10}px`;
  h.style.setProperty("--dx", `${Math.round(Math.random() * 40 - 20)}px`);
  h.style.fontSize = `${14 + Math.random() * 10}px`;
  fx.appendChild(h);
  setTimeout(() => h.remove(), 1500);
}
// Head position from the clip size, not the element: a clip that is just
// being swapped in is still hidden and would measure 0.
function headPoint(clip = current) {
  const c = CLIPS[clip] || CLIPS.sit;
  const [fxp, fyp] = HEAD[clip] || HEAD.sit;
  const box = cat.getBoundingClientRect();
  const w = c.w * scale;
  const h = c.h * scale;
  const left = box.x + (box.width - w) / 2;
  const top = box.bottom - h;
  return { x: left + w * fxp, y: top + h * fyp, w, h };
}

// ---------- reactions ----------
const cat = document.getElementById("cat");

/** A click on the cat: it meows, or hops if lying down. */
function react() {
  if (session) {
    say(t("shh"), 2500);
    return;
  }
  meowSound();
  say(pick("meows"), 2500);
  if (current === "rest" || current === "play") {
    cat.classList.remove("hop");
    void cat.offsetWidth;
    cat.classList.add("hop");
    setTimeout(() => cat.classList.remove("hop"), 500);
  } else {
    show("meow");
  }
}

// Petting: the "Sev" button runs a 4 s petting with a stroking hand; stroking
// the cat with the mouse does the same for as long as you keep stroking.
let petting = false;
let petEndTimer = null;
let heartTimer = null;
const hand = document.getElementById("hand");

function petStart(withHand) {
  if (session) return;
  clearTimeout(idleTimer);
  clearTimeout(petEndTimer);
  if (!petting) {
    petting = true;
    show("pet");
    purrStart();
    cat.classList.add("petting");
    heartTimer = setInterval(() => {
      const p = headPoint("pet");
      heart(p.x + Math.random() * 30 - 15, p.y + 10);
    }, 320);
  }
  if (withHand) {
    // The hand rests on top of the head; #cat is its positioning box.
    const c = CLIPS.pet;
    const [fxp, fyp] = HEAD.pet;
    const handSize = Math.round(36 * (scale / SIZES.medium));
    hand.style.fontSize = `${handSize}px`;
    hand.style.left = `${c.w * scale * fxp - handSize / 2}px`;
    hand.style.top = `${c.h * scale * (fyp + 0.07) - handSize}px`;
    hand.classList.remove("hidden");
  }
}
function petKeepAlive(ms) {
  clearTimeout(petEndTimer);
  petEndTimer = setTimeout(petEnd, ms);
}
function petEnd() {
  if (!petting) return;
  petting = false;
  clearInterval(heartTimer);
  purrStop();
  hand.classList.add("hidden");
  cat.classList.remove("petting");
  say(pick("purr"), 3000);
  idle(true);
}
function petFor(ms) {
  hidePanel();
  petStart(true);
  petKeepAlive(ms);
}

// Stroking with the mouse (button up, moving over the cat).
let strokeDist = 0;
let lastMove = null;
cat.addEventListener("mousemove", (e) => {
  if (down || session) return;
  if (lastMove) strokeDist += Math.abs(e.screenX - lastMove.x) + Math.abs(e.screenY - lastMove.y);
  lastMove = { x: e.screenX, y: e.screenY };
  if (!petting && strokeDist > 260) petStart(false);
  if (petting) {
    petKeepAlive(1200);
    if (Math.random() < 0.12) heart(e.clientX, e.clientY - 10);
  }
});
cat.addEventListener("mouseleave", () => {
  strokeDist = 0;
  lastMove = null;
});
setInterval(() => (strokeDist = Math.max(0, strokeDist - 80)), 250);

function playTime() {
  hidePanel();
  if (session) return;
  clearTimeout(idleTimer);
  meowSound();
  say(pick("playing"), 2500);
  show("play");
}

// ---------- timer ----------
const $ = (id) => document.getElementById(id);
const timerEl = $("timer");
let session = null; // { kind: "focus"|"break", endAt, remaining, paused }

function start(spec) {
  if (petting) petEnd();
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

// ---------- panel & bubble ----------
const panel = $("panel");
let panelTimer = null;
function showPanel() {
  $("panel-idle").classList.toggle("hidden", !!session);
  $("panel-running").classList.toggle("hidden", !session);
  panel.classList.remove("hidden");
  armPanelTimeout();
}
function hidePanel() {
  panel.classList.add("hidden");
  clearTimeout(panelTimer);
}
function armPanelTimeout() {
  clearTimeout(panelTimer);
  panelTimer = setTimeout(hidePanel, 8000);
}
panel.addEventListener("mousemove", armPanelTimeout);
panel.querySelectorAll("[data-start]").forEach((b) => b.addEventListener("click", () => start(b.dataset.start)));
$("act-pet").addEventListener("click", () => petFor(4500));
$("act-play").addEventListener("click", playTime);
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
  if (petting) return; // a click while petting just keeps petting
  react();
  showPanel();
});

// ---------- tray menu ----------
tauri?.event.listen("tray", ({ payload }) => {
  if (payload.startsWith("focus:") || payload.startsWith("break:")) start(payload);
  else if (payload === "stop") stop(t("stopped"));
  else if (payload === "pet") petFor(4500);
  else if (payload === "play") playTime();
  else if (payload === "sound") {
    soundOn = !soundOn;
    localStorage.setItem("sound", soundOn ? "on" : "off");
    if (!soundOn) purrStop();
  } else if (payload.startsWith("size:")) {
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
idle(true);
if (!localStorage.getItem("greeted")) {
  localStorage.setItem("greeted", "1");
  setTimeout(() => say(t("hello"), 6000), 1200);
}
