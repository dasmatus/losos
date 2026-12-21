/* The default incoming call ringtone: a looping sound while the ringing
 * card is shown, stopped the moment the call is accepted, declined, or
 * times out. */

import * as React from "react";

export enum RingtoneUrl {
  Default = "/chat/ringtone.wav",
}

export function playRingtone(url: string = RingtoneUrl.Default): () => void {
  if (typeof Audio === "undefined") return () => {};
  const audio = new Audio(url);
  audio.loop = true;
  void Promise.resolve(audio.play()).catch(() => undefined);
  return () => {
    audio.pause();
    audio.currentTime = 0;
    audio.src = "";
  };
}

export function useRingtone(active: boolean, url: string = RingtoneUrl.Default): void {
  React.useEffect(() => {
    if (!active) return;
    return playRingtone(url);
  }, [active, url]);
}
