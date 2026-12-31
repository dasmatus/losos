import * as React from "react";
import { Hint } from "@/components/hint";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { useT } from "@/lib/i18n-react";
import type { Hints } from "./use-hints";

/* Turns the hints on, and says what is left to wait for or what went wrong. */
export function HintsSwitch({ hints }: { hints: Hints }) {
  const t = useT();
  const id = React.useId();
  const { possible, on, turn, busy, failure } = hints;
  if (!possible) return null;
  const words = busy ? "gitHints.busy" : failure;
  return (
    <div className="flex flex-wrap items-center gap-2" data-hints={on ? (busy ? "busy" : "on") : "off"}>
      <Switch id={id} size="sm" isSelected={on} onChange={turn} />
      <Hint text={t("gitHints.about")} focusable={false}>
        <Label htmlFor={id} className="w-auto text-[13px] font-normal">
          {t("gitHints.show")}
        </Label>
      </Hint>
      <p role="status" className="text-[13px] text-ink">
        {on && words !== null && t(words)}
      </p>
    </div>
  );
}
