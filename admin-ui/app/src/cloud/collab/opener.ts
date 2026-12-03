
import { registerOpener } from "../openers";
import { editable, editHref } from "./api";
import { Users } from "@keyline-icons/react";

/* Text files open in the editor, where everyone in them types together. */
registerOpener({
  id: "collab",
  label: "collab.open",
  icon: Users,
  accepts: (entry) => editable(entry.name, entry.mime),
  href: (entry) => editHref(entry.id),
});
