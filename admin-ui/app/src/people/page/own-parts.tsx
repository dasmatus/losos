import { GroupTitle } from "@/screens/settings/rows";
import { useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { Showcases } from "./showcases";
import { usePage } from "./use-page";

function Parts({ name }: { name: string }) {
  const t = useT();
  const { state, busy, change } = usePage(name);
  if (state.kind !== "ready") return null;
  return (
    <div data-accent={state.profile.accent} data-testid="own-parts" className="pt-5">
      <GroupTitle>{t("profile.page.yours")}</GroupTitle>
      <Showcases profile={state.profile} page={state.page} arrange={{ busy, change }} />
    </div>
  );
}

/** The parts of the reader's own profile page, written and arranged in
 *  Settings › Your account. Someone a sign-in rule holds may change none of
 *  them yet, so they are not shown. */
export function OwnParts({ name }: { name: string }) {
  const held = (useMe()?.locked?.length ?? 0) > 0;
  return held ? null : <Parts name={name} />;
}
