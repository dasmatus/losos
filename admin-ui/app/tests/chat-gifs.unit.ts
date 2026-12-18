/* GIFs in chat (src/chat/gifs/): which Tenor links are a GIF, which
 * message fields draw a GIPHY picture, and what a sent GIF carries. No
 * address from a message ever reaches an <img> or a frame: only an id.
 *
 *   bun tests/chat-gifs.unit.ts
 */

import assert from './assert.ts';

const { tenorIdOf, tenorEmbed, tenorSearch } = await import('../src/chat/gifs/tenor.ts');
const { gifOf, giphyIdOk, giphyPicture, giphyPage } = await import('../src/chat/gifs/giphy.ts');
const { gifMessage } = await import('../src/chat/gifs/send.ts');

assert.equal(tenorIdOf('https://tenor.com/view/dungeong-gif-15689004941277764080'), '15689004941277764080');
assert.equal(tenorIdOf(' https://tenor.com/sk/view/cat-salmon-gif-10072740792941778218 '), '10072740792941778218');
assert.equal(tenorIdOf('https://tenor.com/en-GB/view/x-gif-12345?utm=1'), '12345');
assert.equal(tenorIdOf('look https://tenor.com/view/x-gif-12345'), null);
assert.equal(tenorIdOf('https://tenor.com.evil.example/view/x-gif-12345'), null);
assert.equal(tenorIdOf('http://tenor.com/view/x-gif-12345'), null);
assert.equal(tenorIdOf('https://tenor.com/search/salmon-gifs'), null);
assert.equal(tenorEmbed('12345'), 'https://tenor.com/embed/12345');
assert.equal(tenorSearch('Salmon run!'), 'https://tenor.com/search/salmon-run-gifs');
assert.equal(tenorSearch('  '), 'https://tenor.com/');

assert.equal(giphyIdOk('cZ7rmKfFYOvYI'), true);
assert.equal(giphyIdOk('../../evil'), false);
assert.equal(giphyIdOk('a b'), false);
assert.equal(giphyPicture('cZ7rmKfFYOvYI'), 'https://media.giphy.com/media/cZ7rmKfFYOvYI/200.webp');

const carried = { provider: 'giphy', id: 'cZ7rmKfFYOvYI', title: 'Salmon', user: 'losos', w: 200, h: 150 };
assert.deepEqual(gifOf({ 'org.losos.gif': carried }), carried);
assert.equal(gifOf({}), null);
assert.equal(gifOf({ 'org.losos.gif': { ...carried, id: 'https://evil.example/x.gif' } }), null);
assert.equal(gifOf({ 'org.losos.gif': { ...carried, provider: 'tenor' } }), null);
assert.deepEqual(gifOf({ 'org.losos.gif': { ...carried, w: -1, h: 99999 } }), { ...carried, w: 200, h: 200 });

const gif = { id: 'cZ7rmKfFYOvYI', title: 'Salmon', user: 'losos', width: 200, height: 150, preview: 'https://media1.giphy.com/x.webp' };
const plain = gifMessage(gif, null);
assert.equal(plain['msgtype'], 'm.text');
assert.equal(plain['body'], giphyPage('cZ7rmKfFYOvYI'));
assert.deepEqual(plain['org.losos.gif'], carried);
assert.equal('m.relates_to' in plain, false);
const threaded = gifMessage(gif, { rel_type: 'm.thread', event_id: '$root' });
assert.deepEqual(threaded['m.relates_to'], { rel_type: 'm.thread', event_id: '$root' });

console.log('chat-gifs: ok');
