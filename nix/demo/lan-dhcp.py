#!/usr/bin/env python3
# The DHCP server of the demos' virtual LAN, QEMU's multicast socket on
# loopback. Nothing else there gives out addresses. It answers DHCP and no
# other traffic, and names no router, so the LAN leads nowhere.
import socket
import sys


def dhcp_reply(ask: bytes) -> bytes | None:
    udp = 14 + (ask[14] & 15) * 4
    dhcp = udp + 8
    if len(ask) < dhcp + 240 or int.from_bytes(ask[12:14], "big") != 0x0800 or ask[23] != 17 or int.from_bytes(ask[udp + 2:udp + 4], "big") != 67 or ask[dhcp] != 1:
        return None
    kind = 0
    i = dhcp + 240
    while i + 2 < len(ask) and ask[i] != 255:
        if ask[i] == 0:
            i += 1
            continue
        if ask[i] == 53:
            kind = ask[i + 2]
        i += 2 + ask[i + 1]
    if kind not in (1, 3):
        return None
    server = bytes([10, 77, 0, 1])
    out = bytearray(14 + 20 + 8 + 300)
    out[0:42] = bytes([255, 255, 255, 255, 255, 255, 0x52, 0x54, 0, 0x4D, 0, 1, 8, 0, 0x45, 0, 1, 72, 0, 0, 0, 0, 64, 17, 0, 0, *server, 255, 255, 255, 255, 0, 67, 0, 68, 1, 52])
    s = 0
    for j in range(14, 34, 2):
        s += int.from_bytes(out[j:j + 2], "big")
    out[24:26] = (~((s & 0xFFFF) + (s >> 16)) & 0xFFFF).to_bytes(2, "big")
    at = 42
    out[at:at + 4] = bytes([2, 1, 6, 0])
    out[at + 4:at + 8] = ask[dhcp + 4:dhcp + 8]
    out[at + 8:at + 10] = bytes([0, 0])
    out[at + 10:at + 12] = bytes([0x80, 0])
    out[at + 12:at + 16] = bytes([0, 0, 0, 0])
    out[at + 16:at + 20] = bytes([10, 77, 0, ask[dhcp + 32]])
    out[at + 20:at + 24] = server
    out[at + 28:at + 44] = ask[dhcp + 28:dhcp + 44]
    out[at + 236:at + 260] = bytes([99, 130, 83, 99, 53, 1, 2 if kind == 1 else 5, 54, 4, *server, 51, 4, 0, 1, 81, 128, 1, 4, 255, 255, 255, 0, 255])
    return bytes(out)


def serve_dhcp(port: int) -> None:
    lan = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    lan.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    lan.bind(("230.0.0.1", port))
    lan.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, socket.inet_aton("230.0.0.1") + socket.inet_aton("127.0.0.1"))
    lan.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF, socket.inet_aton("127.0.0.1"))
    while True:
        frame, _ = lan.recvfrom(65535)
        answer = dhcp_reply(frame)
        if answer:
            lan.sendto(answer, ("230.0.0.1", port))


if __name__ == "__main__":
    serve_dhcp(int(sys.argv[1]))
