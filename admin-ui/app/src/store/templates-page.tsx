import { PageHeader } from "@/components/page-header";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { buttonVariants } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { listStoreTemplates } from "./api";
import { CatalogueState } from "./catalogue-state";
import { CatalogueTable } from "./catalogue-table";
import { useShop } from "./shop";
import type { StoreItem } from "./types";
import { useCatalogue } from "./use-catalogue";
import { useInstaller } from "./use-installer";
import { useStoreActions } from "./use-store-actions";

/* LosOS Office templates laid out after national standards, checked in with
 * the box. Installing one copies it into the person's LosOS Cloud under
 * Templates/<country>; a copy already there is kept. */

type Family = "letters" | "academic" | "company";

function families(): Family[] {
  return ["letters", "academic", "company"];
}

/** The folder in LosOS Cloud the box wrote the copy to. */
function folderHref(item: StoreItem): string {
  return `/cloud/files/Templates/${encodeURIComponent(item.publisher)}`;
}

export function TemplatesPage() {
  const t = useT();
  const shop = useShop();
  const catalogue = useCatalogue(shop.active ? listStoreTemplates : null);
  const installer = useInstaller();
  useStoreActions(catalogue.items, installer);
  return (
    <>
      <PageHeader title={t("store.view.templates")} hint={t("storeTemplates.intro")} />
      <CatalogueState catalogue={catalogue}>
        {(items) => (
          <Accordion aria-label={t("store.view.templates")} defaultValue={["letters"]}>
            {families().map((family) => (
              <AccordionItem key={family} value={family} data-testid={`store-templates-${family}`}>
                <AccordionTrigger>{t(`storeTemplates.family.${family}`)}</AccordionTrigger>
                <AccordionContent>
                  <CatalogueTable
                    items={items.filter((item) => item.category === family)}
                    from="publisher"
                    fromLabel={t("store.col.country")}
                    installer={installer}
                    installedAction={(item) => (
                      <a
                        href={folderHref(item)}
                        className={buttonVariants({ size: "sm", variant: "ghost" })}
                        data-testid="store-template-open"
                      >
                        {t("storeTemplates.open")}
                      </a>
                    )}
                  />
                </AccordionContent>
              </AccordionItem>
            ))}
          </Accordion>
        )}
      </CatalogueState>
      {installer.dialogs}
    </>
  );
}
