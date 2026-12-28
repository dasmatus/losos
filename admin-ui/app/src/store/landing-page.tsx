import * as React from "react";
import { Link, useLocation, useNavigate } from "react-router-dom";
import { useUserApps } from "@/apps/use-user-apps";
import { YourApps } from "@/apps/your-apps";
import { PageHeader, PageSection } from "@/components/page-header";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Button, buttonVariants } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { hasSiteSettings, SiteSettings } from "@/screens/settings/site-settings";
import type { SettingsForm } from "@/screens/settings/use-settings-form";
import { Plus } from "@keyline-icons/react";
import { listStoreMcps, listStoreServices } from "./api";
import { BoxApps } from "./box-apps";
import { CatalogueState } from "./catalogue-state";
import { CatalogueTable } from "./catalogue-table";
import { GateReading } from "./gate";
import { useShop } from "./shop";
import type { StoreItem } from "./types";
import { useCatalogue } from "./use-catalogue";
import { useInstaller } from "./use-installer";
import { useStoreActions } from "./use-store-actions";
import { storeHref } from "./views";

/* What the Store opens on: the apps this person made, the ones the box runs,
 * a few to add, and what LosOS Cloud and LosOS Repos are set to for
 * everyone. */

enum Preview {
  Rows = 6,
}

export function LandingPage({ form }: { form: SettingsForm }) {
  const t = useT();
  const navigate = useNavigate();
  const shop = useShop();
  const mine = useUserApps(shop.active);
  const make = (): void => void navigate("/apps/new");
  return (
    <>
      <PageHeader title={t("shell.nav.apps")}>
        <Button size="sm" disabled={form.locked || mine.full} onClick={make} data-testid="your-apps-make">
          <KeylineIcon icon={Plus} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("userApps.make")}
        </Button>
      </PageHeader>
      <div className="flex flex-col gap-8">
        <YourApps mine={mine} disabled={form.locked} />
        <BoxApps active={shop.active} disabled={shop.disabled} />
        <Recommended make={mine.full ? null : make} />
        <SiteFolds form={form} />
      </div>
    </>
  );
}

/** A few things that are not on the box yet: services for an administrator,
 *  add-ons for anyone else. */
function Recommended({ make }: { make: (() => void) | null }) {
  const t = useT();
  const shop = useShop();
  const catalogue = useCatalogue(!shop.active ? null : shop.admin ? listStoreServices : listStoreMcps);
  const installer = useInstaller(catalogue.answer?.runAs ?? undefined);
  const [offered, setOffered] = React.useState<readonly StoreItem[] | null>(null);
  const { items } = catalogue;
  const ready = shop.installed !== null || shop.installedFailed;
  // Picked once: a row stays put when it is installed, and turns into Remove.
  React.useEffect(() => {
    if (items === null || !ready) return;
    setOffered((now) => {
      if (now !== null && now.length >= Preview.Rows) return now;
      const kept = now ?? [];
      const more = items.filter((item) => shop.recordsOf(item).length === 0 && !kept.some((row) => row.id === item.id));
      return [...kept, ...more].slice(0, Preview.Rows);
    });
  }, [items, ready]);
  useStoreActions(items, installer, [
    { id: "store-make", title: t("userApps.make"), icon: Plus, hidden: shop.disabled || make === null, run: () => make?.() },
  ]);
  return (
    <PageSection
      title={t("store.recommended")}
      data-testid="store-recommended"
      action={
        <Link to={storeHref(shop.admin ? "services" : "mcp")} className={buttonVariants({ size: "sm", variant: "ghost" })}>
          {t("store.viewAll")}
        </Link>
      }
    >
      <CatalogueState catalogue={{ ...catalogue, unread: [] }} items={offered}>
        {(rows) => (
          <CatalogueTable
            items={rows}
            from="publisher"
            fromLabel={t("store.col.publisher")}
            installer={installer}
            blocked={GateReading.closed(catalogue.answer?.gate)}
          />
        )}
      </CatalogueState>
      {installer.dialogs}
    </PageSection>
  );
}

/** LosOS Cloud's and LosOS Repos's settings for everyone, each in a fold.
 *  A link from the Advanced pane names the one to open: /apps#repos. */
function SiteFolds({ form }: { form: SettingsForm }) {
  const t = useT();
  const hash = useLocation().hash.slice(1);
  const sites = [
    { app: "cloud", name: "LosOS Cloud" },
    { app: "repos", name: "LosOS Repos" },
  ] as const;
  const shown = sites.filter(({ app }) => hasSiteSettings(form, app));
  const [open, setOpen] = React.useState<string[]>(() => (sites.some(({ app }) => app === hash) ? [hash] : []));
  if (shown.length === 0) return null;
  return (
    <PageSection title={t("store.settings")}>
      <Accordion aria-label={t("store.settings")} value={open} onValueChange={(next) => setOpen(next.map(String))}>
        {shown.map(({ app, name }) => (
          <AccordionItem key={app} value={app} data-testid={`accordion-${app}`}>
            <AccordionTrigger detail={t("cloudApps.git.detail")}>{name}</AccordionTrigger>
            <AccordionContent>
              <SiteSettings form={form} app={app} />
            </AccordionContent>
          </AccordionItem>
        ))}
      </Accordion>
    </PageSection>
  );
}
