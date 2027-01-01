import { useParams } from "react-router-dom";
import { BoxVia } from "@/lib/box-via";
import { useT } from "@/lib/i18n-react";
import { PaneHeader } from "@/screens/settings/rows";
import { BoxApps } from "@/store/box-apps";
import { BackToBoxes } from "./back-to-boxes";
import { BoxSettings } from "./fleet/pages";
import { relayInto } from "./reads";

/** One box that joined this gateway: its apps, whose calls go into that box
 *  (BoxVia), and the values the gateway keeps for it alone. */
export function BoxView() {
  const t = useT();
  const { id = "" } = useParams();
  return (
    <BoxVia value={relayInto(id)}>
      <BackToBoxes />
      <PaneHeader title={id} summary={t("manage.box.summary")} />
      <BoxApps key={`apps ${id}`} disabled={false} />
      <BoxSettings key={`settings ${id}`} id={id} />
    </BoxVia>
  );
}
