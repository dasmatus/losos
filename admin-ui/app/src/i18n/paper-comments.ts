import { defineMessages } from "./define";

/* Comments on the words of a LosOS Office document
 * (src/cloud/office/paper/comments.tsx and selection-bar.tsx). */
export default defineMessages({
  "paper.comments": { en: "Comments", sk: "Komentáre", de: "Kommentare" },
  "paper.comment.new": { en: "New comment", sk: "Nový komentár", de: "Neuer Kommentar" },
  "paper.comment.placeholder": { en: "Write a comment", sk: "Napíšte komentár", de: "Kommentar schreiben" },
  "paper.comment.resolve": { en: "Resolve", sk: "Vyriešiť", de: "Erledigt" },
  "paper.comment.failed": {
    en: "The comment could not be posted, so the sentence was left unmarked",
    sk: "Komentár sa nepodarilo odoslať, preto veta zostala neoznačená",
    de: "Der Kommentar konnte nicht gesendet werden, daher bleibt der Satz unmarkiert",
  },
});
