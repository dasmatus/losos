import * as React from "react";
import { useSearchParams } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { RowButton } from "@/components/ui/row-button";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { when } from "../format";
import { ErrorAlert, failed, PageTitle } from "../parts";
import { ask } from "../questions";
import { useRead } from "../use-read";
import { useAtOnce } from "../at-once";
import { useTrackerActions } from "./actions";
import { tracker, type InboxItem } from "./api";
import { Assignee, StateIcon } from "./parts";
import { CreateIssue, type Draft } from "./create";
import { useIssueAhead } from "./issue-ahead";
import { Reader } from "./reader";
import { useTracker } from "./store";
import { Inbox } from "@keyline-icons/react";

/* What happened to the issues one follows: given to me, a mention, a
 * comment, a change of state, a commit or pull request that names one.
 * Opening an item reads it; the issue opens beside the list. */

const KIND: Record<InboxItem["kind"], MessageKey> = {
  assigned: "tracker.inbox.assigned",
  mention: "tracker.inbox.mention",
  comment: "tracker.inbox.comment",
  state: "tracker.inbox.state",
  link: "tracker.inbox.link",
};

export function InboxScreen() {
  const t = useT();
  const { home, reloadHome } = useTracker();
  const inbox = useRead(ask.inbox());
  const [params, setParams] = useSearchParams();
  const open = params.get("open");
  const [lit, show] = useAtOnce(open, (key) => setParams(key === null ? {} : { open: key }));
  const ahead = useIssueAhead();
  const items = inbox.data?.items ?? [];
  const [creating, setCreating] = React.useState<Draft | null>(null);

  const read = async (ids: number[] | undefined) => {
    inbox.put((last) => ({ ...last, items: last.items.map((i) => (ids === undefined || ids.includes(i.id) ? { ...i, read: true } : i)) }));
    try {
      await tracker.markRead(ids);
      reloadHome();
    } catch (e) {
      failed(t("tracker.error.change"), e);
    }
  };
  const openItem = (item: InboxItem) => {
    show(item.issue.key);
    const same = items.filter((i) => !i.read && i.ticketId === item.ticketId).map((i) => i.id);
    if (same.length > 0) void read(same);
  };
  useTrackerActions(() => setCreating({ project: home?.projects[0]?.key ?? "" }));
  const unread = items.filter((i) => !i.read).length;

  return (
    <div className="flex flex-col gap-3" data-inbox>
      <div className="flex items-center gap-3">
        <PageTitle className="flex-1">{t("tracker.nav.inbox")}</PageTitle>
        <Button variant="secondary" size="sm" onClick={() => void read(undefined)} disabled={unread === 0}>
          {t("tracker.inbox.allRead")}
        </Button>
      </div>
      <Card className="flex h-[min(52rem,calc(100dvh-12rem))] min-h-[28rem] overflow-hidden">
        <section className={cn("min-w-0 flex-col md:flex md:w-96 md:flex-none md:border-r md:border-line", open !== null ? "hidden" : "flex flex-1")} aria-label={t("tracker.nav.inbox")}>
          <div className="min-h-0 flex-1 overflow-y-auto">
            {inbox.data === null && (
              <div className="m-3">
                <ErrorAlert error={inbox.error} />
              </div>
            )}
            {inbox.data?.items.length === 0 && (
              <Empty className="m-3 border-0">
                <EmptyHeader>
                  <EmptyMedia variant="icon">
                    <KeylineIcon icon={Inbox} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                  </EmptyMedia>
                  <EmptyTitle>{t("tracker.inbox.empty")}</EmptyTitle>
                  <EmptyDescription>{t("tracker.inbox.emptyBody")}</EmptyDescription>
                </EmptyHeader>
              </Empty>
            )}
            <ul {...ahead}>
              {items.map((item) => (
                <li key={item.id}>
                  <RowButton
                    current={lit === item.issue.key}
                    className="items-start gap-3 rounded-none border-b border-hair px-3 py-2.5"
                    onClick={() => openItem(item)}
                    aria-current={lit === item.issue.key ? "true" : undefined}
                    data-inbox-item={item.kind}
                    data-issue-key={item.issue.key}
                  >
                    <Assignee login={item.actor} size="sm" className="mt-0.5" />
                    <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                      <span className="flex items-center gap-2">
                        <span aria-label={item.read ? undefined : t("tracker.inbox.unread")} className={cn("size-2 shrink-0 rounded-full", item.read ? "bg-transparent" : "bg-accent")} />
                        <span className={cn("min-w-0 flex-1 truncate text-[13.5px]", !item.read && "font-medium")}>{item.issue.title}</span>
                        <span className="shrink-0 text-[12px] text-muted tabular-nums">{when(item.created)}</span>
                      </span>
                      <span className="flex items-center gap-1.5 pl-4 text-[12.5px] text-muted">
                        <StateIcon category={item.issue.state.category} />
                        <span className="shrink-0 font-mono whitespace-nowrap">{item.issue.key}</span>
                        <span className="min-w-0 truncate">
                          {t(KIND[item.kind], { who: home?.people.find((p) => p.login === item.actor)?.fullName || item.actor })}
                        </span>
                      </span>
                    </span>
                  </RowButton>
                </li>
              ))}
            </ul>
          </div>
        </section>
        <article className={cn("min-w-0 flex-1 flex-col", open !== null ? "flex" : "hidden md:flex")}>
          {open === null ? (
            <Empty className="m-4 border-0">
              <EmptyHeader>
                <EmptyDescription>{t("tracker.inbox.pick")}</EmptyDescription>
              </EmptyHeader>
            </Empty>
          ) : (
            <Reader
              key={open}
              issueKey={open}
              onBack={() => show(null)}
              onChanged={() => {
                inbox.reload();
                reloadHome();
              }}
              onOpen={show}
              onCreateChild={(parent, project) => setCreating({ parent, project })}
              menu={null}
              onMenu={() => {}}
            />
          )}
        </article>
      </Card>
      {creating !== null && (
        <CreateIssue
          draft={creating}
          onClose={() => setCreating(null)}
          onCreated={(_, more) => {
            if (!more) setCreating(null);
            inbox.reload();
          }}
        />
      )}
    </div>
  );
}
