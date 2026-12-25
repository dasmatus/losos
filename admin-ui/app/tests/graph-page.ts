/* The half of graph-bridge.ts that runs in the page: it stands before
 * window.fetch and answers what is posted to a GraphQL endpoint. Playwright
 * sends the function as text, so everything it uses is inside it. */

import type { BridgeArea, BridgeMember } from './graph-bridge.ts';

interface Pick {
  name: string;
  as: string;
  /** Argument names, each with the variable it takes. */
  given: Record<string, string>;
  inside: Pick[];
}

export function answerInPage(areas: BridgeArea[]): void {
  const real = window.fetch.bind(window);

  /** The fields a document asks for. Its arguments are all variables. */
  function picksOf(document: string): Pick[] {
    const words = document.match(/[_A-Za-z]\w*|[{}():$!=[\]]/g) ?? [];
    let at = words.indexOf('{', words[1] !== undefined && words[2] === '(' ? words.indexOf(')') : 0);
    const read = (): Pick[] => {
      const picks: Pick[] = [];
      at++;
      while (words[at] !== '}') {
        const as = words[at++] as string;
        const pick: Pick = { name: as, as, given: {}, inside: [] };
        if (words[at] === ':') {
          pick.name = words[at + 1] as string;
          at += 2;
        }
        if (words[at] === '(') {
          for (at++; words[at] !== ')'; at += 4) pick.given[words[at] as string] = words[at + 3] as string;
          at++;
        }
        if (words[at] === '{') pick.inside = read();
        picks.push(pick);
      }
      at++;
      return picks;
    };
    return read();
  }

  /** What `picks` leave of a route's answer. A field the schema says is
   *  always there and the stub left out stays out. */
  function picked(area: BridgeArea, type: string, value: unknown, picks: Pick[]): unknown {
    const members = area.types[type];
    if (members === undefined || value === null || typeof value !== 'object') return value;
    if (Array.isArray(value)) return value.map((item) => picked(area, type, item, picks));
    const kept: Record<string, unknown> = {};
    for (const { name, as, inside } of picks) {
      const member = members[name];
      const held = (value as Record<string, unknown>)[name];
      if (member === undefined) throw new Error(`the schema's ${type} has no ${name}`);
      if (held !== undefined || !member.required) kept[as] = picked(area, member.type, held ?? null, inside);
    }
    return kept;
  }

  function jsonOf(text: string): unknown {
    try {
      return JSON.parse(text);
    } catch {
      return undefined;
    }
  }

  /** Throws where the box would refuse what a page gives it. */
  function check(area: BridgeArea, member: BridgeMember, value: unknown, at: string): void {
    if (value === undefined || value === null) {
      if (member.required) throw new Error(`the schema wants ${at}`);
      return;
    }
    if (member.list) {
      if (!Array.isArray(value)) throw new Error(`the schema wants a list for ${at}`);
      for (const item of value) check(area, { ...member, list: false }, item, at);
      return;
    }
    const members = area.types[member.type];
    if (members !== undefined) {
      const held = value as Record<string, unknown>;
      for (const name of Object.keys(held)) {
        if (members[name] === undefined && held[name] !== undefined) throw new Error(`the schema's ${member.type} has no ${name}`);
      }
      for (const [name, inner] of Object.entries(members)) check(area, inner, held[name], `${at}.${name}`);
      return;
    }
    const wanted = { String: 'string', ID: 'string', Boolean: 'boolean', Int: 'number', Float: 'number' }[member.type];
    const fits = wanted === undefined || typeof value === wanted;
    if (!fits || (member.type === 'Int' && !Number.isInteger(value))) throw new Error(`the schema wants ${member.type} for ${at}`);
  }

  /** The request a field's arguments make of its route. */
  function requestOf(area: BridgeArea, pick: Pick, variables: Record<string, unknown>, sent: RequestInit): [string, RequestInit] {
    const root = area.roots[pick.name];
    if (root === undefined) throw new Error(`the schema has no field ${pick.name}`);
    for (const [name, member] of Object.entries(root.given)) check(area, member, variables[pick.given[name] ?? ''], `${pick.name}.${name}`);
    const headers = new Headers(sent.headers);
    headers.delete('Content-Type');
    const init: RequestInit = { ...sent, method: root.method, headers };
    delete init.body;
    let path = root.path;
    const query = new URLSearchParams();
    for (const [name, variable] of Object.entries(pick.given)) {
      const value = variables[variable];
      if (value === undefined || value === null) continue;
      const tail = `{${name}:.*}`;
      if (path.includes(`{${name}}`)) path = path.replace(`{${name}}`, encodeURIComponent(String(value)));
      else if (path.includes(tail)) path = path.replace(tail, String(value).split('/').map(encodeURIComponent).join('/'));
      else if (root.method === 'GET' || !['input', 'text'].includes(name)) query.set(name, String(value));
      else {
        headers.set('Content-Type', name === 'text' ? 'text/plain' : 'application/json');
        init.body = name === 'text' ? String(value) : JSON.stringify(value);
      }
    }
    const asked = query.toString();
    return [`${area.base}${path}${asked === '' ? '' : `?${asked}`}`, init];
  }

  async function answer(area: BridgeArea, before: string, sent: RequestInit): Promise<Response> {
    const { query, variables = {} } = JSON.parse(String(sent.body)) as { query: string; variables?: Record<string, unknown> };
    const data: Record<string, unknown> = {};
    const errors: unknown[] = [];
    for (const pick of picksOf(query)) {
      const [path, init] = requestOf(area, pick, variables, sent);
      const response = await real(before + path, init);
      // An answer that went well and says nothing is `true`, and a text is a
      // string. A page is nginx's, not the route's.
      const said = await response.clone().text();
      const plain = response.ok && (response.headers.get('content-type') ?? '').startsWith('text/') && !said.startsWith('<');
      const body: unknown = said === '' && response.ok ? true : (jsonOf(said) ?? (plain ? said : undefined));
      // Nobody signed in, or nginx answering for a service that is down.
      if (response.status === 401 || body === undefined) return response;
      if (response.ok) {
        data[pick.as] = picked(area, area.roots[pick.name]?.type ?? '', body, pick.inside);
        continue;
      }
      const { error, ...details } = body as Record<string, unknown>;
      const reason = error ?? details['message'];
      const message = typeof reason === 'string' && reason !== '' ? reason : `HTTP ${response.status}`;
      errors.push({ message, path: [pick.as], extensions: { ...details, status: response.status } });
    }
    return Response.json(errors.length === 0 ? { data } : { data: null, errors });
  }

  window.fetch = Object.assign(
    async (input: RequestInfo | URL, init?: RequestInit): Promise<Response> => {
      const { pathname, searchParams } = new URL(input instanceof Request ? input.url : input, location.href);
      const [area] = areas
        .filter(({ endpoint }) => pathname.endsWith(endpoint))
        .sort((one, other) => other.endpoint.length - one.endpoint.length);
      if (area === undefined) return real(input, init);
      // A question sent as a GET carries its document in the address.
      const query = searchParams.get('query');
      const asked = query === null ? null : JSON.stringify({ query, variables: JSON.parse(searchParams.get('variables') ?? '{}') });
      const body = init?.body ?? asked;
      if (body === null) return real(input, init);
      return answer(area, pathname.slice(0, -area.endpoint.length), { ...init, body });
    },
    window.fetch,
  );
}
