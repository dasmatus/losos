import * as React from "react";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field";
import { MonoInput } from "@/components/ui/input";
import { NativeSelect, NativeSelectOptGroup, NativeSelectOption } from "@/components/ui/native-select";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useT } from "@/lib/i18n-react";
import { RetryAlert } from "../catalogue-state";
import { TableSkeleton } from "../catalogue-table";
import type { StoreShareMode } from "../types";
import { configKinds, expiries, isGitAddress, type Expiry } from "./configs";
import type { Configs } from "./use-configs";

export interface ShareDraft {
  config: string;
  mode: StoreShareMode;
  repo: string;
  expiry: Expiry;
}

export function emptyDraft(): ShareDraft {
  return { config: "", mode: "link", repo: "", expiry: "week" };
}

/** What to share, how it travels, and what that way still needs. */
export function ShareForm({
  configs,
  picked,
  draft,
  disabled,
  onChange,
}: {
  configs: Configs;
  picked: string;
  draft: ShareDraft;
  disabled: boolean;
  onChange: (draft: ShareDraft) => void;
}) {
  const t = useT();
  const id = React.useId();
  const { options } = configs;
  if (configs.failed) {
    return <RetryAlert variant="crit" text={t("storeSharing.config.failed")} onRetry={configs.retry} testId="store-share-configs-failed" />;
  }
  if (options === null) return <TableSkeleton rows={3} />;
  if (options.length === 0) {
    return (
      <Empty data-testid="store-share-empty">
        <EmptyHeader>
          <EmptyTitle>{t("storeSharing.config.emptyTitle")}</EmptyTitle>
          <EmptyDescription>{t("storeSharing.config.emptyBody")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    );
  }
  return (
    <>
      <Field>
        <FieldLabel htmlFor={`${id}-config`}>{t("storeSharing.config.label")}</FieldLabel>
        <NativeSelect
          id={`${id}-config`}
          value={picked}
          disabled={disabled}
          onChange={(event) => onChange({ ...draft, config: event.target.value })}
          data-testid="store-share-config"
        >
          {configKinds()
            .map(({ kind, label }) => ({ kind, label, rows: options.filter((option) => option.kind === kind) }))
            .filter(({ rows }) => rows.length > 0)
            .map(({ kind, label, rows }) => (
              <NativeSelectOptGroup key={kind} label={t(label)}>
                {rows.map((option) => (
                  <NativeSelectOption key={option.id} value={option.id}>
                    {option.name}
                  </NativeSelectOption>
                ))}
              </NativeSelectOptGroup>
            ))}
        </NativeSelect>
      </Field>
      <Field>
        <FieldLabel id={`${id}-mode`}>{t("storeSharing.mode.label")}</FieldLabel>
        <ToggleGroup
          variant="outline"
          value={draft.mode}
          aria-labelledby={`${id}-mode`}
          onValueChange={(mode) => onChange({ ...draft, mode: mode === "repos" ? "repos" : "link" })}
          data-testid="store-share-mode"
        >
          <ToggleGroupItem value="link" disabled={disabled}>
            {t("storeSharing.mode.link")}
          </ToggleGroupItem>
          <ToggleGroupItem value="repos" disabled={disabled}>
            {t("storeSharing.mode.repos")}
          </ToggleGroupItem>
        </ToggleGroup>
        <FieldDescription>{t(draft.mode === "repos" ? "storeSharing.mode.reposDetail" : "storeSharing.mode.linkDetail")}</FieldDescription>
      </Field>
      {draft.mode === "repos" ? (
        <RepoField id={`${id}-repo`} repo={draft.repo} disabled={disabled} onChange={(repo) => onChange({ ...draft, repo })} />
      ) : (
        <Field>
          <FieldLabel htmlFor={`${id}-expiry`}>{t("storeSharing.expiry.label")}</FieldLabel>
          <NativeSelect
            id={`${id}-expiry`}
            value={draft.expiry}
            disabled={disabled}
            onChange={(event) => onChange({ ...draft, expiry: expiries().find((entry) => entry === event.target.value) ?? "week" })}
            data-testid="store-share-expiry"
          >
            {expiries().map((entry) => (
              <NativeSelectOption key={entry} value={entry}>
                {t(`storeSharing.expiry.${entry}`)}
              </NativeSelectOption>
            ))}
          </NativeSelect>
          <FieldDescription>{t("storeSharing.expiry.hint")}</FieldDescription>
        </Field>
      )}
    </>
  );
}

function RepoField({ id, repo, disabled, onChange }: { id: string; repo: string; disabled: boolean; onChange: (repo: string) => void }) {
  const t = useT();
  const wrong = repo.trim() !== "" && !isGitAddress(repo.trim());
  return (
    <Field invalid={wrong}>
      <FieldLabel htmlFor={id}>{t("storeSharing.repo.label")}</FieldLabel>
      <MonoInput
        id={id}
        type="url"
        value={repo}
        placeholder={t("storeSharing.repo.placeholder")}
        disabled={disabled}
        aria-invalid={wrong || undefined}
        onChange={(event) => onChange(event.target.value)}
        data-testid="store-share-repo"
      />
      <FieldError>{wrong ? t("storeSharing.repo.invalid") : null}</FieldError>
      <FieldDescription>{t("storeSharing.repo.hint")}</FieldDescription>
    </Field>
  );
}
