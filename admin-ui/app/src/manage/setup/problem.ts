import { ApiError } from "@/lib/api";
import { t, type MessageKey } from "@/lib/i18n";

/** Why the gateway refused a step, in words. `wrong` is what a 403 means
 *  there. */
export function refusal(error: unknown, wrong: MessageKey): string {
  const status = error instanceof ApiError ? error.status : 0;
  if (status === 403) return t(wrong);
  if (status === 409) return t("gatewaySetup.taken");
  if (status === 429) return t("gatewaySetup.banned");
  return t("manage.key.failed", { message: error instanceof Error ? error.message : "" });
}
