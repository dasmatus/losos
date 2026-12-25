/* The SFU (losos-calls) on free ports with nginx's part in front of it, for
 * the browser checks that run a real call: tests/calls.browser.ts,
 * tests/voice-changer.browser.mjs and tests/fixtures/voice/{agent,assistant}-call.mjs.
 *
 * nginx in front of the SFU is as modules/calls.nix has it: it names the
 * person LosOS Login signed in as Remote-User and drops any the client sent.
 * Here a path `/as/<name>/` stands in for that sign-in. */

interface SocketData {
  url: string;
  headers: Headers;
  protocols?: string[];
  /* Set when the upstream socket opens; queued until then. */
  up?: WebSocket;
  queue?: (string | ArrayBuffer)[];
}

/* The Matrix access token a check's page holds for `name`: the stand-in
 * homeserver below knows each as that person's. */
export const matrixToken = (name: string): string => `token-${name}`;

/* The box's homeserver as the SFU asks it before a call starts: whose token
 * this is, and who has joined the room, for a member only. `rooms` maps a
 * room to the names joined to it. */
function startHomeserver(server: string, rooms: Record<string, string[]>) {
  return Bun.serve({
    hostname: '127.0.0.1',
    port: 0,
    fetch(req) {
      const name = /^Bearer token-([a-z0-9._-]+)$/.exec(req.headers.get('authorization') ?? '')?.[1];
      if (name === undefined) return Response.json({ errcode: 'M_UNKNOWN_TOKEN' }, { status: 401 });
      const me = `@${name}:${server}`;
      const path = new URL(req.url).pathname;
      if (path === '/_matrix/client/v3/account/whoami') return Response.json({ user_id: me });
      const room = /^\/_matrix\/client\/v3\/rooms\/([^/]+)\/joined_members$/.exec(path)?.[1];
      const joined = room === undefined ? undefined : rooms[decodeURIComponent(room)];
      if (joined === undefined || !joined.includes(name)) return Response.json({ errcode: 'M_FORBIDDEN' }, { status: 403 });
      return Response.json({ joined: Object.fromEntries(joined.map((n) => [`@${n}:${server}`, {}])) });
    },
  });
}

/** What the SFU answered to one mutation: the HTTP status, or the refused
 *  field's own, with the field's value or the refusal's word as `error`. */
export interface Answered {
  status: number;
  body: { call?: string; created?: boolean; url?: string; error?: string };
}

/** Send one mutation to `api`, the address of a person's calls API. */
export async function mutate(api: string, field: string, type: string, asks: string, input: object): Promise<Answered> {
  const response = await fetch(`${api}/graphql`, {
    method: 'POST', keepalive: false, // ffmpeg blocks this process until a kept connection has expired
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ query: `mutation($input: ${type}!) { ${field}(input: $input) { ${asks} } }`, variables: { input } }),
  });
  const answer = await response.json();
  const [refused] = answer.errors ?? [];
  if (refused !== undefined) return { status: refused.extensions.status, body: { error: refused.message } };
  return { status: response.status, body: answer.data?.[field] ?? answer };
}

/** Start `room`'s call as the person whose Matrix token this is. */
export const startCall = (api: string, input: { room: string; token: string; video: boolean }): Promise<Answered> =>
  mutate(api, 'startCall', 'StartCallInput', 'call created', input);

export async function startFront({
  bin: BIN,
  address: ADDRESS,
  serverName: SERVER,
  tmp: TMP,
  registrar,
  rooms = {},
}: {
  bin: string;
  address: string;
  serverName: string;
  tmp: string;
  registrar?: string;
  rooms?: Record<string, string[]>;
}) {
  const homeserver = startHomeserver(SERVER, rooms);
  // The checks stop the SFU and nginx by hand; this one never holds the
  // run open after them.
  homeserver.unref();
  // The SFU, on a free port of its own.
  const probe = Bun.serve({ hostname: '127.0.0.1', port: 0, fetch: () => new Response() });
  const sfuPort = probe.port;
  probe.stop(true);
  const udpPort = 20000 + Math.floor(Math.random() * 20000);
  const tap = `${TMP}/losos-calls-tap-${crypto.randomUUID()}`;
  await Bun.$`mkdir -p ${tap}`;
  const relayToken = `${TMP}/losos-calls-edge-${crypto.randomUUID()}/token`;
  await Bun.write(relayToken, 'box-token\n');
  const sfu = Bun.spawn(
    [BIN, '--listen', `127.0.0.1:${sfuPort}`, '--udp-port', String(udpPort), '--address', ADDRESS, '--server-name', SERVER, '--homeserver', `127.0.0.1:${homeserver.port}`, '--tap', tap, '--ffmpeg', Bun.env.LOSOS_FFMPEG ?? 'ffmpeg', ...(registrar ? ['--registrar', registrar, '--relay-id', 'box-1', '--relay-token-file', relayToken] : [])],
    { stdio: ['ignore', 'inherit', 'inherit'] },
  );
  for (let i = 0; ; i++) {
    try {
      const url = `http://127.0.0.1:${sfuPort}/calls/api/graphql?query=${encodeURIComponent('{ calls { ready } }')}`;
      if ((await fetch(url, { headers: { 'Remote-User': 'anyone' } })).ok) break;
    } catch {}
    if (i > 100) throw new Error('losos-calls did not start');
    await new Promise((r) => setTimeout(r, 100));
  }

  /* nginx in front of the SFU, as modules/calls.nix has it: it names the
   * person LosOS Login signed in as Remote-User and drops any the client sent.
   * Here a path `/as/<name>/` stands in for that sign-in; anything else, a
   * guest's socket among it, reaches the SFU with nobody named. A socket is
   * passed on message by message, the way nginx passes its frames. */
  const forward = (req: Request) => {
    const url = new URL(req.url);
    const m = /^\/as\/([^/]+)(\/.*)$/.exec(url.pathname);
    const headers = new Headers(req.headers);
    headers.delete('remote-user');
    if (m) headers.set('remote-user', decodeURIComponent(m[1]!));
    return { path: (m ? m[2]! : url.pathname) + url.search, headers };
  };
  const nginx = Bun.serve<SocketData>({
    hostname: '127.0.0.1',
    port: 0,
    async fetch(req, server: Bun.Server<SocketData>) {
      const { path, headers } = forward(req);
      if (req.headers.get('upgrade')?.toLowerCase() === 'websocket') {
        for (const h of ['upgrade', 'connection', 'sec-websocket-key', 'sec-websocket-version', 'sec-websocket-extensions', 'host']) headers.delete(h);
        const protocols = req.headers.get('sec-websocket-protocol')?.split(',').map((p) => p.trim());
        headers.delete('sec-websocket-protocol');
        return server.upgrade(req, { data: { url: `ws://127.0.0.1:${sfuPort}${path}`, headers, protocols } })
          ? undefined
          : new Response('upgrade failed', { status: 400 });
      }
      headers.delete('host');
      try {
        return await fetch(`http://127.0.0.1:${sfuPort}${path}`, {
          method: req.method,
          headers,
          body: ['GET', 'HEAD'].includes(req.method) ? undefined : await req.arrayBuffer(),
          redirect: 'manual',
        });
      } catch {
        return new Response('bad gateway', { status: 502 });
      }
    },
    websocket: {
      open(ws) {
        const { headers, protocols } = ws.data;
        // The DOM lib's WebSocket only knows its second argument as the
        // protocols list, and Bun additionally takes connection headers here
        // (the check pages sign in through the `/as/<name>/` path saying who
        // they are). One cast buys both over the DOM lib's narrower shape.
        const up = new WebSocket(ws.data.url, { headers, protocols } as unknown as string[]);
        up.binaryType = 'arraybuffer';
        ws.data.up = up;
        ws.data.queue = [];
        up.onopen = () => {
          for (const m of ws.data.queue?.splice(0) ?? []) up.send(m);
        };
        up.onmessage = (e) => ws.send(e.data);
        up.onclose = (e) => ws.close(e.code === 1005 ? 1000 : e.code, e.reason);
        up.onerror = () => ws.close(1011);
      },
      message(ws, m) {
        const up = ws.data.up;
        if (up && up.readyState === WebSocket.OPEN) up.send(m);
        else ws.data.queue?.push(m as string | ArrayBuffer);
      },
      close(ws) {
        ws.data.up?.close();
      },
    },
  });
  const front = `127.0.0.1:${nginx.port}`;
  const api = (name: string | null) => `http://${front}${name ? `/as/${name}` : ''}/calls/api`;
  return {
    sfu,
    tap,
    nginx,
    front,
    api,
    stop() {
      sfu.kill();
      nginx.stop(true);
      homeserver.stop(true);
    },
  };
}
