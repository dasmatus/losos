import * as React from "react";
import { Link } from "react-router-dom";
import { Button, buttonVariants } from "@/components/ui/button";
import { Spinner } from "@/components/ui/progress";
import { toast } from "@/components/ui/toast";
import { fleetSet } from "@/graph/manage/fleet";
import { useT } from "@/lib/i18n-react";
import { usePartRead } from "@/screens/settings/box-read";
import { isStockName } from "@/screens/settings/mesh-names";
import { everyBoxRead } from "./every-box";
import { offerOf, putOff, putOffBoxes } from "./mesh-offer-rules";

/** Joining the mesh offered in one sentence, on the boxes and on their
 *  settings, until all are in it or the administrator says not now. A box
 *  that connects later brings it back. */
export function MeshOffer() {
  const t = useT();
  const { state, put } = usePartRead(everyBoxRead);
  const [passed, setPassed] = React.useState(putOffBoxes);
  const [busy, setBusy] = React.useState(false);
  if (state?.kind !== "ready") return null;
  const offer = offerOf(state.answer, passed);
  if (offer === null) return null;
  const { boxes, fresh } = offer;
  const count = boxes.length;
  const unnamed = boxes.find(isStockName);
  const join = async (): Promise<void> => {
    setBusy(true);
    try {
      put({ kind: "ready", answer: await fleetSet({ input: { set: { "cluster.enable": "true" }, clear: [] } }) });
      toast.done(t("fleet.saved"));
    } catch (error) {
      toast.error(t("fleet.saveFailed"), error instanceof Error ? error.message : "", { help: "edge-manages-box" });
    } finally {
      setBusy(false);
    }
  };
  return (
    <section data-testid="mesh-offer" className="mb-6 flex flex-col items-start gap-3.5 rounded-card border border-accent/35 bg-accent-wash p-5 max-sm:p-4">
      <p className="text-[15px] leading-relaxed text-ink">
        {fresh !== null && <b className="font-semibold">{t("meshOffer.connected", { name: fresh })} </b>}
        {t("meshOffer.text", { count })}
        {unnamed !== undefined && <> {t("meshOffer.nameFirst", { name: unnamed })}</>}
      </p>
      <div className="flex flex-wrap gap-2.5">
        {unnamed === undefined ? (
          <Button disabled={busy} onClick={() => void join()}>
            {busy && <Spinner size={14} />}
            {t("meshOffer.join", { count })}
          </Button>
        ) : (
          <Link to={`/boxes/${encodeURIComponent(unnamed)}#hostName`} className={buttonVariants()}>
            {t("meshOffer.rename", { name: unnamed })}
          </Link>
        )}
        <Button variant="secondary" disabled={busy} onClick={() => setPassed(putOff(boxes))}>
          {t("meshOffer.later")}
        </Button>
      </div>
    </section>
  );
}
