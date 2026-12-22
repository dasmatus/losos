import { ClientEvent, EventType, KnownMembership, type MatrixClient, type Room } from "matrix-js-sdk";
import type { ToDevicePayload } from "matrix-js-sdk/lib/models/ToDeviceMessage";
import type { ReceivedToDeviceMessage } from "matrix-js-sdk/lib/sync-accumulator";
import type { KeyChannel, KeyMessage } from "@/calls/session";
import { RTC_APPLICATION, RTC_SLOT } from "./rtc";

const joinedUsers = (room: Room): string[] =>
  room
    .getMembers()
    .filter((m) => m.membership === KnownMembership.Join)
    .map((m) => m.userId);

/* The sender keys, as MatrixRTC's `m.per_member` keys (MSC4143): an
 * Olm-encrypted to-device message per device. A key goes only to a device
 * the SFU put in the call whose person is in the room; a key is taken only
 * when Olm says which
 * device sent it and the message names that same member. What the SFU
 * needs on top (the call, the sender's place in it, and the guests' invite
 * secrets) rides under `org.losos.call`. */
interface WireKey {
  room_id: string;
  member_id: string;
  media_key: { index: number; key: string };
  /* The same again, as matrix-js-sdk sends and reads it. */
  keys: { index: number; key: string };
  member: { id: string; claimed_device_id: string };
  session: { application: string; call_id: string; scope: "m.room" };
  sent_ts: number;
  [RTC_APPLICATION]: { call: string; pid: number; guests?: string[] };
}

/** How long a key waits for a device that signed in moments ago to reach
 *  the device list, which follows a sync behind, and for its membership. */
enum DeviceWait {
  Ms = 20_000,
}

export const memberId = (user: string, device: string): string => `${user}:${device}`;
const unpadded = (b64: string): string => b64.replace(/=+$/, "");

export function olmKeys(client: MatrixClient, roomId: string): KeyChannel {
  const me = client.getSafeUserId();
  const myDevice = client.getDeviceId() ?? "";
  return {
    async send(to, msg) {
      const crypto = client.getCrypto();
      if (crypto === undefined) return;
      const room = client.getRoom(roomId);
      if (room === null) return;
      const inRoom = new Set(joinedUsers(room));
      const devices = to.filter((d) => inRoom.has(d.user)).map((d) => ({ userId: d.user, deviceId: d.device }));
      if (devices.length === 0) return;
      const users = [...new Set(devices.map((d) => d.userId))];
      // Someone who has just signed in on a new device joins the call
      // before that device is in the list; give it a few syncs. The SFU's
      // list decides who is in the call: a membership can reach this page
      // later than the person does.
      for (const until = Date.now() + DeviceWait.Ms; Date.now() < until; ) {
        const known = await crypto.getUserDeviceInfo(users);
        if (devices.every((d) => known.get(d.userId)?.has(d.deviceId) === true)) break;
        await new Promise((resolve) => setTimeout(resolve, 1000));
      }
      const key = { index: msg.index, key: unpadded(msg.key) };
      const content: WireKey = {
        room_id: roomId,
        member_id: memberId(me, myDevice),
        media_key: key,
        keys: key,
        member: { id: memberId(me, myDevice), claimed_device_id: myDevice },
        session: { application: RTC_APPLICATION, call_id: RTC_SLOT.id, scope: "m.room" },
        sent_ts: Date.now(),
        [RTC_APPLICATION]: { call: msg.call, pid: msg.pid, ...(msg.guests !== undefined ? { guests: msg.guests } : {}) },
      };
      await client.encryptAndSendToDevice(EventType.CallEncryptionKeysPrefix, devices, content as unknown as ToDevicePayload);
    },
    subscribe(handler) {
      const on = ({ message, encryptionInfo }: ReceivedToDeviceMessage): void => {
        // A key that came in the clear is dropped, as MSC4143 asks.
        if (message.type !== EventType.CallEncryptionKeysPrefix || encryptionInfo === null) return;
        const device = encryptionInfo.senderDevice;
        if (device === undefined || encryptionInfo.sender !== message.sender) return;
        // Keys and guest secrets come only from the room's own people: a
        // device the SFU let in who left the room, or never joined it,
        // hands this call nothing.
        const room = client.getRoom(roomId);
        if (room === null || !joinedUsers(room).includes(encryptionInfo.sender)) return;
        const content = message.content as Partial<WireKey>;
        const ours = content[RTC_APPLICATION];
        const key = content.media_key;
        if (content.room_id !== roomId || typeof ours !== "object" || ours === null || typeof key !== "object" || key === null) return;
        // The member the message names must be the device Olm says sent it.
        if (content.member_id !== memberId(encryptionInfo.sender, device)) return;
        if (typeof key.key !== "string" || !Number.isInteger(key.index) || key.index < 0 || key.index > 255) return;
        handler(
          { user: encryptionInfo.sender, device },
          {
            call: ours.call,
            pid: ours.pid,
            index: key.index,
            key: key.key.padEnd(Math.ceil(key.key.length / 4) * 4, "="),
            ...(Array.isArray(ours.guests) ? { guests: ours.guests } : {}),
          } as KeyMessage,
        );
      };
      client.on(ClientEvent.ReceivedToDeviceMessage, on);
      return () => {
        client.off(ClientEvent.ReceivedToDeviceMessage, on);
      };
    },
  };
}
