import { Progress } from "@/components/ui/progress";
import { useT } from "@/lib/i18n-react";
import { formatBytes } from "./format";
import { useMe } from "./store";

/** The person's used and free space, at the foot of the sidebar. */
export function Usage() {
  const t = useT();
  const me = useMe();
  const total = me === null ? 0 : me.used + me.free;
  if (me === null || !(total > 0)) return null;
  return (
    <div className="flex flex-col gap-1.5" data-usage>
      <Progress value={(me.used / total) * 100} label={t("cloud.usage.label")} />
      <p className="text-[12px] text-muted">{t("cloud.usage.text", { used: formatBytes(me.used), free: formatBytes(me.free) })}</p>
    </div>
  );
}
