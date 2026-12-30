import { defineMessages } from "./define";

/* The list of a LosOS Repos repository's pull requests, and the stack one
 * is in (src/repos/pull-list/, src/repos/pull/stack.tsx). */

export default defineMessages({
  "gitPulls.mergedWhen": { en: "merged {when}", sk: "zlúčený {when}", de: "gemergt {when}" },
  "gitPulls.closedWhen": { en: "closed {when}", sk: "zatvorený {when}", de: "geschlossen {when}" },
  "gitPulls.list": { en: "Pull requests", sk: "Pull requesty", de: "Pull-Requests" },
  "gitPulls.search": { en: "Search pull requests", sk: "Hľadať pull requesty", de: "Pull-Requests suchen" },
  "gitPulls.author": { en: "Author", sk: "Autor", de: "Autor" },
  "gitPulls.label": { en: "Label", sk: "Štítok", de: "Label" },
  "gitPulls.assignee": { en: "Assignee", sk: "Pridelené", de: "Zugewiesen" },
  "gitPulls.review": { en: "Review", sk: "Review", de: "Review" },
  "gitPulls.checks": { en: "Checks", sk: "Kontroly", de: "Prüfungen" },
  "gitPulls.sort": { en: "Sort: {by}", sk: "Zoradiť: {by}", de: "Sortieren: {by}" },
  "gitPulls.sort.newest": { en: "Newest", sk: "Najnovšie", de: "Neueste" },
  "gitPulls.sort.oldest": { en: "Oldest", sk: "Najstaršie", de: "Älteste" },
  "gitPulls.sort.updated": { en: "Recently updated", sk: "Nedávno zmenené", de: "Kürzlich geändert" },
  "gitPulls.sort.comments": { en: "Most commented", sk: "Najviac komentárov", de: "Meiste Kommentare" },
  "gitPulls.review.approved": { en: "Approved", sk: "Schválené", de: "Genehmigt" },
  "gitPulls.review.changes_requested": { en: "Changes requested", sk: "Žiada zmeny", de: "Änderungen verlangt" },
  "gitPulls.review.requested": { en: "Review requested", sk: "Čaká na review", de: "Review angefragt" },
  "gitPulls.review.none": { en: "No review", sk: "Bez review", de: "Kein Review" },
  "gitPulls.checks.failure": { en: "Failed", sk: "Zlyhalo", de: "Fehlgeschlagen" },
  "gitPulls.checks.pending": { en: "Running", sk: "Beží", de: "Läuft" },
  "gitPulls.checks.cancelled": { en: "Cancelled", sk: "Zrušené", de: "Abgebrochen" },
  "gitPulls.checks.success": { en: "Passed", sk: "Prešlo", de: "Bestanden" },
  "gitPulls.checks.skipped": { en: "Skipped", sk: "Preskočené", de: "Übersprungen" },
  "gitPulls.checks.none": { en: "No checks", sk: "Bez kontrol", de: "Keine Prüfungen" },
  "gitPulls.checks.of": {
    en: "Checks passed: {passed} of {total}",
    sk: "Kontroly, ktoré prešli: {passed} z {total}",
    de: "Bestandene Prüfungen: {passed} von {total}",
  },
  "gitPulls.comments": { en: "Comments: {count}", sk: "Komentáre: {count}", de: "Kommentare: {count}" },
  "gitPulls.linked": { en: "Linked issues: {count}", sk: "Prepojené úlohy: {count}", de: "Verknüpfte Issues: {count}" },
  "gitPulls.assigned": { en: "Assigned to {names}", sk: "Pridelené: {names}", de: "Zugewiesen an {names}" },
  "gitPulls.place": {
    en: "Number {place} of {size} in its stack, counted from the lowest",
    sk: "{place}. z {size} vo svojom stacku, počítané od najnižšieho",
    de: "Nummer {place} von {size} in seinem Stack, von unten gezählt",
  },
  "gitPulls.noMatch": { en: "No pull request matches", sk: "Žiadny pull request nevyhovuje", de: "Kein Pull-Request passt" },
  "gitPulls.more": { en: "Show {count} more", sk: "Zobraziť ďalších {count}", de: "{count} weitere anzeigen" },
  "gitPulls.stack": { en: "Stack", sk: "Stack", de: "Stack" },
  "gitPulls.stackHint": {
    en: "Open pull requests that build on each other. Merge them in this order.",
    sk: "Otvorené pull requesty, ktoré na seba nadväzujú. Zlučujte ich v tomto poradí.",
    de: "Offene Pull-Requests, die aufeinander aufbauen. Merge sie in dieser Reihenfolge.",
  },
});
