/* What an app's page and its editor read of the app (screens.tsx). */
import { useKept } from "@/kept/use-kept";
import { ApiError, getUserApp, type UserApp } from "@/lib/api";

export type Loaded = { state: "missing" } | { state: "failed" } | { state: "ready"; app: UserApp };

/** What the answer about an app is kept as. */
export const keyOf = (id: string): string => `user app ${id}`;

/** None for the editor of an app that is not made yet. */
async function readApp(id: string | undefined): Promise<Loaded> {
  if (id === undefined) return { state: "missing" };
  try {
    return { state: "ready", app: (await getUserApp(id)).app };
  } catch (error) {
    return { state: error instanceof ApiError && error.status === 404 ? "missing" : "failed" };
  }
}

export function useUserApp(key: string, id: string | undefined): [Loaded, () => void] {
  const { value, again } = useKept(key, () => readApp(id));
  return [value, () => void again()];
}
