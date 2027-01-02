import * as React from "react";
import { useNavigate } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { adminBoxLink, adminBoxUnlink } from "@/graph/manage/admins";
import type { GatewayAdmins, VouchingBox } from "@/graph/manage/admins-types";
import { ApiError, saveToken } from "@/lib/api";
import type { t as translate } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { Group, PaneSection, Row, RowText } from "@/screens/settings/rows";
import { start } from "@/screens/settings/box-read";
import { adminsRead } from "./reads";
import { askBox, giveApproval } from "./session";

/* Signing in with the passkey an administrator has on a box. This page is
 * plain http, where a browser offers no passkey, so the box's LosOS Login asks
 * for it, and the box sends the person back here with its word behind the
 * address's # (edge/registrar/src/server/manage/through_box.rs). */

const answered = /^#box\/([\w-]{43})\/([0-9a-f]{64})\/([a-z0-9._-]+)$/;

function reason(error: unknown): string {
  return error instanceof Error ? error.message : "";
}

function whyNot(t: typeof translate, error: unknown): string {
  const status = error instanceof ApiError ? error.status : 0;
  if (status === 401) return t("gatewayPasskey.here");
  return status === 403 ? t("gatewayPasskey.late") : reason(error);
}

/** Hands the gateway what a box answered, when this page opens with one. */
export function BoxAnswer() {
  const t = useT();
  const navigate = useNavigate();
  React.useEffect(() => {
    const [, ask, approval, account] = answered.exec(window.location.hash) ?? [];
    if (ask === undefined) return;
    // It works once, so it does not stay in the address.
    window.history.replaceState(window.history.state, "", window.location.pathname);
    giveApproval({ ask, approval, account })
      .then((said) => {
        if (said.token !== undefined) return saveToken(said.token);
        start(adminsRead);
        void navigate("/admins");
        toast.done(t("gatewayPasskey.done", { box: said.linked ?? "" }));
      })
      .catch((error: unknown) => toast.error(t("gatewayPasskey.failed"), whyNot(t, error), { help: "edge-manages-box" }));
  }, [t, navigate]);
  return null;
}

/** One button for each box that an administrator can sign in through. */
export function PasskeyButtons({ boxes, onProblem }: { boxes: VouchingBox[]; onProblem: (problem: string) => void }) {
  const t = useT();
  const go = (id: string) =>
    void askBox(id)
      .then((said) => window.location.assign(said.url))
      .catch((error: unknown) => onProblem(t("manage.key.failed", { message: reason(error) })));
  return boxes.map((box) => (
    <Button key={box.id} type="button" variant="secondary" data-through={box.id} onClick={() => go(box.id)}>
      {t("gatewayPasskey.signIn", { box: box.name })}
    </Button>
  ));
}

/** Whose passkey opens this page for the administrator who is signed in. */
export function YourPasskey({ answer, onChange }: { answer: GatewayAdmins; onChange: (next: GatewayAdmins) => void }) {
  const t = useT();
  const you = answer.admins.find((admin) => admin.name === answer.you);
  if (you === undefined) return null;
  const failed = (error: unknown) => toast.error(t("admins.failed"), reason(error), { help: "edge-manages-box" });
  const link = (id: string) => void adminBoxLink({ input: { id } }).then((said) => window.location.assign(said.url), failed);
  const unlink = () => void adminBoxUnlink().then(onChange, failed);
  const linked = answer.boxes.find((box) => box.id === you.box)?.name ?? you.box;
  return (
    <PaneSection title={t("gatewayPasskey.section")}>
      <Group>
        {linked !== null ? (
          <Row last>
            <RowText title={t("gatewayPasskey.linked", { box: linked })} hint={t("gatewayPasskey.linkedHint")} />
            <Button size="sm" variant="secondary" onClick={unlink}>{t("gatewayPasskey.unlink")}</Button>
          </Row>
        ) : (
          <Row last>
            <RowText
              title={t("gatewayPasskey.linkTitle")}
              detail={answer.boxes.length === 0 ? t("gatewayPasskey.noBox") : undefined}
              hint={t("gatewayPasskey.linkHint")}
            />
            <div className="flex shrink-0 flex-wrap justify-end gap-2">
              {answer.boxes.map((box) => (
                <Button key={box.id} size="sm" variant="secondary" onClick={() => link(box.id)}>
                  {t("gatewayPasskey.link", { box: box.name })}
                </Button>
              ))}
            </div>
          </Row>
        )}
      </Group>
    </PaneSection>
  );
}
