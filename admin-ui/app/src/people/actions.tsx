import { buttonVariants } from "@/components/ui/button";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { canHandTo, chatWithHref, composeMailHref } from "@/lib/intents";
import { Mail, MessageSquare, Phone } from "@keyline-icons/react";
import { BookButton } from "./book-button";
import type { Met } from "./who";

function Reach({ href, icon, label }: { href: string; icon: IconComponent; label: string }) {
  return (
    <a href={href} aria-label={label} title={label} className={buttonVariants({ variant: "secondary", size: "icon-sm" })}>
      <KeylineIcon icon={icon} size={15} aria-hidden="true" />
    </a>
  );
}

/** Adding someone to contacts, and reaching them where the box can: on
 *  the card their name opens and on their profile page. */
export function Reaching({ met }: { met: Met }) {
  const t = useT();
  useMe(); // what the person may use decides the buttons
  const chat = canHandTo("chat") ? met.matrixId : undefined;
  const mail = canHandTo("mail") ? met.emails[0] : undefined;
  return (
    <>
      <BookButton met={met} />
      {chat !== undefined && <Reach href={chatWithHref(chat)} icon={MessageSquare} label={t("contacts.act.chat")} />}
      {chat !== undefined && <Reach href={chatWithHref(chat, { call: "voice" })} icon={Phone} label={t("contacts.act.call")} />}
      {mail !== undefined && <Reach href={composeMailHref({ to: [mail] })} icon={Mail} label={t("contacts.act.mail")} />}
    </>
  );
}
