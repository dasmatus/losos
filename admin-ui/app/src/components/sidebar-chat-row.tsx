/* A conversation as a sidebar entry: the same row on the chat page, which
 * can read the conversations, and on every other page, which has only their
 * names. A phone's list, a page of its own, draws bigger rows (room-row.tsx). */

import type * as React from "react";
import { Bot, Message, Users } from "@keyline-icons/react";
import { Glyph } from "@/components/sidebar-glyph";
import { SidebarGroupLabel } from "@/components/ui/sidebar";
import type { IconComponent } from "@/lib/icon";

/** The icon of a conversation: with an assistant, with a person, or a room. */
export function conversationIcon(person: string | null): IconComponent {
  if (person === null) return Users;
  return /^@tag-[^:]+:/u.test(person) ? Bot : Message;
}

/** What is inside a conversation's row; `children` go at its end. */
export function ChatRowLabel({ icon, name, active = false, children }: { icon: IconComponent; name: string; active?: boolean; children?: React.ReactNode }) {
  return (
    <>
      <Glyph icon={icon} active={active} />
      <span className="min-w-0 flex-1 truncate" data-private="">{name}</span>
      {children}
    </>
  );
}

/** A named part of the list, its label like the one over the pins. */
export function ChatSection({ title, action, children }: { title: string; action?: React.ReactNode; children: React.ReactNode }) {
  return (
    <section className="mt-1.5 first:mt-0" aria-label={title}>
      <div className="flex min-h-7 items-center justify-between gap-1">
        <SidebarGroupLabel className="min-w-0 truncate py-0">
          <h2>{title}</h2>
        </SidebarGroupLabel>
        {action !== undefined && <span className="flex shrink-0 items-center gap-0.5">{action}</span>}
      </div>
      {children}
    </section>
  );
}
