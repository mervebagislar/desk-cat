// Desk Cat front end: picks which kitten clip plays, handles clicks, petting
// and play, runs the focus timer, and tells the Rust side where the mouse
// should be caught.
const tauri = window.__TAURI__;
const invoke = (cmd, args) => (tauri ? tauri.core.invoke(cmd, args) : Promise.resolve());

// ---------- text ----------
const STRINGS = {
  tr: {
    title: "Ne yapalım?",
    titleNamed: "ne yapalım?",
    nameHint: "Kediye isim ver",
    namePlaceholder: "Kedinin adı",
    save: "Kaydet",
    named: (n) => `Artık adım ${n}! Miyav!`,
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
    woke: "Mrrr… uyuyordum ama.",
    closeBrowser: "Tarayıcıyı kapat",
    fetchFolder: "Dosya getir",
    sleep: "Uyu",
    sleepy: "Uyuyacağım, rahatsız etme beni.",
    min: "dk",
    startFocus: "Başlat",
    pickFolder: "Hangi klasörü getireyim?",
    walk: "Yürü",
    fetching: "Hemen getiriyorum!",
    pickFile: "Hangi dosyayı getireyim?",
    needAx: "Pencereyi çekmek için izin lazım: Ayarlar › Gizlilik ve Güvenlik › Erişilebilirlik › Desk Cat. Açtıysan bir kez kapatıp aç.",
    noBrowser: "Açık bir tarayıcı göremedim.",
    closing: "Bunu kapatıyorum!",
    closed: "Kapattım. Hadi odaklan!",
    here: (n) => `Buyur: ${n}`,
    remember: (n) => `${n} klasörünü hatırlayacağım.`,
    folderGone: "Onu bulamadım, yenisini seç.",
  },
  en: {
    title: "What shall we do?",
    titleNamed: "what shall we do?",
    nameHint: "Name the cat",
    namePlaceholder: "Cat's name",
    save: "Save",
    named: (n) => `My name is ${n} now! Meow!`,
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
    woke: "Mrrr… I was napping.",
    closeBrowser: "Close browser",
    fetchFolder: "Fetch a file",
    sleep: "Sleep",
    sleepy: "Going to sleep, don't disturb me.",
    min: "min",
    startFocus: "Start",
    pickFolder: "Which folder shall I fetch?",
    walk: "Walk",
    fetching: "Fetching it!",
    pickFile: "Which file shall I fetch?",
    needAx: "To pull the window I need: System Settings › Privacy & Security › Accessibility › Desk Cat on.",
    noBrowser: "I can't see an open browser.",
    closing: "I'm closing this!",
    closed: "Closed it. Now focus!",
    here: (n) => `Here you go: ${n}`,
    remember: (n) => `I'll remember ${n}.`,
    folderGone: "I can't find it, pick a new one.",
  },
};
// Always Turkish; the English strings stay for later.
const lang = "tr";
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
  sit: { w: 486, h: 288, loop: true },
  sitdown: { w: 486, h: 288, loop: false }, // stops, turns and sits down like a cat
  rest: { w: 486, h: 288, loop: true }, // lies like a loaf, eyes open, breathing
  lie: { w: 486, h: 288, loop: false }, // sitting -> lying down
  rise: { w: 486, h: 288, loop: false }, // lying -> sitting up
  watch: { w: 486, h: 288, loop: true },
  play: { w: 486, h: 288, loop: false }, // rears up and bats at a toy
  groom: { w: 486, h: 288, loop: false }, // washes a paw
  meow: { w: 486, h: 288, loop: false },
  pet: { w: 486, h: 288, loop: true },
  settle: { w: 520, h: 380, loop: false },
  sleep: { w: 520, h: 380, loop: true },
  walk: { w: 486, h: 288, loop: true },
};
// Where the head is in each clip (fraction of width/height), for the petting hand.
// Measured from the clips' alpha: head centre x, top of the head y.
const HEAD = {
  sit: [0.62, 0.05],
  pet: [0.62, 0.05],
  meow: [0.26, 0.62],
  rest: [0.26, 0.62],
  lie: [0.2, 0.15],
  watch: [0.26, 0.62],
  settle: [0.3, 0.1],
  sleep: [0.27, 0.58],
  walk: [0.84, 0.16],
};
const SIZES = { small: 0.4, medium: 0.52, large: 0.68 };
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
function show(name, still = false) {
  const next = videos[name];
  if (current === name && next.loop && !still) {
    if (next.paused) next.play().catch(() => {});
    return;
  }
  // A still pose: one calm frame, held (the cat sits quietly while you focus).
  next.currentTime = still ? 0.5 : 0;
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
  next.playbackRate = name === "sleep" ? 0.8 : 1;
  if (still) {
    next.pause();
    if (next.readyState >= 2) swap();
    else next.addEventListener("seeked", swap, { once: true });
  } else next.play().then(swap, swap);
  current = name;
  setZzz(name === "sleep");
}

// Little "z"s float up from the sleeping cat's head.
let zzzTimer = null;
function setZzz(on) {
  clearInterval(zzzTimer);
  zzzTimer = null;
  if (!on) return;
  const puff = () => {
    const p = headPoint("sleep");
    const z = document.createElement("span");
    z.className = "zzz";
    z.textContent = "z";
    z.style.left = `${p.x}px`;
    z.style.top = `${p.y - 6}px`;
    z.style.fontSize = `${12 + Math.random() * 8}px`;
    document.getElementById("fx").appendChild(z);
    setTimeout(() => z.remove(), 2600);
  };
  puff();
  zzzTimer = setInterval(puff, 1300);
}

// One-shot clips go back to idle when they end.
// After sitting poses it lies down again (like a cat settling), then rests.
videos.play.addEventListener("ended", () => idle());
videos.groom.addEventListener("ended", () => idle());
videos.lie.addEventListener("ended", () => current === "lie" && (session ? focusPose() : show("rest")));
// Lies down and curls up, then sleeps with its eyes shut.
videos.settle.addEventListener("ended", () => current === "settle" && show("sleep"));
const asleep = () => current === "sleep" || current === "settle";
const SITTING = ["sit", "sitdown", "groom", "play", "walk", "meow", "pet"];

/** Goes to the resting pose: lies down from a sitting pose, or just rests. */
function toRest() {
  if (current === "rest" || current === "lie") return;
  if (SITTING.includes(current)) show("lie");
  else show("rest");
}

/** Sits up from the resting pose (resolves when done), so what comes next starts sitting. */
function rise() {
  if (current !== "rest") return Promise.resolve();
  return new Promise((resolve) => {
    let done = false;
    const finish = () => {
      if (done) return;
      done = true;
      resolve();
    };
    videos.rise.addEventListener("ended", finish, { once: true });
    setTimeout(finish, 3500);
    show("rise");
  });
}

// Idle: lies like a loaf, eyes open, breathing. Now and then it sits up to wash a paw,
// or dozes off. It does not wander off by itself: walking only when asked.
let idleTimer = null;
function idle(keepPose) {
  clearTimeout(idleTimer);
  if (session || petting) return;
  if (walking) {
    // Never change pose while the window is still sliding along.
    idleTimer = setTimeout(() => idle(keepPose), 2000);
    return;
  }
  if (keepPose) toRest();
  else {
    const r = Math.random();
    if (current === "rest" && r < 0.4) {
      rise().then(() => !session && !petting && !busy && current === "rise" && show("groom")); // washes a paw
    } else if (current === "rest" && r < 0.5) {
      sleepNow(); // dozes off now and then, even if nobody asked
      return;
    } else if (current === "rest" && r < 0.62) {
      stroll(); // a short wander now and then (sits up first, lies down after)
    } else toRest();
  }
  // Naps last longer than the other poses.
  const nap = asleep() ? 30000 : 0;
  idleTimer = setTimeout(idle, nap + 8000 + Math.random() * 10000);
}

// ---------- sounds (made with Web Audio, no files) ----------
let soundOn = localStorage.getItem("sound") !== "off";
let audio = null;
const ctx = () => (audio ||= new AudioContext());

// A real kitten's meow (cut from the AI walk video's sound), in three pitches.
const meows = ["meow1", "meow2", "meow3"].map((n) => {
  const a = new Audio(`sounds/${n}.m4a`);
  a.preload = "auto";
  return a;
});
function meowSound() {
  if (!soundOn) return;
  const a = meows[Math.floor(Math.random() * meows.length)];
  a.currentTime = 0;
  a.volume = 0.8;
  a.play().catch(() => {});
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
  let [fxp, fyp] = HEAD[clip] || HEAD.sit;
  if (facingLeft && (clip === "walk" || FACING_POSES.includes(clip))) fxp = 1 - fxp;
  if (LEFT_NATIVE.includes(clip) && !facingLeft) fxp = 1 - fxp;
  const box = cat.getBoundingClientRect();
  const w = c.w * scale;
  const h = c.h * scale;
  const left = box.x + (box.width - w) / 2;
  const top = box.bottom - h;
  return { x: left + w * fxp, y: top + h * fyp, w, h };
}

// ---------- reactions ----------
const cat = document.getElementById("cat");

function hop() {
  cat.classList.remove("hop");
  void cat.offsetWidth;
  cat.classList.add("hop");
  setTimeout(() => cat.classList.remove("hop"), 500);
}

/** A click on the cat: it meows, or hops if lying down. */
function react() {
  if (session) {
    say(t("shh"), 2500);
    return;
  }
  if (walking) stopWalking();
  if (asleep()) {
    // Woken up: a sleepy word, then back to sitting.
    say(t("woke"), 2500);
    hop();
    idle(true);
    return;
  }
  meowSound();
  say(pick("meows"), 2500);
  if (current === "rest") {
    // Gets up and looks around for a bit, then lies back down.
    clearTimeout(idleTimer);
    rise().then(() => {
      if (session || petting || busy || current !== "rise") return;
      show("sit");
      idleTimer = setTimeout(() => idle(true), 5000 + Math.random() * 3000);
    });
  } else if (current === "play") hop();
  else show("meow");
}

// ---------- nap on request ----------
async function sleepNow() {
  hidePanel();
  if (session) return;
  stopWalking();
  if (petting) petEnd();
  clearTimeout(idleTimer);
  if (!asleep()) {
    await rise(); // sits up first, then curls up for the nap
    if (session) return;
    show("settle");
  }
  say(t("sleepy"), 2500);
  // A proper nap: a couple of minutes, or until clicked.
  idleTimer = setTimeout(() => idle(true), 120000 + Math.random() * 60000);
}

// ---------- walking ----------
// The walk clip faces right; mirrored, it walks left. The window itself
// slides while the clip plays, so the cat really goes somewhere.
let facingLeft = false;
let walking = false;
const walkSpeed = () => 300 * scale * (window.devicePixelRatio || 1); // physical px per second

const FACING_POSES = ["sitdown", "sit", "pet"]; // filmed facing the camera, follow the walk
// Filmed facing left: mirrored when the cat faces right.
const LEFT_NATIVE = ["rest", "lie", "rise", "groom", "watch", "meow", "settle", "sleep"];
function face(left) {
  facingLeft = left;
  videos.walk.style.transform = left ? "scaleX(-1)" : "";
  // The sitting poses follow the walk, or the cat would flip round when it sits down.
  for (const n of FACING_POSES) videos[n].style.transform = left ? "scaleX(-1)" : "";
  // The sleeping clips were filmed facing left: mirror them when the cat faces right.
  for (const n of LEFT_NATIVE) videos[n].style.transform = left ? "" : "scaleX(-1)";
}

/** Walks `dx` physical px (negative = left). Resolves with how far it went. */
async function walk(dx, ms) {
  if (!tauri || !dx) return 0;
  face(dx < 0);
  show("walk");
  walking = true;
  try {
    ms ??= (Math.abs(dx) / walkSpeed()) * 1000;
    return await invoke("walk_by", { dx: Math.round(dx), ms: Math.round(ms) });
  } finally {
    walking = false;
  }
}

face(false); // sets the mirroring of the clips to match

function stopWalking() {
  if (walking) invoke("stop_walk");
}

/** A little walk along the taskbar, then sit down again. */
async function stroll() {
  if (busy || walking) return;
  await rise(); // lying -> sits up before it walks
  if (busy || walking || session) return;
  const dpr = window.devicePixelRatio || 1;
  const dist = (320 + Math.random() * 380) * dpr; // a proper walk, not a shuffle
  const dx = Math.random() < 0.5 ? -dist : dist;
  try {
    const went = await walk(dx);
    // At the edge of the screen: turn round and go the other way.
    if (walking === false && Math.abs(went) < Math.abs(dx) / 3 && !busy && !session && !petting) await walk(-dx);
  } finally {
    // Unless something else (closing the browser…) took over the cat.
    if (!busy && current === "walk") {
      if (session || petting) idle(true);
      else show("lie"); // lies down like a cat; "ended" hands over to the resting pose
    }
  }
}

// ---------- close the browser ----------
// Only when asked (menu, tray) or, if the user turned it on, when a focus
// session starts. Closing goes through the window's own close, so the
// browser can still ask about open tabs and will restore them.
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const stageEl = document.getElementById("stage");
let busy = false;
let closeOnFocus = localStorage.getItem("closeOnFocus") === "1";
invoke("sync_tray", { closeOnFocus });

// Where the window's close button is, in logical px from the window's top
// edge and its left (macOS: the red one) or right (Windows: the X) side.
const isMac = /Mac OS X|Macintosh/.test(navigator.userAgent);
const CLOSE_BTN = isMac ? { side: 20, top: 18 } : { side: 23, top: 16 };
const BAR_FEET = 36; // same as in main.rs
// Room kept under the cat's feet while it stands on a browser, so its paw
// can reach down to the close button.
const PERCH_PAD = 34;

// A little ring where the paw presses.
function tapFx(x, y) {
  const r = document.createElement("span");
  r.className = "tap";
  r.style.left = `${x}px`;
  r.style.top = `${y}px`;
  document.getElementById("fx").appendChild(r);
  setTimeout(() => r.remove(), 700);
}

async function closeBrowser(dry = false) {
  dry = dry === true; // only the demo passes true; a click event is not a dry run
  hidePanel();
  if (busy) return;
  stopWalking();
  const target = tauri ? await invoke("find_browser") : null;
  if (!target) {
    say(t("noBrowser"), 3000);
    return;
  }
  busy = true;
  try {
    stageEl.classList.add("away");
    await wait(260);
    const dpr = window.devicePixelRatio || 1;
    const winW = target.w / dpr;
    // The sitting cat's head (and paw) is left of its middle; on macOS it
    // sits just right of the red button with its paw on it. On Windows the
    // X is in the right corner, so the cat sits just left of it.
    // (On macOS the cat faces left, so the sitting pose is mirrored.)
    const headFrac = isMac ? 1 - HEAD.sit[0] : HEAD.sit[0];
    const headOff = (0.5 - headFrac) * CLIPS.sit.w * scale;
    const stand = isMac ? CLOSE_BTN.side + headOff : Math.max(CLOSE_BTN.side + 48, 70);
    // Land a few steps away on the tab bar, then walk up to the button.
    const start = Math.min(winW - 120, 520);
    stageEl.classList.add("perched");
    const catH = CLIPS.sit.h * scale + 40; // the cat and its bubble
    const mode = await invoke(
      "perch_on",
      isMac ? { target, fromLeft: start, pad: PERCH_PAD, catH } : { target, fromRight: start, pad: PERCH_PAD, catH },
    );
    const onBar = mode === 1; // 2 = full screen: no button in reach
    face(isMac);
    show("walk");
    stageEl.classList.remove("away");
    const went = (await walk((isMac ? -(start - stand) : start - stand) * dpr)) / dpr;
    // Where it really stopped (the walk keeps the cat on the screen).
    const at = isMac ? start + went : start - went;
    show("sit");
    await wait(300);
    meowSound();
    say(t("closing"), 2200);
    await wait(1400);
    // Paw on the button.
    const bx = innerWidth / 2 + (isMac ? CLOSE_BTN.side - at : at - CLOSE_BTN.side);
    const feet = innerHeight - PERCH_PAD;
    if (mode !== 2) tapFx(bx, onBar ? feet - (BAR_FEET - CLOSE_BTN.top) : feet + CLOSE_BTN.top);
    hop();
    await wait(150);
    const closed = dry || (await invoke("close_browser", { target }));
    await wait(900);
    // macOS: pressing another app's close button needs Accessibility.
    say(t(closed ? "closed" : "needAx"), closed ? 2500 : 9000);
    await wait(1400);
    stageEl.classList.add("away");
    await wait(260);
  } finally {
    await invoke("go_home");
    stageEl.classList.remove("away", "perched");
    busy = false;
    if (session) focusPose();
    else idle(true);
  }
}

// ---------- fetch a file ----------
// As in the reel: the cat opens your work file (or folder), and its window
// slides in from the right edge of the screen while the cat walks backwards,
// pulling it to the middle.
const fileName = (p) => p.split(/[\\/]/).filter(Boolean).pop() || p;

async function choose(kind) {
  if (!tauri) return null;
  say(t(kind === "folder" ? "pickFolder" : "pickFile"), 3000);
  return invoke(kind === "folder" ? "pick_folder" : "pick_file");
}

async function fetchFile(kind = "file", given) {
  hidePanel();
  if (busy) return;
  stopWalking();
  // Asks every time which file (or folder) to bring.
  const path = given || (await choose(kind));
  if (!path) return;
  busy = true;
  try {
    meowSound();
    say(t("fetching"), 2500);
    let res;
    try {
      res = await invoke("open_and_grab", { path });
    } catch (_) {
      say(t("folderGone"), 3500);
      return;
    }
    if (res && res.pull) {
      const { fromX, toX, y, catX } = res.pull;
      const dpr = window.devicePixelRatio || 1;
      // Jump next to the window's left edge, then walk left, pulling it.
      stageEl.classList.add("away");
      await wait(260);
      await invoke("place_cat", { x: catX - 60 * dpr });
      face(true);
      show("walk");
      stageEl.classList.remove("away");
      const dx = toX - fromX;
      const ms = Math.min(4000, Math.max(1600, (Math.abs(dx) / walkSpeed()) * 1000));
      await Promise.all([walk(dx, ms), invoke("slide_grabbed", { fromX, toX, y, ms: Math.round(ms) })]);
      show("sit");
      say(t("here")(fileName(path)), 3000);
    } else if (res && res.needsPermission) {
      say(t("needAx"), 9000);
    } else {
      say(t("here")(fileName(path)), 3000);
    }
  } finally {
    busy = false;
  }
}

// Drop a file or folder on the cat and it fetches that one.
tauri?.webview?.getCurrentWebview().onDragDropEvent(async ({ payload }) => {
  if (payload.type === "enter" || payload.type === "over") cat.classList.add("drop-target");
  else if (payload.type === "leave") cat.classList.remove("drop-target");
  else if (payload.type === "drop") {
    cat.classList.remove("drop-target");
    const dropped = payload.paths && payload.paths[0];
    if (!dropped || !(await invoke("can_fetch", { path: dropped }))) return;
    meowSound();
    const p = headPoint();
    for (let i = 0; i < 5; i++) setTimeout(() => heart(p.x + Math.random() * 40 - 20, p.y + 10), i * 150);
    fetchFile("file", dropped);
  }
});

// Petting: the "Sev" button runs a 4 s petting with a stroking hand; stroking
// the cat with the mouse does the same for as long as you keep stroking.
let petting = false;
let petEndTimer = null;
let heartTimer = null;
const hand = document.getElementById("hand");

function petStart(withHand) {
  if (session) return;
  stopWalking();
  clearTimeout(idleTimer);
  clearTimeout(petEndTimer);
  if (!petting) {
    petting = true;
    // Stands up (sits up) first, like before, then sits to be stroked.
    rise().then(() => petting && show("pet"));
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
  petStart(false);
  petKeepAlive(ms);
}

// Stroking with the mouse (button up, moving over the cat).
let strokeDist = 0;
let lastMove = null;
// Pointer events so a finger stroke on a touch screen pets the cat too.
cat.addEventListener("pointermove", (e) => {
  if (down || session) return;
  if (lastMove) strokeDist += Math.abs(e.screenX - lastMove.x) + Math.abs(e.screenY - lastMove.y);
  lastMove = { x: e.screenX, y: e.screenY };
  if (!petting && strokeDist > 260) petStart(false);
  if (petting) {
    petKeepAlive(1200);
    if (Math.random() < 0.12) heart(e.clientX, e.clientY - 10);
  }
});
cat.addEventListener("pointerleave", () => {
  strokeDist = 0;
  lastMove = null;
});
setInterval(() => (strokeDist = Math.max(0, strokeDist - 80)), 250);

async function playTime() {
  hidePanel();
  stopWalking();
  if (session) return;
  clearTimeout(idleTimer);
  meowSound();
  say(pick("playing"), 2500);
  await rise();
  if (!session) show("play");
}

// ---------- timer ----------
const $ = (id) => document.getElementById(id);
const timerEl = $("timer");
let session = null; // { kind: "focus"|"break", endAt, remaining, paused }
// Focus: sits still, facing you. Break: lies down and rests.
const focusPose = () => (session && session.kind === "break" ? show("rest") : show("rest", true));

function start(spec) {
  stopWalking();
  if (petting) petEnd();
  const [kind, minutes] = spec.split(":");
  session = { kind, endAt: Date.now() + Number(minutes) * 60000, remaining: 0, paused: false };
  clearTimeout(idleTimer);
  focusPose();
  $("timer-label").textContent = t(kind);
  timerEl.classList.remove("hidden", "paused");
  $("pause").textContent = t("pause");
  hidePanel();
  hideBubble();
  tick();
  if (kind === "focus" && closeOnFocus) closeBrowser();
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
    setTimeout(meowSound, 700);
    setTimeout(meowSound, 1600);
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

// Focus length: type it, or nudge it with − / + (5 min steps) or the wheel.
const minutesEl = $("minutes");
const clampMin = (v) => Math.min(240, Math.max(1, Math.round(Number(v) || 25)));
minutesEl.value = clampMin(localStorage.getItem("focusMinutes") || 25);
function setMinutes(v) {
  minutesEl.value = clampMin(v);
  localStorage.setItem("focusMinutes", minutesEl.value);
}
$("min-down").addEventListener("click", () => setMinutes(Math.ceil(minutesEl.value / 5) * 5 - 5 || 1));
$("min-up").addEventListener("click", () => setMinutes(Math.floor(minutesEl.value / 5) * 5 + 5));
minutesEl.addEventListener("change", () => setMinutes(minutesEl.value));
minutesEl.addEventListener("input", armPanelTimeout);
minutesEl.addEventListener("wheel", (e) => {
  e.preventDefault();
  setMinutes(Number(minutesEl.value) + (e.deltaY < 0 ? 1 : -1));
});
minutesEl.addEventListener("keydown", (e) => {
  if (e.key === "Enter") $("start-focus").click();
});
$("start-focus").addEventListener("click", () => {
  setMinutes(minutesEl.value);
  start(`focus:${minutesEl.value}`);
});
$("act-pet").addEventListener("click", () => petFor(4500));
$("act-play").addEventListener("click", playTime);
$("act-browser").addEventListener("click", () => closeBrowser());
$("act-folder").addEventListener("click", () => fetchFile("file"));
$("act-sleep").addEventListener("click", sleepNow);

// The cat's name: shown at the top of the panel, set with the pencil.
let catName = localStorage.getItem("catName") || "";
function renderTitle() {
  $("panel-title").textContent = catName ? `${catName}, ${t("titleNamed")}` : t("title");
  document.title = catName || "Desk Cat";
}
renderTitle();
$("name-edit").title = t("nameHint");
$("name-input").placeholder = t("namePlaceholder");
$("name-save").textContent = t("save");
$("name-edit").addEventListener("click", () => {
  const row = $("name-row");
  row.classList.toggle("hidden");
  if (!row.classList.contains("hidden")) {
    $("name-input").value = catName;
    $("name-input").focus();
  }
  armPanelTimeout();
});
function saveName() {
  const name = $("name-input").value.trim().slice(0, 20);
  catName = name;
  if (name) localStorage.setItem("catName", name);
  else localStorage.removeItem("catName");
  renderTitle();
  $("name-row").classList.add("hidden");
  hidePanel();
  if (name) {
    meowSound();
    say(t("named")(name), 3500);
    if (!session) show("meow");
  }
}
$("name-save").addEventListener("click", saveName);
$("name-input").addEventListener("keydown", (e) => {
  if (e.key === "Enter") saveName();
  if (e.key === "Escape") $("name-row").classList.add("hidden");
});
$("name-input").addEventListener("input", armPanelTimeout);
$("act-walk").addEventListener("click", () => {
  hidePanel();
  stroll();
});
$("pause").addEventListener("click", () => {
  togglePause();
  armPanelTimeout();
});
$("stop").addEventListener("click", () => stop(t("stopped")));
timerEl.addEventListener("click", () => (panel.classList.contains("hidden") ? showPanel() : hidePanel()));
document.addEventListener("keydown", (e) => e.key === "Escape" && hidePanel());

const bubble = $("bubble");
// The window can hang past the screen edge when the cat walks there;
// nudge the bubble back so all of it can be read.
function keepOnScreen(el) {
  el.style.left = "0px";
  const r = el.getBoundingClientRect();
  const sx = window.screenX - (screen.availLeft || 0);
  const lo = Math.max(8, 8 - sx);
  const hi = Math.min(innerWidth, (screen.availWidth || innerWidth) - sx) - 8;
  let shift = 0;
  if (r.right > hi) shift = hi - r.right;
  if (r.left + shift < lo) shift = lo - r.left;
  el.style.left = `${Math.round(shift)}px`;
}
let bubbleTimer = null;
function say(text, ms = 4000) {
  bubble.textContent = text;
  bubble.classList.remove("hidden");
  keepOnScreen(bubble);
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
    stopWalking();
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
  else if (payload === "close_browser") closeBrowser();
  else if (payload === "fetch_folder") fetchFile();
  else if (payload === "walk") stroll();
  // Only from DESKCAT_DEMO, for trying "fetch" with a given file.
  else if (payload.startsWith("fetch:")) fetchFile("file", payload.slice(6));
  else if (payload === "change_folder") fetchFile("folder");
  else if (payload === "sleep") sleepNow();
  // Demo only: walks to the close button and presses nothing.
  else if (payload === "perch_test") closeBrowser(true);
  else if (payload === "close_on_focus") {
    closeOnFocus = !closeOnFocus;
    localStorage.setItem("closeOnFocus", closeOnFocus ? "1" : "0");
    invoke("sync_tray", { closeOnFocus });
  }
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
