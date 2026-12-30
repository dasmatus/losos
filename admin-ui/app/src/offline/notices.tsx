import * as React from "react";
import { CloudOff, Download, ShieldLock, X } from "@keyline-icons/react";

import { AppStores } from "@/components/get-app";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { thisDevice } from "@/lib/app-stores";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import {
  dismissInstallOffer,
  getInstallOffer,
  promptInstall,
  subscribeInstallOffer,
} from "./install";
import { getReach, probeBox, startReachability, subscribeReach } from "./reachability";

const TrustDialog = React.lazy(() => import("./trust-dialog"));

/* The banners over the page for offline mode and for installing the web app
 * as a PWA. Both are the web app's Alert, like the mesh notice beside them. */

export function OfflineBanner() {
  const t = useT();
  const reach = React.useSyncExternalStore(subscribeReach, getReach, () => "unknown" as const);
  const [busy, setBusy] = React.useState(false);
  React.useEffect(() => startReachability(), []);
  if (reach !== "offline") return null;
  return (
    <Alert variant="warn" role="status" data-testid="offline-banner" className="mb-4">
      <KeylineIcon icon={CloudOff} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertTitle>{t("offline.banner.title")}</AlertTitle>
      <AlertDescription>
        <p>{t("offline.banner.body")}</p>
        <Button
          variant="outline"
          size="sm"
          className="mt-1 w-fit justify-self-start"
          disabled={busy}
          data-testid="offline-retry"
          onClick={() => {
            setBusy(true);
            void probeBox().finally(() => setBusy(false));
          }}
        >
          {t("offline.banner.retry")}
        </Button>
      </AlertDescription>
    </Alert>
  );
}

export function InstallOffer() {
  const t = useT();
  const offer = React.useSyncExternalStore(subscribeInstallOffer, getInstallOffer, () => "none" as const);
  const [trusting, setTrusting] = React.useState(false);
  if (offer === "none") return null;
  const trust = offer === "trust";
  return (
    <Alert role="status" data-testid="install-offer" data-offer={offer} className="mb-4 pr-11">
      <KeylineIcon icon={trust ? ShieldLock : Download} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertTitle>{t(trust ? "offline.trust.title" : "offline.install.title")}</AlertTitle>
      <AlertDescription>
        <p>{trust ? t("offline.trust.body") : offer === "ios" ? t("offline.install.ios") : t("offline.install.body")}</p>
        {offer === "prompt" && (
          <Button size="sm" className="my-1 w-fit justify-self-start" data-testid="install-action" onClick={() => void promptInstall()}>
            {t("offline.install.action")}
          </Button>
        )}
        {!trust && (
          <>
            <p>{t("offline.install.lososApp")}</p>
            <AppStores device={thisDevice()} />
          </>
        )}
        {trust && (
          <Button size="sm" className="mt-1 w-fit justify-self-start" data-testid="trust-action" onClick={() => setTrusting(true)}>
            {t("offline.trust.action")}
          </Button>
        )}
        {trusting && (
          <React.Suspense fallback={null}>
            <TrustDialog open={trusting} onOpenChange={setTrusting} />
          </React.Suspense>
        )}
      </AlertDescription>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("ui.dismiss")}
        data-testid="install-dismiss"
        className="absolute top-2 right-2"
        onClick={dismissInstallOffer}
      >
        <KeylineIcon icon={X} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </Button>
    </Alert>
  );
}
