/* Assistants and bots stay out of LosOS Chat's lists until asked for: the
 * room list leaves them out unless "Show assistants and bots" is on (kept
 * per browser), the new chat picker lists them only when searched. While
 * AI is off (GET /api/ai `tag`), Chat shows them nowhere: no switch, no
 * picker rows, no mentions, no New Assistant or Anchor button. */

import * as React from "react";
import { getAi } from "@/lib/assistant-api";
import { boxBots } from "./model";

let asked: Promise<boolean> | null = null;
let answered = false;

/** Whether AI assistants may show in Chat: the box's AI switch, asked once. */
export function botsAllowed(): Promise<boolean> {
  asked ??= getAi()
    .then((view) => view.tag)
    .catch(() => false)
    .then((on) => (answered = on));
  return asked;
}

/** The last answer of `botsAllowed`, for code that cannot wait; false until it comes. */
export function botsAllowedNow(): boolean {
  return answered;
}

/** `botsAllowed` as React state. */
export function useBotsAllowed(): boolean {
  const [allowed, setAllowed] = React.useState(answered);
  React.useEffect(() => {
    let live = true;
    void botsAllowed().then((on) => live && setAllowed(on));
    return () => {
      live = false;
    };
  }, []);
  return allowed;
}

enum Stored {
  Key = "losos-chat-show-bots",
  On = "1",
}

/** Whether a Matrix ID is a LosOS Tag assistant or another bot. */
export function isBot(userId: string): boolean {
  return boxBots.has(userId) || /^@tag-[^:]+:/u.test(userId);
}

/** The room list's switch for assistants and bots: off unless turned on. */
export function useShowBots(): [boolean, (on: boolean) => void] {
  const [shown, setShown] = React.useState(() => localStorage.getItem(Stored.Key) === Stored.On);
  const set = React.useCallback((on: boolean) => {
    if (on) localStorage.setItem(Stored.Key, Stored.On);
    else localStorage.removeItem(Stored.Key);
    setShown(on);
  }, []);
  return [shown, set];
}
