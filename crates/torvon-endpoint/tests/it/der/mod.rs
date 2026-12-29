//! Certificates built in memory for tests. Nothing is written to disk. The hand-built ones carry
//! placeholder key and signature bytes: enough to name algorithms by object identifier.
#![allow(dead_code)] // each test file uses a different part
#![allow(clippy::expect_used)] // test support fails loudly when setup fails

use rcgen::{
    BasicConstraints, CertificateParams, CustomExtension, DistinguishedName, DnType, IsCa, Issuer,
    KeyPair, SignatureAlgorithm,
};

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
    // The shortest form, as DER asks: names are compared byte by byte.
    let mut out = vec![tag];
    match length.to_be_bytes() {
        [0, low @ 0..=0x7f] => out.push(low),
        [0, low] => out.extend([0x81, low]),
        [high, low] => out.extend([0x82, high, low]),
    }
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

/// A certificate with an RSA key of `bytes` * 8 bits, signed with `signature_oid`. The key and
/// signature bytes are placeholders.
pub fn rsa_of(bytes: usize, signature_oid: &str) -> Vec<u8> {
    let rsa = tlv(0x30, &[&oid("1.2.840.113549.1.1.1"), &[0x05, 0x00]]);
    let mut modulus = vec![0x00, 0xc1];
    modulus.resize(bytes + 1, 0xab);
    let exponent = tlv(0x02, &[&[0x01, 0x00, 0x01]]);
    let public_key = tlv(0x30, &[&tlv(0x02, &[&modulus]), &exponent]);
    let signature = tlv(0x30, &[&oid(signature_oid), &[0x05, 0x00]]);
    hand_built_key("rsa.example", &rsa, &public_key, &signature)
}

/// A certificate whose key and signature algorithms are both `algorithm_oid`.
pub fn with_oid(algorithm_oid: &str) -> Vec<u8> {
    let algorithm = tlv(0x30, &[&oid(algorithm_oid)]);
    hand_built("oid.example", &algorithm, &algorithm)
}

/// A self-issued certificate of `common_name` whose elliptic curve key spells the curve out
/// instead of naming it.
pub fn explicit_curve(common_name: &str) -> Vec<u8> {
    let parameters = tlv(0x30, &[&[0x02, 0x01, 0x01]]);
    let key = tlv(0x30, &[&oid("1.2.840.10045.2.1"), &parameters]);
    let signature = tlv(0x30, &[&oid("1.2.840.10045.4.3.3")]);
    hand_built(common_name, &key, &signature)
}

fn hand_built(common_name: &str, key_algorithm: &[u8], signature: &[u8]) -> Vec<u8> {
    hand_built_key(common_name, key_algorithm, &[1, 2, 3], signature)
}

fn hand_built_key(
    common_name: &str,
    key_algorithm: &[u8],
    public_key: &[u8],
    signature: &[u8],
) -> Vec<u8> {
    let common_name = tlv(0x0c, &[common_name.as_bytes()]);
    let attribute = tlv(0x30, &[&oid("2.5.4.3"), &common_name]);
    let name = tlv(0x30, &[&tlv(0x31, &[&attribute])]);
    let time = |text: &[u8]| tlv(0x17, &[text]);
    let validity = tlv(0x30, &[&time(b"260102000000Z"), &time(b"270304000000Z")]);
    let bits = tlv(0x03, &[&[0, 1, 2, 3]]);
    let key = tlv(0x30, &[key_algorithm, &tlv(0x03, &[&[0], public_key])]);
    let version = tlv(0xa0, &[&[0x02, 0x01, 0x02]]);
    let serial = [0x02, 0x01, 0x01];
    let tbs = tlv(
        0x30,
        &[&version, &serial, signature, &name, &validity, &name, &key],
    );
    tlv(0x30, &[&tbs, signature, &bits])
}

/// A certificate authority built for one test, with what it needs to sign others.
pub struct Ca {
    params: CertificateParams,
    key: KeyPair,
    /// Its certificate.
    pub der: Vec<u8>,
}

fn ca_params(name: &str) -> CertificateParams {
    let mut params = CertificateParams::new(Vec::<String>::new()).expect("params");
    params.distinguished_name = DistinguishedName::new();
    params.distinguished_name.push(DnType::CommonName, name);
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.use_authority_key_identifier_extension = true;
    params
}

impl Ca {
    /// A self-signed CA with a key of `algorithm`.
    pub fn root(name: &str, algorithm: &'static SignatureAlgorithm) -> Self {
        let key = KeyPair::generate_for(algorithm).expect("a key");
        let params = ca_params(name);
        let der = params.self_signed(&key).expect("a root").der().to_vec();
        Self { params, key, der }
    }

    fn issuer(&self) -> Issuer<'_, &KeyPair> {
        Issuer::from_params(&self.params, &self.key)
    }

    /// A CA with its own key, signed by this one.
    pub fn intermediate(&self, name: &str, algorithm: &'static SignatureAlgorithm) -> Self {
        let key = KeyPair::generate_for(algorithm).expect("a key");
        let params = ca_params(name);
        let signed = params.signed_by(&key, &self.issuer()).expect("signed");
        let der = signed.der().to_vec();
        Self { params, key, der }
    }

    /// The name and key of `other`, certified by this CA.
    pub fn cross_sign(&self, other: &Ca) -> Vec<u8> {
        let signed = other.params.signed_by(&other.key, &self.issuer());
        signed.expect("signed").der().to_vec()
    }

    /// A leaf signed by this CA, with the certificate policies `policies`.
    pub fn leaf(&self, policies: &[&str]) -> Vec<u8> {
        self.sign_leaf(&leaf_params(policies), &rcgen::PKCS_ECDSA_P384_SHA384)
    }

    /// A leaf with no Authority Key Identifier.
    pub fn leaf_without_key_identifier(&self) -> Vec<u8> {
        let mut params = leaf_params(&[]);
        params.use_authority_key_identifier_extension = false;
        self.sign_leaf(&params, &rcgen::PKCS_ECDSA_P384_SHA384)
    }

    /// A leaf with a P-256 key signed by this CA.
    pub fn p256_leaf(&self) -> Vec<u8> {
        self.sign_leaf(&leaf_params(&[]), &rcgen::PKCS_ECDSA_P256_SHA256)
    }

    fn sign_leaf(
        &self,
        params: &CertificateParams,
        algorithm: &'static SignatureAlgorithm,
    ) -> Vec<u8> {
        let key = KeyPair::generate_for(algorithm).expect("a key");
        let signed = params.signed_by(&key, &self.issuer()).expect("signed");
        signed.der().to_vec()
    }
}

fn leaf_params(policies: &[&str]) -> CertificateParams {
    let mut params = CertificateParams::new(vec!["leaf.example".to_string()]).expect("params");
    params.distinguished_name = DistinguishedName::new();
    params
        .distinguished_name
        .push(DnType::CommonName, "leaf.example");
    params.use_authority_key_identifier_extension = true;
    if !policies.is_empty() {
        params.custom_extensions = vec![certificate_policies(policies)];
    }
    params
}

/// The certificate policies extension (2.5.29.32) naming `policies`, in order.
fn certificate_policies(policies: &[&str]) -> CustomExtension {
    let entries: Vec<Vec<u8>> = policies.iter().map(|p| tlv(0x30, &[&oid(p)])).collect();
    let entries: Vec<&[u8]> = entries.iter().map(Vec::as_slice).collect();
    CustomExtension::from_oid_content(&[2, 5, 29, 32], tlv(0x30, &entries))
}

/// A self-signed leaf with the certificate policies `policies`.
pub fn self_signed_leaf(policies: &[&str]) -> Vec<u8> {
    let key = KeyPair::generate_for(&rcgen::PKCS_ECDSA_P384_SHA384).expect("a key");
    let signed = leaf_params(policies).self_signed(&key);
    signed.expect("a certificate").der().to_vec()
}
