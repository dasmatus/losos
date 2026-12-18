/* The install dialog's configuration rows (store/services-section.tsx):
 * key and value pairs for this one service, turned into the install's
 * `values` through the shared values-form patterns
 * (screens/settings/values-form): a `Changes` map keyed by `pathKey`. */

import { Button } from "@/components/ui/button";
import { HintMark } from "@/components/hint";
import { Input } from "@/components/ui/input";
import { useT } from "@/lib/i18n-react";
import { pathKey, type Changes, type Path } from "@/screens/settings/values-form";

export interface ConfigRow {
  id: string;
  key: string;
  value: string;
}

/** Rows → `Changes`, keyed by `pathKey([key])`, empty keys dropped. */
export function rowsToChanges(rows: readonly ConfigRow[]): Changes {
  const out = new Map<string, unknown>();
  for (const row of rows) {
    const key = row.key.trim();
    if (key.length === 0) continue;
    const path: Path = [key];
    out.set(pathKey(path), row.value);
  }
  return out;
}

let configRowSeq = 0;
function newRow(): ConfigRow {
  configRowSeq += 1;
  return { id: `cfg-${configRowSeq}`, key: "", value: "" };
}

export function ServiceConfigForm({
  rows,
  onChange,
  disabled,
}: {
  rows: readonly ConfigRow[];
  onChange: (rows: ConfigRow[]) => void;
  disabled: boolean;
}) {
  const t = useT();

  const update = (id: string, patch: Partial<ConfigRow>): void => {
    onChange(rows.map((row) => (row.id === id ? { ...row, ...patch } : row)));
  };

  return (
    <fieldset className="flex flex-col gap-2" disabled={disabled}>
      <legend className="mb-1 text-sm font-medium text-ink">
        {t("storeServices.install.configuration")}
      </legend>
      {rows.length === 0 && (
        <p
          className="text-[12.5px] leading-snug text-muted"
          data-testid="store-service-config-empty"
        >
          {t("storeServices.install.noConfig")}
        </p>
      )}
      {rows.map((row) => (
        <div
          key={row.id}
          className="flex items-end gap-2"
          data-testid="store-service-config-row"
        >
          <label className="flex min-w-0 flex-1 flex-col gap-1">
            <span className="text-[12px] text-muted">
              {t("storeServices.install.key")}
            </span>
            <Input
              value={row.key}
              autoComplete="off"
              spellCheck={false}
              className="h-8 font-mono text-[12.5px]"
              data-testid="store-service-config-key"
              onChange={(event) => update(row.id, { key: event.target.value })}
            />
          </label>
          <label className="flex min-w-0 flex-1 flex-col gap-1">
            <span className="text-[12px] text-muted">
              {t("storeServices.install.value")}
            </span>
            <Input
              value={row.value}
              autoComplete="off"
              spellCheck={false}
              className="h-8 font-mono text-[12.5px]"
              data-testid="store-service-config-value"
              onChange={(event) =>
                update(row.id, { value: event.target.value })
              }
            />
          </label>
          <Button
            type="button"
            size="sm"
            variant="ghost"
            disabled={disabled}
            data-testid="store-service-config-remove"
            onClick={() => onChange(rows.filter((r) => r.id !== row.id))}
          >
            {t("storeServices.install.removeField")}
          </Button>
        </div>
      ))}
      <Button
        type="button"
        size="sm"
        variant="secondary"
        className="self-start"
        disabled={disabled}
        data-testid="store-service-config-add"
        onClick={() => onChange([...rows, newRow()])}
      >
        {t("storeServices.install.addField")}
      </Button>
      <HintMark text={t("storeServices.install.configurationCaption")} />
    </fieldset>
  );
}
