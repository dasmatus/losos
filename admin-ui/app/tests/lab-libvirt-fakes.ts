/* Stand-ins for the libvirt helper tests/lab.browser.ts drives: the helper
 * (hello, guests, the two sockets per guest) and libvirt's remote protocol
 * behind its relay socket, with what the page sent kept in `seen`. */

import type { Page, Route } from 'playwright';
import { routeWebSocket, type FakeSocket } from './harness.ts';

declare global {
  interface Window {
    __wsProtocols: [string, string[]][];
  }
}

/* A set of page.route stubs a check installs before it navigates. `authed`
 * asks whether the request carries this tab's key, the way lososd refuses it
 * without one. */
export type RouteStubs = (page: Page, authed: (route: Route) => boolean) => Promise<void>;

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/* libvirt's remote protocol as far as the page's client drives it (program
 * 0x20008086: AUTH_LIST, CONNECT_OPEN, DOMAIN_CREATE_XML, LOOKUP_BY_NAME,
 * OPEN_CONSOLE, RESUME, DESTROY, CONNECT_CLOSE), behind the relay socket.
 * A KVM domain is refused the way a machine without KVM refuses it, so the
 * client's fallback to plain QEMU is walked too. */
/* The shape a lab post from the page carries; the checks read a few fields. */
interface LabPost {
  id: string;
  name: string;
  role: string;
  cmdline: string;
  macs: string[];
}

interface LibvirtSeen {
  posts: LabPost[];
  protocols: unknown[];
  typed: string;
  deleted: string[];
  tickets: number;
  procs: number[];
  xmls: string[];
  nicOpened: boolean;
  uri?: string | null;
  flags?: number;
  name?: string;
}

function fakeLibvirt(ws: FakeSocket, seen: LibvirtSeen) {
  const PROG = 0x20008086;
  const text = new TextEncoder();
  const words = new TextDecoder();
  const cat = (...parts: Uint8Array[]): Uint8Array => {
    const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
    parts.reduce((at, p) => (out.set(p, at), at + p.length), 0);
    return out;
  };
  const view = (b: Uint8Array) => new DataView(b.buffer, b.byteOffset, b.byteLength);
  const u32 = (...v: number[]): Uint8Array => {
    const b = new Uint8Array(4 * v.length);
    v.forEach((x, i) => view(b).setUint32(4 * i, x >>> 0));
    return b;
  };
  const str = (s: string): Uint8Array => {
    const b = text.encode(s);
    return cat(u32(b.length), b, new Uint8Array((4 - (b.length % 4)) % 4));
  };
  const readStr = (p: Uint8Array, off: number): [string, number] => {
    const n = view(p).getUint32(off);
    return [words.decode(p.subarray(off + 4, off + 4 + n)), off + 4 + n + ((4 - (n % 4)) % 4)];
  };
  const packet = (proc: number, type: number, serial: number, status: number, body: Uint8Array = new Uint8Array(0)): Uint8Array =>
    cat(u32(28 + body.length, PROG, 1, proc, type, serial, status), body);
  const dom = (name: string): Uint8Array => cat(str(name), new Uint8Array(16).fill(0xab), u32(1));
  // virNetMessageError: code, domain, message, level, dom, str1..3, int1, int2, net
  const error = (message: string): Uint8Array => cat(u32(1, 10, 1), str(message), u32(2, 0, 0, 0, 0, 0, 0, 0));
  let buf: Uint8Array = new Uint8Array(0);
  let consoleSerial = 0;
  ws.onMessage((m) => {
    buf = cat(buf, typeof m === 'string' ? text.encode(m) : new Uint8Array(m));
    while (buf.length >= 4 && buf.length >= view(buf).getUint32(0)) {
      const p = buf.subarray(0, view(buf).getUint32(0));
      buf = buf.subarray(p.length);
      const v = view(p);
      if (v.getUint32(4) !== PROG) continue;
      const proc = v.getInt32(12);
      const type = v.getUint32(16);
      const serial = v.getUint32(20);
      const body = p.subarray(28);
      if (type === 3) {
        seen.typed += words.decode(body);
        continue;
      }
      seen.procs.push(proc);
      let ret: Uint8Array = new Uint8Array(0);
      if (proc === 66) ret = u32(1, 0); // AUTH_LIST: none
      if (proc === 1) seen.uri = view(body).getUint32(0) ? readStr(body, 4)[0] : null;
      if (proc === 10) {
        const [xml, off] = readStr(body, 0);
        seen.xmls.push(xml);
        seen.flags = view(body).getUint32(off);
        if (xml.startsWith("<domain type='kvm'>")) {
          ws.send(packet(proc, 1, serial, 1, error("unsupported configuration: domain type 'kvm' is not available here")));
          continue;
        }
        seen.name = /<name>([^<]*)<\/name>/.exec(xml)![1]!;
        ret = dom(seen.name);
      }
      if (proc === 23) ret = dom(readStr(body, 0)[0]);
      if (proc === 201) consoleSerial = serial;
      ws.send(packet(proc, 1, serial, 0, ret));
      if (proc === 28) ws.send(packet(201, 3, consoleSerial, 2, text.encode('Welcome to the LosOS stand-in\r\n\x1b[32mmattbox is ready\x1b[0m\r\n# ')));
    }
  });
}

/* A fake helper: hello, guests, and the two sockets per guest. `refuse`
 * makes POST /guests answer as libvirt refusing the domain. `virsh: false`
 * is a helper whose virsh is missing, and `virt` adds the relay path: the
 * ticket, the relay socket (fakeLibvirt) and the page guest's NIC socket. */
export function fakeHelper({ refuse = false, gear = false, virsh = true, virt = false }: { refuse?: boolean; gear?: boolean; virsh?: boolean; virt?: boolean } = {}) {
  const seen: LibvirtSeen = { posts: [], protocols: [], typed: '', deleted: [], tickets: 0, procs: [], xmls: [], nicOpened: false };
  const routes: RouteStubs = async (page, authed) => {
    const hello = virsh
      ? { available: true, virsh: true, domainType: 'kvm', label: 'KVM via libvirt', reason: null }
      : { available: false, virsh: false, domainType: 'qemu', label: 'QEMU via libvirt (no KVM)', reason: 'libvirt did not answer: virsh: No such file or directory' };
    await page.route('**/api/lab/hello', (route) =>
      authed(route)
        ? json(route, 200, {
            ...hello,
            images: { kernel: true, rootfs: true, gear, dir: '/srv/lab guest' },
            maxGuests: 8,
            memoryMiB: 96,
            ...(virt ? { virt: { available: true, socket: '/run/libvirt/virtqemud-sock', reason: null } } : {}),
          })
        : json(route, 401, {}),
    );
    if (virt) {
      await page.route('**/api/lab/virt-ticket', (route) => {
        if (!authed(route) || route.request().method() !== 'POST') return json(route, 401, {});
        seen.tickets++;
        return json(route, 200, {
          ticket: 'aa'.repeat(16),
          expiresIn: 30,
          uri: 'qemu:///system?socket=/run/libvirt/virtqemud-sock',
          nic: { guest: 'virt-c0ffee', domain: 'losos-lab-virt-c0ffee', ticket: '11ff', helperPort: 40001, qemuPort: 40002 },
        });
      });
      await routeWebSocket(page, /\/api\/lab\/virt$/, (ws) => fakeLibvirt(ws, seen));
    }
    await page.route('**/api/lab/guests', (route) => {
      if (!authed(route)) return json(route, 401, {});
      seen.posts.push(route.request().postDataJSON());
      return refuse
        ? json(route, 502, { error: 'libvirt refused the guest: no KVM here' })
        : json(route, 201, { guest: 'd1-abc123', domain: 'losos-lab-d1-abc123', ticket: '00ff', nics: 1, label: 'KVM via libvirt' });
    });
    await page.route('**/api/lab/guests/*', (route) => {
      seen.deleted.push(route.request().method() + ' ' + new URL(route.request().url()).pathname);
      return json(route, 200, {});
    });
    await routeWebSocket(page, /\/api\/lab\/ws\//, (ws) => {
      if (ws.url().endsWith('/console')) {
        ws.send(new TextEncoder().encode('Welcome to the LosOS stand-in\r\n\x1b[32mmattbox is ready\x1b[0m\r\n# '));
        ws.onMessage((m) => {
          seen.typed += typeof m === 'string' ? m : new TextDecoder().decode(m);
        });
      }
    });
    // after routeWebSocket, whose own init script replaces WebSocket too, so
    // the URL recorded here is the one the page asked for
    await page.addInitScript(() => {
      const WS = window.WebSocket;
      window.__wsProtocols = [];
      window.WebSocket = class extends WS {
        constructor(url: string | URL, protocols?: string | string[]) {
          window.__wsProtocols.push([String(url), ([] as string[]).concat(protocols ?? [])]);
          super(url, protocols);
        }
      } as typeof window.WebSocket;
    });
  };
  return { seen, routes };
}
