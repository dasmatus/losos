import { Link } from "react-router-dom";
import { Badge } from "@/components/ui/badge";
import { buttonVariants } from "@/components/ui/button";
import type { ManagedBox } from "@/graph/manage/boxes-types";
import type { FleetBox } from "@/graph/manage/fleet-types";
import { useT } from "@/lib/i18n-react";
import { start } from "@/screens/settings/box-read";
import { Row, RowText } from "@/screens/settings/rows";
import { appsRead } from "@/screens/settings/use-installed-apps";
import { BoxState } from "./fleet/box-state";
import { oneBoxRead } from "./fleet/pages";
import { relayInto } from "./reads";

/** A box the gateway routes, one it keeps settings for, or both. */
export interface Listed {
  id: string;
  routed: ManagedBox | null;
  settings: FleetBox | null;
}

/** Ask for the box's page while the pointer is on its way to the link. */
function readBox(id: string): void {
  start(oneBoxRead(id));
  start(appsRead(relayInto(id)));
}

export function BoxRow({ box }: { box: Listed }) {
  const t = useT();
  const { routed, settings } = box;
  const seen = (secs: number) =>
    t("manage.boxes.seen", {
      ago: secs < 60 ? t("manage.boxes.justNow") : t("manage.boxes.minutes", { count: Math.floor(secs / 60) }),
    });
  const detail = [
    routed !== null && routed.hostname !== box.id ? box.id : null,
    routed === null ? null : seen(routed.seenAgoSecs),
    settings?.state === "failed" ? settings.message : null,
  ].filter((part) => part !== null);
  return (
    <Row data-testid={`box-${box.id}`} className="max-sm:flex-col max-sm:items-start">
      <RowText title={routed?.hostname ?? box.id} detail={detail.length > 0 ? detail.join(" · ") : undefined} />
      <div className="flex shrink-0 items-center gap-3">
        {settings !== null ? (
          <>
            <BoxState box={settings} />
            <Link
              to={`/boxes/${encodeURIComponent(box.id)}`}
              onPointerEnter={() => readBox(box.id)}
              onFocus={() => readBox(box.id)}
              className={buttonVariants({ size: "sm", variant: "secondary" })}
            >
              {t("fleet.boxOnly")}
            </Link>
          </>
        ) : (
          <Badge variant="neutral">{t(routed?.managed === true ? "fleet.state.waiting" : "manage.boxes.notManaged")}</Badge>
        )}
      </div>
    </Row>
  );
}
