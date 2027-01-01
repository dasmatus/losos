import { defineMessages } from "./define";

/* The Advanced pane as text (screens/settings/advanced-text.tsx), and the
 * row of an option that waits for a value (screens/settings/needs.ts). */
export default defineMessages({
  "advanced.needsValue": {
    en: "Needs losos.{name}, which is empty. Set that on the Advanced pane first.",
    sk: "Potrebuje losos.{name}, a to je prázdne. Najprv ho nastavte na paneli Rozšírené.",
    de: "Braucht losos.{name}, und das ist leer. Trag es zuerst unter Erweitert ein.",
  },
  "advanced.view.label": { en: "Show the options as", sk: "Zobraziť možnosti ako", de: "Optionen anzeigen als" },
  "advanced.view.list": { en: "List", sk: "Zoznam", de: "Liste" },
  "advanced.view.text": { en: "Text", sk: "Text", de: "Text" },
  "advanced.text.label": { en: "The settings as Nix", sk: "Nastavenia v jazyku Nix", de: "Die Einstellungen als Nix" },
  "advanced.text.cancel": { en: "Back to the list", sk: "Späť na zoznam", de: "Zurück zur Liste" },
  "advanced.text.take": { en: "Use this text", sk: "Použiť tento text", de: "Diesen Text übernehmen" },
  "advanced.text.hint": {
    en: "Puts the text's values into the settings. Apply then writes them to the box. A setting you removed goes back to its default, and comments are not kept.",
    sk: "Prevezme hodnoty z textu do nastavení. Do zariadenia ich potom zapíše Použiť. Odstránené nastavenie sa vráti na predvolenú hodnotu a komentáre sa nezachovajú.",
    de: "Übernimmt die Werte aus dem Text in die Einstellungen. Anwenden schreibt sie dann auf die Box. Eine entfernte Einstellung geht auf ihren Standard zurück, und Kommentare bleiben nicht erhalten.",
  },
});
