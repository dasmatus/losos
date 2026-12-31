import { Link, useParams } from "react-router-dom";
import { ProfileCard } from "@/components/profile-card";
import { openReport } from "@/components/report-dialog";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Empty, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { useCard } from "@/home/load";
import { getMe, useMe } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Flag, User } from "@keyline-icons/react";
import { Reaching } from "../actions";
import { InCommon } from "../in-common";
import { meet } from "../who";
import type { PagedProfile, ProfilePage } from "./api";
import { Showcases } from "./showcases";
import { usePage } from "./use-page";

/* Someone's profile page at /people/<name>: their banner and picture, the
 * showcases they chose in the order they gave them, and beside those what
 * they share with the reader. A person writes and arranges their own page
 * in Settings › Your account (own-parts.tsx). */

export { readAhead } from "./use-page";

export default function PersonScreen() {
  const { name = "" } = useParams();
  const data = usePage(name);
  const t = useT();
  if (data.state.kind !== "ready") {
    return (
      <Empty>
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <KeylineIcon icon={User} strokeWidth={1.5} aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>{t(data.state.kind === "nobody" ? "profile.page.nobody" : "profile.page.failed", { name })}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }
  return <Page key={name} profile={data.state.profile} page={data.state.page} />;
}

function Page({ profile, page }: { profile: PagedProfile; page: ProfilePage }) {
  const t = useT();
  useMe(); // what the person may use decides what is drawn
  const own = getMe()?.name === profile.name;
  const met = useCard(`${profile.name} met`, true, () => meet({ name: profile.name, displayName: profile.displayName }));
  const theirs = own ? null : met;
  const said = page.accolades.length > 0 || page.words.body !== "";
  return (
    <div data-accent={profile.accent} data-testid="profile-page" className="flex flex-col gap-4">
      <ProfileCard
        profile={profile}
        look="wide"
        actions={
          own ? (
            <Link to="/settings/account" className={buttonVariants({ variant: "secondary", size: "sm" })} data-testid="profile-edit">
              {t("profile.card.edit")}
            </Link>
          ) : (
            theirs !== null && <Reaching met={theirs} />
          )
        }
      />
      <div className={own ? "min-w-0" : "grid min-w-0 items-start gap-4 lg:grid-cols-[minmax(0,1fr)_19rem]"}>
        <Showcases profile={profile} page={page} />
        {theirs !== null && (
          <aside className="flex min-w-0 flex-col gap-3">
            <Card className="overflow-hidden not-has-[[data-in-common]]:hidden">
              <h2 className="border-b border-hair px-4 py-3 text-[14px] font-semibold">{t("profile.page.common")}</h2>
              <InCommon met={theirs} live={[]} posts={!page.showcases.includes("forum")} />
            </Card>
            {said && (
              <Button
                variant="ghost"
                size="sm"
                className="self-start"
                onClick={() => openReport({ app: "profile", about: profile.name, ref: "accolades" })}
              >
                <KeylineIcon icon={Flag} size={15} aria-hidden="true" />
                {t("report.action")}
              </Button>
            )}
          </aside>
        )}
      </div>
    </div>
  );
}
