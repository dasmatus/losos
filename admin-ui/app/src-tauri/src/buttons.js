// How frame.js draws what it puts into a page: the window's buttons and the
// app's own actions. `state` is frame.js's and says how things are now.
((app, act, state) => {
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
    // The narrow sidebar hides the words, so there a tooltip says them.
    const hint = () => (made.title = getComputedStyle(text).display === "none" ? action.label : action.detail || "");
    made.addEventListener("pointerenter", hint);
    return made;
  };

  // One that is on or off, with a tick while it is on.
  const toggle = (action, on) => {
    const made = button(on ? { ...action, path: "M2.5 2.5h11v11h-11zM5 8l2 2 4-4.5" } : { ...action, path: "M2.5 2.5h11v11h-11z" });
    made.setAttribute("aria-pressed", String(on));
    return made;
  };

  // The window's buttons look as tauri-controls draws them: Windows 11's
  // wide flat ones, or GNOME's round ones.
  const looks = {
    windows: { width: "46px", height: "32px", rest: "transparent", over: 6 },
    gnome: { width: "24px", height: "24px", borderRadius: "12px", margin: "4px", rest: 13, over: 20 },
  };
  const shade = (part) => (typeof part === "number" ? `color-mix(in srgb, currentColor ${part}%, transparent)` : part);
  // A picture of the icon theme, in the page's own ink.
  const picture = (address) => {
    const made = document.createElement("span");
    const mask = `url("${address}") center / contain no-repeat`;
    Object.assign(made.style, { width: "16px", height: "16px", background: "currentColor", mask, webkitMask: mask });
    return made;
  };
  const control = (action) => {
    const made = press(action);
    const { rest, over, ...shape } = looks[app.look];
    const flat = { all: "unset", boxSizing: "border-box", display: "grid", placeItems: "center", flexShrink: 0 };
    Object.assign(made.style, flat, shape, { background: shade(rest) });
    const now = action.name === "maximize" && state.maximized ? "restore" : action.name;
    const drawing = app.drawings[now];
    const size = app.look === "gnome" ? 9 : 10;
    const own = { fill: "none", stroke: "currentColor", "stroke-width": 1.5, d: action.path };
    if (state.themed && state.bar.icons[now]) made.append(picture(state.bar.icons[now]));
    else made.append(drawing ? svg(drawing.box, size, { fill: "currentColor", d: drawing.path }) : svg("0 0 16 16", size + 4, own));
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

  return { button, control, toggle };
})
