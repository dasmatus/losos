import { defineMessages } from "./define";

/* Writing on pull requests (src/repos/pull/): changing words, drafts,
 * merging by itself, labels and assignees. */

export default defineMessages({
  "gitTalk.menu": { en: "Change or delete", sk: "Zmeniť alebo vymazať", de: "Ändern oder löschen" },
  "gitTalk.edit": { en: "Edit", sk: "Upraviť", de: "Bearbeiten" },
  "gitTalk.edited": { en: "edited", sk: "upravené", de: "bearbeitet" },
  "gitTalk.delete": { en: "Delete", sk: "Vymazať", de: "Löschen" },
  "gitTalk.delete.title": { en: "Delete this comment?", sk: "Vymazať tento komentár?", de: "Diesen Kommentar löschen?" },
  "gitTalk.delete.forGood": {
    en: "It cannot be brought back. Answers to it stay.",
    sk: "Nedá sa obnoviť. Odpovede naň zostanú.",
    de: "Er lässt sich nicht zurückholen. Antworten darauf bleiben.",
  },
  "gitTalk.deleteFailed": { en: "The comment was not deleted", sk: "Komentár sa nevymazal", de: "Der Kommentar wurde nicht gelöscht" },
  "gitTalk.save": { en: "Save", sk: "Uložiť", de: "Speichern" },
  "gitTalk.saveFailed": { en: "That was not saved", sk: "Neuložilo sa to", de: "Das wurde nicht gespeichert" },
  "gitTalk.title.edit": { en: "Edit the title and the base branch", sk: "Upraviť názov a cieľovú vetvu", de: "Titel und Ziel-Branch bearbeiten" },

  // ── Drafts ────────────────────────────────────────────────────────────
  "gitTalk.draft.badge": { en: "Draft", sk: "Koncept", de: "Entwurf" },
  "gitTalk.draft.is": { en: "This is a draft", sk: "Toto je koncept", de: "Das ist ein Entwurf" },
  "gitTalk.draft.about": {
    en: "A draft cannot be merged. Code owners are asked for a review once it is ready.",
    sk: "Koncept sa nedá zlúčiť. Vlastníci kódu dostanú žiadosť o review, až keď bude pripravený.",
    de: "Ein Entwurf lässt sich nicht mergen. Code-Owner werden erst um ein Review gebeten, wenn er bereit ist.",
  },
  "gitTalk.draft.open": { en: "Open as draft", sk: "Otvoriť ako koncept", de: "Als Entwurf öffnen" },
  "gitTalk.draft.ready": { en: "Ready for review", sk: "Pripravené na review", de: "Bereit zum Review" },
  "gitTalk.draft.back": { en: "Turn back into a draft", sk: "Zmeniť späť na koncept", de: "Wieder zum Entwurf machen" },

  // ── Merging by itself ─────────────────────────────────────────────────
  "gitTalk.auto.start": { en: "Merge when ready", sk: "Zlúčiť, keď to bude pripravené", de: "Mergen, sobald bereit" },
  "gitTalk.auto.about": {
    en: "The box merges it as you once every check has passed, no reviewer asks for changes and there is no conflict.",
    sk: "Box ho zlúči za teba, keď prejdú všetky kontroly, nikto nežiada zmeny a niet konfliktu.",
    de: "Die Box mergt ihn in deinem Namen, sobald alle Checks bestanden sind, niemand Änderungen verlangt und es keinen Konflikt gibt.",
  },
  "gitTalk.auto.on": {
    en: "{name} set this to merge when it is ready",
    sk: "{name}: zlúčiť, keď to bude pripravené",
    de: "{name} lässt ihn mergen, sobald er bereit ist",
  },
  "gitTalk.auto.stop": { en: "Turn off", sk: "Vypnúť", de: "Ausschalten" },
  "gitTalk.auto.waits.draft": { en: "It is still a draft.", sk: "Ešte je to koncept.", de: "Er ist noch ein Entwurf." },
  "gitTalk.auto.waits.conflict": { en: "It has conflicts.", sk: "Má konflikty.", de: "Er hat Konflikte." },
  "gitTalk.auto.waits.behind": {
    en: "Its branch lacks commits of the base branch, so it cannot fast-forward.",
    sk: "Vetve chýbajú commity cieľovej vetvy, takže fast-forward sa nedá.",
    de: "Dem Branch fehlen Commits des Ziel-Branches, ein Fast-Forward geht nicht.",
  },
  "gitTalk.auto.waits.changes": { en: "A reviewer asks for changes.", sk: "Niekto žiada zmeny.", de: "Jemand verlangt Änderungen." },
  "gitTalk.auto.waits.checks": {
    en: "Not every check has passed yet.",
    sk: "Ešte neprešli všetky kontroly.",
    de: "Noch sind nicht alle Checks bestanden.",
  },
  "gitTalk.auto.waits.soon": { en: "Nothing is in the way.", sk: "Nič tomu nebráni.", de: "Nichts steht im Weg." },

  // ── Beside the conversation ───────────────────────────────────────────
  "gitTalk.labels": { en: "Labels", sk: "Štítky", de: "Labels" },
  "gitTalk.assignees": { en: "Assignees", sk: "Pridelené", de: "Zugewiesen" },
  "gitTalk.assignees.add": { en: "Assign people", sk: "Prideliť ľuďom", de: "Personen zuweisen" },
  "gitTalk.closes": { en: "Closes when merged", sk: "Zlúčením sa zatvorí", de: "Schließt beim Mergen" },
  "gitTalk.closed": { en: "Closed by this", sk: "Zatvorené týmto", de: "Dadurch geschlossen" },
});
