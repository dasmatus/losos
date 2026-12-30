import { chatToken, GitError, refused } from "../ask";

/* The files sent with issues (backend/src/forge/tracker/api/files.rs). They
 * belong to the project, and the words of an issue or a comment link to
 * them, so nothing else has to know of them. */

enum Address {
  Projects = "/repos/api/v1/tracker/projects/",
  Files = "/repos/api/v1/tracker/files/",
}

interface Sent {
  uuid: string;
  name: string;
}

/** Sends a file to a project and answers with its address. */
export async function sendIssueFile(project: string, file: Blob, name: string): Promise<{ name: string; address: string }> {
  const token = chatToken();
  const headers: Record<string, string> = { "Content-Type": "application/octet-stream" };
  if (token !== null) headers.Authorization = `token ${token}`;
  const to = `${Address.Projects}${encodeURIComponent(project)}/files?name=${encodeURIComponent(name)}`;
  const res = await fetch(to, { method: "POST", headers, body: file, credentials: "same-origin" });
  const answer = (await res.json().catch(() => null)) as (Sent & { message?: string }) | null;
  if (!res.ok) throw refused(res.status, answer?.message ?? res.statusText, {});
  if (answer === null) throw new GitError(502, res.statusText);
  return { name: answer.name, address: `${Address.Files}${answer.uuid}/${inLink(encodeURIComponent(answer.name))}` };
}

/** `encodeURIComponent` leaves brackets, which would end a Markdown link. */
function inLink(encoded: string): string {
  return encoded.replaceAll("(", "%28").replaceAll(")", "%29");
}

/** The Markdown that shows a picture, or links to any other file. */
export function fileMarkdown(name: string, address: string): string {
  const label = name.replace(/[\\[\]*_`~<>!]/gu, "\\$&");
  return `${/\.(png|jpe?g|gif|webp|avif)$/iu.test(name) ? "!" : ""}[${label}](${address})`;
}

/** Whether a link goes to a recording sent with an issue. */
export function isRecording(href: string): boolean {
  return href.startsWith(Address.Files) && /\.(ogg|oga|opus|webm|weba|m4a|mp3|wav)$/iu.test(href);
}
