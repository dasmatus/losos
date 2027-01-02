import type { ReactNode } from "react";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { optionPage, useGateway } from "@/lib/managed";
import { Lock, SquareArrowOutUpRight } from "@keyline-icons/react";

/* Why a control is greyed on a box that joined a gateway, in words anyone
 * sees without hovering, and the way to that very option on the gateway. */

export function HeldLink({ option }: { option: string }) {
  const t = useT();
  const gateway = useGateway();
  if (gateway === null) return null;
  return (
    <a
      href={optionPage(gateway, option)}
      target="_blank"
      rel="noreferrer"
      data-held={option}
      className="inline-flex max-w-full items-center gap-1.5 text-[12.5px] text-accent underline-offset-4 hover:underline"
    >
      <KeylineIcon icon={Lock} size={13} strokeWidth={1.75} className="shrink-0" aria-hidden="true" />
      <span className="min-w-0 truncate">{t("managed.held", { name: gateway.name })}</span>
      <KeylineIcon icon={SquareArrowOutUpRight} size={13} strokeWidth={1.75} className="shrink-0" aria-hidden="true" />
    </a>
  );
}

/** The `why` of a row: `other` where there is more to say, and the link while
 *  the gateway holds the option. */
export function heldWhy(held: boolean, option: string, other?: ReactNode): ReactNode {
  if (!held) return other;
  return (
    <>
      {other != null && <div>{other}</div>}
      <HeldLink option={option} />
    </>
  );
}
