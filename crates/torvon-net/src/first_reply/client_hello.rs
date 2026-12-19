//! The bytes of a `ClientHello` for TLS 1.2 or lower: no `supported_versions`, so the version
//! field is the offer.

use torvon_endpoint::LegacyOffer;

/// Cipher suites with ephemeral elliptic curve key exchange that exist since TLS 1.0.
const ECDHE_CBC: [u16; 4] = [0xC009, 0xC013, 0xC00A, 0xC014];
/// The AEAD suites of TLS 1.2.
const ECDHE_AEAD: [u16; 6] = [0xC02B, 0xC02F, 0xC02C, 0xC030, 0xCCA8, 0xCCA9];
/// Finite field suites, so a server without elliptic curves still shows its version.
const DHE: [u16; 4] = [0x0033, 0x0039, 0x009E, 0x009F];
/// Suites with RSA key transport that exist since TLS 1.0.
const RSA_CBC: [u16; 3] = [0x002F, 0x0035, 0x000A];

/// The suites offered; the server must choose one of them.
pub(super) fn suites(offer: LegacyOffer) -> Vec<u16> {
    match offer {
        LegacyOffer::Tls10 | LegacyOffer::Tls11 => {
            [&ECDHE_CBC[..], &DHE[..2], &RSA_CBC[..]].concat()
        }
        LegacyOffer::Tls12 => [
            &ECDHE_AEAD[..],
            &ECDHE_CBC[..],
            &DHE,
            &[0x009C, 0x009D],
            &RSA_CBC[..],
        ]
        .concat(),
        LegacyOffer::RsaKeyTransport => {
            vec![0x009C, 0x009D, 0x002F, 0x0035, 0x003C, 0x003D, 0x000A]
        }
    }
}

/// The version field of the offer.
pub(super) const fn version(offer: LegacyOffer) -> u16 {
    match offer {
        LegacyOffer::Tls10 => 0x0301,
        LegacyOffer::Tls11 => 0x0302,
        LegacyOffer::Tls12 | LegacyOffer::RsaKeyTransport => 0x0303,
    }
}

/// `bytes` after its length, written in `width` bytes. Every field here is far below the limit.
fn prefixed(width: usize, bytes: &[u8]) -> Vec<u8> {
    let length = bytes.len().to_be_bytes();
    [&length[length.len() - width..], bytes].concat()
}

fn words(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_be_bytes()).collect()
}

fn extension(kind: u16, data: &[u8]) -> Vec<u8> {
    [&kind.to_be_bytes()[..], &prefixed(2, data)].concat()
}

fn extensions(server_name: Option<&str>) -> Vec<u8> {
    let mut list = Vec::new();
    if let Some(name) = server_name {
        let entry = [&[0u8][..], &prefixed(2, name.as_bytes())].concat();
        list.extend(extension(0, &prefixed(2, &entry)));
    }
    // x25519, secp256r1, secp384r1, then uncompressed points.
    list.extend(extension(
        10,
        &prefixed(2, &words(&[0x001D, 0x0017, 0x0018])),
    ));
    list.extend(extension(11, &prefixed(1, &[0])));
    let schemes = words(&[
        0x0403, 0x0804, 0x0401, 0x0503, 0x0805, 0x0501, 0x0201, 0x0203,
    ]);
    list.extend(extension(13, &prefixed(2, &schemes)));
    list.extend(extension(0xFF01, &[0]));
    list
}

/// The whole record, ready to send.
pub(super) fn build(offer: LegacyOffer, server_name: Option<&str>, random: &[u8; 32]) -> Vec<u8> {
    let body = [
        &version(offer).to_be_bytes()[..],
        random,
        &prefixed(1, &[]),
        &prefixed(2, &words(&suites(offer))),
        &prefixed(1, &[0]),
        &prefixed(2, &extensions(server_name)),
    ]
    .concat();
    let message = [&[1u8][..], &prefixed(3, &body)].concat();
    [&[22u8, 3, 1][..], &prefixed(2, &message)].concat()
}
