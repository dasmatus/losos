// The DHCP server of the demos' virtual LAN, QEMU's multicast socket on
// loopback. Nothing else there gives out addresses: the edge image and the
// boxes only ask for one. It answers DHCP and no other traffic, and names no
// router, so the LAN leads nowhere. The bootstrap.ts scripts, which are piped
// from curl, put this file beside their stage two.
import { createSocket } from "node:dgram";

// The Ethernet frame that answers `ask`, or null when it is no DHCP request.
// The address is 10.77.0.X with X the fifth byte of the VM's MAC, so there is
// no lease to remember.
export function dhcpReply(ask: Buffer): Buffer | null {
  const udp = 14 + (ask[14] & 15) * 4, dhcp = udp + 8;
  if (ask.length < dhcp + 240 || ask.readUInt16BE(12) !== 0x0800 || ask[23] !== 17 || ask.readUInt16BE(udp + 2) !== 67 || ask[dhcp] !== 1) return null;
  let kind = 0;
  for (let i = dhcp + 240; i + 2 < ask.length && ask[i] !== 255; i += ask[i] === 0 ? 1 : 2 + ask[i + 1]) if (ask[i] === 53) kind = ask[i + 2];
  if (kind !== 1 && kind !== 3) return null;
  const server = [10, 77, 0, 1], out = Buffer.alloc(14 + 20 + 8 + 300), at = 42;
  out.set([255, 255, 255, 255, 255, 255, 0x52, 0x54, 0, 0x4d, 0, 1, 8, 0, 0x45, 0, 1, 72, 0, 0, 0, 0, 64, 17, 0, 0, ...server, 255, 255, 255, 255, 0, 67, 0, 68, 1, 52]);
  let sum = 0;
  for (let i = 14; i < 34; i += 2) sum += out.readUInt16BE(i);
  out.writeUInt16BE(~((sum & 0xffff) + (sum >>> 16)) & 0xffff, 24);
  out.set([2, 1, 6, 0, ...ask.subarray(dhcp + 4, dhcp + 8), 0, 0, 0x80, 0, 0, 0, 0, 0, 10, 77, 0, ask[dhcp + 32], ...server], at);
  out.set(ask.subarray(dhcp + 28, dhcp + 44), at + 28);
  out.set([99, 130, 83, 99, 53, 1, kind === 1 ? 2 : 5, 54, 4, ...server, 51, 4, 0, 1, 81, 128, 1, 4, 255, 255, 255, 0, 255], at + 236);
  return out;
}

export function serveDhcp(port: number): void {
  const lan = createSocket({ type: "udp4", reuseAddr: true });
  lan.on("message", (frame) => { const answer = dhcpReply(frame); if (answer) lan.send(answer, port, "230.0.0.1"); });
  lan.bind(port, "230.0.0.1", () => { lan.addMembership("230.0.0.1", "127.0.0.1"); lan.setMulticastInterface("127.0.0.1"); });
}

if (import.meta.main) serveDhcp(Number(process.argv[2]));
