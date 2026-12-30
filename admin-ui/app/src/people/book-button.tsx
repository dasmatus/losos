import * as React from "react";
import { Button, buttonVariants } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { useLoaded } from "@/home/load";
import { askAgain } from "@/kept/use-kept";
import { useMe, type Contact } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { canHandTo, contactHref } from "@/lib/intents";
import { useSiteLink } from "@/lib/site";
import { UserCheck, UserPlus } from "@keyline-icons/react";
import { addToBook, findInBook } from "./book";
import type { Met } from "./who";

/** Adds someone to the reader's contacts with one press, or leads to their
 *  card when they are there already. */
export function BookButton({ met }: { met: Met }) {
  const t = useT();
  useMe(); // what the person may use decides the button
  const link = useSiteLink();
  const key = `person ${met.handle} book`;
  const found = useLoaded(key, canHandTo("contacts"), () => findInBook(met));
  const [added, setAdded] = React.useState<Contact | null>(null);
  const [busy, setBusy] = React.useState(false);
  if (found.state === "absent") return null;
  const contact = added ?? (found.state === "ready" ? found.value : null);
  const name = met.profile.displayName.trim() || met.profile.name;
  if (contact !== null) {
    return link(contactHref({ id: contact.id }), {
      className: buttonVariants({ variant: "secondary", size: "sm" }),
      "data-testid": "person-card-in-book",
      children: (
        <>
          <KeylineIcon icon={UserCheck} size={15} aria-hidden="true" />
          {t("profile.card.inBook")}
        </>
      ),
    });
  }
  const add = async () => {
    setBusy(true);
    try {
      setAdded(await addToBook(met));
      void askAgain(key);
      toast.done(t("profile.card.added", { name }));
    } catch {
      toast.error(t("profile.card.addFailed", { name }), undefined, { help: "index" });
    } finally {
      setBusy(false);
    }
  };
  return (
    <Button size="sm" disabled={busy || found.state === "loading"} onClick={() => void add()} data-testid="person-card-add">
      <KeylineIcon icon={UserPlus} size={15} aria-hidden="true" />
      {t("contacts.act.addToBook")}
    </Button>
  );
}
