import { KeylineIcon } from "@/lib/icon";
import { ArrowLeft, ArrowRight } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";

interface NextButtonProps {
  label: string;
  busy?: boolean;
  disabled?: boolean;
  /** Without it the button sends the form it is in. */
  onClick?: () => void;
}

/** The way on, at the end of a step's buttons. */
export function NextButton({ label, busy = false, disabled = false, onClick }: NextButtonProps) {
  return (
    <>
      {busy && <Spinner label={label} />}
      <Button type={onClick === undefined ? "submit" : "button"} size="lg" disabled={busy || disabled} onClick={onClick}>
        {label}
        <KeylineIcon icon={ArrowRight} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </Button>
    </>
  );
}

export function BackButton({ onClick }: { onClick: () => void }) {
  const t = useT();
  return (
    <Button type="button" variant="outline" size="lg" onClick={onClick} className="mr-auto">
      <KeylineIcon icon={ArrowLeft} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t("wizard.nav.back")}
    </Button>
  );
}
