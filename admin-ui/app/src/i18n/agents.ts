import { defineMessages } from "./define";

/* Account › AI tools (screens/settings/agents-section.tsx): what the
 * person's AI tools may do on the box through the LosOS companion. */
export default defineMessages({
  "agents.grants.title": { en: "AI tools", sk: "Nástroje AI", de: "KI-Werkzeuge" },
  "agents.grants.write": {
    en: "Let AI tools change things",
    sk: "Nástroje AI smú meniť veci",
    de: "KI-Werkzeuge dürfen Dinge ändern",
  },
  "agents.grants.writeHint": {
    en: "Off: they only read. On: they may change things too, and ask you before anything that cannot be undone.",
    sk: "Vypnuté: iba čítajú. Zapnuté: smú aj meniť veci a pred niečím, čo sa nedá vrátiť, sa vás opýtajú.",
    de: "Aus: Sie lesen nur. An: Sie dürfen auch Dinge ändern und fragen dich vor allem, was sich nicht rückgängig machen lässt.",
  },
  "agents.grants.admin": {
    en: "Let AI tools use administrator pages",
    sk: "Nástroje AI smú používať stránky správcu",
    de: "KI-Werkzeuge dürfen Administratorseiten nutzen",
  },
  "agents.grants.adminHint": {
    en: "The box's settings, people and the rest only an administrator reaches.",
    sk: "Nastavenia zariadenia, ľudia a ostatné, kam sa dostane iba správca.",
    de: "Die Einstellungen der Box, die Personen und alles, was nur Administratoren erreichen.",
  },
  "agents.grants.secure": {
    en: "Let AI tools into SDSMM",
    sk: "Nástroje AI smú do SDSMM",
    de: "KI-Werkzeuge dürfen in SDSMM",
  },
  "agents.grants.secureHint": {
    en: "Your super duper secure messages. Off keeps them from every AI tool.",
    sk: "Vaše super bezpečné správy. Vypnuté ich drží mimo každého nástroja AI.",
    de: "Deine supersicheren Nachrichten. Aus hält sie von jedem KI-Werkzeug fern.",
  },
  "agents.grants.caption": {
    en: "What the AI tools on your computers may do on this box through the LosOS companion. They always read what you can read.",
    sk: "Čo smú nástroje AI na vašich počítačoch robiť na tomto zariadení cez pomocníka LosOS. Vždy čítajú to, čo môžete čítať vy.",
    de: "Was die KI-Werkzeuge auf deinen Computern über den LosOS-Begleiter auf dieser Box tun dürfen. Sie lesen immer, was du lesen kannst.",
  },
  "agents.grants.failed": {
    en: "The box did not keep that. Try again.",
    sk: "Zariadenie to neuložilo. Skúste znova.",
    de: "Die Box hat das nicht gespeichert. Versuch es noch einmal.",
  },
});
