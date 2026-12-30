import type { ReactNode } from "react";
import { TriangleAlert } from "@keyline-icons/react";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { buttonVariants } from "@/components/ui/button";
import { AppDevice, StoreLink } from "@/lib/app-stores";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";

/* The ways to install the LosOS app, as buttons. The box's pages and the
 * public site draw this same file (handbook/src/plugins/web-ui.ts), so a new
 * store is one edit. The links into a store's own app are plain addresses:
 * they need no script. */

function StoreButton({ to, second = false, children }: { to: StoreLink; second?: boolean; children: ReactNode }) {
  const web = to.startsWith("https:") && to !== StoreLink.FDroid && to !== StoreLink.FlatpakRemote;
  return (
    <a
      href={to}
      data-variant={second ? "link" : "secondary"}
      {...(web ? { target: "_blank", rel: "noopener" } : {})}
      className={cn(buttonVariants({ variant: second ? "link" : "secondary", size: "sm" }), !second && "no-underline")}
    >
      {children}
    </a>
  );
}

function Buttons({ children }: { children: ReactNode }) {
  return <div className="flex flex-wrap gap-2">{children}</div>;
}

function AppleStores() {
  const t = useT();
  return (
    <>
      <Buttons>
        <StoreButton to={StoreLink.AltStore}>{t("getApp.altstore")}</StoreButton>
        <StoreButton to={StoreLink.SideStore}>{t("getApp.sidestore")}</StoreButton>
      </Buttons>
      <Buttons>
        <StoreButton to={StoreLink.AltStoreSite} second>
          {t("getApp.altstoreSite")}
        </StoreButton>
        <StoreButton to={StoreLink.SideStoreSite} second>
          {t("getApp.sidestoreSite")}
        </StoreButton>
      </Buttons>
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

/** The buttons for one kind of device. */
export function AppStores({ device }: { device: `${AppDevice}` }) {
  const t = useT();
  return (
    <div className="flex flex-col gap-3" data-app-stores={device}>
      {device === AppDevice.Apple && <AppleStores />}
      {device === AppDevice.Android && (
        <Buttons>
          <StoreButton to={StoreLink.FDroid}>{t("getApp.fdroid")}</StoreButton>
        </Buttons>
      )}
      {device === AppDevice.Linux && (
        <Buttons>
          <StoreButton to={StoreLink.FlatPark}>{t("getApp.flatpark")}</StoreButton>
          <StoreButton to={StoreLink.FlatpakRemote}>{t("getApp.flatpak")}</StoreButton>
        </Buttons>
      )}
      {device === AppDevice.Computer && (
        <Buttons>
          <StoreButton to={StoreLink.Windows}>{t("getApp.windows")}</StoreButton>
          <StoreButton to={StoreLink.Mac}>{t("getApp.mac")}</StoreButton>
        </Buttons>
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
