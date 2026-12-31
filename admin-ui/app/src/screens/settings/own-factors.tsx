import * as React from "react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import {
  LoginRefusal,
  addPasskey,
  beginApp,
  getOwnFactors,
  removeApp,
  removePasskey,
  type NewApp,
  type OwnFactors,
} from "@/lib/login-factors";
import { intlTag } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { askAgain } from "@/kept/use-kept";
import { partRead, usePartRead } from "./box-read";
import { Group, GroupTitle, PaneSection, Row, RowText, RowValue } from "./rows";
import { AppSetupDialog } from "./own-factors-app";
import { ConfirmPasswordDialog } from "./own-factors-confirm";
import { NewPasskeyRow } from "./own-factors-passkey";

/* Your account's second factors on a box that runs LosOS Login itself
 * (backend/src/signon/manage/): the authenticator app and passkeys are
 * added and removed here. A change refused for "elevation" asks for the
 * password once and is tried again. */

type Translate = ReturnType<typeof useT>;
type Action = () => Promise<void>;

function day(seconds: number): string {
  return new Intl.DateTimeFormat(intlTag(), { dateStyle: "medium" }).format(new Date(seconds * 1000));
}

function refusalText(t: Translate, failure: unknown): string {
  if (failure instanceof DOMException) return t("ownFactors.passkeyCancelled");
  if (!(failure instanceof LoginRefusal)) return t("ownFactors.error");
  if (failure.reason === "signIn" || failure.reason === "secondFactor") return t("ownFactors.signIn");
  if (failure.reason === "banned") return t("ownFactors.banned");
  if (failure.reason === "unavailable") return t("ownFactors.appUnavailable");
  if (failure.reason === "refused") return t("ownFactors.refused");
  return t("ownFactors.error");
}

export const factorsRead = partRead<{ factors: OwnFactors | null }>("own factors", {
  ask: async () => ({ factors: await getOwnFactors() }),
  refused: (_error, last) => ({ factors: last?.factors ?? null }),
});

export function OwnFactorsSection({
  required,
  disabled,
  onChanged,
}: {
  required: boolean;
  disabled: boolean;
  onChanged: () => void;
}) {
  const t = useT();
  const { state } = usePartRead(factorsRead);
  const factors = state?.factors ?? null;
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [waiting, setWaiting] = React.useState<Action | null>(null);
  const [setup, setSetup] = React.useState<NewApp | null>(null);

  const changed = async () => {
    await askAgain(factorsRead.key);
    onChanged();
  };

  const run = async (action: Action) => {
    setBusy(true);
    setError(null);
    try {
      await action();
      await changed();
    } catch (failure) {
      if (failure instanceof LoginRefusal && failure.reason === "elevation") setWaiting(() => action);
      else setError(refusalText(t, failure));
    } finally {
      setBusy(false);
    }
  };

  const confirmed = (yes: boolean) => {
    const action = waiting;
    setWaiting(null);
    if (yes && action !== null) void run(action);
  };

  const off = disabled || busy || factors === null;
  return (
    <PaneSection data-testid="account-factors">
      <GroupTitle hint={`${t("account.factors.caption")}${required ? ` ${t("account.factors.required")}` : ""}`}>{t("account.factors.title")}</GroupTitle>
      <Group>
        {factors === null && (
          <Row last>
            <RowText title={state === null ? t("ownFactors.loading") : t("ownFactors.failed")} />
          </Row>
        )}
        {factors !== null && (
          <Row>
            <RowText
              title={t("account.factors.app")}
              hint={factors.appAvailable ? undefined : t("ownFactors.appUnavailable")}
            />
            <div className="flex items-center gap-2">
              <Badge variant={factors.app !== null ? "ok" : "neutral"} data-testid="account-app">
                {factors.app !== null ? t("account.factors.added") : t("account.factors.notAdded")}
              </Badge>
              {factors.app !== null ? (
                <Button size="sm" variant="secondary" data-testid="own-factors-app-remove" disabled={off} onClick={() => void run(removeApp)}>
                  {t("ownFactors.remove")}
                </Button>
              ) : (
                <Button
                  size="sm"
                  variant="secondary"
                  data-testid="own-factors-app-add"
                  disabled={off || !factors.appAvailable}
                  onClick={() => void run(async () => setSetup(await beginApp()))}
                >
                  {t("ownFactors.add")}
                </Button>
              )}
            </div>
          </Row>
        )}
        {factors?.passkeys.map((key) => (
          <Row key={key.id} data-testid="own-factors-passkey">
            <RowText title={key.label} />
            <div className="flex items-center gap-2">
              <RowValue>{t("ownFactors.passkeyAdded", { date: day(key.created) })}</RowValue>
              <Button size="sm" variant="secondary" disabled={off} onClick={() => void run(() => removePasskey(key.id))}>
                {t("ownFactors.remove")}
              </Button>
            </div>
          </Row>
        ))}
        {factors !== null && <NewPasskeyRow disabled={off} onAdd={(label) => void run(async () => void (await addPasskey(label)))} />}
      </Group>
      {error !== null && (
        <FieldError className="pt-2" data-testid="own-factors-error">
          {error}
        </FieldError>
      )}
      <ConfirmPasswordDialog open={waiting !== null} onDone={confirmed} />
      <AppSetupDialog
        setup={setup}
        onClose={() => setSetup(null)}
        onAdded={() => {
          setSetup(null);
          void changed();
        }}
      />
    </PaneSection>
  );
}
