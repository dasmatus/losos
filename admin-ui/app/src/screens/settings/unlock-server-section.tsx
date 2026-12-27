import * as React from "react";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { HelpLink } from "@/components/ui/help-link";
import { MonoInput } from "@/components/ui/input";
import { unlockServer, unlockServerClear, unlockServerSet } from "@/graph/box/unlock-server";
import type { UnlockServer } from "@/graph/box/unlock-server-types";
import { useT } from "@/lib/i18n-react";
import { Group, PaneSection, Row, RowText, RowValue } from "./rows";
import type { SettingsForm } from "./use-settings-form";

/* Settings › Security › Open the disk only at home: a Tang server the box
 * asks at every start, beside its TPM chip, before the disk opens
 * (backend/src/unlock_server.rs). The box seals the disk key to the server
 * and rebuilds; it takes effect at the first start that goes through the
 * server, so until then the row says the box has to restart. A box without
 * a TPM has no such section: the notice above says what it gives up. */

/** A request here rebuilds the box and reloads the form, edits included. */
function held(form: SettingsForm): boolean {
  return form.locked || !form.ready || form.applying || form.dirty;
}

function Chosen({ view, form }: { view: UnlockServer; form: SettingsForm }) {
  const t = useT();
  return (
    <Group data-testid="unlock-server-chosen">
      <Row>
        <RowText title={t("unlockServer.server")} detail={view.thumbprint} className="[&_p:last-child]:break-all" />
        <RowValue className="truncate" title={view.url ?? undefined}>
          {view.url}
        </RowValue>
      </Row>
      <Row last>
        <RowText
          title={t(view.inUse ? "unlockServer.inUse" : "unlockServer.waiting")}
          hint={t(view.inUse ? "unlockServer.inUseDetail" : "unlockServer.waitingDetail")}
        />
        <Badge variant={view.inUse ? "ok" : "warn"}>
          {t(view.inUse ? "unlockServer.badgeOn" : "unlockServer.badgeWaiting")}
        </Badge>
        <Button
          size="sm"
          variant="secondary"
          disabled={held(form)}
          onClick={() => void form.follow(() => unlockServerClear(), "unlockServer.clearing", () => "tpm")}
        >
          {t("unlockServer.clear")}
        </Button>
      </Row>
    </Group>
  );
}

function Choose({ form }: { form: SettingsForm }) {
  const t = useT();
  const urlId = React.useId();
  const thumbprintId = React.useId();
  const [url, setUrl] = React.useState("");
  const [thumbprint, setThumbprint] = React.useState("");
  const disabled = held(form);

  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    const input = { url: url.trim(), thumbprint: thumbprint.trim() };
    void form.follow(() => unlockServerSet({ input }), "unlockServer.saving", () => "tpm");
  };

  return (
    <form onSubmit={submit} data-testid="unlock-server-form">
      <Alert variant="warn" className="mb-3">
        <AlertTitle>{t("unlockServer.cost")}</AlertTitle>
        <AlertDescription>
          <p>{t("unlockServer.costDetail")}</p>
          <HelpLink entry="tpm" label={t("unlockServer.link")} />
        </AlertDescription>
      </Alert>
      <Group>
        <Row>
          <RowText title={t("unlockServer.url")} htmlFor={urlId} />
          <MonoInput
            id={urlId}
            className="sm:w-[20rem]"
            value={url}
            placeholder="http://192.168.1.1:7500"
            autoComplete="off"
            spellCheck={false}
            disabled={disabled}
            onChange={(event) => setUrl(event.target.value)}
          />
        </Row>
        <Row last>
          <RowText title={t("unlockServer.thumbprint")} hint={t("unlockServer.thumbprintDetail")} htmlFor={thumbprintId} />
          <MonoInput
            id={thumbprintId}
            className="sm:w-[20rem]"
            value={thumbprint}
            autoComplete="off"
            spellCheck={false}
            disabled={disabled}
            onChange={(event) => setThumbprint(event.target.value)}
          />
        </Row>
      </Group>
      <div className="mt-3 flex justify-end">
        <Button type="submit" size="sm" disabled={disabled || url.trim() === "" || thumbprint.trim() === ""}>
          {t("unlockServer.set")}
        </Button>
      </div>
    </form>
  );
}

function Installed({ servers }: { servers: string[] }) {
  const t = useT();
  return (
    <Group data-testid="unlock-server-installed">
      <Row last>
        <RowText title={t("unlockServer.installed")} hint={t("unlockServer.installedDetail")} />
        <RowValue className="truncate">{servers.join(", ")}</RowValue>
      </Row>
    </Group>
  );
}

export function UnlockServerSection({ form }: { form: SettingsForm }) {
  const t = useT();
  const [view, setView] = React.useState<UnlockServer | null>(null);

  React.useEffect(() => {
    if (form.locked || form.applying) return;
    const ctl = new AbortController();
    unlockServer({ signal: ctl.signal })
      .then(setView)
      .catch(() => {
        // An older box, or a person who may not read it: no section.
      });
    return () => ctl.abort();
  }, [form.locked, form.applying]);

  if (view?.available !== true) return null;
  return (
    <PaneSection data-testid="unlock-server" title={t("unlockServer.title")} hint={t("unlockServer.intro")}>
      {view.installed.length > 0 ? (
        <Installed servers={view.installed} />
      ) : view.url !== null ? (
        <Chosen view={view} form={form} />
      ) : (
        <Choose form={form} />
      )}
      {form.dirty && <p className="mt-2 px-1.5 text-[12.5px] text-muted">{t("unlockServer.dirty")}</p>}
    </PaneSection>
  );
}
