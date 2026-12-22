/* Step 1: Trust this box.
 *
 * The box signs its own certificate (modules/tls.nix), so every browser on
 * the network treats its https address as untrusted until the owner installs
 * it. This step hands over the certificate and the fingerprint to check it
 * against, and asks them to come back on the encrypted address.
 *
 * It is the one step that can be skipped honestly: the rest of the setup
 * still works over plain http, only without a passkey. */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { Alert as AlertIcon, CircleCheck, Download, Globe, Info, SquareArrowOutUpRight } from "@keyline-icons/react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { buttonVariants } from "@/components/ui/button";
import { HelpLink } from "@/components/ui/help-link";
import { Skeleton } from "@/components/ui/skeleton";
import { intlTag } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { useTrustedHttps } from "@/offline/trust";
import { ReadoutRow, StepActions, StepHead, StepText, type StepNav } from "./parts";
import { passkeysPossibleHere } from "./passkey";
import { commandFor, detectPlatform, scriptFor, TrustCommand, type Platform } from "./TrustCommand";
import { TrustDetails } from "./TrustDetails";
import { TrustPlatform } from "./TrustPlatform";
import type { SetupQuery } from "./useSetupState";

export function StepTrust({ query, back, forward }: StepNav & { query: SetupQuery }) {
  const t = useT();
  return (
    <>
      <StepHead title={t("wizard.steps.trust")}>{t("wizard.trust.intro")}</StepHead>
      <div className="wizard-ask">
        {query.kind === "loading" && <Skeleton className="h-16 w-full" aria-busy="true" />}
        {query.kind === "ready" && <ReadyTrust query={query} back={back} forward={forward} />}
        {query.kind === "blocked" && (
          <Alert variant="warn">
            <KeylineIcon icon={AlertIcon} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertTitle>{t("wizard.trust.blocked.title")}</AlertTitle>
            <AlertDescription>
              <p>{t("wizard.trust.blocked.body")}</p>
              <HelpLink entry="certificate-warning" />
            </AlertDescription>
          </Alert>
        )}
        {query.kind === "absent" && (
          <NothingToInstall words={t(passkeysPossibleHere() ? "wizard.trust.absent" : "wizard.trust.absentNoPasskey")} />
        )}
        {query.kind === "failed" && (
          <Alert variant="crit">
            <KeylineIcon icon={AlertIcon} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertTitle>{t("wizard.trust.failed.title")}</AlertTitle>
            <AlertDescription>
              <p className="break-words">{query.message}</p>
              <p>{t("wizard.trust.failed.body")}</p>
              <HelpLink entry="certificate-warning" />
            </AlertDescription>
          </Alert>
        )}
        {query.kind !== "ready" && (
          <StepActions>
            {back}
            {forward}
          </StepActions>
        )}
      </div>
    </>
  );
}

function NothingToInstall({ words }: { words: string }) {
  const t = useT();
  return (
    <Alert variant="default">
      <KeylineIcon icon={Info} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertTitle>{t("wizard.trust.nothing.title")}</AlertTitle>
      <AlertDescription>
        <p>{words}</p>
      </AlertDescription>
    </Alert>
  );
}

/** The step for a box that has answered, also drawn by the banner's dialog
 *  (offline/trust-dialog.tsx), which has no Back and no next step. */
export function ReadyTrust({
  query,
  back = null,
  forward = null,
}: Partial<StepNav> & { query: Extract<SetupQuery, { kind: "ready" }> }) {
  const t = useT();
  const { fqdn, tls, certificate, hostName, address } = query.state;
  const secure = useTrustedHttps();
  const onTheRightName = secure && window.location.hostname === fqdn;
  const [platform, setPlatform] = React.useState<Platform>(detectPlatform);
  const nav = (
    <StepActions>
      {back}
      {forward}
    </StepActions>
  );

  if (!tls || certificate === null) {
    const words = passkeysPossibleHere() ? "wizard.trust.noTls" : "wizard.trust.noTlsNoPasskey";
    return (
      <>
        <NothingToInstall words={t(words, { name: hostName })} />
        {nav}
      </>
    );
  }

  // Not on a page the browser already trusts: the step is done there, and
  // asking to install what is installed reads as "something is wrong".
  const install = secure ? null : certificate.install;
  const line = install !== null && platform !== "phone";
  return (
    <>
      {install !== null && <TrustPlatform value={platform} onChange={setPlatform} />}
      {line && <TrustCommand command={commandFor(platform, install, address)} />}
      {/* An anchor with no `download`: the browser's own handling of the
          type is what opens Firefox's import dialog and iOS' profile flow. */}
      {!line && (
        <a
          href={certificate.url}
          className={cn(buttonVariants({ variant: "outline", size: "lg" }), "w-fit")}
          rel="noopener"
        >
          <KeylineIcon icon={Download} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("wizard.trust.getCert")}
        </a>
      )}
      <ReadoutRow label={t("wizard.trust.checkFingerprint")}>
        <code className="numeric text-[14px] leading-relaxed break-all text-ink select-all">{certificate.fingerprintDisplay}</code>
      </ReadoutRow>
      {!secure && (
        <TrustDetails
          state={query.state}
          script={line ? scriptFor(platform, install, address) : null}
          certificate={certificate.url}
          expires={expiryDate(certificate.expires)}
        />
      )}
      {secure && !onTheRightName && (
        <Alert variant="default">
          <KeylineIcon icon={Globe} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <AlertTitle>{t("wizard.trust.otherName.title")}</AlertTitle>
          <AlertDescription>
            <p>{t("wizard.trust.otherName.body", { fqdn })}</p>
          </AlertDescription>
        </Alert>
      )}
      <StepActions>
        {back}
        {onTheRightName ? (
          <StepText className="inline-flex items-center gap-1.5">
            <KeylineIcon icon={CircleCheck} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("wizard.trust.alreadyEncrypted")}
          </StepText>
        ) : (
          <a
            href={`https://${fqdn}${window.location.pathname}${window.location.search}`}
            className={cn(buttonVariants({ size: "lg" }))}
          >
            <KeylineIcon icon={SquareArrowOutUpRight} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("wizard.trust.reopen", { fqdn })}
          </a>
        )}
        {forward}
      </StepActions>
    </>
  );
}

/** The document's ISO date in the interface language, or null for none. */
function expiryDate(iso: string): string | null {
  if (iso === "") return null;
  const when = new Date(iso);
  return Number.isNaN(when.getTime()) ? iso : when.toLocaleDateString(intlTag(), { dateStyle: "long" });
}
