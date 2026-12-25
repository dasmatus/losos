import * as React from "react";
import { PageHeader } from "@/components/page-header";
import { useT } from "@/lib/i18n-react";
import { listStoreMcps, listStoreServices } from "./api";
import { CatalogueState } from "./catalogue-state";
import { CatalogueTable } from "./catalogue-table";
import { GateNotice, GateReading } from "./gate";
import { useShop } from "./shop";
import { useCatalogue } from "./use-catalogue";
import { useInstaller } from "./use-installer";
import { useStoreActions } from "./use-store-actions";
import type { StoreViewMeta } from "./views";

/* The add-ons for assistants, and the services for the whole box: the pages
 * of the Store that are one catalogue and nothing else. */

export function McpPage({ view }: { view: StoreViewMeta }) {
  const t = useT();
  const shop = useShop();
  const catalogue = useCatalogue(shop.active ? listStoreMcps : null);
  const installer = useInstaller();
  const gate = catalogue.answer?.gate;
  const blocked = GateReading.closed(gate);
  useStoreActions(blocked ? null : catalogue.items, installer);
  return (
    <>
      <PageHeader title={t(view.labelKey)} hint={t("storeMcps.intro")} />
      <GateNotice gate={gate} />
      <CatalogueState catalogue={catalogue}>
        {(items) => (
          <CatalogueTable items={items} from="publisher" fromLabel={t("store.col.publisher")} installer={installer} blocked={blocked} />
        )}
      </CatalogueState>
      {installer.dialogs}
    </>
  );
}

/** Every service, or the ones of the view's category. */
export function ServicesPage({ view }: { view: StoreViewMeta }) {
  const t = useT();
  const shop = useShop();
  const catalogue = useCatalogue(shop.active && shop.admin ? listStoreServices : null);
  const installer = useInstaller(catalogue.answer?.runAs ?? undefined);
  const category = view.serviceCategory;
  const items = React.useMemo(
    () => catalogue.items?.filter((item) => category === undefined || item.category === category) ?? null,
    [catalogue.items, category],
  );
  useStoreActions(items, installer);
  return (
    <>
      <PageHeader title={t(view.labelKey)} hint={t("storeServices.scopeHint")} />
      <CatalogueState catalogue={catalogue} items={items}>
        {(shown) => <CatalogueTable items={shown} from="publisher" fromLabel={t("store.col.publisher")} installer={installer} />}
      </CatalogueState>
      {installer.dialogs}
    </>
  );
}
