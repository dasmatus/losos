import { defineMessages } from "./define";

/* The first-run setup without JavaScript (backend/plugins/basic/src/setup/).
 * It uses the wizard's own words, and these for what only a script can do:
 * put the key on the clipboard, open the print dialog, make a passkey. */
export default defineMessages({
  "basic.setup.copyKey": {
    en: "Click the key to select it, then copy it with Ctrl+C, or Cmd+C on a Mac.",
    sk: "Kliknutím kľúč označte a skopírujte ho cez Ctrl+C, na Macu Cmd+C.",
    de: "Klicke auf den Schlüssel, um ihn zu markieren, und kopiere ihn mit Strg+C, auf dem Mac mit Cmd+C.",
  },
  "basic.setup.print": {
    en: "Use the browser's own Print: Ctrl+P, or Cmd+P on a Mac. Only the key and what it is for are printed.",
    sk: "Použite tlač prehliadača: Ctrl+P, na Macu Cmd+P. Vytlačí sa len kľúč a na čo slúži.",
    de: "Nimm das Drucken des Browsers: Strg+P, auf dem Mac Cmd+P. Gedruckt wird nur der Schlüssel und wofür er da ist.",
  },
  "basic.setup.passkey": {
    en: "Making a passkey needs JavaScript in the browser. You can add one later under Account, from a browser that has it on.",
    sk: "Vytvorenie prístupového kľúča potrebuje v prehliadači JavaScript. Pridať ho môžete neskôr v časti Účet z prehliadača, ktorý ho má zapnutý.",
    de: "Für einen Passkey braucht der Browser JavaScript. Du kannst später unter Konto einen hinzufügen, in einem Browser, der es eingeschaltet hat.",
  },
});
