/* What the mail page reads before it can draw, kept between visits. */
import { ApiError, getMail, getMailMessages, getMe, loadMe, type MailFolder, type MailHome, type MailPage } from "@/lib/api";
import type { Load } from "@/kept/answer";
import { readAhead as keepAhead } from "@/kept/use-kept";

export function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export type MailState =
  | { kind: "signIn" }
  | { kind: "missing" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; home: MailHome };

/** One folder's messages, or a search in it, as the page last read them. */
export interface FolderList {
  folder: string;
  page: MailPage | null;
  error: string | null;
}

export function firstFolder(home: MailHome): MailFolder | undefined {
  return home.mailboxes.find((f) => f.role === "inbox") ?? home.mailboxes[0];
}

/** What the folder's list is kept as, and how it is read. */
export function folderList(folder: string, search: string): [string, Load<FolderList>] {
  return [
    `mail ${folder} ${search}`,
    async (last) => {
      if (folder === "") return { folder, page: null, error: null };
      try {
        return { folder, page: await getMailMessages(folder, search, 0), error: null };
      } catch (error) {
        return { folder, page: last?.page ?? null, error: message(error) };
      }
    },
  ];
}

export async function readMail(last?: MailState): Promise<MailState> {
  try {
    if ((getMe() ?? (await loadMe())) === null) return { kind: "signIn" };
    const home = await getMail();
    const inbox = firstFolder(home);
    if (inbox !== undefined) keepAhead(...folderList(inbox.id, ""));
    return { kind: "ready", home };
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) return { kind: "missing" };
    if (error instanceof ApiError && error.status === 409) return { kind: "signIn" };
    return last?.kind === "ready" ? last : { kind: "failed", message: message(error) };
  }
}

/** What the page needs before it can draw (lib/screens.ts). */
export const readAhead = () => keepAhead("mail", readMail);
