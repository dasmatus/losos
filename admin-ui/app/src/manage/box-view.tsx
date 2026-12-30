import * as React from "react";
import { Link, useParams } from "react-router-dom";
import { routeThrough } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { PaneHeader } from "@/screens/settings/rows";
import { BoxApps } from "@/store/box-apps";
import { BoxSettings } from "./fleet/pages";
import { ArrowLeft } from "@keyline-icons/react";

export function BackToBoxes() {
  const t = useT();
  return (
    <Link
      to="/"
      className="mb-4 inline-flex items-center gap-1.5 text-[13px] text-accent hover:underline"
    >
      <KeylineIcon icon={ArrowLeft} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t("manage.box.back")}
    </Link>
  );
}

/** One box's apps, and the values set for it alone. */
export function BoxView() {
  const t = useT();
  const { id = "" } = useParams();
  /* Every /api/ call below goes into this box through the edge. The route is
   * set before the parts mount: children run their effects before a
   * parent's, so they wait for `routed`. */
  const [routed, setRouted] = React.useState<string | null>(null);
  React.useLayoutEffect(() => {
    routeThrough(`/manage/api/boxes/${encodeURIComponent(id)}`);
    setRouted(id);
    return () => {
      routeThrough(null);
      setRouted(null);
    };
  }, [id]);

  return (
    <>
      <BackToBoxes />
      <PaneHeader title={id} summary={t("manage.box.summary")} />
      {routed === id && (
        <React.Suspense fallback={null}>
          <BoxApps disabled={false} />
        </React.Suspense>
      )}
      <BoxSettings id={id} />
    </>
  );
}
