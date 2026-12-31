import * as React from "react";
import { useNavigate } from "react-router-dom";
import { HintMark } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { repoImport } from "@/graph/repos/repos";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { ArrowDown } from "@keyline-icons/react";
import type { Repo, Visibility } from "./api";
import { explain, VisibilityField } from "./parts";
import { gp } from "./paths";
import { madeAnew } from "./use-read";

/** Opens the form that brings a repository over from GitHub. */
export function ImportButton() {
  const t = useT();
  const [open, setOpen] = React.useState(false);
  const id = React.useId();
  return (
    <>
      <Button size="sm" variant="secondary" onClick={() => setOpen(true)} data-task="import-repository">
        <KeylineIcon icon={ArrowDown} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("gitImport.open")}
      </Button>
      <Dialog open={open} onOpenChange={setOpen} labelledBy={id} dialogClassName="w-[min(30rem,calc(100vw-2rem))]">
        <ImportForm titleId={id} close={() => setOpen(false)} />
      </Dialog>
    </>
  );
}

/** The name in an address like `https://github.com/owner/name`. */
function nameIn(address: string): string {
  return /^(?:.*github\.com[/:])?[\w-]+\/([\w.-]+?)(?:\.git)?(?:[/?#].*)?$/u.exec(address.trim())?.[1] ?? "";
}

function ImportForm({ titleId, close }: { titleId: string; close: () => void }) {
  const t = useT();
  const id = React.useId();
  const navigate = useNavigate();
  const [address, setAddress] = React.useState("");
  const [token, setToken] = React.useState("");
  const [name, setName] = React.useState("");
  const [visibility, setVisibility] = React.useState<Visibility>("private");
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    if (address.trim() === "" || busy) return;
    setBusy(true);
    setError(null);
    repoImport<Repo>({ input: { address: address.trim(), token: token.trim(), name: name.trim(), visibility } }).then(
      (repo) => {
        madeAnew(repo.owner.login, repo.name);
        close();
        navigate(gp(`/${repo.owner.login}/${repo.name}`));
      },
      (err: unknown) => {
        setBusy(false);
        setError(explain(err));
      },
    );
  };
  return (
    <form onSubmit={submit} data-import-form>
      <DialogHeader>
        <DialogTitle id={titleId}>
          <span className="inline-flex items-center gap-1.5">
            {t("gitImport.open")}
            <HintMark text={t("gitImport.what")} />
          </span>
        </DialogTitle>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-4">
        <Field invalid={error !== null}>
          <FieldLabel htmlFor={`${id}-address`}>{t("gitImport.address")}</FieldLabel>
          <Input id={`${id}-address`} value={address} placeholder="https://github.com/…" autoComplete="off" spellCheck={false} onChange={(e) => setAddress(e.target.value)} />
          {error !== null && <FieldError>{error}</FieldError>}
        </Field>
        <Field>
          <span className="flex items-center gap-1.5">
            <FieldLabel htmlFor={`${id}-token`}>{t("gitImport.token")}</FieldLabel>
            <HintMark text={t("gitImport.tokenHint")} />
          </span>
          <Input id={`${id}-token`} type="password" value={token} autoComplete="off" onChange={(e) => setToken(e.target.value)} />
        </Field>
        <Field>
          <FieldLabel htmlFor={`${id}-name`}>{t("gitImport.name")}</FieldLabel>
          <Input id={`${id}-name`} value={name} placeholder={nameIn(address)} autoComplete="off" spellCheck={false} onChange={(e) => setName(e.target.value)} />
        </Field>
        <VisibilityField value={visibility} onChange={setVisibility} />
      </DialogBody>
      <DialogFooter>
        <Button type="button" variant="secondary" onClick={close}>
          {t("git.cancel")}
        </Button>
        <Button type="submit" disabled={address.trim() === "" || busy}>
          {t("gitImport.start")}
        </Button>
      </DialogFooter>
    </form>
  );
}
