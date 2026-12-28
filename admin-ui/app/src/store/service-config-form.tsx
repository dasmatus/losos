/* The install dialog's configuration rows (store/service-install-dialog.tsx):
 * key and value pairs for this one service, turned into the install's
 * `values` through the shared values-form patterns
 * (screens/settings/values-form): a `Changes` map keyed by `pathKey`. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { Hint } from "@/components/hint";
import { FieldError, Input } from "@/components/ui/input";
import { useT } from "@/lib/i18n-react";
import { pathKey, type Changes, type Path } from "@/screens/settings/values-form";
import { ServiceValues } from "./service-values";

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
    out.set(pathKey(path), ServiceValues.sent(key, row.value.trim()));
  }
  return out;
}

/** Whether the box would take every row. */
export const rowsFit = (rows: readonly ConfigRow[]): boolean =>
  rows.every((row) => ServiceValues.wrong(row.key.trim(), row.value.trim()) === null);

let configRowSeq = 0;
function newRow(): ConfigRow {
  configRowSeq += 1;
  return { id: `cfg-${configRowSeq}`, key: "", value: "" };
}

export function ServiceConfigForm({
  installRef,
  rows,
  onChange,
  disabled,
}: {
  /** The service's image, whose own settings are suggested. */
  installRef: string;
  rows: readonly ConfigRow[];
  onChange: (rows: ConfigRow[]) => void;
  disabled: boolean;
}) {
  const t = useT();
  const knownId = React.useId();
  const known = ServiceValues.suggestions(installRef).filter(({ name }) => !rows.some((row) => row.key === name));

  const update = (id: string, patch: Partial<ConfigRow>): void => {
    onChange(rows.map((row) => (row.id === id ? { ...row, ...patch } : row)));
  };

  return (
    <fieldset className="flex flex-col gap-2" disabled={disabled}>
      <legend className="mb-1 text-sm font-medium text-ink">
        <Hint text={t("storeServices.install.configurationCaption")}>
          <span>{t("storeServices.install.configuration")}</span>
        </Hint>
      </legend>
      <datalist id={knownId}>
        {known.map(({ name, about }) => (
          <option key={name} value={name} label={about === undefined ? undefined : t(about)} />
        ))}
      </datalist>
      {rows.map((row) => (
        <div key={row.id} data-testid="store-service-config-row">
          <div className="flex items-end gap-2">
            <label className="flex min-w-0 flex-1 flex-col gap-1">
              <span className="text-[12px] text-muted">
                {t("storeServices.install.key")}
              </span>
              <Input
                value={row.key}
                list={knownId}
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
          <RowError row={row} />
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
    </fieldset>
  );
}

/** Under a row the box would refuse, why. */
function RowError({ row }: { row: ConfigRow }) {
  const t = useT();
  const wrong = row.value === "" ? null : ServiceValues.wrong(row.key.trim(), row.value.trim());
  return <FieldError>{wrong === null ? null : t(wrong)}</FieldError>;
}
