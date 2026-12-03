/* The offline page's text in English, Slovak and German, chosen the way the
 * web app chooses its language: the stored pick (losos-lang), else the
 * browser's languages. Classic script: the page has no bundle. */
(function () {
  var TEXT = {
    en: {
      title: "This box cannot be reached",
      body: "The web app has not been saved in this browser yet, so there is nothing to open offline. Try again once the box is reachable.",
      retry: "Try again",
    },
    sk: {
      title: "Toto zariadenie nie je dostupné",
      body: "Webová aplikácia ešte nie je uložená v tomto prehliadači, takže offline nie je čo otvoriť. Skúste to znova, keď bude zariadenie dostupné.",
      retry: "Skúsiť znova",
    },
    de: {
      title: "Diese Box ist nicht erreichbar",
      body: "Die Web-App wurde in diesem Browser noch nicht gespeichert, daher kann offline nichts geöffnet werden. Versuchen Sie es erneut, sobald die Box erreichbar ist.",
      retry: "Erneut versuchen",
    },
  };
  function locale() {
    var stored = null;
    try {
      stored = window.localStorage.getItem("losos-lang");
    } catch (e) {
      stored = null;
    }
    var list = stored === "en" || stored === "sk" || stored === "de" ? [stored] : navigator.languages || [navigator.language];
    for (var i = 0; i < list.length; i++) {
      var code = String(list[i] || "").toLowerCase().split("-")[0];
      if (code === "en" || code === "sk" || code === "de") return code;
    }
    return "en";
  }
  var lang = locale();
  document.documentElement.lang = lang;
  var text = TEXT[lang];
  var nodes = document.querySelectorAll("[data-text]");
  for (var j = 0; j < nodes.length; j++) {
    var key = nodes[j].getAttribute("data-text");
    if (text[key]) nodes[j].textContent = text[key];
  }
  document.title = "LosOS: " + text.title;
  var button = document.querySelector("button");
  if (button) button.addEventListener("click", function () { window.location.reload(); });
})();
