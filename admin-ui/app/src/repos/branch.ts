/** A branch and its last commit. */
export interface Branch {
  name: string;
  default: boolean;
  commit: { sha: string; subject: string | null; date: string | null; author: string | null };
}
