/* The default incoming call ringtone: a looping sound while the ringing
 * card is shown, stopped the moment the call is accepted, declined, or
 * times out. */

import * as React from "react";

export enum RingtoneUrl {
  Default = "/chat/ringtone.wav",
}

/** The lock that lets one tab of the box play it. */
enum Turn {
  Lock = "losos-ringtone",
}

export function playRingtone(url: string = RingtoneUrl.Default, blocked: () => void = () => undefined): () => void {
  if (typeof Audio === "undefined") return () => {};
  const audio = new Audio(url);
  audio.loop = true;
  void Promise.resolve(audio.play()).catch(blocked);
  return () => {
    audio.pause();
    audio.currentTime = 0;
    audio.src = "";
  };
}

/** Rings in this tab once no other tab does. A tab the browser keeps silent
 *  (nobody has clicked in it yet) lets the next one try. */
function ringInTurn(url: string): () => void {
  if (!("locks" in navigator)) return playRingtone(url);
  const over = new AbortController();
  navigator.locks
    .request(Turn.Lock, { signal: over.signal }, () => {
      const quiet = Promise.withResolvers<void>();
      const stop = playRingtone(url, quiet.resolve);
      over.signal.addEventListener("abort", () => quiet.resolve());
      return quiet.promise.then(stop);
    })
    .catch(() => undefined);
  return () => over.abort();
}

export function useRingtone(active: boolean, url: string = RingtoneUrl.Default): void {
  React.useEffect(() => {
    if (!active) return;
    return ringInTurn(url);
  }, [active, url]);
}
