//! Certificates built in memory for tests. Nothing is written to disk. The hand-built ones carry
//! placeholder key and signature bytes: enough to name algorithms by object identifier.
#![allow(dead_code)] // each test file uses a different part
#![allow(clippy::expect_used)] // test support fails loudly when setup fails

use rcgen::{CertificateParams, DnType, KeyPair, SignatureAlgorithm};

/// A self-signed certificate with a key of `algorithm`.
pub fn signed(algorithm: &'static SignatureAlgorithm) -> Vec<u8> {
    named(algorithm, "leaf.example")
}

/// The same, with `common_name` as the subject.
pub fn named(algorithm: &'static SignatureAlgorithm, common_name: &str) -> Vec<u8> {
    let key = KeyPair::generate_for(algorithm).expect("a key");
    let mut params = CertificateParams::new(vec!["leaf.example".to_string()]).expect("params");
    params
        .distinguished_name
        .push(DnType::CommonName, common_name);
    params.not_before = rcgen::date_time_ymd(2026, 1, 2);
    params.not_after = rcgen::date_time_ymd(2027, 3, 4);
    params
        .self_signed(&key)
        .expect("a certificate")
        .der()
        .to_vec()
}

fn tlv(tag: u8, parts: &[&[u8]]) -> Vec<u8> {
    let body = parts.concat();
    let length = u16::try_from(body.len()).expect("short");
    let mut out = vec![tag, 0x82];
    out.extend_from_slice(&length.to_be_bytes());
    out.extend(body);
    out
}

fn oid(dotted: &str) -> Vec<u8> {
    let arcs: Vec<u64> = dotted
        .split('.')
        .map(|a| a.parse().expect("an arc"))
        .collect();
    let mut body = vec![u8::try_from(arcs[0] * 40 + arcs[1]).expect("first arcs")];
    for arc in &arcs[2..] {
        let mut groups = vec![u8::try_from(arc & 0x7f).expect("7 bits")];
        let mut rest = arc >> 7;
        while rest > 0 {
            groups.push(0x80 | u8::try_from(rest & 0x7f).expect("7 bits"));
            rest >>= 7;
        }
        body.extend(groups.iter().rev());
    }
    let mut out = vec![0x06, u8::try_from(body.len()).expect("short")];
    out.extend(body);
    out
}

/// A certificate whose key and signature algorithms are both `algorithm_oid`.
pub fn with_oid(algorithm_oid: &str) -> Vec<u8> {
    let algorithm = tlv(0x30, &[&oid(algorithm_oid)]);
    let common_name = tlv(0x0c, &[b"oid.example"]);
    let attribute = tlv(0x30, &[&oid("2.5.4.3"), &common_name]);
    let name = tlv(0x30, &[&tlv(0x31, &[&attribute])]);
    let time = |text: &[u8]| tlv(0x17, &[text]);
    let validity = tlv(0x30, &[&time(b"260102000000Z"), &time(b"270304000000Z")]);
    let bits = tlv(0x03, &[&[0, 1, 2, 3]]);
    let key = tlv(0x30, &[&algorithm, &bits]);
    let version = tlv(0xa0, &[&[0x02, 0x01, 0x02]]);
    let serial = [0x02, 0x01, 0x01];
    let tbs = tlv(
        0x30,
        &[&version, &serial, &algorithm, &name, &validity, &name, &key],
    );
    tlv(0x30, &[&tbs, &algorithm, &bits])
}
