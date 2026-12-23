/* The links other screens make into chat (src/chat/links.ts): a whole
 * Matrix ID or a bare sign-in name in `?with=`, and what is refused.
 *
 *   bun tests/chat-links.unit.ts
 */

import assert from './assert.ts';

const { withUserId, withoutLink, linkedCall, linkedRoom, withoutCall } = await import('../src/chat/links.ts');

const server = 'mattbox.local';
assert.equal(withUserId('eva', server), '@eva:mattbox.local');
assert.equal(withUserId(' eva ', server), '@eva:mattbox.local');
assert.equal(withUserId('@eva:mattbox.local', server), '@eva:mattbox.local');
assert.equal(withUserId('@eva:other.example', server), '@eva:other.example');
assert.equal(withUserId(null, server), null);
assert.equal(withUserId('', server), null);
assert.equal(withUserId('Eva', server), null);
assert.equal(withUserId('eva smith', server), null);
assert.equal(withUserId('@eva', server), null);
assert.equal(withUserId('@:mattbox.local', server), null);
assert.equal(withUserId('@eva:', server), null);
assert.equal(withUserId('eva:mattbox.local', server), null);

assert.equal(withoutLink('https://mattbox.local/chat/?with=eva'), '/chat/');
assert.equal(withoutLink('https://mattbox.local/chat/?with=eva&call=video#/room/x'), '/chat/?call=video#/room/x');
assert.equal(withoutLink('https://mattbox.local/chat/?share=Docs%2Fa.pdf&share=b.png&text=hi'), '/chat/');

assert.equal(linkedCall('?with=eva&call=video'), true);
assert.equal(linkedCall('?with=eva&call=voice'), false);
assert.equal(linkedCall('?with=eva'), null);
assert.equal(linkedCall('?with=eva&call=fax'), null);
assert.equal(withoutCall('/chat/?call=video#/room/x'), '/chat/#/room/x');
assert.equal(withoutCall('/chat/?x=1&call=voice'), '/chat/?x=1');

const hashed = '!Nm-jCFJ2koH0EWUp1O-cQBdALxPqbJYVUnshdvZTtw0';
assert.deepEqual(linkedRoom('?join=!abc:b.local'), { room: '!abc:b.local', via: ['b.local'] });
assert.deepEqual(linkedRoom('?join=!abc:b.local:8448'), { room: '!abc:b.local:8448', via: ['b.local:8448'] });
assert.deepEqual(linkedRoom(`?join=${hashed}&via=b.local`), { room: hashed, via: ['b.local'] });
assert.deepEqual(linkedRoom(`?join=${hashed}`), { room: hashed, via: [] });
assert.equal(linkedRoom('?join=abc:b.local'), null);
assert.equal(linkedRoom('?join=!:b.local'), null);

console.log('chat links: ok');
