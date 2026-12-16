/* Store: document templates (user scope).
 *
 * LosOS Office templates laid out after national standards for letters
 * and academic work (DIN 5008, ÖNORM A 1080, STN and ČSN 01 6910, APA,
 * MLA and more), checked in with the box: GET /api/store/templates needs
 * no network. Installing one copies the .tmplt into the person's LosOS
 * Cloud under Templates/<country>; a copy already there is kept.
 */

import * as React from "react";

import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { buttonVariants } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { Group, GroupCaption, PaneSection } from "@/screens/settings/rows";
import { installStoreItem, listStoreInstalled, listStoreTemplates } from "./api";
import { StoreCompactRow, StoreGrid } from "./compact-row";
import type { StoreInstalled, StoreItem, StoreSectionProps } from "./types";

type Family = "letters" | "academic" | "company";

/** Where a template's copy sits in LosOS Cloud (the folder the box wrote
 * it to: Templates/<country>), as a link into LosOS Cloud's files. */
function folderHref(item: StoreItem): string {
  return `/cloud/files/Templates/${encodeURIComponent(item.publisher)}`;
}

export function StoreTemplatesSection({ active, disabled }: StoreSectionProps) {
  const t = useT();
  const [items, setItems] = React.useState<StoreItem[] | null>(null);
  const [installed, setInstalled] = React.useState<StoreInstalled[]>([]);
  const [error, setError] = React.useState<string | null>(null);
  const [busyId, setBusyId] = React.useState<string | null>(null);

  React.useEffect(() => {
    if (!active) return;
    const controller = new AbortController();
    Promise.all([listStoreTemplates({ signal: controller.signal }), listStoreInstalled({ signal: controller.signal })])
      .then(([list, records]) => {
        setItems(list.items);
        setInstalled(records.items.filter((r) => r.kind === "template"));
      })
      .catch((e: unknown) => {
        if (!controller.signal.aborted) setError(e instanceof Error ? e.message : String(e));
      });
    return () => controller.abort();
  }, [active]);

  const install = async (item: StoreItem) => {
    setBusyId(item.id);
    try {
      const record = await installStoreItem({ itemId: item.id, target: "box" });
      setInstalled((list) => [...list, record]);
      toast.success(t(record.keptExisting === true ? "storeTemplates.kept" : "storeTemplates.added", { name: item.name }));
    } catch (e) {
      toast.error(t("storeTemplates.installFailed", { reason: e instanceof Error ? e.message : String(e) }), undefined, { help: "apps" });
    } finally {
      setBusyId(null);
    }
  };

  const families: Family[] = ["letters", "academic", "company"];
  return (
    <PaneSection data-testid="store-templates-section" data-scope="user">
      <Group>
        <GroupCaption>{t("storeTemplates.intro")}</GroupCaption>
      </Group>
      {error !== null && (
        <Alert variant="crit" data-testid="store-templates-error">
          <AlertDescription>{t("storeTemplates.failed", { reason: error })}</AlertDescription>
        </Alert>
      )}
      {items === null && error === null && <Spinner size={16} label={t("storeTemplates.loading")} />}
      {items !== null && (
        <Accordion aria-label={t("storeTemplates.title")} defaultValue={["letters"]}>
          {families.map((family) => (
            <AccordionItem key={family} value={family} data-testid={`store-templates-${family}`}>
              <AccordionTrigger>{t(`storeTemplates.family.${family}`)}</AccordionTrigger>
              <AccordionContent>
                <StoreGrid>
                  {items
                    .filter((item) => item.category === family)
                    .map((item) => {
                      const record = installed.find((r) => r.itemId === item.id);
                      return (
                        <StoreCompactRow
                          key={item.id}
                          item={item}
                          installed={record}
                          busy={busyId === item.id}
                          disabled={disabled}
                          testId="store-template"
                          installTestId="store-template-install"
                          removeTestId="store-template-remove"
                          onInstall={() => void install(item)}
                          installedAction={
                            <a href={folderHref(item)} className={buttonVariants({ size: "sm", variant: "ghost" })} data-testid="store-template-open">
                              {t("storeTemplates.open")}
                            </a>
                          }
                        />
                      );
                    })}
                </StoreGrid>
              </AccordionContent>
            </AccordionItem>
          ))}
        </Accordion>
      )}
    </PaneSection>
  );
}
