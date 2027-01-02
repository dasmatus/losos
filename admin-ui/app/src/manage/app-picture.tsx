import { QrCode } from "@/chat/secure/qr";
import { buttonVariants } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import type { NewApp } from "./session";

/** The key for an authenticator app, as a picture, a link and text. */
export function AppPicture({ app }: { app: NewApp }) {
  const t = useT();
  return (
    <div className="flex flex-wrap items-start gap-4">
      <QrCode text={app.uri} label={t("admins.signIn.qr")} />
      <div className="min-w-0 flex-1">
        <p className="text-sm text-ink">
          {t("ownFactors.app.key")}{" "}
          <span data-testid="admin-app-secret" data-private="" className="numeric font-medium tracking-wider break-all select-all">
            {app.secret}
          </span>
        </p>
        <a href={app.uri} className={buttonVariants({ variant: "secondary", size: "sm", className: "mt-3" })}>
          {t("ownFactors.app.link")}
        </a>
      </div>
    </div>
  );
}
