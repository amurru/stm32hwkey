//! CTAP2 command dispatch and the `authenticatorGetInfo` response.
//!
//! Only `GetInfo` is implemented so far. It needs no keys and no user presence,
//! which makes it the right first command: it exercises the HID transport and
//! the CBOR encoder without touching the crypto and entropy work that is still
//! missing.
//!
//! Reference: CTAP 2.1, section 6.4 (`authenticatorGetInfo`).

// The full status and command space is listed for reference and will be used
// as more commands land.
#![allow(dead_code)]

use crate::cbor::Encoder;

/// Largest CTAP2 message we reassemble and advertise in `GetInfo`.
pub const MAX_MSG_SIZE: usize = 1024;

/// Room for the `GetInfo` response, which is currently under 128 bytes.
pub const MAX_RESPONSE: usize = 256;

// CTAP2 command bytes.
const CMD_MAKE_CREDENTIAL: u8 = 0x01;
const CMD_GET_ASSERTION: u8 = 0x02;
const CMD_GET_INFO: u8 = 0x04;
const CMD_CLIENT_PIN: u8 = 0x06;
const CMD_RESET: u8 = 0x07;
const CMD_GET_NEXT_ASSERTION: u8 = 0x08;

// CTAP2 status codes.
pub const CTAP2_OK: u8 = 0x00;
pub const ERR_INVALID_COMMAND: u8 = 0x01;
pub const ERR_INVALID_PARAMETER: u8 = 0x02;
pub const ERR_INVALID_LENGTH: u8 = 0x03;
pub const ERR_CBOR_UNEXPECTED_TYPE: u8 = 0x11;
pub const ERR_INVALID_CBOR: u8 = 0x12;
pub const ERR_MISSING_PARAMETER: u8 = 0x14;
pub const ERR_OTHER: u8 = 0x7f;

/// Fixed AAGUID for this educational device model.
///
/// A real authenticator uses a UUID assigned by the vendor and the same value
/// for every unit of that model. `hwkey-fido2-0001` is readable on purpose.
const AAGUID: [u8; 16] = *b"hwkey-fido2-0001";

const VERSIONS: &[&str] = &["FIDO_2_0"];
const TRANSPORTS: &[&str] = &["usb"];

/// Dispatches one CTAP2 request and writes the response into `out`.
///
/// The request is the raw CTAP2 payload: one command byte followed by the
/// command parameters. The response is always a status byte followed by CBOR
/// data on success. On failure only the status byte is returned. This
/// `status || CBOR` layout is what host libraries expect; it is not a raw CBOR
/// stream.
pub fn handle(request: &[u8], out: &mut [u8]) -> usize {
    if out.is_empty() {
        return 0;
    }

    match dispatch(request, &mut out[1..]) {
        Ok(len) => {
            out[0] = CTAP2_OK;
            len + 1
        }
        Err(code) => {
            out[0] = code;
            1
        }
    }
}

fn dispatch(request: &[u8], out: &mut [u8]) -> Result<usize, u8> {
    let (&cmd, params) = request.split_first().ok_or(ERR_INVALID_LENGTH)?;

    match cmd {
        CMD_GET_INFO => {
            // GetInfo takes no parameters. Accept an empty parameter block, or
            // an empty CBOR map for clients that always encode one.
            if !(params.is_empty() || params == [0xa0]) {
                return Err(ERR_INVALID_LENGTH);
            }
            get_info(out)
        }
        CMD_MAKE_CREDENTIAL
        | CMD_GET_ASSERTION
        | CMD_CLIENT_PIN
        | CMD_RESET
        | CMD_GET_NEXT_ASSERTION => Err(ERR_INVALID_COMMAND),
        _ => Err(ERR_INVALID_COMMAND),
    }
}

/// Encodes the `authenticatorGetInfo` response.
///
/// Only capabilities that exist are advertised: no resident keys, no PIN, no
/// platform attachment. `up` (user presence) is true because assertions will
/// require the button. The algorithm list names ES256, which is the first
/// signing target, even though it is not implemented yet.
fn get_info(out: &mut [u8]) -> Result<usize, u8> {
    let mut e = Encoder::new(out);

    e.map(7);

    e.uint(0x01); // versions
    e.array(VERSIONS.len() as u64);
    for version in VERSIONS {
        e.text(version);
    }

    e.uint(0x02); // extensions
    e.array(0);

    e.uint(0x03); // aaguid
    e.bytes(&AAGUID);

    e.uint(0x04); // options
    e.map(3);
    e.text("rk");
    e.bool(false);
    e.text("up");
    e.bool(true);
    e.text("plat");
    e.bool(false);

    e.uint(0x05); // maxMsgSize
    e.uint(MAX_MSG_SIZE as u64);

    e.uint(0x09); // transports
    e.array(TRANSPORTS.len() as u64);
    for transport in TRANSPORTS {
        e.text(transport);
    }

    e.uint(0x0a); // algorithms
    e.array(1);
    e.map(2);
    e.text("alg");
    e.int(-7); // ES256: ECDSA with SHA-256 over P-256
    e.text("type");
    e.text("public-key");

    e.finish().ok_or(ERR_OTHER)
}
