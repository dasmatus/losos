import * as React from "react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { adminRemove, admins } from "@/graph/manage/admins";
import type { GatewayAdmin, GatewayAdmins } from "@/graph/manage/admins-types";
import { isAbort } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { Group, PaneHeader, PaneSection, Row, RowText } from "@/screens/settings/rows";
import { AdminDialog, RemoveDialog, type Editing } from "./admin-dialogs";

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : "";
}

/** Who may sign in to this gateway by name. */
export function AdminsPage() {
  const t = useT();
  const [answer, setAnswer] = React.useState<GatewayAdmins | null>(null);
  const [failed, setFailed] = React.useState<string | null>(null);
  const [editing, setEditing] = React.useState<Editing | null>(null);
  const [leaving, setLeaving] = React.useState<string | null>(null);

  React.useEffect(() => {
    const controller = new AbortController();
    admins({ signal: controller.signal })
      .then(setAnswer)
      .catch((error: unknown) => {
        if (!isAbort(error)) setFailed(messageOf(error));
      });
    return () => controller.abort();
  }, []);

  const remove = async (name: string) => {
    setLeaving(null);
    try {
      setAnswer(await adminRemove({ name }));
      toast.done(t("admins.removed", { name }));
    } catch (error) {
      toast.error(t("admins.failed"), messageOf(error), { help: "edge-manages-box" });
    }
  };

  return (
    <>
      <PaneHeader title={t("admins.title")} summary={t("admins.summary")} />
      {failed !== null && (
        <Alert variant="crit">
          <AlertDescription>{t("manage.key.failed", { message: failed })}</AlertDescription>
        </Alert>
      )}
      {answer !== null && (
        <PaneSection>
          <Group>
            {answer.admins.map((admin) => (
              <AdminRow
                key={admin.name}
                admin={admin}
                you={answer.you === admin.name}
                onPassword={() => setEditing({ name: admin.name })}
                onRemove={() => setLeaving(admin.name)}
              />
            ))}
            <Row last>
              <RowText title={t(answer.admins.length === 0 ? "admins.none" : "admins.another")} hint={t("admins.hint")} />
              <Button size="sm" onClick={() => setEditing({ name: null })}>
                {t("admins.add")}
              </Button>
            </Row>
          </Group>
        </PaneSection>
      )}
      <AdminDialog editing={editing} onClose={() => setEditing(null)} onSaved={setAnswer} />
      <RemoveDialog name={leaving} onClose={() => setLeaving(null)} onRemove={(name) => void remove(name)} />
    </>
  );
}

interface AdminRowProps {
  admin: GatewayAdmin;
  you: boolean;
  onPassword: () => void;
  onRemove: () => void;
}

function AdminRow({ admin, you, onPassword, onRemove }: AdminRowProps) {
  const t = useT();
  return (
    <Row data-admin={admin.name}>
      <RowText
        title={you ? t("admins.you", { name: admin.name }) : admin.name}
        detail={t(admin.secondFactor ? "admins.app.ready" : "admins.app.waiting")}
      />
      <div className="flex shrink-0 flex-wrap justify-end gap-2">
        <Button size="sm" variant="secondary" onClick={onPassword}>
          {t("admins.newPassword")}
        </Button>
        <Button size="sm" variant="secondary" onClick={onRemove}>
          {t("admins.remove")}
        </Button>
      </div>
    </Row>
  );
}
