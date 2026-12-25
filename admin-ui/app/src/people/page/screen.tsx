import { Link, useParams, useSearchParams } from "react-router-dom";
import { ProfileCard } from "@/components/profile-card";
import { openReport } from "@/components/report-dialog";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Empty, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Spinner } from "@/components/ui/spinner";
import { useLoaded } from "@/home/load";
import { getMe, useMe } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Check, Flag, Pen, User } from "@keyline-icons/react";
import { Reaching } from "../actions";
import { InCommon } from "../in-common";
import { meet } from "../who";
import type { PagedProfile, ProfilePage } from "./api";
import { Showcases } from "./showcases";
import { usePage, type PageData } from "./use-page";

/* Someone's profile page at /people/<name>: their banner and picture, the
 * showcases they chose in the order they gave them, and beside those what
 * they share with the reader. On their own page a person writes accolades
 * and arranges the parts right there. */

export default function PersonScreen() {
  const { name = "" } = useParams();
  const data = usePage(name);
  const t = useT();
  if (data.state.kind === "loading") {
    return (
      <div className="grid min-h-48 place-items-center text-muted">
        <Spinner />
      </div>
    );
  }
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
  return <Page key={name} profile={data.state.profile} page={data.state.page} data={data} />;
}

function OwnActions({ arranging, onArrange }: { arranging: boolean; onArrange: (next: boolean) => void }) {
  const t = useT();
  return (
    <>
      <Link to="/settings/account" className={buttonVariants({ variant: "secondary", size: "sm" })}>
        {t("profile.card.edit")}
      </Link>
      <Button size="sm" aria-pressed={arranging} onClick={() => onArrange(!arranging)} data-testid="profile-arrange">
        <KeylineIcon icon={arranging ? Check : Pen} size={15} aria-hidden="true" />
        {t(arranging ? "profile.page.done" : "profile.page.change")}
      </Button>
    </>
  );
}

function Page({ profile, page, data }: { profile: PagedProfile; page: ProfilePage; data: PageData }) {
  const t = useT();
  useMe(); // what the person may use decides what is drawn
  const [asked, setAsked] = useSearchParams();
  const own = getMe()?.name === profile.name;
  const arranging = own && asked.get("edit") !== null;
  const met = useLoaded(true, () => meet({ name: profile.name, displayName: profile.displayName }), profile.name);
  const theirs = !own && met.state === "ready" ? met.value : null;
  const said = page.accolades.length > 0 || page.words.body !== "";
  return (
    <div data-accent={profile.accent} data-testid="profile-page" className="flex flex-col gap-4">
      <ProfileCard
        profile={profile}
        look="wide"
        actions={
          own ? (
            <OwnActions arranging={arranging} onArrange={(next) => setAsked(next ? { edit: "" } : {}, { replace: true })} />
          ) : (
            theirs !== null && <Reaching met={theirs} />
          )
        }
      />
      <div className={own ? "min-w-0" : "grid min-w-0 items-start gap-4 lg:grid-cols-[minmax(0,1fr)_19rem]"}>
        <Showcases profile={profile} page={page} arranging={arranging} busy={data.busy} change={data.change} />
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
