import type {Draw} from '../../components/company/acting';
import type {Actor} from './actor';
import type {Cast} from './cast';

/** Every moment of a scene the build has looked at. A scene draws all of
 * its parts at once, so each moment is acted out only once. */
export class Film {
  readonly #moments = new Map<number, Map<Actor, Map<string, string>>>();
  readonly #actors: Actor[];

  readonly #draw: Draw;
  constructor(
    cast: Cast,
    draw: Draw,
  ) {
    this.#draw = draw;
    this.#actors = [cast, ...cast.inner.values()].flatMap((one) => [...one.parts.values()].flat());
  }

  look(actor: Actor, at: number): Map<string, string> {
    let moment = this.#moments.get(at);
    if (!moment) {
      this.#draw(at);
      moment = new Map(this.#actors.map((one) => [one, new Map(one.did)]));
      this.#moments.set(at, moment);
    }
    return moment.get(actor)!;
  }
}
