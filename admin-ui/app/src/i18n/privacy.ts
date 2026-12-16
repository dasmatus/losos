import { defineMessages } from "./define";

/* Presentation mode (lib/presenting.ts, components/presenting.tsx): what
 * the person's menu, the mark beside the bell and a hidden notification
 * say. */
export default defineMessages({
  "privacy.mode": { en: "Presentation mode", sk: "Režim prezentácie", de: "Präsentationsmodus" },
  "privacy.turnOff": {
    en: "Presentation mode is on. Turn it off",
    sk: "Režim prezentácie je zapnutý. Vypnúť ho",
    de: "Präsentationsmodus ist an. Ausschalten",
  },
  "privacy.why.manual": {
    en: "Passwords, keys, codes, addresses and messages are hidden while you present. Press {keys} or here to show them again.",
    sk: "Heslá, kľúče, kódy, adresy a správy sú počas prezentácie skryté. Znova ich zobrazíte klávesmi {keys} alebo kliknutím sem.",
    de: "Passwörter, Schlüssel, Codes, Adressen und Nachrichten sind verborgen, solange du präsentierst. Drück {keys} oder hier, um sie wieder zu zeigen.",
  },
  "privacy.why.capture": {
    en: "This screen is being shared from a call, so passwords, keys, codes, addresses and messages are hidden until the sharing stops.",
    sk: "Táto obrazovka sa zdieľa z hovoru, preto sú heslá, kľúče, kódy, adresy a správy skryté, kým sa zdieľanie neskončí.",
    de: "Dieser Bildschirm wird aus einem Anruf geteilt. Passwörter, Schlüssel, Codes, Adressen und Nachrichten bleiben verborgen, bis das Teilen endet.",
  },
  "privacy.why.system": {
    en: "This device is recording or mirroring the screen, so passwords, keys, codes, addresses and messages are hidden until it stops.",
    sk: "Toto zariadenie nahráva alebo zrkadlí obrazovku, preto sú heslá, kľúče, kódy, adresy a správy skryté, kým neprestane.",
    de: "Dieses Gerät nimmt den Bildschirm auf oder spiegelt ihn. Passwörter, Schlüssel, Codes, Adressen und Nachrichten bleiben verborgen, bis es aufhört.",
  },
  "privacy.notification.hidden": {
    en: "New message, hidden while you present",
    sk: "Nová správa, počas prezentácie skrytá",
    de: "Neue Nachricht, verborgen, solange du präsentierst",
  },
});
