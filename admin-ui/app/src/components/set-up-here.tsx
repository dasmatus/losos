import { Button } from "@/components/ui/button";
import { inDesktopApp, openDesktopSetup } from "@/lib/desktop-app";
import { useT } from "@/lib/i18n-react";

/** The way to the LosOS app's setup page; nothing in a browser. */
export function SetUpHere() {
  const t = useT();
  if (!inDesktopApp()) return null;
  return (
    <Button variant="secondary" className="self-start" onClick={openDesktopSetup}>
      {t("native.here.button")}
    </Button>
  );
}
