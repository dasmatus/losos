import * as React from "react";
import { useNavigate } from "react-router-dom";
import { HintMark } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { repoImport, repoImportFind } from "@/graph/repos/repos";
import type { RepoImportFound } from "@/graph/repos/repos-types";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { ArrowDown } from "@keyline-icons/react";
import type { Repo, Visibility } from "./api";
import { ImportChoice } from "./import-choice";
import { nameIn } from "./import-name";
import { explain, VisibilityField } from "./parts";
import { gp } from "./paths";
import { madeAnew } from "./use-read";

/** Opens the form that brings repositories over from another forge. */
export function ImportButton() {
  const t = useT();
  const [open, setOpen] = React.useState(false);
  // Each opening starts with an empty form.
  const [times, setTimes] = React.useState(0);
  const id = React.useId();
  const begin = () => {
    setTimes(times + 1);
    setOpen(true);
  };
  return (
    <>
      <Button size="sm" variant="secondary" onClick={begin} data-task="import-repository">
        <KeylineIcon icon={ArrowDown} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("gitImport.open")}
      </Button>
      <Dialog open={open} onOpenChange={setOpen} labelledBy={id} dialogClassName="w-[min(34rem,calc(100vw-2rem))]">
        <ImportSteps key={times} titleId={id} close={() => setOpen(false)} />
      </Dialog>
    </>
  );
}

/** What was typed into the form. */
export interface ImportFrom {
  address: string;
  token: string;
  name: string;
  visibility: Visibility;
}

/** The address first. When it is of a person or a group, their repositories
 *  come next, to choose from. */
function ImportSteps({ titleId, close }: { titleId: string; close: () => void }) {
  const [from, setFrom] = React.useState<ImportFrom>({ address: "", token: "", name: "", visibility: "private" });
  const [found, setFound] = React.useState<RepoImportFound | null>(null);
  return found === null ? (
    <ImportForm titleId={titleId} from={from} change={setFrom} choose={setFound} close={close} />
  ) : (
    <ImportChoice titleId={titleId} from={from} found={found} back={() => setFound(null)} close={close} />
  );
}

function ImportForm(props: {
  titleId: string;
  from: ImportFrom;
  change: (from: ImportFrom) => void;
  choose: (found: RepoImportFound) => void;
  close: () => void;
}) {
  const { from, change, choose, close } = props;
  const t = useT();
  const id = React.useId();
  const navigate = useNavigate();
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const address = from.address.trim();
  const token = from.token.trim();
  const submit = async () => {
    const found = await repoImportFind({ input: { address, token } });
    if (found.profile) return choose(found);
    const input = { address, token, name: from.name.trim(), visibility: from.visibility };
    const repo = await repoImport<Repo>({ input });
    madeAnew(repo.owner.login, repo.name);
    close();
    navigate(gp(`/${repo.owner.login}/${repo.name}`));
  };
  return (
    <form
      data-import-form
      onSubmit={(event) => {
        event.preventDefault();
        if (address === "" || busy) return;
        setBusy(true);
        setError(null);
        submit().catch((err: unknown) => {
          setBusy(false);
          setError(explain(err));
        });
      }}
    >
      <DialogHeader>
        <DialogTitle id={props.titleId}>
          <span className="inline-flex items-center gap-1.5">
            {t("gitImport.open")}
            <HintMark text={t("gitImport.what")} />
          </span>
        </DialogTitle>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-4">
        <Field invalid={error !== null}>
          <span className="flex items-center gap-1.5">
            <FieldLabel htmlFor={`${id}-address`}>{t("gitImport.address")}</FieldLabel>
            <HintMark text={t("gitImport.addressHint")} />
          </span>
          <Input id={`${id}-address`} value={from.address} placeholder="https://…" autoComplete="off" spellCheck={false} onChange={(e) => change({ ...from, address: e.target.value })} />
          {error !== null && <FieldError>{error}</FieldError>}
        </Field>
        <Field>
          <span className="flex items-center gap-1.5">
            <FieldLabel htmlFor={`${id}-token`}>{t("gitImport.token")}</FieldLabel>
            <HintMark text={t("gitImport.tokenHint")} />
          </span>
          <Input id={`${id}-token`} type="password" value={from.token} autoComplete="off" onChange={(e) => change({ ...from, token: e.target.value })} />
        </Field>
        <Field>
          <FieldLabel htmlFor={`${id}-name`}>{t("gitImport.name")}</FieldLabel>
          <Input id={`${id}-name`} value={from.name} placeholder={nameIn(from.address)} autoComplete="off" spellCheck={false} onChange={(e) => change({ ...from, name: e.target.value })} />
        </Field>
        <VisibilityField value={from.visibility} onChange={(visibility) => change({ ...from, visibility })} />
      </DialogBody>
      <DialogFooter>
        <Button type="button" variant="secondary" onClick={close}>
          {t("git.cancel")}
        </Button>
        <Button type="submit" disabled={address === "" || busy}>
          {t("gitImport.start")}
        </Button>
      </DialogFooter>
    </form>
  );
}
