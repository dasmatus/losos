import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { Copy } from "@keyline-icons/react";

/** Copies one value, and says whether the browser let it. */
export function CopyValue({ value, what }: { value: string; what: string }) {
  const t = useT();
  return (
    <Button
      size="icon-sm"
      variant="ghost"
      aria-label={t("storeSharing.copy", { what })}
      title={t("storeSharing.copy", { what })}
      onClick={() => {
        void navigator.clipboard?.writeText(value).then(
          () => toast.done(t("storeSharing.copied")),
          () => toast.error(t("storeSharing.copyFailed"), undefined, { help: "apps" }),
        );
      }}
      data-testid="store-sharing-copy"
    >
      <KeylineIcon icon={Copy} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </Button>
  );
}
