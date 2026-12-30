import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Switch } from "@/components/ui/switch";
import { nixString, type OptionEditor } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { nixUnquote } from "@/lib/option-value";
import { ListEditor, TextEditor, type EditorProps } from "./option-text-editors";

/* The editor an option's kind calls for: on the Advanced pane, and on an
 * edge gateway's page for its boxes (src/manage/fleet/). */

export function ValueEditor(props: EditorProps) {
  const { editor } = props;
  switch (editor.kind) {
    case "bool":
      return <BoolEditor {...props} />;
    case "enum":
      return <EnumEditor {...props} values={editor.values} />;
    case "int":
      return <TextEditor {...props} inputMode="numeric" width="w-[8rem]" />;
    case "float":
      return <TextEditor {...props} inputMode="decimal" width="w-[8rem]" />;
    case "str":
      return <TextEditor {...props} quoted width={editor.form === "path" ? "w-[20rem]" : "w-[16rem]"} />;
    case "list":
      return <ListEditor {...props} />;
    case "nullable":
      return <NullableEditor {...props} inner={editor.inner} />;
    case "opaque":
      // Read-only rows never reach an editor; see OptionRow.
      return null;
    default: {
      const exhaustive: never = editor;
      return exhaustive;
    }
  }
}

function BoolEditor({ id, name, raw, defaultRaw, disabled, onChange }: EditorProps) {
  const t = useT();
  const on = (raw ?? defaultRaw) === "true";
  return (
    <Switch
      id={id}
      aria-label={t("advanced.value.label", { name })}
      isSelected={on}
      isDisabled={disabled}
      onChange={(next) => onChange(next ? "true" : "false")}
    />
  );
}

function EnumEditor({ id, name, raw, defaultRaw, disabled, invalid, errorId, values, onChange }: EditorProps & { values: string[] }) {
  const t = useT();
  const value = nixUnquote(raw ?? defaultRaw ?? '""') ?? "";
  return (
    <NativeSelect
      id={id}
      aria-label={t("advanced.value.label", { name })}
      aria-invalid={invalid}
      aria-describedby={invalid ? errorId : undefined}
      value={value}
      disabled={disabled}
      onChange={(event) => onChange(nixString(event.target.value))}
    >
      {values.map((option) => (
        <NativeSelectOption key={option} value={option}>
          {option}
        </NativeSelectOption>
      ))}
    </NativeSelect>
  );
}

/* `null` or the inner kind. An empty field is null (unset, which for every
 * nullable option on this box is also the default). */
function NullableEditor({ inner, ...props }: EditorProps & { inner: OptionEditor }) {
  const t = useT();
  const raw = props.raw === "null" ? null : props.raw;
  const defaultRaw = props.defaultRaw === "null" ? null : props.defaultRaw;
  const onChange = (next: string | null) => props.onChange(next === null ? (props.defaultRaw === "null" ? null : "null") : next);
  if (inner.kind === "str") {
    return (
      <TextEditor
        {...props}
        raw={raw}
        defaultRaw={defaultRaw}
        onChange={onChange}
        quoted
        width={inner.form === "path" ? "w-[20rem]" : "w-[16rem]"}
        hint={t("advanced.nullable.hint")}
      />
    );
  }
  return <ValueEditor {...props} editor={inner} raw={raw} defaultRaw={defaultRaw} onChange={onChange} />;
}
