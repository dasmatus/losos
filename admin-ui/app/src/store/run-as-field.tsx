import * as React from "react";

import { Hint } from "@/components/hint";
import { Field, FieldLabel } from "@/components/ui/field";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type { AppRunAs } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";

/* The account a Docker Hub service runs as, in the install dialog. The
 * owner's (`notshared`) is always open; `shared` while the box shares its
 * storage in a mesh, `kindashared` while it shares with its local
 * gateways. lososd lists the open ones on GET /api/store/services
 * (`runAs`) and refuses a closed one with 409 all the same. */

/** The three accounts, the owner's first. */
function accounts(): AppRunAs[] {
  return ["notshared", "shared", "kindashared"];
}

function labelOf(account: AppRunAs): MessageKey {
  switch (account) {
    case "notshared":
      return "storeRunAs.notshared";
    case "shared":
      return "storeRunAs.shared";
    case "kindashared":
      return "storeRunAs.kindashared";
  }
}

function hintOf(account: AppRunAs): MessageKey {
  switch (account) {
    case "notshared":
      return "storeRunAs.notsharedHint";
    case "shared":
      return "storeRunAs.sharedHint";
    case "kindashared":
      return "storeRunAs.kindasharedHint";
  }
}

/** Whether a word from the box is one of the three accounts. */
export function isRunAs(value: string): value is AppRunAs {
  return accounts().some((account) => account === value);
}

export interface StoreRunAsFieldProps {
  /** The accounts open now; the owner's when the box named none. */
  open: readonly AppRunAs[];
  value: AppRunAs;
  disabled: boolean;
  onChange: (value: AppRunAs) => void;
}

export function StoreRunAsField({ open, value, disabled, onChange }: StoreRunAsFieldProps) {
  const t = useT();
  const labelId = React.useId();
  return (
    <Field data-testid="store-service-run-as">
      <Hint text={t(hintOf(value))}>
        <FieldLabel id={labelId} className="w-fit">
          {t("storeRunAs.label")}
        </FieldLabel>
      </Hint>
      <ToggleGroup
        variant="outline"
        value={value}
        aria-labelledby={labelId}
        onValueChange={(next) => {
          if (isRunAs(next)) onChange(next);
        }}
      >
        {accounts().map((account) => (
          <ToggleGroupItem
            key={account}
            value={account}
            disabled={disabled || !open.includes(account)}
            data-run-as={account}
            data-open={open.includes(account) ? "true" : "false"}
          >
            {t(labelOf(account))}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
    </Field>
  );
}
