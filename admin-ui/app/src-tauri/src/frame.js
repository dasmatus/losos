// What the LosOS app puts into every page of its window: the window's
// buttons, the app's own actions and how `losos sync` is doing. A page of
// the web UI keeps places for them, marked data-losos-app-slot
// (src/components/app-slots.tsx), and nothing is put anywhere else in it. A
// page without places, as LosOS Login's, gets the buttons in its corner.
// frame.rs fills in the settings below.
((app) => {
  const invoke = window.__TAURI_INTERNALS__?.invoke;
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
  // it, or the one that turns it on.
  const status = () => {
    if (sync === null) return [];
    const row = button(sync.on ? { ...app.sync.on, label: sync.label } : app.sync.off);
    row.dataset.lososAppSync = sync.state;
    if (sync.detail) row.title = sync.detail;
    return sync.on ? [row, button(app.sync.stop)] : [row];
  };

  const buttons = (side) => state.bar[side].map((name) => control(app.window.find((action) => action.name === name)));
  const contents = {
    "window-left": () => buttons("left"),
    window: () => buttons("right"),
    sync: status,
    actions: () => app.actions.map(button),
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
  window.addEventListener("keydown", (event) => {
    const keys = (event.ctrlKey || event.metaKey) && event.shiftKey && event.code === "KeyO";
    if (!keys || state.bar.controls === "system") return;
    event.preventDefault();
    act("switch-box");
  });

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
    value: Object.freeze({ setUp: app.setUp, sync: shown, window: barred }),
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
  };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})(__LOSOS_FRAME__);
