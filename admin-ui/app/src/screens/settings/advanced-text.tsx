import * as React from "react";

import { CodeEditor } from "@/components/code-editor";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { buildOverridesNix, type OptionsResponse, type SettingsResponse } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { heldByGateway } from "@/lib/managed";
import { NixSettings } from "@/lib/settings-help/language";
import { SettingsText } from "./settings-text";
import type { SettingsForm } from "./use-settings-form";

/* The Advanced pane as text: what overrides.nix would hold after an Apply,
 * to be read and written as Nix. Nothing goes into the draft until the
 * person takes the text over, and a text with a mistake cannot be. */

export function AdvancedText({
  form,
  options,
  draft,
  disabled,
  ask,
  onDone,
}: {
  form: SettingsForm;
  options: OptionsResponse;
  draft: SettingsResponse;
  disabled: boolean;
  /** Runs `commit`, after a question when one of the names is dangerous. */
  ask: (names: readonly string[], commit: () => void) => void;
  onDone: () => void;
}) {
  const t = useT();
  const nix = React.useMemo(() => new NixSettings(options), [options]);
  const before = React.useMemo(() => buildOverridesNix(draft, form.extra), [draft, form.extra]);
  const [text, setText] = React.useState(before);
  // The draft moved under it (discard, a reload): follow it.
  React.useEffect(() => setText(before), [before]);

  const take = (): void => {
    const change = SettingsText.change(form, options, NixSettings.assignments(text));
    const held = options.options.filter((one) => heldByGateway(form, one) && change.names.includes(one.name));
    if (held.length > 0) {
      const names = held.map((one) => one.name).join(", ");
      toast.error(t("managed.text.refused", { names }), t("managed.strip.hint"), { help: "edge-manages-box" });
      return;
    }
    ask(change.names, () => {
      change.commit();
      onDone();
    });
  };

  return (
    <div className="flex flex-col gap-3">
      <CodeEditor
        className="h-[min(34rem,60vh)]"
        language={nix}
        label={t("advanced.text.label")}
        value={text}
        disabled={disabled}
        onChange={setText}
      />
      <div className="flex justify-end gap-2">
        <Button variant="ghost" onClick={onDone}>
          {t("advanced.text.cancel")}
        </Button>
        <Hint text={t("advanced.text.hint")}>
          <Button disabled={disabled || text === before || !SettingsText.sound(nix, text)} onClick={take} data-testid="advanced-text-take">
            {t("advanced.text.take")}
          </Button>
        </Hint>
      </div>
    </div>
  );
}
