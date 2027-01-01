import * as React from "react";
import { Explained } from "@/components/hint";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { CheckboxLabel } from "@/components/ui/checkbox-label";
import { DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { FieldError } from "@/components/ui/field";
import { ScrollArea } from "@/components/ui/scroll-area";
import { toast } from "@/components/ui/toast";
import { repoImportMany } from "@/graph/repos/repos";
import type { RepoImportChoice, RepoImportFound } from "@/graph/repos/repos-types";
import { useT } from "@/lib/i18n-react";
import type { ImportFrom } from "./import-dialog";
import type { Visibility } from "./api";
import { explain, VisibilityField } from "./parts";
import { ask } from "./questions";
import { madeAnew, reread } from "./use-read";

/** Which repositories of a person or a group are brought over: all that are
 *  not here yet, unless some are unticked. */
export function ImportChoice(props: { titleId: string; from: ImportFrom; found: RepoImportFound; back: () => void; close: () => void }) {
  const { from, found, back, close } = props;
  const t = useT();
  const free = found.repos.filter((one) => !one.taken).map((one) => one.name);
  const [chosen, setChosen] = React.useState<ReadonlySet<string>>(() => new Set(free));
  const [visibility, setVisibility] = React.useState<Visibility>(from.visibility);
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const tick = (name: string, on: boolean) => {
    const next = new Set(chosen);
    if (on) next.add(name);
    else next.delete(name);
    setChosen(next);
  };
  const submit = async () => {
    const names = free.filter((name) => chosen.has(name));
    const input = { address: from.address.trim(), token: from.token.trim(), names, visibility };
    const { repos, left } = await repoImportMany({ input });
    for (const repo of repos) madeAnew(repo.owner.login, repo.name);
    for (const one of left) toast.error(t("gitImport.left", { name: one.name, why: one.why }));
    if (repos.length > 0) toast.success(t("gitImport.started", { count: repos.length }));
    reread(ask.mine());
    close();
  };
  return (
    <form
      data-import-choice
      onSubmit={(event) => {
        event.preventDefault();
        if (chosen.size === 0 || busy) return;
        setBusy(true);
        setError(null);
        submit().catch((err: unknown) => {
          setBusy(false);
          setError(explain(err));
        });
      }}
    >
      <DialogHeader>
        <DialogTitle id={props.titleId}>{t("gitImport.theirs", { source: found.source })}</DialogTitle>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-4">
        {found.repos.length === 0 ? (
          <p className="text-[13px] text-ink">{t("gitImport.none")}</p>
        ) : (
          <div className="flex flex-col gap-2">
            <CheckboxLabel
              className="font-medium"
              checked={chosen.size === free.length && free.length > 0}
              disabled={free.length === 0}
              indeterminate={chosen.size > 0 && chosen.size < free.length}
              onChange={(event) => setChosen(new Set(event.target.checked ? free : []))}
            >
              {t("gitImport.all", { count: free.length })}
            </CheckboxLabel>
            <ScrollArea className="flex max-h-64 flex-col gap-2 rounded-control border border-line p-3" aria-label={t("gitImport.theirs", { source: found.source })}>
              {found.repos.map((one) => (
                <Choice key={one.name} one={one} on={chosen.has(one.name)} tick={tick} />
              ))}
            </ScrollArea>
          </div>
        )}
        <VisibilityField value={visibility} onChange={setVisibility} />
        {found.repos.some((one) => one.private) && visibility !== "private" && <p className="text-[13px] text-ink">{t("gitImport.stayPrivate")}</p>}
        {error !== null && <FieldError>{error}</FieldError>}
      </DialogBody>
      <DialogFooter>
        <Button type="button" variant="secondary" onClick={back}>
          {t("gitImport.back")}
        </Button>
        <Button type="submit" disabled={chosen.size === 0 || busy}>
          {t("gitImport.startMany", { count: chosen.size })}
        </Button>
      </DialogFooter>
    </form>
  );
}

function Choice({ one, on, tick }: { one: RepoImportChoice; on: boolean; tick: (name: string, on: boolean) => void }) {
  const t = useT();
  const marks = [one.private && t("git.visibility.private"), one.fork && t("gitImport.fork"), one.taken && t("gitImport.taken")];
  const words = marks.filter((mark) => mark !== false);
  return (
    <CheckboxLabel
      className="w-full items-center [&>[data-slot=checkbox]]:mt-0"
      aria-label={[one.name, ...words].join(", ")}
      checked={on}
      disabled={one.taken}
      onChange={(event) => tick(one.name, event.target.checked)}
    >
      <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
        <Explained text={one.description} focusable={false}>
          <span className="min-w-0 truncate">{one.name}</span>
        </Explained>
        {words.map((mark) => (
          <Badge key={mark} variant="outline">
            {mark}
          </Badge>
        ))}
      </span>
    </CheckboxLabel>
  );
}
