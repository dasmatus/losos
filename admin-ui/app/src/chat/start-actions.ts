import { useT } from "@/lib/i18n-react";
import { useAppActions } from "@/palette/app-actions";
import { taskById, taskWords } from "@/palette/tasks";

/** The search's ways to start a conversation. They run from here and not by
 *  pressing the list's buttons, which are off the page while Chat is folded
 *  away in the sidebar. */
export function useStartActions(onNewChat: () => void, onNewRoom: () => void): void {
  const t = useT();
  const starts = [
    { task: taskById("new-chat"), run: onNewChat },
    { task: taskById("new-room"), run: onNewRoom },
  ];
  useAppActions(
    t("shell.nav.chat"),
    starts.flatMap(({ task, run }) => (task === undefined ? [] : [{ id: task.id, title: t(task.title), icon: task.icon, words: taskWords(task), run }])),
  );
}
