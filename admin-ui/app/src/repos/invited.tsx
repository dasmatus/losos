import { PageHeader } from "@/components/page-header";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import type { Repo, User } from "./api";
import { ErrorAlert } from "./parts";
import { ask } from "./questions";
import { RepoTable } from "./repo-table";
import { useMe, useVisitor } from "./store";
import { useRead } from "./use-read";

/* The private repositories other people added this person to. They are in
 * the list of all repositories too; here they stand alone. */

/** LosOS Repos lists someone else's private repository only to the people
 *  its owner added, so the owner and the setting are enough to tell. */
function invitedTo(repos: readonly Repo[], me: User | null): Repo[] {
  return me === null ? [] : repos.filter((repo) => repo.visibility === "private" && repo.owner.login !== me.login);
}

export function InvitedView() {
  const t = useT();
  return (
    <div className="flex flex-col gap-4" data-invited>
      <PageHeader title={t("git.invited.title")} hint={t("git.invited.summary")} />
      {useVisitor() ? <None title={t("git.invited.signIn")} /> : <InvitedList />}
    </div>
  );
}

function InvitedList() {
  const t = useT();
  const me = useMe();
  const { data, error } = useRead(ask.mine());
  if (data === null) return <ErrorAlert error={error} />;
  const invited = invitedTo(data, me);
  return invited.length === 0 ? <None title={t("git.invited.emptyTitle")} body={t("git.invited.emptyBody")} /> : <RepoTable repos={invited} />;
}

function None({ title, body }: { title: string; body?: string }) {
  return (
    <Empty className="min-h-64">
      <EmptyHeader>
        <EmptyTitle>{title}</EmptyTitle>
        {body !== undefined && <EmptyDescription>{body}</EmptyDescription>}
      </EmptyHeader>
    </Empty>
  );
}
