/* The incoming call ringtone (src/calls/ringtone.ts), without a browser:
 * playRingtone loads the default wav, loops it, ignores a rejected play()
 * promise, and stops and resets the audio on cleanup. In the Nix build it
 * also reads the sound that ships.
 *
 *   bun tests/ringtone.unit.ts
 */

import { mock } from 'bun:test';
import assert from './assert.ts';

mock.module('react', () => ({ useEffect: () => undefined }));

class FakeAudio {
  static #last: FakeAudio | undefined;
  static get last() { return FakeAudio.#last; }
  static set last(value: FakeAudio | undefined) { FakeAudio.#last = value; }
  static #nextPlay: Promise<void> = Promise.resolve();
  static get nextPlay() { return FakeAudio.#nextPlay; }
  static set nextPlay(value: Promise<void>) { FakeAudio.#nextPlay = value; }
  static #plays = 0;
  static get plays() { return FakeAudio.#plays; }
  static set plays(value: number) { FakeAudio.#plays = value; }
  #loop = false;
  get loop() { return this.#loop; }
  set loop(value: boolean) { this.#loop = value; }
  #currentTime = 1;
  get currentTime() { return this.#currentTime; }
  set currentTime(value: number) { this.#currentTime = value; }
  #src: string;
  get src() { return this.#src; }
  set src(value: string) { this.#src = value; }
  #paused = false;
  get paused() { return this.#paused; }
  set paused(value: boolean) { this.#paused = value; }

  constructor(src: string) {
    this.#src = src;
    FakeAudio.#last = this;
  }

  play(): Promise<void> {
    FakeAudio.#plays++;
    return FakeAudio.#nextPlay;
  }

  pause(): void {
    this.#paused = true;
  }
}

(globalThis as { Audio?: unknown }).Audio = FakeAudio;

const { RingtoneUrl, playRingtone } = await import('../src/calls/ringtone.ts');

FakeAudio.nextPlay = Promise.resolve();
const stop = playRingtone();
const audio = FakeAudio.last as FakeAudio;
assert.equal(audio.src, RingtoneUrl.Default);
assert.equal(audio.src, '/chat/ringtone.wav');
assert.equal(audio.loop, true);
assert.equal(FakeAudio.plays, 1);
stop();
assert.equal(audio.paused, true);
assert.equal(audio.currentTime, 0);
assert.equal(audio.src, '');

FakeAudio.nextPlay = Promise.reject(new Error('blocked'));
const stopRejected = playRingtone();
await Promise.resolve();
await Promise.resolve();
assert.equal(FakeAudio.last?.loop, true);
assert.equal(FakeAudio.plays, 2);
stopRejected();
assert.equal(FakeAudio.last?.paused, true);

/* The sound itself (nix/ringtone), which only the Nix build renders: thirty
 * seconds that are never silent, and whose end meets its start. */
const rendered = Bun.env['LOSOS_RINGTONE'];
if (rendered) {
  const wav = new DataView(await Bun.file(rendered).arrayBuffer());
  assert.equal(wav.getUint16(22, true), 2);
  assert.equal(wav.getUint32(24, true), 44100);
  const samples = new Int16Array(wav.buffer, 44);
  assert.equal(samples.length, 30 * 44100 * 2);
  const second = 44100 * 2;
  for (let from = 0; from < samples.length; from += second) {
    const loudest = samples.subarray(from, from + second).reduce((most, one) => Math.max(most, Math.abs(one)), 0);
    assert.equal(loudest > 3000 && loudest < 32000, true);
  }
  assert.equal(Math.abs((samples[0] ?? 0) - (samples[samples.length - 2] ?? 0)) < 1500, true);
}

console.log(`ringtone unit tests passed: ${rendered ? 3 : 2}`);
