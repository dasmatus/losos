import { defineMessages } from "./define";

/* Templates in LosOS Office: a document's look from its front matter or a
 * template (src/cloud/office/paper/setup.ts, from-template.tsx). */
export default defineMessages({
  "paper.fromTemplate": { en: "New document from template", sk: "Nový dokument zo šablóny", de: "Neues Dokument aus Vorlage" },
  "paper.fromThisTemplate": {
    en: "New document from this template",
    sk: "Nový dokument z tejto šablóny",
    de: "Neues Dokument aus dieser Vorlage",
  },
  "paper.pickTemplate": { en: "From a template", sk: "Zo šablóny", de: "Aus einer Vorlage" },
  "paper.noTemplates": {
    en: "No templates in the Templates folder",
    sk: "V priečinku Templates nie sú žiadne šablóny",
    de: "Keine Vorlagen im Ordner Templates",
  },
  "paper.fromTemplateFailed": {
    en: "Couldn't make a document from this template",
    sk: "Z tejto šablóny sa nepodarilo vytvoriť dokument",
    de: "Aus dieser Vorlage konnte kein Dokument angelegt werden",
  },
});
