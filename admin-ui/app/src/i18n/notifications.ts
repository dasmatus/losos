import { defineMessages } from "./define";

/* The notification centre at the foot of the sidebar. Every label drawn by
 * components/notification-center.tsx lives here, en/sk/de side by side. */
export default defineMessages({
  "notifications.title": { en: "Notifications", sk: "Upozornenia", de: "Benachrichtigungen" },
  "notifications.open": { en: "Open notifications", sk: "Otvoriť upozornenia", de: "Benachrichtigungen öffnen" },
  "notifications.openUnread": {
    en: { one: "1 unread notification", other: "{count} unread notifications" },
    sk: {
      one: "1 neprečítané upozornenie",
      few: "{count} neprečítané upozornenia",
      many: "{count} neprečítaných upozornení",
      other: "{count} neprečítaných upozornení",
    },
    de: { one: "1 ungelesene Benachrichtigung", other: "{count} ungelesene Benachrichtigungen" },
  },
  "notifications.summary": {
    en: { one: "1 unread", other: "{count} unread" },
    sk: { one: "1 neprečítané", few: "{count} neprečítané", many: "{count} neprečítaných", other: "{count} neprečítaných" },
    de: { one: "1 ungelesen", other: "{count} ungelesen" },
  },
  "notifications.caughtUp": {
    en: "Nothing unread",
    sk: "Nič neprečítané",
    de: "Nichts ungelesen",
  },
  "notifications.filter.label": {
    en: "Show notifications",
    sk: "Zobraziť upozornenia",
    de: "Benachrichtigungen anzeigen",
  },
  "notifications.filter.all": { en: "All", sk: "Všetky", de: "Alle" },
  "notifications.filter.unread": { en: "Unread", sk: "Neprečítané", de: "Ungelesen" },
  "notifications.filter.dismissed": { en: "Dismissed", sk: "Zrušené", de: "Verworfen" },
  "notifications.markAllRead": {
    en: "Mark all read",
    sk: "Označiť všetky ako prečítané",
    de: "Alle als gelesen markieren",
  },
  "notifications.dnd.label": {
    en: "Do not disturb",
    sk: "Nerušiť",
    de: "Nicht stören",
  },
  "notifications.dnd.hint": {
    en: "New events wait here instead of appearing in the corner.",
    sk: "Nové udalosti čakajú tu a neobjavia sa v rohu obrazovky.",
    de: "Neue Ereignisse warten hier und erscheinen nicht in der Ecke.",
  },
  "notifications.empty.all": {
    en: "No notifications yet.",
    sk: "Zatiaľ žiadne upozornenia.",
    de: "Noch keine Benachrichtigungen.",
  },
  "notifications.empty.unread": {
    en: "You have read every notification.",
    sk: "Všetky upozornenia sú prečítané.",
    de: "Du hast alle Benachrichtigungen gelesen.",
  },
  "notifications.empty.dismissed": {
    en: "Nothing has been dismissed.",
    sk: "Nič nebolo zrušené.",
    de: "Nichts wurde verworfen.",
  },
  "notifications.group.today": { en: "Today", sk: "Dnes", de: "Heute" },
  "notifications.group.yesterday": { en: "Yesterday", sk: "Včera", de: "Gestern" },
  "notifications.group.earlier": { en: "Earlier", sk: "Skôr", de: "Früher" },
  "notifications.source.assistant": { en: "Assistant", sk: "Asistent", de: "Assistent" },
  "notifications.source.person": { en: "From a person", sk: "Od osoby", de: "Von einer Person" },
  "notifications.source.system": { en: "This box", sk: "Toto zariadenie", de: "Diese Box" },
  "notifications.person.message": {
    en: "New message",
    sk: "Nová správa",
    de: "Neue Nachricht",
  },
  "notifications.state.dismissed": { en: "Dismissed", sk: "Zrušené", de: "Verworfen" },
  "notifications.state.queued": { en: "Queued", sk: "Čaká", de: "Zurückgestellt" },
  "notifications.dismiss": {
    en: "Dismiss notification",
    sk: "Zrušiť upozornenie",
    de: "Benachrichtigung verwerfen",
  },
  "notifications.restore": { en: "Restore", sk: "Obnoviť", de: "Wiederherstellen" },
  "notifications.restoreLabel": {
    en: "Restore notification: {title}",
    sk: "Obnoviť upozornenie: {title}",
    de: "Benachrichtigung wiederherstellen: {title}",
  },
  "notifications.assistant.answer": {
    en: "Assistant answered",
    sk: "Asistent odpovedal",
    de: "Assistent hat geantwortet",
  },
});
