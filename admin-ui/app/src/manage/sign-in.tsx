import * as React from "react";
import { QrCode } from "@/chat/secure/qr";
import { Button, buttonVariants } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { forgetAll, keep, lastKept } from "@/kept/use-kept";
import { ApiError, saveToken } from "@/lib/api";
import type { t as translate } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { pageRead, usePageRead } from "@/screens/settings/box-read";
import { Group, PaneHeader, StackRow } from "@/screens/settings/rows";
import { KeyForm } from "./key-form";
import { giveCode, givePassword, hasAdmins, type Ticket } from "./session";

/** Whether the gateway asks for a name. */
export const signInRead = pageRead<boolean>("edge sign-in", {
  ask: hasAdmins,
  // An answer that is not one leaves the key, which says what is wrong.
  refused: (_error, last) => last ?? false,
});

/** Someone signed out: nothing of theirs stays but the way back in. */
export function forgetPerson(): void {
  const named = lastKept<boolean>(signInRead.key);
  forgetAll();
  if (named !== undefined) keep(signInRead.key, named);
}

/** The way in: an admin's name, password and code, or the manage key. */
export function SignIn() {
  const { state: named } = usePageRead(signInRead);
  const [byKey, setByKey] = React.useState(false);
  return named && !byKey ? <AdminForm onKey={() => setByKey(true)} /> : <KeyForm />;
}

function whyNot(t: typeof translate, error: unknown): string {
  const status = error instanceof ApiError ? error.status : 0;
  if (status === 403) return t("admins.signIn.wrong");
  if (status === 429) return t("admins.signIn.banned");
  return t("manage.key.failed", { message: error instanceof Error ? error.message : "" });
}

function AdminForm({ onKey }: { onKey: () => void }) {
  const t = useT();
  const id = React.useId();
  const [name, setName] = React.useState("");
  const [password, setPassword] = React.useState("");
  const [code, setCode] = React.useState("");
  const [ticket, setTicket] = React.useState<Ticket | null>(null);
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setProblem(null);
    try {
      if (ticket !== null) {
        // The button stays busy until the boxes are drawn in this form's place.
        saveToken((await giveCode(ticket.ticket, code)).token);
        return;
      }
      setTicket(await givePassword(name.trim(), password));
    } catch (error) {
      setProblem(whyNot(t, error));
      setCode("");
    }
    setBusy(false);
  };
  const again = () => {
    setTicket(null);
    setPassword("");
    setCode("");
    setProblem(null);
  };
  const ready = ticket === null ? name.trim() !== "" && password !== "" : /^\d{6}$/.test(code);

  return (
    <form onSubmit={(event) => void submit(event)} noValidate>
      <PaneHeader title={t("manage.key.title")} summary={t("admins.signIn.summary")} />
      <Group>
        {ticket === null ? (
          <>
            <StackRow>
              <Label htmlFor={`${id}-name`} className="mb-1.5 block">{t("admins.name")}</Label>
              <Input id={`${id}-name`} autoComplete="username" autoCapitalize="none" spellCheck={false} value={name} onChange={(event) => setName(event.target.value)} />
            </StackRow>
            <StackRow last>
              <Label htmlFor={`${id}-password`} className="mb-1.5 block">{t("admins.password")}</Label>
              <Input id={`${id}-password`} type="password" autoComplete="current-password" value={password} onChange={(event) => setPassword(event.target.value)} />
            </StackRow>
          </>
        ) : (
          <>
            {ticket.app !== null && <SetUp secret={ticket.app.secret} uri={ticket.app.uri} />}
            <StackRow last>
              <Label htmlFor={`${id}-code`} className="mb-1.5 block">{t("ownFactors.app.code")}</Label>
              <Input
                id={`${id}-code`}
                autoFocus
                inputMode="numeric"
                autoComplete="one-time-code"
                maxLength={6}
                className="w-[10rem]"
                value={code}
                onChange={(event) => setCode(event.target.value.replace(/\D/g, ""))}
              />
            </StackRow>
          </>
        )}
      </Group>
      {problem !== null && <FieldError className="mt-2">{problem}</FieldError>}
      <div className="mt-4 flex flex-wrap items-center gap-2">
        <Button type="submit" disabled={busy || !ready}>
          {t(ticket === null ? "admins.signIn.next" : "manage.key.submit")}
        </Button>
        <Button type="button" variant="ghost" onClick={ticket === null ? onKey : again}>
          {t(ticket === null ? "admins.signIn.key" : "admins.signIn.back")}
        </Button>
      </div>
    </form>
  );
}

/** A first sign-in: the key for the app, as a picture, a link and text. */
function SetUp({ secret, uri }: { secret: string; uri: string }) {
  const t = useT();
  return (
    <StackRow>
      <p className="mb-3 text-sm text-ink">{t("admins.signIn.setUp")}</p>
      <div className="flex flex-wrap items-start gap-4">
        <QrCode text={uri} label={t("admins.signIn.qr")} />
        <div className="min-w-0 flex-1">
          <p className="text-sm text-ink">
            {t("ownFactors.app.key")}{" "}
            <span data-testid="admin-app-secret" data-private="" className="numeric font-medium tracking-wider break-all select-all">
              {secret}
            </span>
          </p>
          <a href={uri} className={buttonVariants({ variant: "secondary", size: "sm", className: "mt-3" })}>
            {t("ownFactors.app.link")}
          </a>
        </div>
      </div>
    </StackRow>
  );
}
