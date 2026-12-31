import { Link } from "react-router-dom";
import { ProfileCard, type ProfileLike } from "@/components/profile-card";
import { buttonVariants } from "@/components/ui/button";
import { useMe } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Pen } from "@keyline-icons/react";

/** The reader's own card in Settings, with the way to arrange their page.
 *  Someone a sign-in rule holds can open nothing else, so they get no link. */
export function OwnProfileCard({ profile }: { profile: ProfileLike }) {
  const t = useT();
  const held = (useMe()?.locked?.length ?? 0) > 0;
  return (
    <ProfileCard
      profile={profile}
      data-testid="profile-card"
      actions={
        held ? undefined : (
          <Link
            to={`/people/${encodeURIComponent(profile.name)}?edit`}
            className={buttonVariants({ variant: "secondary", size: "sm" })}
            data-testid="profile-arrange-link"
          >
            <KeylineIcon icon={Pen} size={15} aria-hidden="true" />
            {t("profile.page.change")}
          </Link>
        )
      }
    />
  );
}
