import { useParams } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { BoxVia } from "@/lib/box-via";
import { useT } from "@/lib/i18n-react";
import { ApplyBar } from "@/screens/settings/apply-bar";
import { AiPane } from "@/screens/settings/pane-ai";
import { GroupCaption, PaneHeader, PaneSection } from "@/screens/settings/rows";
import { SiteSettings } from "@/screens/settings/site-settings";
import { BoxApps } from "@/store/box-apps";
import { Alert as AlertIcon } from "@keyline-icons/react";
import { BackToBoxes } from "./back-to-boxes";
import { relayInto } from "./reads";
import { useSiteForm } from "./use-site-form";

/** One box, whose owner lets this edge manage it. Every call of its parts
 *  goes into that box through the edge (BoxVia). */
export function BoxView() {
  const t = useT();
  const { id = "" } = useParams();
  return (
    <BoxVia value={relayInto(id)}>
      <BackToBoxes />
      <PaneHeader title={id} summary={t("manage.box.summary")} />
      <BoxParts key={id} />
    </BoxVia>
  );
}

function BoxParts() {
  const t = useT();
  const form = useSiteForm();
  return (
    <>
      {form.failed !== null ? (
        <PaneSection>
          <Alert variant="crit">
            <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertDescription>
              <p>{form.refused ? t("manage.box.refused") : t("manage.site.failed", { message: form.failed })}</p>
              <Button size="sm" variant="secondary" className="mt-2" onClick={form.reload}>
                {t("manage.boxes.retry")}
              </Button>
            </AlertDescription>
          </Alert>
        </PaneSection>
      ) : form.options !== null && form.options.options.length === 0 ? (
        <PaneSection title="LosOS Cloud · LosOS Repos">
          <GroupCaption>{t("manage.site.none")}</GroupCaption>
        </PaneSection>
      ) : (
        <>
          <SiteSettings form={form} app="cloud" title="LosOS Cloud" />
          <SiteSettings form={form} app="repos" title="LosOS Repos" />
          <AiPane form={form} />
        </>
      )}

      {form.failed === null && (
        <BoxApps disabled={form.applying} onBox={false} />
      )}

      <ApplyBar form={form} />
    </>
  );
}
