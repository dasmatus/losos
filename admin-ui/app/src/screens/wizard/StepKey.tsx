/* Step 3: the spare admin key. The name and password open the admin pages at
 * LosOS Login; while that service is down the password cannot be checked,
 * and this key is the way in. lososd releases it exactly once, in the claim
 * reply, which is why it is shown here, copyable and printable, and nowhere
 * else. */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { Copy, Key, Printer } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { CodeBlock, CodeBlockContent } from "@/components/ui/code-block";
import { toast } from "@/components/ui/toast";
import { intlTag } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { copyText } from "./copy";
import { ReadoutRow, StepActions, StepHead, type StepNav } from "./parts";

export interface StepKeyProps extends StepNav {
  value: string;
  boxName: string;
  /** The LosOS Cloud account, which the desktop and phone apps ask for. */
  account: string | null;
}

export function StepKey({ value, boxName, account, back, forward }: StepKeyProps) {
  const t = useT();
  const keyRef = React.useRef<HTMLPreElement>(null);

  const copy = async (): Promise<void> => {
    if (await copyText(value, keyRef.current)) {
      toast.success(t("wizard.signin.key.copiedTitle"), t("wizard.signin.key.copiedBody"));
    } else {
      toast.error(t("wizard.copyFailedTitle"), t("wizard.signin.key.copyFailed"), { help: "sign-in-and-spare-key" });
    }
  };

  return (
    <>
      <StepHead title={t("wizard.steps.key")}>{t("wizard.signin.key.body")}</StepHead>
      <div className="wizard-ask">
        <ReadoutRow label={t("wizard.signin.key.label")}>
          <div className="wizard-line">
            <CodeBlock>
              <CodeBlockContent ref={keyRef} wrap>
                {value}
              </CodeBlockContent>
            </CodeBlock>
            <Button size="lg" variant="outline" onClick={() => void copy()}>
              <KeylineIcon icon={Copy} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              {t("wizard.signin.key.copy")}
            </Button>
          </div>
        </ReadoutRow>
        {account !== null && (
          <ReadoutRow label={t("wizard.signin.done.name")}>
            <code className="numeric text-[16px] text-ink select-all">{account}</code>
          </ReadoutRow>
        )}
        <StepActions>
          {back}
          {/* Prints the document; ./wizard.css narrows that to the sheet. */}
          <Button size="lg" variant="outline" onClick={() => window.print()}>
            <KeylineIcon icon={Printer} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("wizard.signin.key.print")}
          </Button>
          {forward}
        </StepActions>
      </div>
      <KeySheet boxName={boxName} value={value} />
    </>
  );
}

/* What comes out of the printer: the key, what it is for, and the date, in
 * the interface language, so the sheet still makes sense in a drawer in two
 * years with no wizard around it. */
function KeySheet({ boxName, value }: { boxName: string; value: string }) {
  const t = useT();
  return (
    <section className="wizard-print-sheet hidden print:block">
      <h1 className="text-lg font-semibold">
        {t("wizard.signin.key.sheetTitle", { name: boxName })}
      </h1>
      <p className="mt-1 text-sm">
        {t("wizard.signin.key.sheetPrinted", {
          date: new Date().toLocaleDateString(intlTag(), { dateStyle: "long" }),
        })}
      </p>
      <p className="numeric mt-6 text-xl break-all">{value}</p>
      <p className="mt-6 max-w-prose text-sm leading-relaxed">
        {t("wizard.signin.key.sheetBody")}
      </p>
      <p className="mt-4 flex items-center gap-2 text-sm">
        <KeylineIcon
          icon={Key}
          size={16}
          strokeWidth={1.5}
          color="currentColor"
          aria-hidden="true"
        />
        {t("wizard.signin.key.sheetKey")}
      </p>
    </section>
  );
}
