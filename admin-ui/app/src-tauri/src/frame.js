// What the LosOS app puts into every page of its window: the window's
// buttons, the app's own actions and how `losos sync` is doing. A page of
// the web UI keeps places for them, marked data-losos-app-slot
// (src/components/app-slots.tsx), and nothing is put anywhere else in it. A
// page without places, as LosOS Login's, gets the buttons in its corner.
// frame.rs fills in the settings below.
((app) => {
  const invoke = window.__TAURI_INTERNALS__?.invoke;
  const send = (name, given) => invoke?.("plugin:losos-bridge|act", { name, given })?.catch(() => {});
  const act = (name) => invoke?.("plugin:losos-bridge|act", { name })?.then(resized, () => {});
  const local = location.protocol === "tauri:" || location.hostname === "tauri.localhost";
  let sync = null;

  // What the drawings go by (buttons.js): which buttons stand on which side,
  // the desktop's setting on Linux; whether the window fills the screen; and
  // whether the page's own policy lets the icon theme's pictures in.
  const state = { bar: app.bar, maximized: false, themed: true };
  const { button, control } = __LOSOS_BUTTONS__(app, act, state);
  const inPage = () => state.bar.left.length + state.bar.right.length > 0;

  // How `losos sync` is doing: a row that opens the folder and one to stop
  // it, or the one that turns it on. The menu bar of macOS has the last two.
  const status = () => {
    if (sync === null || (app.menus && !sync.on)) return [];
    const row = button(sync.on ? { ...app.sync.on, ...sync, name: app.sync.on.name } : app.sync.off);
    row.dataset.lososAppSync = sync.state;
    return sync.on && !app.menus ? [row, button(app.sync.stop)] : [row];
  };

  const buttons = (side) => state.bar[side].map((name) => control(app.window.find((action) => action.name === name)));
  const contents = {
    "window-left": () => buttons("left"),
    window: () => buttons("right"),
    sync: status,
    actions: () => (app.menus ? [] : app.actions.map(button)),
  };

  // The corners of a page that keeps no place: the window's buttons and, on
  // a box's page, the way to another box.
  const corner = (side) => {
    const box = document.createElement("div");
    box.dataset.lososAppCorner = side;
    const edge = app.look === "windows" ? "0" : "4px";
    const place = { position: "fixed", top: edge, [side]: edge, zIndex: 2147483647, display: "flex" };
    Object.assign(box.style, place, { color: "CanvasText" });
    const away = local || side === "left" ? [] : app.actions.filter((action) => action.name === "switch-box");
    box.append(...away.map(control), ...buttons(side));
    return box;
  };

  const fill = () => {
    const slots = document.querySelectorAll("[data-losos-app-slot]");
    for (const slot of slots) {
      slot.dataset.look = app.look;
      const make = contents[slot.dataset.lososAppSlot];
      if (make && slot.childElementCount === 0) slot.append(...make());
    }
    const windowed = document.querySelector("[data-losos-app-slot=window]") !== null;
    const held = document.querySelectorAll("[data-losos-app-corner]");
    if (windowed) for (const box of held) box.remove();
    else if (held.length === 0 && document.body && inPage()) document.body.append(corner("left"), corner("right"));
  };

  // The top of the window moves it, as a title bar would, except where the
  // page has something to press or read there.
  const grips = (event) => {
    if (event.button !== 0 || event.clientY > app.grip || state.bar.controls === "none") return false;
    const at = event.target;
    if (!(at instanceof Element)) return false;
    if (at.closest("a,button,input,textarea,select,label,summary,canvas,iframe,video,[role],[contenteditable],[tabindex]")) return false;
    return ![...at.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && node.data.trim() !== "");
  };
  window.addEventListener("mousedown", (event) => {
    if (!grips(event)) return;
    event.preventDefault();
    act(event.detail === 2 ? "maximize" : "drag");
  });
  // The keys of what macOS has in its menu bar.
  const keyed = (event) => {
    if (event.altKey || !(event.ctrlKey || event.metaKey)) return undefined;
    if (event.shiftKey && event.code === "KeyO") return "switch-box";
    return { "+": "zoom-in", "=": "zoom-in", "-": "zoom-out", 0: "zoom-reset" }[event.key];
  };
  window.addEventListener("keydown", (event) => {
    const name = app.menus || event.defaultPrevented ? undefined : keyed(event);
    if (name === undefined) return;
    event.preventDefault();
    act(name);
  });

  // The menu bar has the page's places and actions, and a choice of one comes
  // back here by its name: src/lib/app-menus.ts takes it, or the address does.
  let taken;
  const menus = app.menus && {
    menus: (given, take) => {
      taken = take;
      send("menus", given);
    },
  };
  const chosen = (id) => {
    if (id === "reload") location.reload();
    else if (id === "back") history.back();
    else if (id === "forward") history.forward();
    else if (taken) taken(id);
    else if (id.startsWith("go:/") && !local) location.assign(id.slice(3));
  };

  // An iPhone's text size, which its web view leaves to the page: the size of
  // its body text against the usual 17.
  const measure = () => {
    const probe = document.createElement("span");
    probe.style.font = "-apple-system-body";
    document.documentElement.append(probe);
    send("text-size", Number.parseFloat(getComputedStyle(probe).fontSize) / 17);
    probe.remove();
  };
  if (app.measures) document.addEventListener("visibilitychange", () => document.hidden || measure());

  // The Liquid Glass slider, and whether the system's own glass is behind.
  const glass = ({ behind, amount }) => {
    const root = document.documentElement;
    root.toggleAttribute("data-losos-glass-behind", behind);
    root.toggleAttribute("data-losos-glass", amount !== null);
    if (amount !== null) root.style.setProperty("--losos-glass", amount);
  };
  const zoomed = (factor) => document.documentElement.style.setProperty("--losos-app-zoom", factor);

  // Stay signed in: LosOS Login's own box to tick, ticked.
  const remember = () => {
    const box = document.querySelector("form input[type=checkbox][name=remember]");
    if (box && location.pathname.startsWith("/auth/")) box.checked = true;
  };

  const shown = (next) => {
    sync = next;
    redraw("sync");
  };
  // The desktop's setting changed, or the page started with an older one.
  const barred = (next) => {
    if (JSON.stringify(next) === JSON.stringify(state.bar)) return;
    state.bar = next;
    document.documentElement.dataset.lososApp = state.bar.controls;
    redraw("window");
  };
  document.addEventListener("securitypolicyviolation", (event) => {
    if (!state.themed || event.effectiveDirective !== "img-src" || !event.blockedURI.startsWith("data")) return;
    state.themed = false;
    redraw("window");
  });
  Object.defineProperty(window, "__LOSOS_APP__", {
    value: Object.freeze({ setUp: app.setUp, sync: shown, window: barred, chosen, glass, zoomed, ...menus }),
  });

  // Redraw what the app put in, in the places of one kind.
  const redraw = (kind) => {
    for (const slot of document.querySelectorAll(`[data-losos-app-slot^=${kind}]`)) slot.replaceChildren();
    if (kind === "window") for (const box of document.querySelectorAll("[data-losos-app-corner]")) box.remove();
    fill();
  };
  const resized = (now) => {
    if (now === state.maximized) return;
    state.maximized = now;
    redraw("window");
  };
  let settling = 0;
  window.addEventListener("resize", () => {
    clearTimeout(settling);
    settling = setTimeout(() => act("shown"), 150);
  });

  const start = () => {
    // The box says it too, by the cookie nginx sets for this window; one from
    // before that, or a page opened first, learns it here.
    document.documentElement.dataset.lososApp = state.bar.controls;
    fill();
    remember();
    new MutationObserver(fill).observe(document.documentElement, { childList: true, subtree: true });
    act("shown");
    if (app.menus && local) send("menus", {});
    if (app.measures) measure();
  };

  if (app.measures && window === window.top) {
    const born = Date.now(); let step = "own"; const log = [];
    const size = () => { const p = document.createElement("span"); p.style.font = "-apple-system-body"; document.documentElement.append(p); const f = getComputedStyle(p).fontSize; p.remove(); return f; };
    const out = document.createElement("pre");
    out.style.cssText = "position:fixed;left:8px;top:330px;z-index:99999;background:#ff0;color:#000;font-size:11px;padding:6px;white-space:pre-wrap;width:300px";
    const try1 = (ms, name, go) => setTimeout(() => { step = name; go(); }, ms);
    const root = document.documentElement;
    try1(9000, "native 1.5", () => { invoke("plugin:losos-bridge|act", { name: "text-size", given: 1.5 }).then((x) => log.push("ok " + x), (e) => log.push("err " + JSON.stringify(e))); });
    try1(18000, "native 1 + css zoom 1.5", () => { send("text-size", 1); root.style.zoom = "1.5"; });
    try1(27000, "text-size-adjust 150%", () => { root.style.zoom = ""; root.style.webkitTextSizeAdjust = "150%"; });
    setInterval(() => { if (document.body && !out.isConnected) document.body.append(out);
      out.textContent = `${step}  t=${Math.round((Date.now() - born) / 1000)}\nprobe ${size()}  told ${root.style.getPropertyValue("--losos-app-zoom")}\niw ${innerWidth} vv ${visualViewport.width}x${visualViewport.scale} sw ${screen.width} dpr ${devicePixelRatio}\n${log.join("\n")}`; }, 500);
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})(__LOSOS_FRAME__);
