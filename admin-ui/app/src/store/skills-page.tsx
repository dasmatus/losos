import * as React from "react";
import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { Plus } from "@keyline-icons/react";
import { listStoreSkills } from "./api";
import { CatalogueState } from "./catalogue-state";
import { CatalogueTable } from "./catalogue-table";
import { useShop } from "./shop";
import { SkillReposDialog } from "./skill-repos-dialog";
import { useSkillRepos } from "./skill-repos";
import { useCatalogue, type LoadCatalogue } from "./use-catalogue";
import { useInstaller } from "./use-installer";
import { useStoreActions } from "./use-store-actions";

/* The skills an assistant can carry, from every repository the box reads
 * and the ones this person added, in one table. */

export function SkillsPage() {
  const t = useT();
  const shop = useShop();
  const repos = useSkillRepos();
  const [adding, setAdding] = React.useState(false);
  const sources = repos.sources.join(",");
  const load = React.useCallback<LoadCatalogue>((options) => listStoreSkills({ ...options, sources }), [sources]);
  const catalogue = useCatalogue(shop.active ? load : null);
  const installer = useInstaller();
  useStoreActions(catalogue.items, installer, [
    { id: "store-add-repository", title: t("storeSkills.add"), icon: Plus, hidden: shop.disabled, run: () => setAdding(true) },
  ]);
  return (
    <>
      <PageHeader title={t("store.view.skills")} hint={t("storeSkills.intro")}>
        <Button size="sm" disabled={shop.disabled} onClick={() => setAdding(true)} data-testid="store-skills-add">
          <KeylineIcon icon={Plus} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("storeSkills.add")}
        </Button>
      </PageHeader>
      <CatalogueState catalogue={catalogue}>
        {(items) => <CatalogueTable items={items} from="source" fromLabel={t("store.col.repository")} installer={installer} />}
      </CatalogueState>
      {installer.dialogs}
      <SkillReposDialog open={adding} repos={repos} onClose={() => setAdding(false)} />
    </>
  );
}
