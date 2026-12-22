/* The fold under the line: what it does and does not do, the script to read
 * before running it, and the certificate for someone who would rather add
 * it by hand. "Paste this into a terminal" is what every security page tells
 * people never to do, so the case for this one is a click away. */

import { KeylineIcon } from "@/lib/icon";
import { ArrowDown } from "@keyline-icons/react";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { useT } from "@/lib/i18n-react";
import type { SetupState } from "./api";

interface TrustDetailsProps {
  state: SetupState;
  /** The script the line fetches, or null when there is no line to explain. */
  script: string | null;
  /** Where the box serves its certificate. */
  certificate: string;
  /** The date the certificate runs out, in the reader's words, or null. */
  expires: string | null;
}

export function TrustDetails({ state, script, certificate, expires }: TrustDetailsProps) {
  const t = useT();
  const fqdn = state.fqdn;
  return (
    <Collapsible className="text-[15px] leading-relaxed text-ink">
      <CollapsibleTrigger className="group flex min-h-11 cursor-pointer items-center gap-2 font-semibold">
        <KeylineIcon
          icon={ArrowDown}
          size={18}
          strokeWidth={1.5}
          color="currentColor"
          className="-rotate-90 transition-transform group-data-panel-open:rotate-0"
          aria-hidden="true"
        />
        {t(script === null ? "wizard.trust.more" : "wizard.trust.quick.title")}
      </CollapsibleTrigger>
      <CollapsibleContent>
        <div className="flex max-w-prose flex-col gap-2 pb-1">
          {script !== null && (
            <>
              <p>{t("wizard.trust.quick.what")}</p>
              <p>{t("wizard.trust.quick.where")}</p>
              <p>
                <a href={script} target="_blank" rel="noopener" className="underline underline-offset-4">
                  {t("wizard.trust.quick.read")}
                </a>{" "}
                {t("wizard.trust.quick.readTail")}
              </p>
              <p>{t("wizard.trust.quick.then", { fqdn })}</p>
              <p>
                {t("wizard.trust.byHand")}{" "}
                <a href={certificate} rel="noopener" className="underline underline-offset-4">
                  {t("wizard.trust.getCert")}
                </a>
              </p>
            </>
          )}
          <p>{t("wizard.trust.fingerprintBody", { name: state.hostName })}</p>
          <p>{t("wizard.trust.unencrypted.body", { fqdn })}</p>
          {expires !== null && <p>{t("wizard.trust.validUntil", { date: expires })}</p>}
        </div>
      </CollapsibleContent>
    </Collapsible>
  );
}
