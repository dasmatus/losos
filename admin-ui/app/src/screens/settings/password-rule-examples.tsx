import * as React from "react";
import { Button } from "@/components/ui/button";
import { CodeBlock, CodeBlockContent } from "@/components/ui/code-block";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useT } from "@/lib/i18n-react";
import { exampleGroups } from "@/lib/password-rules/examples";
import { exampleRule, loadLanguage } from "@/lib/password-rules/language";
import { Group, GroupTitle, RowText, StackRow } from "./rows";

/** Rules to read and to copy: each with its text, as the editor takes it. */
export function PasswordRuleExamples({
  open,
  script,
  onAdd,
  onClose,
}: {
  open: boolean;
  /** The rules being written. */
  script: string;
  onAdd: (rule: string) => void;
  onClose: () => void;
}) {
  const t = useT();
  const id = React.useId();
  const [ready, setReady] = React.useState(false);
  React.useEffect(() => {
    if (open) loadLanguage().then(() => setReady(true), () => setReady(false));
  }, [open]);
  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      labelledBy={`${id}-title`}
      describedBy={`${id}-body`}
      dialogClassName="w-[min(40rem,calc(100vw-2rem))]"
    >
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t("passwordRules.examples")}</DialogTitle>
        <DialogDescription id={`${id}-body`}>{t("passwordRules.examples.hint")}</DialogDescription>
      </DialogHeader>
      <DialogBody className="flex max-h-[60vh] flex-col gap-4 overflow-y-auto" data-testid="password-rules-example-list">
        {ready &&
          exampleGroups.map((group) => (
            <div key={group.title}>
              <GroupTitle hint={group.hint && t(group.hint)}>{t(group.title)}</GroupTitle>
              <Group>
                {Object.entries(group.examples).map(([example, says]) => (
                  <ExampleRow key={example} id={example} says={t(says)} script={script} onAdd={onAdd} />
                ))}
              </Group>
            </div>
          ))}
      </DialogBody>
      <DialogFooter>
        <Button type="button" data-testid="password-rules-examples-done" onClick={onClose}>
          {t("passwordRules.done")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}

interface ExampleRowProps {
  id: string;
  says: string;
  script: string;
  onAdd: (rule: string) => void;
}

function ExampleRow({ id, says, script, onAdd }: ExampleRowProps) {
  const t = useT();
  const rule = exampleRule(id, says);
  const added = script.includes(rule.trim());
  return (
    <StackRow data-example={id}>
      <div className="flex items-center justify-between gap-4">
        <RowText title={says} />
        <Button
          size="sm"
          variant="secondary"
          disabled={added}
          aria-label={t("passwordRules.addNamed", { rule: says })}
          onClick={() => onAdd(rule)}
        >
          {t(added ? "passwordRules.added" : "passwordRules.add")}
        </Button>
      </div>
      <CodeBlock size="sm">
        <CodeBlockContent className="max-h-56">{rule.trimEnd()}</CodeBlockContent>
      </CodeBlock>
    </StackRow>
  );
}
