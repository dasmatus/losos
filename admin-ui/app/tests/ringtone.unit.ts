/* The incoming call ringtone (src/calls/ringtone.ts), without a browser:
 * playRingtone loads the default wav, loops it, ignores a rejected play()
 * promise, and stops and resets the audio on cleanup.
 *
 *   bun tests/ringtone.unit.ts
 */

import { mock } from 'bun:test';
import assert from './assert.ts';

mock.module('react', () => ({ useEffect: () => undefined }));

class FakeAudio {
  static last: FakeAudio | undefined;
  static nextPlay: Promise<void> = Promise.resolve();
  static plays = 0;
  loop = false;
  currentTime = 1;
  src: string;
  paused = false;

  constructor(src: string) {
    this.src = src;
    FakeAudio.last = this;
  }

  play(): Promise<void> {
    FakeAudio.plays++;
    return FakeAudio.nextPlay;
  }

  pause(): void {
    this.paused = true;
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

console.log('ringtone unit tests passed: 2');
