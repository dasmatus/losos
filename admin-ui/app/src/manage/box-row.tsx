import { Link } from "react-router-dom";
import { Badge } from "@/components/ui/badge";
import type { ManagedBox } from "@/graph/manage/boxes-types";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { start } from "@/screens/settings/box-read";
import { Row, RowText } from "@/screens/settings/rows";
import { appsRead } from "@/screens/settings/use-installed-apps";
import { relayInto, siteRead } from "./reads";

/** Ask for the box's page while the pointer is on its way to the link. */
function readBox(id: string): void {
  start(siteRead(relayInto(id)));
  start(appsRead(relayInto(id)));
}

function seenAgo(t: ReturnType<typeof useT>, secs: number): string {
  if (secs < 60) return t("manage.boxes.justNow");
  return t("manage.boxes.minutes", { count: Math.floor(secs / 60) });
}

export function BoxRow({ box, last }: { box: ManagedBox; last: boolean }) {
  const t = useT();
  const detail = [
    box.hostname !== box.id ? box.id : null,
    t("manage.boxes.seen", { ago: seenAgo(t, box.seenAgoSecs) }),
    box.managed ? null : t("manage.boxes.notManagedDetail"),
  ]
    .filter((part) => part !== null)
    .join(" · ");
  return (
    <Row last={last} data-testid={`box-${box.id}`}>
      <RowText title={box.hostname} detail={detail} />
      <div className="flex shrink-0 items-center gap-2">
        <Badge variant={box.managed ? "ok" : "neutral"}>
          {box.managed ? t("manage.boxes.managed") : t("manage.boxes.notManaged")}
        </Badge>
        {box.managed && (
          <Link
            to={`/boxes/${encodeURIComponent(box.id)}`}
            onPointerEnter={() => readBox(box.id)}
            onFocus={() => readBox(box.id)}
            className={cn(
              "inline-flex items-center rounded-control px-2.5 py-1 text-[13px] font-medium",
              "bg-accent text-surface transition-opacity duration-150 hover:opacity-90",
            )}
          >
            {t("manage.boxes.open")}
          </Link>
        )}
      </div>
    </Row>
  );
}
