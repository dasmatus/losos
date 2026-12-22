/* What a page and the frame it answers a call in say to each other. The
 * call is in the frame's address, the news of it comes back as messages
 * between two documents of this origin. */

export interface Answer {
  room: string;
  call: string;
  video: boolean;
}

/** `failed`: why the call did not go on. `over`: it is off the screen. `done`:
 *  the room was told, and the frame can go. */
export type AnswerNews = { answer: "failed"; detail: string } | { answer: "over" } | { answer: "done" };

export function answerHref(answer: Answer): string {
  const query = new URLSearchParams({ room: answer.room, call: answer.call, video: answer.video ? "1" : "0" });
  return `/chat/answer.html#${query.toString()}`;
}

export function readAnswer(hash: string): Answer | null {
  const query = new URLSearchParams(hash.replace(/^#/, ""));
  const [room, call] = [query.get("room"), query.get("call")];
  return room === null || call === null ? null : { room, call, video: query.get("video") === "1" };
}

export function tellPage(news: AnswerNews): void {
  window.parent.postMessage(news, window.location.origin);
}

export function newsFrom(frame: HTMLIFrameElement | null, event: MessageEvent): AnswerNews | null {
  if (event.origin !== window.location.origin || frame === null || event.source !== frame.contentWindow) return null;
  const said = event.data as Partial<AnswerNews> | null;
  return said?.answer === "failed" || said?.answer === "over" || said?.answer === "done" ? (said as AnswerNews) : null;
}
