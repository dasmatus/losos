import type {Draw} from '../../components/company/acting';
import {play as backup} from '../../components/company/asks/plays/backup';
import {play as border} from '../../components/company/asks/plays/border';
import {play as disk} from '../../components/company/asks/plays/disk';
import {play as gate} from '../../components/company/asks/plays/gate';
import {play as lock} from '../../components/company/asks/plays/lock';
import {spendTheDay} from '../../components/company/office-day';
import {cable} from '../../components/company/tower-ride';
import type {Actor} from './actor';
import type {Cast} from './cast';
import {days} from './days';
import {Film} from './film';
import {Track} from './keyframes';

/** What plays in each scene, by its data-scene. */
const plays: Record<string, (root: HTMLElement) => Draw> = {
  tower: cable,
  offices: spendTheDay,
  violet: backup,
  green: border,
  deep: disk,
  night: gate,
  amber: lock,
};

/** Scenes with a stylesheet of their own (css/), which has all they do. */
const styled = ['river', 'screens', 'closing'];

/** How far a keyframe may be off, in the drawing's units. */
const slack = (property: string): number => (property === 'opacity' || property.startsWith('stroke') ? 0.012 : 0.4);

/** Acts the scenes out and writes down what every part does as keyframes. */
export class Acts {
  readonly #names = new Map<string, string>();
  readonly #rules: string[] = [];
  get rules() { return this.#rules; }

  readonly #scenes: Map<string, Cast>;
  get scenes() { return this.#scenes; }
  constructor(scenes: Map<string, Cast>) {
    this.#scenes = scenes;
    for (const [name, cast] of scenes) this.play(name, cast);
  }

  play(name: string, cast: Cast): void {
    if (name === 'plain') {
      this.#rules.push(days(cast));
      return;
    }
    if (styled.includes(name)) return;
    const play = plays[name];
    if (!play) throw new Error(`No play for the scene "${name}" in ${import.meta.path}`);
    const film = new Film(cast, play(cast as unknown as HTMLElement));
    this.write(`[data-scene='${name}']`, cast, film);
    for (const [part, drawing] of cast.inner) this.write(`[data-scene='${name}'] [data-part='${part}']`, drawing, film);
  }

  write(scope: string, cast: Cast, film: Film): void {
    for (const [part, actors] of cast.parts) {
      actors.forEach((actor, nth) => this.act(`${scope} [data-part='${part}'][data-nth='${nth}']`, actor, film));
    }
  }

  act(selector: string, actor: Actor, film: Film): void {
    const still: string[] = [];
    const moving: string[] = [];
    for (const property of film.look(actor, 0).keys()) {
      const track = new Track((at) => film.look(actor, at).get(property)!, slack(property));
      if (track.moves) moving.push(this.keyframes(track.css(property)));
      else still.push(`${property}:${track.frames[0].value}`);
    }
    if (moving.length) {
      still.push(`animation:${moving.map((name) => `${name} 1s linear both`).join(',')}`);
      still.push('animation-timeline:--scene','animation-range:contain');
    }
    if (still.length) this.#rules.push(`${selector}{${still.join(';')}}`);
  }

  /** The name of the keyframes with this body, written once however many parts share them. */
  keyframes(body: string): string {
    const known = this.#names.get(body);
    if (known) return known;
    const name = `hb-act-${this.#names.size}`;
    this.#names.set(body, name);
    this.#rules.push(`@keyframes ${name}{${body}}`);
    return name;
  }
}
