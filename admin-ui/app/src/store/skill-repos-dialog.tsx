import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field";
import { MonoInput } from "@/components/ui/input";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { readSource, type SkillRepos } from "./skill-repos";

/* Adds a repository of skills to the page, and takes one away again. */

export function SkillReposDialog({ open, repos, onClose }: { open: boolean; repos: SkillRepos; onClose: () => void }) {
  const t = useT();
  const titleId = React.useId();
  const fieldId = React.useId();
  const [typed, setTyped] = React.useState("");
  const [wrong, setWrong] = React.useState<MessageKey | null>(null);
  React.useEffect(() => {
    if (!open) return;
    setTyped("");
    setWrong(null);
  }, [open]);

  const add = (event: React.FormEvent): void => {
    event.preventDefault();
    const read = readSource(typed);
    if ("error" in read) {
      setWrong(read.error);
      return;
    }
    repos.add(read.source);
    onClose();
  };

  return (
    <Dialog open={open} onOpenChange={(next) => next || onClose()} labelledBy={titleId} data-testid="store-skills-dialog">
      <form onSubmit={add} noValidate>
        <DialogHeader>
          <DialogTitle id={titleId}>{t("storeSkills.add")}</DialogTitle>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-4">
          <Field invalid={wrong !== null}>
            <FieldLabel htmlFor={fieldId}>{t("store.col.repository")}</FieldLabel>
            <MonoInput
              id={fieldId}
              value={typed}
              disabled={repos.full}
              placeholder="owner/repository"
              autoComplete="off"
              spellCheck={false}
              aria-invalid={wrong !== null || undefined}
              onChange={(event) => {
                setTyped(event.target.value);
                setWrong(null);
              }}
              data-testid="store-skills-repo"
            />
            <FieldError>{repos.full ? t("storeSkills.full") : wrong === null ? null : t(wrong)}</FieldError>
            <FieldDescription>{t("storeSkills.custom.hint")}</FieldDescription>
          </Field>
          {repos.sources.length > 0 && (
            <ul className="flex flex-col" aria-label={t("storeSkills.added")}>
              {repos.sources.map((source) => (
                <li key={source} className="flex items-center justify-between gap-3 border-t border-hair py-1.5" data-testid="store-skills-added">
                  <span className="min-w-0 truncate font-mono text-[12.5px] text-ink">{source}</span>
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => repos.remove(source)}
                    aria-label={t("store.removeLabel", { name: source })}
                  >
                    {t("store.remove")}
                  </Button>
                </li>
              ))}
            </ul>
          )}
        </DialogBody>
        <DialogFooter>
          <Button variant="ghost" onClick={onClose}>
            {t("store.cancel")}
          </Button>
          <Button type="submit" disabled={repos.full} data-testid="store-skills-repo-add">
            {t("storeSkills.addConfirm")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}
