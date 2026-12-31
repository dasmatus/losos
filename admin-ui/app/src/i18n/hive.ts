import { defineMessages } from "./define";

/* Settings › Mesh › Hive (screens/settings/hive-section.tsx and
 * hive-pairing.tsx): the boxes this one is paired with in hivemind, and
 * pairing another (handbook in-depth/hivemind). */

export default defineMessages({
  "hive.title": { en: "Hive", sk: "Úľ", de: "Schwarm" },
  "hive.caption": {
    en: "Paired boxes keep this box's people's files ready, sealed so they cannot read them. While this box is busy, the edge may have a paired box that shares its storage serve them, and sends them back once this box is calm.",
    sk: "Spárované zariadenia držia súbory ľudí z tohto zariadenia pripravené, zapečatené tak, že ich nemôžu čítať. Keď je toto zariadenie zaťažené, edge môže nechať ľudí obslúžiť spárované zariadenie, ktoré zdieľa svoje úložisko, a keď sa toto zariadenie upokojí, vráti ich späť.",
    de: "Gekoppelte Boxen halten die Dateien der Personen dieser Box bereit, so versiegelt, dass sie sie nicht lesen können. Ist diese Box ausgelastet, kann der Edge eine gekoppelte Box, die ihren Speicher teilt, sie bedienen lassen und schickt sie zurück, sobald diese Box wieder ruhig ist.",
  },
  "hive.reading": { en: "Reading the hive…", sk: "Čítam úľ…", de: "Lese den Schwarm…" },
  "hive.off": { en: "hivemind is not running on this box.", sk: "hivemind na tomto zariadení nebeží.", de: "hivemind läuft auf dieser Box nicht." },
  "hive.offHint": {
    en: "It runs while this box shares with its network, shares its storage, or is in a mesh.",
    sk: "Beží, kým zariadenie zdieľa so svojou sieťou, zdieľa svoje úložisko alebo je v sieti mesh.",
    de: "Es läuft, solange die Box mit ihrem Netzwerk oder ihren Speicher teilt oder im Mesh ist.",
  },
  "hive.thisBox": { en: "This box", sk: "Toto zariadenie", de: "Diese Box" },
  "hive.standby": { en: "Can stand in", sk: "Môže zaskočiť", de: "Kann einspringen" },
  "hive.notStandby": { en: "Does not stand in", sk: "Nezaskakuje", de: "Springt nicht ein" },
  "hive.standbyHint": {
    en: "This box shares its storage, so the edge may have it serve the people of a busy paired box.",
    sk: "Toto zariadenie zdieľa svoje úložisko, takže ho edge môže nechať obslúžiť ľudí zaťaženého spárovaného zariadenia.",
    de: "Diese Box teilt ihren Speicher, daher kann der Edge sie die Personen einer ausgelasteten gekoppelten Box bedienen lassen.",
  },
  "hive.notStandbyHint": {
    en: "Only a box that shares its storage stands in for another. Turn on sharing on the Storage pane to let it.",
    sk: "Za iné zariadenie zaskočí len zariadenie, ktoré zdieľa svoje úložisko. Zapnite zdieľanie na paneli Úložisko.",
    de: "Nur eine Box, die ihren Speicher teilt, springt für eine andere ein. Schalten Sie das Teilen im Bereich Speicher ein.",
  },
  "hive.pooled": { en: "Same gateway", sk: "Rovnaká brána", de: "Gleiches Gateway" },
  "hive.pooledDetail": {
    en: "Shares storage with this box",
    sk: "Zdieľa s týmto zariadením úložisko",
    de: "Teilt Speicher mit dieser Box",
  },
  "hive.pooledHint": {
    en: "This network's edge gateway lists it, so nobody had to pair it. It keeps encrypted copies of this box's volumes and cannot read them.",
    sk: "Uvádza ho edge brána tejto siete, takže ho nikto nemusel párovať. Uchováva šifrované kópie zväzkov tohto zariadenia a nemôže ich čítať.",
    de: "Das Edge-Gateway dieses Netzwerks führt sie auf, daher musste sie niemand koppeln. Sie hält verschlüsselte Kopien der Volumes dieser Box und kann sie nicht lesen.",
  },
  "hive.none": { en: "No paired boxes yet", sk: "Zatiaľ žiadne spárované zariadenia", de: "Noch keine gekoppelten Boxen" },
  "hive.peer.key": {
    en: "Its key begins {key}. Both boxes pinned each other's key when they were paired.",
    sk: "Jeho kľúč začína {key}. Obe zariadenia si pri párovaní pripli kľúč toho druhého.",
    de: "Sein Schlüssel beginnt mit {key}. Beide Boxen haben beim Koppeln den Schlüssel der anderen festgehalten.",
  },
  "hive.peer.moved": { en: "Serving this box's people", sk: "Obsluhuje ľudí z tohto zariadenia", de: "Bedient die Personen dieser Box" },

  // ── Pairing ─────────────────────────────────────────────────────────────
  "hive.pair.show": { en: "Pair from another box", sk: "Spárovať z iného zariadenia", de: "Von einer anderen Box koppeln" },
  "hive.pair.showHint": {
    en: "Show a code here and type it, with this box's name, on the other box. It works once, right or wrong, for ten minutes.",
    sk: "Zobrazte tu kód a zadajte ho spolu s názvom tohto zariadenia na druhom zariadení. Platí raz, správne či nesprávne, desať minút.",
    de: "Zeigen Sie hier einen Code an und geben Sie ihn mit dem Namen dieser Box auf der anderen Box ein. Er gilt einmal, richtig oder falsch, zehn Minuten lang.",
  },
  "hive.pair.showButton": { en: "Show a code", sk: "Zobraziť kód", de: "Code anzeigen" },
  "hive.pair.showFailed": { en: "No code could be shown", sk: "Kód sa nepodarilo zobraziť", de: "Es konnte kein Code angezeigt werden" },
  "hive.pair.address": { en: "Other box", sk: "Druhé zariadenie", de: "Andere Box" },
  "hive.pair.addressHint": {
    en: "The name of the box showing the code, like other-box.local, or its address.",
    sk: "Názov zariadenia, ktoré zobrazuje kód, napríklad other-box.local, alebo jeho adresa.",
    de: "Der Name der Box, die den Code zeigt, etwa other-box.local, oder ihre Adresse.",
  },
  "hive.pair.code": { en: "Its code", sk: "Jeho kód", de: "Ihr Code" },
  "hive.pair.button": { en: "Pair", sk: "Spárovať", de: "Koppeln" },
  "hive.pair.done": { en: "Paired with {name}", sk: "Spárované so zariadením {name}", de: "Mit {name} gekoppelt" },
  "hive.pair.failed": { en: "The boxes were not paired", sk: "Zariadenia sa nespárovali", de: "Die Boxen wurden nicht gekoppelt" },
});
