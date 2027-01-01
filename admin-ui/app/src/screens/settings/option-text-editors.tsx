import * as React from "react";
import { HintMark } from "@/components/hint";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { nixString, type OptionEditor } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { nixList, nixStringList, nixUnquote } from "@/lib/option-value";
import { cn } from "@/lib/utils";

/* The option editors that are typed into. */

export interface EditorProps {
  id: string;
  name: string;
  editor: OptionEditor;
  /** The draft's literal, or null for "unset: the default". */
  raw: string | null;
  defaultRaw: string | null;
  disabled: boolean;
  invalid: boolean;
  errorId: string;
  /** A new literal, or null to go back to the default. */
  onChange: (raw: string | null) => void;
}

/* A number or a string, committed on blur or Enter. `quoted` editors show
 * the string inside the literal and write it back quoted; the others show
 * the literal itself. Empty goes back to the default. */
export function TextEditor({
  id,
  name,
  raw,
  defaultRaw,
  disabled,
  invalid,
  errorId,
  onChange,
  quoted = false,
  inputMode,
  width,
  hint,
}: EditorProps & {
  quoted?: boolean;
  inputMode?: "numeric" | "decimal";
  width: string;
  hint?: string;
}) {
  const t = useT();
  const [text, setText] = React.useState(() => showLiteral(raw, quoted));
  // The draft moved under us (discard, a reload): follow it.
  React.useEffect(() => setText(showLiteral(raw, quoted)), [raw, quoted]);

  const commit = () => {
    const trimmed = text.trim();
    if (trimmed === showLiteral(raw, quoted)) return;
    if (trimmed.length === 0) {
      onChange(null);
      return;
    }
    onChange(quoted ? nixString(trimmed) : trimmed);
  };

  return (
    <>
      <Input
        id={id}
        aria-label={t("advanced.value.label", { name })}
        aria-invalid={invalid}
        aria-describedby={invalid ? errorId : undefined}
        value={text}
        placeholder={showLiteral(defaultRaw, quoted)}
        inputMode={inputMode}
        autoComplete="off"
        spellCheck={false}
        autoCapitalize="off"
        autoCorrect="off"
        disabled={disabled}
        className={cn("numeric", width, "max-w-full")}
        onChange={(event) => setText(event.target.value)}
        onBlur={commit}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            event.preventDefault();
            commit();
          }
        }}
      />
      {hint !== undefined && <HintMark text={hint} />}
    </>
  );
}

/** The text a field shows for a literal: the string inside a quoted one. */
function showLiteral(literal: string | null, quoted: boolean): string {
  if (literal === null) return "";
  return quoted ? (nixUnquote(literal) ?? literal) : literal;
}

export function ListEditor({ id, name, raw, defaultRaw, disabled, invalid, errorId, onChange }: EditorProps) {
  const t = useT();
  const [text, setText] = React.useState(() => showLines(raw));
  React.useEffect(() => setText(showLines(raw)), [raw]);

  const commit = () => {
    if (text === showLines(raw)) return;
    const items = text
      .split("\n")
      .map((line) => line.trim())
      .filter((line) => line.length > 0);
    onChange(items.length === 0 && raw === null ? null : nixList(items));
  };

  return (
    <>
      <Textarea
        id={id}
        aria-label={t("advanced.value.label", { name })}
        aria-invalid={invalid}
        aria-describedby={invalid ? errorId : undefined}
        value={text}
        placeholder={showLines(defaultRaw)}
        rows={3}
        spellCheck={false}
        disabled={disabled}
        className="numeric w-[20rem] max-w-full"
        onChange={(event) => setText(event.target.value)}
        onBlur={commit}
      />
      <HintMark text={t("advanced.list.hint")} />
    </>
  );
}

function showLines(literal: string | null): string {
  if (literal === null) return "";
  return (nixStringList(literal) ?? [literal]).join("\n");
}
