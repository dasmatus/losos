import * as React from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useT } from "@/lib/i18n-react";
import { presets, type PresetGroup } from "@/lib/password-rules/presets";
import { sentenceOf } from "@/lib/password-rules/sentence";
import type { Rule } from "@/lib/password-rules/types";
import { Group, GroupTitle, SwitchRow } from "./rows";

const groups: PresetGroup[] = ["strong", "game"];
const same = (one: Rule, other: Rule) => JSON.stringify(one.check) === JSON.stringify(other.check);

/** The ready-made rules, each a switch: on while the draft has it. */
export function PasswordRulePresets({
  open,
  rules,
  onChange,
  onClose,
}: {
  open: boolean;
  rules: Rule[];
  onChange: (rules: Rule[]) => void;
  onClose: () => void;
}) {
  const t = useT();
  const id = React.useId();
  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      labelledBy={`${id}-title`}
      describedBy={`${id}-body`}
      dialogClassName="w-[min(34rem,calc(100vw-2rem))]"
    >
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t("passwordRules.presets")}</DialogTitle>
        <DialogDescription id={`${id}-body`}>{t("passwordRules.presets.hint")}</DialogDescription>
      </DialogHeader>
      <DialogBody className="flex max-h-[60vh] flex-col gap-4 overflow-y-auto" data-testid="password-rules-preset-list">
        {groups.map((group) => {
          const inGroup = presets.filter((preset) => preset.group === group);
          return (
            <div key={group}>
              <GroupTitle hint={group === "game" ? t("passwordRules.group.gameHint") : undefined}>
                {t(group === "game" ? "passwordRules.group.game" : "passwordRules.group.strong")}
              </GroupTitle>
              <Group>
                {inGroup.map(({ id: preset, rule }, at) => (
                  <SwitchRow
                    key={preset}
                    id={`${id}-${preset}`}
                    option={preset}
                    title={sentenceOf(t, rule)}
                    checked={rules.some((kept) => same(kept, rule))}
                    last={at === inGroup.length - 1}
                    onCheckedChange={(on) =>
                      onChange(on ? [...rules, rule] : rules.filter((kept) => !same(kept, rule)))
                    }
                  />
                ))}
              </Group>
            </div>
          );
        })}
      </DialogBody>
      <DialogFooter>
        <Button type="button" data-testid="password-rules-presets-done" onClick={onClose}>
          {t("passwordRules.done")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
