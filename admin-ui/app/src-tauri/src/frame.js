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
  let maximized = false;

  const svg = (box, size, drawn) => {
    const at = "http://www.w3.org/2000/svg";
    const made = document.createElementNS(at, "svg");
    const line = document.createElementNS(at, "path");
    const set = (on, attributes) => {
      for (const [name, value] of Object.entries(attributes)) on.setAttribute(name, value);
    };
    set(made, { viewBox: box, width: size, height: size, "aria-hidden": "true" });
    set(line, drawn);
    made.append(line);
    return made;
  };

  const press = ({ name, label }) => {
    const made = document.createElement("button");
    made.type = "button";
    made.dataset.lososAppAction = name;
    made.title = label;
    made.setAttribute("aria-label", label);
    made.addEventListener("click", () => act(name));
    return made;
  };

  // One of the app's own actions, drawn by the web UI's styles.
  const button = (action) => {
    const made = press(action);
    made.className = "losos-app-button";
    const text = document.createElement("span");
    text.textContent = action.label;
    const line = { fill: "none", stroke: "currentColor", "stroke-width": 1.25, "stroke-linejoin": "round" };
    made.append(svg("0 0 16 16", 16, { ...line, "stroke-linecap": "round", d: action.path }), text);
    return made;
  };

  // The window's buttons look as tauri-controls draws them: Windows 11's
  // wide flat ones, or GNOME's round ones.
  const looks = {
    windows: { width: "46px", height: "32px", rest: "transparent", over: 6 },
    gnome: { width: "24px", height: "24px", borderRadius: "12px", margin: "4px", rest: 13, over: 20 },
  };
  const shade = (part) => (typeof part === "number" ? `color-mix(in srgb, currentColor ${part}%, transparent)` : part);
  const control = (action) => {
    const made = press(action);
    const { rest, over, ...shape } = looks[app.look];
    const flat = { all: "unset", boxSizing: "border-box", display: "grid", placeItems: "center", flexShrink: 0 };
    Object.assign(made.style, flat, shape, { background: shade(rest) });
    const drawing = app.drawings[action.name === "maximize" && maximized ? "restore" : action.name];
    const size = app.look === "gnome" ? 9 : 10;
    const own = { fill: "none", stroke: "currentColor", "stroke-width": 1.5, d: action.path };
    made.append(drawing ? svg(drawing.box, size, { fill: "currentColor", d: drawing.path }) : svg("0 0 16 16", size + 4, own));
    const red = action.name === "close" && app.look === "windows";
    const lit = (on) => {
      made.style.background = on && red ? "#c42b1c" : shade(on ? over : rest);
      made.style.color = on && red ? "#fff" : "";
    };
    made.addEventListener("pointerenter", () => lit(true));
    made.addEventListener("pointerleave", () => lit(false));
    made.addEventListener("focus", () => (made.style.outline = made.matches(":focus-visible") ? "2px solid" : ""));
    made.addEventListener("blur", () => (made.style.outline = ""));
    return made;
  };

  // How `losos sync` is doing: a row that opens the folder and one to stop
  // it, or the one that turns it on.
  const status = () => {
    if (sync === null) return [];
    const row = button(sync.on ? { ...app.sync.on, label: sync.label } : app.sync.off);
    row.dataset.lososAppSync = sync.state;
    if (sync.detail) row.title = sync.detail;
    return sync.on ? [row, button(app.sync.stop)] : [row];
  };

  const contents = {
    window: () => (app.controls === "page" ? app.window.map(control) : []),
    actions: () => [...status(), ...app.actions.map(button)],
  };

  // The corner of a page that keeps no place: the window's buttons and, on
  // a box's page, the way to another box.
  const corner = () => {
    const box = document.createElement("div");
    box.dataset.lososAppCorner = "";
    const edge = app.look === "windows" ? "0" : "4px";
    const place = { position: "fixed", top: edge, right: edge, zIndex: 2147483647, display: "flex" };
    Object.assign(box.style, place, { color: "CanvasText" });
    const away = local ? [] : app.actions.filter((action) => action.name === "switch-box");
    box.append(...away.map(control), ...contents.window());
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
    const held = document.querySelector("[data-losos-app-corner]");
    if (windowed) held?.remove();
    else if (held === null && document.body && app.controls === "page") document.body.append(corner());
  };

  // The top of the window moves it, as a title bar would, except where the
  // page has something to press or read there.
  const grips = (event) => {
    if (event.button !== 0 || event.clientY > app.grip || app.controls === "none") return false;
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
    if (!keys || app.controls !== "page") return;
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
    redraw("actions");
  };
  Object.defineProperty(window, "__LOSOS_APP__", {
    value: Object.freeze({ setUp: app.setUp, sync: shown }),
  });

  // Redraw what the app put in, in the places of one kind.
  const redraw = (kind) => {
    for (const slot of document.querySelectorAll(`[data-losos-app-slot=${kind}]`)) slot.replaceChildren();
    if (kind === "window") document.querySelector("[data-losos-app-corner]")?.remove();
    fill();
  };
  const resized = (now) => {
    if (now === maximized) return;
    maximized = now;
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
    document.documentElement.dataset.lososApp ??= app.controls;
    fill();
    remember();
    new MutationObserver(fill).observe(document.documentElement, { childList: true, subtree: true });
    act("shown");
  };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})(__LOSOS_FRAME__);
