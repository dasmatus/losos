import { KeylineIcon } from "@/lib/icon";
import { Key } from "@keyline-icons/react";
import { intlTag } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";

interface KeySheetProps {
  title: string;
  body: string;
  label: string;
  value: string;
}

/* What comes out of the printer: the key, what it is for, and the date, in
 * the interface language, so the sheet still makes sense in a drawer in two
 * years with no wizard around it. */
export function KeySheet({ title, body, label, value }: KeySheetProps) {
  const t = useT();
  return (
    <section className="wizard-print-sheet hidden print:block">
      <h1 className="text-lg font-semibold">{title}</h1>
      <p className="mt-1 text-sm">
        {t("wizard.signin.key.sheetPrinted", {
          date: new Date().toLocaleDateString(intlTag(), { dateStyle: "long" }),
        })}
      </p>
      <p className="numeric mt-6 text-xl break-all">{value}</p>
      <p className="mt-6 max-w-prose text-sm leading-relaxed">{body}</p>
      <p className="mt-4 flex items-center gap-2 text-sm">
        <KeylineIcon icon={Key} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {label}
      </p>
    </section>
  );
}
