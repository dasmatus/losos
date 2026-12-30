import type { ReactNode } from "react";
import { Box, Laptop, Monitor, PackagePlus, Smartphone, TriangleAlert } from "@keyline-icons/react";

import altstoreBadge from "@/assets/stores/altstore.png";
import flatparkBadge from "@/assets/stores/flatpark.png";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { buttonVariants } from "@/components/ui/button";
import { StoreBadge } from "@/components/store-badge";
import { AppDevice, StoreLink } from "@/lib/app-stores";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";

/* The ways to install the LosOS app, as store badges. The box's pages and the
 * public site draw this same file (handbook/src/plugins/web-ui.ts), so a new
 * store is one edit. The links into a store's own app are plain addresses:
 * they need no script. */

function SiteLink({ to, children }: { to: StoreLink; children: ReactNode }) {
  return (
    <a href={to} target="_blank" rel="noopener" data-variant="link" className={buttonVariants({ variant: "link", size: "sm" })}>
      {children}
    </a>
  );
}

function Row({ children }: { children: ReactNode }) {
  return <div className="flex flex-wrap gap-2">{children}</div>;
}

function AppleStores() {
  const t = useT();
  return (
    <>
      <Row>
        <StoreBadge to={StoreLink.AltStore} image={altstoreBadge} alt={t("getApp.altstore")} />
        <StoreBadge to={StoreLink.SideStore} icon={Smartphone} lead={t("getApp.addTo")} name="SideStore" />
      </Row>
      <Row>
        <SiteLink to={StoreLink.AltStoreSite}>{t("getApp.altstoreSite")}</SiteLink>
        <SiteLink to={StoreLink.SideStoreSite}>{t("getApp.sidestoreSite")}</SiteLink>
      </Row>
      <Alert variant="warn" role="note" data-testid="altstore-pal">
        <KeylineIcon icon={TriangleAlert} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        <AlertTitle className="m-0!">{t("getApp.pal.title")}</AlertTitle>
        <AlertDescription>
          <p className="m-0!">{t("getApp.pal.body")}</p>
        </AlertDescription>
      </Alert>
    </>
  );
}

/** The badges for one kind of device. */
export function AppStores({ device }: { device: `${AppDevice}` }) {
  const t = useT();
  return (
    <div className="flex flex-col gap-3" data-app-stores={device}>
      {device === AppDevice.Apple && <AppleStores />}
      {device === AppDevice.Android && (
        <Row>
          <StoreBadge to={StoreLink.FDroid} icon={PackagePlus} lead={t("getApp.addTo")} name="F-Droid" />
        </Row>
      )}
      {device === AppDevice.Linux && (
        <Row>
          <StoreBadge to={StoreLink.FlatPark} web image={flatparkBadge} alt={t("getApp.flatpark")} />
          <StoreBadge to={StoreLink.FlatpakRemote} icon={Box} lead={t("getApp.addThe")} name={t("getApp.flatpak")} />
        </Row>
      )}
      {device === AppDevice.Computer && (
        <Row>
          <StoreBadge to={StoreLink.Windows} web icon={Monitor} lead={t("getApp.downloadFor")} name="Windows" />
          <StoreBadge to={StoreLink.Mac} web icon={Laptop} lead={t("getApp.downloadFor")} name="Mac" />
        </Row>
      )}
    </div>
  );
}

/** Every kind of device, each under its name. */
export function GetApp({ className }: { className?: string }) {
  const t = useT();
  return (
    <div className={cn("grid gap-5 md:grid-cols-2", className)} data-testid="get-app">
      {Object.values(AppDevice).map((device) => (
        <div key={device} className="flex flex-col gap-2">
          <h3 className="m-0! text-sm! font-semibold">{t(`getApp.${device}`)}</h3>
          <AppStores device={device} />
        </div>
      ))}
    </div>
  );
}
