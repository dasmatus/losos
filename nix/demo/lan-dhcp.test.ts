import { expect, test } from "bun:test";
import { dhcpReply } from "./lan-dhcp.ts";

function ask(kind: number, port = 67): Buffer {
  const frame = Buffer.alloc(14 + 20 + 8 + 300);
  frame.set([0x52, 0x54, 0, 0xb0, 0x12, 1], 6);
  frame.set([8, 0, 0x45], 12);
  frame[23] = 17;
  frame.writeUInt16BE(port, 36);
  frame.set([1, 1, 6, 0, 1, 2, 3, 4], 42);
  frame.set([0x52, 0x54, 0, 0xb0, 0x12, 1], 42 + 28);
  frame.set([99, 130, 83, 99, 0, 53, 1, kind, 255], 42 + 236);
  return frame;
}

test("a VM is offered, then given, the address its MAC names", () => {
  for (const [kind, answer] of [[1, 2], [3, 5]]) {
    const reply = dhcpReply(ask(kind))!;
    expect([...reply.subarray(42 + 4, 42 + 8)]).toEqual([1, 2, 3, 4]);
    expect([...reply.subarray(42 + 16, 42 + 20)]).toEqual([10, 77, 0, 0x12]);
    expect(reply[42 + 242]).toBe(answer);
  }
});

test("no router is named, and nothing but a request is answered", () => {
  const reply = dhcpReply(ask(1))!;
  expect([...reply.subarray(42 + 240, 42 + 264)]).toEqual([53, 1, 2, 54, 4, 10, 77, 0, 1, 51, 4, 0, 1, 81, 128, 1, 4, 255, 255, 255, 0, 255, 0, 0]);
  expect(dhcpReply(reply)).toBeNull();
  expect(dhcpReply(ask(8))).toBeNull();
  expect(dhcpReply(ask(1, 5353))).toBeNull();
  expect(dhcpReply(Buffer.alloc(20))).toBeNull();
});
