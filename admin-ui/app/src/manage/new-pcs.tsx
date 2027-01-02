import * as React from "react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Hint } from "@/components/hint";
import { toast } from "@/components/ui/toast";
import { newPcAccept, newPcDecline, newPcForget, newPcsOpen } from "@/graph/manage/netboot";
import type { ImageOffer, NewPc, NewPcs } from "@/graph/manage/netboot-types";
import { useT } from "@/lib/i18n-react";
import { usePageRead } from "@/screens/settings/box-read";
import { Group, GroupTitle, PaneHeader, PaneSection, Row, RowText, SwitchRow } from "@/screens/settings/rows";
import { EraseDialog } from "./erase-pc-dialog";
import { newPcsRead } from "./reads";

/** The PCs that start from the network, and the switch that installs them. */
export function NewPcsPage() {
  const t = useT();
  const { state, put } = usePageRead(newPcsRead);
  const [erasing, setErasing] = React.useState<NewPc | null>(null);

  const change = async (made: Promise<NewPcs>) => {
    try {
      put({ kind: "ready", answer: await made });
    } catch (error) {
      toast.error(t("newPcs.failed"), error instanceof Error ? error.message : "");
    }
  };

  return (
    <>
      <PaneHeader title={t("newPcs.title")} summary={t("newPcs.summary")} />
      {state.kind === "failed" && (
        <Alert variant="crit">
          <AlertDescription>{t("manage.key.failed", { message: state.message })}</AlertDescription>
        </Alert>
      )}
      {state.kind === "ready" && !state.answer.available && (
        <Alert>
          <AlertDescription>{t("newPcs.off")}</AlertDescription>
        </Alert>
      )}
      {state.kind === "ready" && state.answer.available && (
        <>
          <PaneSection>
            <Group>
              <SwitchRow
                id="new-pcs-open"
                title={t("newPcs.switch")}
                description={t("newPcs.switchHint")}
                checked={state.answer.open}
                onCheckedChange={(open) => void change(newPcsOpen({ input: { open } }))}
                last
              />
            </Group>
          </PaneSection>
          {state.answer.open && <Boxes boxes={state.answer.boxes} />}
          {(state.answer.open || state.answer.pcs.length > 0) && (
            <PaneSection>
              <GroupTitle>{t("newPcs.pcs")}</GroupTitle>
              <Group>
                {state.answer.pcs.map((pc, at) => (
                  <PcRow
                    key={pc.mac}
                    pc={pc}
                    last={at === state.answer.pcs.length - 1}
                    onAccept={() => setErasing(pc)}
                    onDecline={() => void change(newPcDecline({ mac: pc.mac }))}
                    onForget={() => void change(newPcForget({ mac: pc.mac }))}
                  />
                ))}
                {state.answer.pcs.length === 0 && (
                  <Row last>
                    <RowText title={t("newPcs.pcs.none")} hint={t("newPcs.pcs.noneHint")} />
                  </Row>
                )}
              </Group>
            </PaneSection>
          )}
          <EraseDialog
            pc={erasing}
            boxes={state.answer.boxes}
            onClose={() => setErasing(null)}
            onErase={(mac, from) => {
              setErasing(null);
              void change(newPcAccept({ mac, input: { from } }));
            }}
          />
        </>
      )}
    </>
  );
}

function Boxes({ boxes }: { boxes: ImageOffer[] }) {
  const t = useT();
  return (
    <PaneSection>
      <GroupTitle>{t("newPcs.boxes")}</GroupTitle>
      <Group>
        {boxes.map((box, at) => (
          <Row key={box.name} data-box={box.name} last={at === boxes.length - 1}>
            <RowText title={box.name} detail={t(box.state === "ready" ? "newPcs.box.ready" : "newPcs.box.preparing")} />
          </Row>
        ))}
        {boxes.length === 0 && (
          <Row last>
            <RowText title={t("newPcs.boxes.none")} hint={t("newPcs.boxes.noneHint")} />
          </Row>
        )}
      </Group>
    </PaneSection>
  );
}

/** What the PC does now, or waits for. */
function standing(pc: NewPc, t: ReturnType<typeof useT>): string {
  if (pc.state === "accepted") return t("newPcs.pc.accepted");
  if (pc.state === "done") return t("newPcs.pc.done", { name: pc.from ?? "" });
  if (pc.state === "declined") return t("newPcs.pc.declined");
  return t(pc.used ? "newPcs.pc.used" : "newPcs.pc.starting");
}

interface PcRowProps {
  pc: NewPc;
  last: boolean;
  onAccept: () => void;
  onDecline: () => void;
  onForget: () => void;
}

function PcRow({ pc, last, onAccept, onDecline, onForget }: PcRowProps) {
  const t = useT();
  const waits = pc.state === "waiting" && pc.used;
  return (
    <Row last={last} data-pc={pc.mac}>
      <RowText title={`${pc.model || t("newPcs.pc.unnamed")} (${pc.mac})`} detail={standing(pc, t)} />
      <div className="flex shrink-0 flex-wrap justify-end gap-2">
        {waits && (
          <Button size="sm" onClick={onAccept}>
            {t("newPcs.accept")}
          </Button>
        )}
        {(pc.state === "waiting" || pc.state === "accepted") && (
          <Button size="sm" variant="secondary" onClick={onDecline}>
            {t("newPcs.decline")}
          </Button>
        )}
        {(pc.state === "done" || pc.state === "declined") && (
          <Hint text={t("newPcs.forgetHint")}>
            <Button size="sm" variant="secondary" onClick={onForget}>
              {t("newPcs.forget")}
            </Button>
          </Hint>
        )}
      </div>
    </Row>
  );
}
