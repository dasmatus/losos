import { defineMessages } from "./define";

/* Templates in LosOS Office: a document's look from its front matter or a
 * template (src/cloud/office/paper/setup.ts, from-template.tsx). */
export default defineMessages({
  "paper.fromTemplate": { en: "New document from template", sk: "Nový dokument zo šablóny", de: "Neues Dokument aus Vorlage" },
  "paper.fromTemplateFailed": {
    en: "Couldn't make a document from this template",
    sk: "Z tejto šablóny sa nepodarilo vytvoriť dokument",
    de: "Aus dieser Vorlage konnte kein Dokument angelegt werden",
  },
});
