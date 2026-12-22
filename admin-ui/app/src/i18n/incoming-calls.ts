import { defineMessages } from "./define";

/* A call that rings outside LosOS Chat (src/calls/incoming.tsx), and the
 * names of the icons on notifications (components/notification-actions.tsx). */
export default defineMessages({
  "notifications.action.open": { en: "Open", sk: "Otvoriť", de: "Öffnen" },
  "notifications.action.reply": { en: "Reply", sk: "Odpovedať", de: "Antworten" },
  "notifications.action.call": { en: "Call", sk: "Zavolať", de: "Anrufen" },
  "notifications.action.video": { en: "Video call", sk: "Zavolať s videom", de: "Videoanruf" },
  "notifications.action.help": { en: "What to do", sk: "Čo robiť", de: "Was tun" },
  "calls.missed": { en: "Missed call", sk: "Zmeškaný hovor", de: "Verpasster Anruf" },
  "calls.missedIn": { en: "{name} in {room}", sk: "{name} v miestnosti {room}", de: "{name} in {room}" },
  "calls.busy": { en: "You are in another call", sk: "Už ste v inom hovore", de: "Du bist schon in einem Anruf" },
  "calls.busyDetail": {
    en: "It is open in another tab. Hang up there, then answer this one.",
    sk: "Je otvorený na inej karte. Ukončite ho tam a potom prijmite tento.",
    de: "Er ist in einem anderen Tab offen. Leg dort auf und nimm dann diesen an.",
  },
  "calls.answerFrame": { en: "Call", sk: "Hovor", de: "Anruf" },
});
