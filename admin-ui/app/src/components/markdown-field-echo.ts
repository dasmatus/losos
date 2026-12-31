/** The texts a field has reported and not seen come back yet. React draws a
 *  text after the keys that followed it, so a `value` that is one of these is
 *  older than what is in the field and must not replace it. */
export class Echoes {
  private waiting: string[] = [];

  sent(text: string): void {
    this.waiting.push(text);
  }

  /** Whether `value` is the field's own text coming back. It and the texts
   *  before it are then done with; any other value is a new one. */
  returned(value: string): boolean {
    const at = this.waiting.indexOf(value);
    this.waiting = this.waiting.slice(at + 1);
    if (at === -1) this.waiting = [];
    return at !== -1;
  }
}
