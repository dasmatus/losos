// LosOS Forum: a channel's newer messages without a reload.
//
// The page works without this file: the list is drawn by the server and the
// form posts and redirects. Where scripts run, this asks the server every few
// seconds for the messages after the last one shown, appends them, and sends
// the form in the background so the page does not reload.
(() => {
  "use strict";
  const list = document.querySelector("[data-forum-messages]");
  if (!list) return;
  const base = list.getAttribute("data-forum-messages");
  const form = document.querySelector("[data-forum-say]");
  let busy = false;

  const reveal = () => {
    if (!list.classList.contains("hidden")) return;
    list.classList.remove("hidden");
    const empty = list.previousElementSibling;
    if (empty) empty.hidden = true;
  };

  const pull = async () => {
    if (busy || document.hidden) return;
    busy = true;
    try {
      const after = list.getAttribute("data-after") || "0";
      const res = await fetch(`${base}/messages?after=${encodeURIComponent(after)}`, {
        credentials: "same-origin",
        headers: { Accept: "text/html" },
      });
      if (!res.ok) return;
      const text = await res.text();
      if (!text.trim()) return;
      const doc = new DOMParser().parseFromString(`<ol>${text}</ol>`, "text/html");
      const stick = list.scrollHeight - list.scrollTop - list.clientHeight < 40;
      for (const li of doc.querySelectorAll("li[data-message]")) {
        if (document.getElementById(li.id)) continue;
        list.append(document.adoptNode(li));
        list.setAttribute("data-after", li.getAttribute("data-message"));
      }
      reveal();
      if (stick) list.lastElementChild?.scrollIntoView({ block: "end" });
    } catch {
      // The next tick tries again.
    } finally {
      busy = false;
    }
  };

  if (form) {
    const box = form.querySelector("textarea");
    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      const body = new URLSearchParams(new FormData(form));
      if (!body.get("body")?.trim()) return;
      const button = form.querySelector("button");
      if (button) button.disabled = true;
      try {
        const res = await fetch(form.action, {
          method: "POST",
          body,
          credentials: "same-origin",
          redirect: "manual",
        });
        if (res.ok || res.type === "opaqueredirect") {
          if (box) box.value = "";
          await pull();
        } else {
          form.submit();
        }
      } catch {
        form.submit();
      } finally {
        if (button) button.disabled = false;
        box?.focus();
      }
    });
    box?.addEventListener("keydown", (event) => {
      if (event.key === "Enter" && !event.shiftKey && !event.isComposing) {
        event.preventDefault();
        form.requestSubmit();
      }
    });
  }

  setInterval(pull, 3000);
  document.addEventListener("visibilitychange", pull);
})();
