/* The fold under the step: why the box's own screen decides, and what the
 * certificate is. */

import { KeylineIcon } from "@/lib/icon";
import { ArrowDown } from "@keyline-icons/react";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { useT } from "@/lib/i18n-react";
import type { SetupState } from "./api";

interface TrustDetailsProps {
  state: SetupState;
  /** The date the certificate runs out, in the reader's words, or null. */
  expires: string | null;
}

export function TrustDetails({ state, expires }: TrustDetailsProps) {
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
        {t("wizard.trust.more")}
      </CollapsibleTrigger>
      <CollapsibleContent>
        <div className="flex max-w-prose flex-col gap-2 pb-1">
          <p>{t("wizard.trust.fingerprintBody", { name: state.hostName })}</p>
          <p>{t("wizard.trust.where")}</p>
          <p>{t("wizard.trust.unencrypted.body", { fqdn })}</p>
          {expires !== null && <p>{t("wizard.trust.validUntil", { date: expires })}</p>}
        </div>
      </CollapsibleContent>
    </Collapsible>
  );
}
