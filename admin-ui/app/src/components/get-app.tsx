import { Box, PackagePlus, Smartphone } from "@keyline-icons/react";

import altstoreBadge from "@/assets/stores/altstore.png";
import flatparkBadge from "@/assets/stores/flatpark.png";
import githubBadge from "@/assets/stores/github.png";
import { StoreBadge } from "@/components/store-badge";
import { AppDevice, StoreLink } from "@/lib/app-stores";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";

/* The ways to install the LosOS app, as store badges. The box's pages and the
 * public site draw this same file (handbook/src/plugins/web-ui.ts), so a new
 * store is one edit. The links into a store's own app are plain addresses:
 * they need no script. */

/** GitHub's badge, on every device: the newest release with its files. */
function GitHubBadge({ to }: { to: StoreLink }) {
  const t = useT();
  return <StoreBadge to={to} web image={githubBadge} alt={t("getApp.github")} />;
}

function Badges({ device }: { device: `${AppDevice}` }) {
  const t = useT();
  switch (device) {
    case AppDevice.Android:
      return (
        <>
          <StoreBadge to={StoreLink.FDroid} icon={PackagePlus} lead={t("getApp.addTo")} name="F-Droid" />
          <GitHubBadge to={StoreLink.GitHubAndroid} />
        </>
      );
    case AppDevice.Apple:
      return (
        <>
          <StoreBadge to={StoreLink.AltStore} image={altstoreBadge} alt={t("getApp.altstore")} />
          <StoreBadge to={StoreLink.SideStore} icon={Smartphone} lead={t("getApp.addTo")} name="SideStore" />
          <GitHubBadge to={StoreLink.GitHubApple} />
        </>
      );
    case AppDevice.Linux:
      return (
        <>
          <StoreBadge to={StoreLink.FlatPark} web image={flatparkBadge} alt={t("getApp.flatpark")} />
          <StoreBadge to={StoreLink.FlatpakRemote} icon={Box} lead={t("getApp.addThe")} name={t("getApp.flatpak")} />
          <GitHubBadge to={StoreLink.GitHubLinux} />
        </>
      );
    case AppDevice.Windows:
      return <GitHubBadge to={StoreLink.GitHubWindows} />;
    case AppDevice.Mac:
      return <GitHubBadge to={StoreLink.GitHubMac} />;
  }
}

/** The badges for one kind of device, and nothing else. */
export function AppStores({ device }: { device: `${AppDevice}` }) {
  return (
    <div className="flex flex-wrap gap-2" data-app-stores={device}>
      <Badges device={device} />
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
