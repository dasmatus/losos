/** Which of a moved release tag's runs have to be started again. */

export enum RunStatus {
  Completed = "completed",
}

export interface TagRun {
  id: number;
  status: string;
  /** The branch or tag the run is of. */
  tag: string;
  workflow: number;
  name: string;
}

export class TagRestartPlan {
  constructor(
    private readonly runs: TagRun[],
    private readonly tag: string,
  ) {}

  /** The tag's own runs that have not ended, one for each workflow. A branch
   * push of the same commit is not the tag's, and a finished run has read
   * its commit already. */
  unfinished(): TagRun[] {
    const chosen = new Map<number, TagRun>();
    for (const run of this.runs) {
      if (run.tag !== this.tag || run.status === RunStatus.Completed) continue;
      if (!chosen.has(run.workflow)) chosen.set(run.workflow, run);
    }
    return [...chosen.values()];
  }
}
