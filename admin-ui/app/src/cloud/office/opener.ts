
import { registerOpener, registeringOpener } from "../openers";
import { officeTypes, opensInOffice } from "./api";
import { isMarkdown } from "./markdown/new";
import { isPaper } from "./paper/new";
import { ChartColumn, FileArrowDown } from "@keyline-icons/react";

/* Native LosOS Office capabilities: legacy formats are imported; native
 * .paper/.slides/.tmplt/.md are handled by their own routes/openers. */
registeringOpener(
  officeTypes().then((types) =>
    registerOpener({
      id: "office",
      label: "office.open",
      icon: FileArrowDown,
      accepts: (entry) => {
        if (isMarkdown(entry.name) || isPaper(entry.name)) return false;
        return opensInOffice(entry.name, types);
      },
      href: (entry) => `/cloud/office/${entry.id}`,
    }),
  ),
);

/* Markdown is Office's own: open as a document or presentation. */
registerOpener({
  id: "office-markdown",
  label: "office.md.open",
  icon: ChartColumn,
  accepts: (entry) => isMarkdown(entry.name),
  href: (entry) => `/cloud/office/${entry.id}`,
});

