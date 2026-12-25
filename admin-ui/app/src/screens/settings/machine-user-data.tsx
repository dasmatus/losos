import * as React from "react";
import { Skeleton } from "@/components/ui/skeleton";
import { useT } from "@/lib/i18n-react";
import { RowText, StackRow } from "./rows";

const CodeEditor = React.lazy(() =>
  import("@/components/code-editor").then((editor) => ({ default: editor.CodeEditor })),
);

interface UserDataRowProps {
  value: string;
  disabled: boolean;
  onChange: (value: string) => void;
}

/* What a new machine is told on its first start: a cloud-init file, which
 * the editor knows the keys of, or a script. The group around it must not
 * cut what overflows: the list of suggestions opens over its edge. */
export function UserDataRow({ value, disabled, onChange }: UserDataRowProps) {
  const t = useT();
  return (
    <StackRow>
      <RowText title={t("machines.start.userData")} hint={t("machines.start.userDataDetail")} />
      <React.Suspense fallback={<Skeleton className="h-44 w-full rounded-control" />}>
        <CodeEditor
          value={value}
          onChange={onChange}
          language="yaml:user-data"
          label={t("machines.start.userData")}
          placeholder="#cloud-config"
          disabled={disabled}
          className="h-44"
        />
      </React.Suspense>
    </StackRow>
  );
}
