//! CTAP HID transport framing: FIDO2 messages over a USB HID interface.
//!
//! The wire format is fixed at 64-byte reports. Each report starts with a
//! 4-byte channel ID followed by a command byte or a continuation sequence
//! number:
//!
//! ```text
//! initialization packet:  CID(4) | 0x80|CMD | BCNT(2) | payload (57 max)
//! continuation packet:    CID(4) | SEQ     | payload (59 max)
//! ```
//!
//! The first packet carries the total message length (`BCNT`); continuation
//! packets carry sequence numbers starting at zero. See CTAP 2.1, section 11.2.
//!
//! Responses use the same layout. The command byte in a response has the
//! initialization bit set (for example `0x90` for a CBOR response), which is
//! what host libraries expect.

// The whole command and error space is documented here, even though only the
// subset used by the current command dispatcher is referenced.
#![allow(dead_code)]

use core::cmp::min;

use embassy_usb::class::hid::HidWriter;
use embassy_usb::driver::Driver;

/// Size of one HID report, both directions.
pub const PACKET_SIZE: usize = 64;

/// Largest message we reassemble. Advertised as `maxMsgSize` in `GetInfo`.
pub const MAX_MSG: usize = 1024;

/// Set in the command byte of the first packet of a message.
pub const TYPE_INIT: u8 = 0x80;

// CTAPHID command bytes (the low 7 bits; the init bit is added on the wire).
pub const CMD_PING: u8 = 0x01;
pub const CMD_MSG: u8 = 0x03;
pub const CMD_LOCK: u8 = 0x04;
pub const CMD_INIT: u8 = 0x06;
pub const CMD_WINK: u8 = 0x08;
pub const CMD_CBOR: u8 = 0x10;
pub const CMD_KEEPALIVE: u8 = 0x3b;
pub const CMD_ERROR: u8 = 0x3f;

// CTAPHID error codes.
pub const ERR_INVALID_CMD: u8 = 0x01;
pub const ERR_INVALID_PAR: u8 = 0x02;
pub const ERR_INVALID_LEN: u8 = 0x03;
pub const ERR_INVALID_SEQ: u8 = 0x04;
pub const ERR_MSG_TIMEOUT: u8 = 0x05;
pub const ERR_CHANNEL_BUSY: u8 = 0x06;
pub const ERR_INVALID_CHANNEL: u8 = 0x0b;
pub const ERR_OTHER: u8 = 0x7f;

// Capability flags returned by CTAPHID_INIT.
pub const CAPABILITY_WINK: u8 = 0x01;
pub const CAPABILITY_CBOR: u8 = 0x04;

// CTAPHID protocol version and device version returned by CTAPHID_INIT.
pub const HID_PROTOCOL_VERSION: u8 = 1;
pub const DEVICE_VERSION_MAJOR: u8 = 0;
pub const DEVICE_VERSION_MINOR: u8 = 1;
pub const DEVICE_VERSION_BUILD: u8 = 0;

const INIT_HEADER: usize = 7;
const CONT_HEADER: usize = 5;
const INIT_PAYLOAD: usize = PACKET_SIZE - INIT_HEADER;
const CONT_PAYLOAD: usize = PACKET_SIZE - CONT_HEADER;
const MAX_CHANNELS: usize = 4;

/// USB HID report descriptor for a FIDO authenticator.
///
/// Usage page `0xF1D0`, usage `0x01`, one 64-byte input report and one 64-byte
/// output report. This is the descriptor browsers and `libfido2` look for.
pub const REPORT_DESCRIPTOR: [u8; 34] = [
    0x06, 0xd0, 0xf1, // Usage Page (FIDO Alliance)
    0x09, 0x01, // Usage (U2F HID Authenticator Device)
    0xa1, 0x01, // Collection (Application)
    0x09, 0x20, //   Usage (Input Report Data)
    0x15, 0x00, //   Logical Minimum (0)
    0x26, 0xff, 0x00, //   Logical Maximum (255)
    0x75, 0x08, //   Report Size (8)
    0x95, 0x40, //   Report Count (64)
    0x81, 0x02, //   Input (Data, Var, Abs)
    0x09, 0x21, //   Usage (Output Report Data)
    0x15, 0x00, //   Logical Minimum (0)
    0x26, 0xff, 0x00, //   Logical Maximum (255)
    0x75, 0x08, //   Report Size (8)
    0x95, 0x40, //   Report Count (64)
    0x91, 0x02, //   Output (Data, Var, Abs)
    0xc0, // End Collection
];

/// Header of a fully reassembled message.
#[derive(Clone, Copy, Debug)]
pub struct Header {
    pub cid: u32,
    pub cmd: u8,
    pub len: usize,
}

/// Result of feeding one HID report to the transport.
pub enum Event {
    /// More packets are needed, or the report was ignored.
    None,
    /// A complete message is ready in [`CtapHid::payload`].
    Message(Header),
    /// The host sent something the transport rejects; reply with this error.
    Error { cid: u32, code: u8 },
}

/// Reassembles incoming reports and tracks channel IDs.
pub struct CtapHid {
    channels: [u32; MAX_CHANNELS],
    next_slot: usize,
    next_cid: u32,

    buf: [u8; MAX_MSG],
    len: usize,
    bcnt: usize,
    cid: u32,
    cmd: u8,
    next_seq: u8,
    assembling: bool,
}

impl CtapHid {
    pub const fn new() -> Self {
        Self {
            channels: [0; MAX_CHANNELS],
            next_slot: 0,
            next_cid: 0x1000,
            buf: [0; MAX_MSG],
            len: 0,
            bcnt: 0,
            cid: 0,
            cmd: 0,
            next_seq: 0,
            assembling: false,
        }
    }

    /// Feeds one 64-byte report. Returns a message only when it is complete.
    pub fn feed(&mut self, packet: &[u8]) -> Event {
        if packet.len() < PACKET_SIZE {
            return Event::None;
        }

        let cid = u32::from_be_bytes([packet[0], packet[1], packet[2], packet[3]]);
        let command = packet[4];

        if command & TYPE_INIT != 0 {
            let cmd = command & !TYPE_INIT;
            let bcnt = u16::from_be_bytes([packet[5], packet[6]]) as usize;

            // Start a new message. Any partial message is discarded.
            self.assembling = false;
            self.len = 0;
            self.cid = cid;
            self.cmd = cmd;
            self.bcnt = bcnt;
            self.next_seq = 0;

            if bcnt > MAX_MSG {
                self.bcnt = 0;
                return Event::Error {
                    cid,
                    code: ERR_INVALID_LEN,
                };
            }

            let n = min(bcnt, INIT_PAYLOAD);
            self.buf[..n].copy_from_slice(&packet[INIT_HEADER..INIT_HEADER + n]);
            self.len = n;

            if self.len >= self.bcnt {
                return Event::Message(Header {
                    cid,
                    cmd,
                    len: self.bcnt,
                });
            }

            self.assembling = true;
            Event::None
        } else {
            // Continuation packet: layout is CID(4) | SEQ | payload.
            if !self.assembling {
                return Event::None;
            }

            let seq = command & 0x7f;
            if cid != self.cid || seq != self.next_seq {
                self.assembling = false;
                self.len = 0;
                return Event::Error {
                    cid,
                    code: ERR_INVALID_SEQ,
                };
            }

            let remaining = self.bcnt - self.len;
            let n = min(remaining, CONT_PAYLOAD);
            self.buf[self.len..self.len + n].copy_from_slice(&packet[CONT_HEADER..CONT_HEADER + n]);
            self.len += n;
            self.next_seq = (self.next_seq + 1) & 0x7f;

            if self.len >= self.bcnt {
                self.assembling = false;
                return Event::Message(Header {
                    cid: self.cid,
                    cmd: self.cmd,
                    len: self.bcnt,
                });
            }

            Event::None
        }
    }

    /// The payload of the most recent complete message.
    pub fn payload(&self) -> &[u8] {
        &self.buf[..self.len]
    }

    /// Allocates a non-zero channel ID, skipping the broadcast ID.
    ///
    /// The small table is enough for browser plus CLI use. When it wraps, old
    /// channels are forgotten; a host that keeps a stale channel will simply
    /// INIT again.
    pub fn allocate_channel(&mut self) -> u32 {
        loop {
            self.next_cid = self.next_cid.wrapping_add(1);
            if self.next_cid != 0 && self.next_cid != 0xffff_ffff {
                break;
            }
        }
        self.channels[self.next_slot] = self.next_cid;
        self.next_slot = (self.next_slot + 1) % MAX_CHANNELS;
        self.next_cid
    }
}

/// Fragments `data` into HID reports and writes them to the IN endpoint.
///
/// Every report is padded to exactly [`PACKET_SIZE`] bytes, so no zero-length
/// packet handling is needed. Write errors are ignored: the endpoint can only
/// fail if the host goes away, and the caller will see it on the next read.
pub async fn send<'d, D: Driver<'d>>(
    writer: &mut HidWriter<'d, D, PACKET_SIZE>,
    cid: u32,
    cmd: u8,
    data: &[u8],
) {
    let mut packet = [0u8; PACKET_SIZE];
    packet[0..4].copy_from_slice(&cid.to_be_bytes());
    packet[4] = TYPE_INIT | (cmd & !TYPE_INIT);
    packet[5..7].copy_from_slice(&(data.len() as u16).to_be_bytes());

    let n = min(data.len(), INIT_PAYLOAD);
    packet[7..7 + n].copy_from_slice(&data[..n]);
    writer.write(&packet).await.ok();

    let mut offset = n;
    let mut seq = 0u8;
    while offset < data.len() {
        let mut packet = [0u8; PACKET_SIZE];
        packet[0..4].copy_from_slice(&cid.to_be_bytes());
        packet[4] = seq & 0x7f;

        let n = min(data.len() - offset, CONT_PAYLOAD);
        packet[5..5 + n].copy_from_slice(&data[offset..offset + n]);
        writer.write(&packet).await.ok();

        offset += n;
        seq = (seq + 1) & 0x7f;
    }
}
