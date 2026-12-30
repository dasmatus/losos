import { Link } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { ArrowLeft } from "@keyline-icons/react";

export function BackToBoxes() {
  const t = useT();
  return (
    <Link
      to="/"
      className="mb-4 inline-flex items-center gap-1.5 text-[13px] text-accent hover:underline"
    >
      <KeylineIcon icon={ArrowLeft} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t("manage.box.back")}
    </Link>
  );
}
