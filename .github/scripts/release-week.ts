/** Whether this week's minor release is still due: one goes out from each Monday on. */
export class ReleaseWeek {
  constructor(
    /** When the newest release was published; undefined when it has not been. */
    private readonly published: Date | undefined,
    private readonly now: Date,
  ) {}

  /** Midnight UTC of the newest Monday. */
  monday(): Date {
    const back = (this.now.getUTCDay() + 6) % 7;
    return new Date(Date.UTC(this.now.getUTCFullYear(), this.now.getUTCMonth(), this.now.getUTCDate() - back));
  }

  due(): boolean {
    return this.published === undefined || this.published < this.monday();
  }
}
