#!/usr/bin/env python3
"""Probe the CTAP HID transport directly through /dev/hidrawN.

This bypasses libfido2 so the transport can be tested on its own. It sends
CTAPHID_INIT, CTAPHID_PING and a CTAP2 getInfo request, then prints the raw
responses.

The device must already be bound to usbhid. Find the node with:

    fido2-token -L

Usage:

    python3 tools/fido2-hid-probe.py /dev/hidraw0

Only the CTAP HID framing and the getInfo status byte are checked here; the
CBOR body is printed as hex.
"""

import argparse
import os
import select
import struct
import sys

PACKET = 64
BROADCAST_CID = 0xFFFFFFFF

CMD_PING = 0x01
CMD_INIT = 0x06
CMD_CBOR = 0x10

CAP_WINK = 0x01
CAP_CBOR = 0x04
CAP_NMSG = 0x08

INIT_HEADER = 7
CONT_HEADER = 5


def send(fd, cid, cmd, data):
    # Linux hidraw expects a leading report ID byte on write. This device uses
    # unnumbered reports, so the byte is 0x00 and the CTAPHID packet follows.
    # libfido2 and python-fido2 do the same thing.
    first = struct.pack(">IBH", cid, 0x80 | cmd, len(data)) + data
    os.write(fd, b"\x00" + first[:PACKET].ljust(PACKET, b"\0"))

    offset = PACKET - INIT_HEADER
    seq = 0
    while offset < len(data):
        chunk = data[offset : offset + PACKET - CONT_HEADER]
        packet = struct.pack(">IB", cid, seq) + chunk
        os.write(fd, b"\x00" + packet.ljust(PACKET, b"\0"))
        offset += PACKET - CONT_HEADER
        seq = (seq + 1) & 0x7F


def recv_packet(fd, timeout):
    ready, _, _ = select.select([fd], [], [], timeout)
    if not ready:
        raise TimeoutError("no HID report within %.1f s" % timeout)
    return os.read(fd, PACKET)


def recv_message(fd, timeout):
    first = recv_packet(fd, timeout)
    cid, command, bcnt = struct.unpack_from(">IBH", first)
    if not command & 0x80:
        raise ValueError("response did not start with an initialization packet")

    cmd = command & 0x7F
    payload = bytearray(first[INIT_HEADER:])
    expected_seq = 0

    while len(payload) < bcnt:
        cont = recv_packet(fd, timeout)
        if struct.unpack_from(">I", cont)[0] != cid:
            raise ValueError("continuation packet on a different channel")
        seq = cont[4] & 0x7F
        if seq != expected_seq:
            raise ValueError("expected sequence %d, got %d" % (expected_seq, seq))
        payload.extend(cont[CONT_HEADER:])
        expected_seq = (expected_seq + 1) & 0x7F

    return cid, cmd, bytes(payload[:bcnt])


def describe_caps(caps):
    names = []
    if caps & CAP_WINK:
        names.append("wink")
    if caps & CAP_CBOR:
        names.append("cbor")
    if caps & CAP_NMSG:
        names.append("nmsg")
    return ", ".join(names) if names else "none"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("device", nargs="?", default="/dev/hidraw0")
    parser.add_argument("--timeout", type=float, default=3.0)
    parser.add_argument("--ping", default="hwkey-ping")
    args = parser.parse_args()

    fd = os.open(args.device, os.O_RDWR)
    try:
        nonce = os.urandom(8)
        send(fd, BROADCAST_CID, CMD_INIT, nonce)
        cid, cmd, payload = recv_message(fd, args.timeout)

        if cmd != CMD_INIT or len(payload) != 17:
            raise ValueError(
                "bad INIT response: cmd=0x%02x len=%d" % (cmd, len(payload))
            )
        if payload[:8] != nonce:
            raise ValueError("INIT response echoed the wrong nonce")

        channel = struct.unpack_from(">I", payload, 8)[0]
        proto, major, minor, build = payload[12:16]
        caps = payload[16]
        print(
            "INIT: channel=0x%08x proto=%d version=%d.%d.%d caps=0x%02x (%s)"
            % (channel, proto, major, minor, build, caps, describe_caps(caps))
        )

        send(fd, channel, CMD_PING, args.ping.encode())
        _, cmd, payload = recv_message(fd, args.timeout)
        if cmd != CMD_PING or payload != args.ping.encode():
            raise ValueError("PING failed: cmd=0x%02x payload=%r" % (cmd, payload))
        print("PING: %r echoed" % payload.decode(errors="replace"))

        send(fd, channel, CMD_CBOR, bytes([0x04]))  # authenticatorGetInfo
        _, cmd, payload = recv_message(fd, args.timeout)
        if cmd != CMD_CBOR:
            raise ValueError(
                "getInfo returned cmd=0x%02x, expected 0x%02x" % (cmd, CMD_CBOR)
            )
        if not payload:
            raise ValueError("getInfo response is empty")
        print("GETINFO: %d bytes, status=0x%02x" % (len(payload), payload[0]))
        print(payload[1:].hex())
        if payload[0] != 0x00:
            print("getInfo failed; see the CBOR status code above", file=sys.stderr)
            return 1
    finally:
        os.close(fd)

    return 0


if __name__ == "__main__":
    sys.exit(main())
