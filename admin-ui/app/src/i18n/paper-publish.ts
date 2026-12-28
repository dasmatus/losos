import { defineMessages } from "./define";

/* Publishing a LosOS Office document to the box's Blog or Forum
 * (src/cloud/office/paper/publish.tsx). */
export default defineMessages({
  "paper.publish": { en: "Publish", sk: "Zverejniť", de: "Veröffentlichen" },
  "paper.publish.blog": { en: "Publish on my blog", sk: "Zverejniť na mojom blogu", de: "In meinem Blog veröffentlichen" },
  "paper.publish.forum": { en: "Start a forum topic", sk: "Založiť tému vo fóre", de: "Thema im Forum eröffnen" },
  "paper.publish.title": { en: "Title", sk: "Názov", de: "Titel" },
  "paper.publish.summary": { en: "Summary", sk: "Zhrnutie", de: "Zusammenfassung" },
  "paper.publish.category": { en: "Category", sk: "Kategória", de: "Kategorie" },
  "paper.publish.now": { en: "Publish", sk: "Zverejniť", de: "Veröffentlichen" },
  "paper.publish.onBlog": { en: "Published on your blog", sk: "Zverejnené na vašom blogu", de: "In deinem Blog veröffentlicht" },
  "paper.publish.onForum": { en: "Posted in the forum", sk: "Uverejnené vo fóre", de: "Im Forum veröffentlicht" },
  "paper.publish.failed": { en: "Not published", sk: "Nezverejnené", de: "Nicht veröffentlicht" },
  "paper.publish.signedOut": {
    en: "Not published: your LosOS Login session ended. Sign in in another tab, then press Publish again.",
    sk: "Nezverejnené: vaša relácia LosOS Login sa skončila. Prihláste sa na inej karte a znova stlačte Zverejniť.",
    de: "Nicht veröffentlicht: Deine Sitzung bei LosOS Login ist abgelaufen. Melde dich in einem anderen Tab an und drücke noch einmal Veröffentlichen.",
  },
  "paper.publish.noForum": { en: "The forum is not running on this box", sk: "Fórum na tomto zariadení nebeží", de: "Das Forum läuft auf dieser Box nicht" },
});
