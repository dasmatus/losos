
import { registerOpener } from "../../openers";
import { isPaper } from "./new";
import { FilePlus, FileText } from "@keyline-icons/react";

/* Documents, presentations and templates of LosOS Office's own open in its editor.
 * Imported before the text editor's opener, so a document's name opens it
 * as it looks and "Edit together" on its source stays in the selection
 * bar. */
registerOpener({
  id: "office-paper",
  label: "paper.open",
  icon: FileText,
  accepts: (entry) => isPaper(entry.name),
  href: (entry) => `/cloud/office/${entry.id}`,
});

/* A template also starts a new document: one beside it that names it in
 * its front matter, with the template's text to fill in. */
registerOpener({
  id: "office-from-template",
  label: "paper.fromTemplate",
  icon: FilePlus,
  accepts: (entry) => /\.tmpltx?$/i.test(entry.name),
  href: (entry) => `/cloud/office/new?template=${entry.id}`,
});
