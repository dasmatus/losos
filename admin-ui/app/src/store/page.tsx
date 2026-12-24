import * as React from "react";
import { useSearchParams } from "react-router-dom";
import type { SettingsForm } from "@/screens/settings/use-settings-form";
import { McpPage, ServicesPage } from "./catalogue-page";
import { InstalledPage } from "./installed-page";
import { LandingPage } from "./landing-page";
import { SharingPage } from "./sharing/sharing-page";
import { ShopProvider, useShop } from "./shop";
import { SkillsPage } from "./skills-page";
import { TemplatesPage } from "./templates-page";
import { parseStoreView, storeViewsFor } from "./views";

/* The Store: one frame for all of its pages, which the sidebar lists under
 * Store and `?view=` picks. Each page draws its own title, its one main
 * button and its rows; finding something is the search every page has.
 *
 * Nothing here names a container runtime or any of its nouns: the reader
 * owns a box that runs apps, and how those are packaged is this system's
 * problem, not theirs. */

export function StorePage({ form }: { form: SettingsForm }) {
  return (
    <ShopProvider active={!form.locked} disabled={form.locked || !form.ready}>
      <StoreView form={form} />
    </ShopProvider>
  );
}

function StoreView({ form }: { form: SettingsForm }) {
  const { admin } = useShop();
  const [params] = useSearchParams();
  const asked = parseStoreView(params.get("view"));
  // An address that is not this person's to open lands on the Store itself.
  const view = storeViewsFor(admin).find((entry) => entry.id === asked);
  const page = (): React.ReactNode => {
    switch (view?.id) {
      case "installed":
        return <InstalledPage />;
      case "mcp":
        return <McpPage view={view} />;
      case "services":
      case "automation":
      case "files":
      case "media":
        return <ServicesPage view={view} />;
      case "skills":
        return <SkillsPage />;
      case "templates":
        return <TemplatesPage />;
      case "sharing":
        return <SharingPage />;
      default:
        return <LandingPage form={form} />;
    }
  };
  // Keyed on the page, so its rows and dialogs start afresh with it.
  return (
    <div key={view?.id ?? "all"} className="flex flex-col gap-4" data-testid="store-shelf" data-store-view={view?.id ?? "all"}>
      {page()}
    </div>
  );
}
