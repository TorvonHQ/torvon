//! A C# `SignData`, `SignHash`, `VerifyData` or `VerifyHash` call that names its hash and its
//! RSA padding is one RSA signature. The hash inside it is not a use of its own.

use std::collections::BTreeSet;

use tree_sitter::Node;

use super::match_capture::node_text;

/// Longest class or member name read.
const MAX_NAME_BYTES: usize = 256;

/// The rules that report such a call.
const SIGNATURE_RULES: [&str; 2] = [
    "signature-weak-hash-csharp",
    "signature-quantum-vulnerable-csharp",
];

/// The `HashAlgorithmName` members that name a hash. The name of the signature is built only
/// from these, so no other text of the source reaches it.
const HASHES: [(&str, &str); 8] = [
    ("MD5", "MD5"),
    ("SHA1", "SHA1"),
    ("SHA256", "SHA256"),
    ("SHA384", "SHA384"),
    ("SHA512", "SHA512"),
    ("SHA3_256", "SHA3-256"),
    ("SHA3_384", "SHA3-384"),
    ("SHA3_512", "SHA3-512"),
];

/// A signing or verifying call has a few arguments; a longer list is not one.
const MAX_ARGUMENTS: usize = 8;

/// The signature a call states.
pub(super) struct RsaSignature {
    /// `<hash>withRSA` or `<hash>withRSAandMGF1`.
    pub name: String,
    /// Byte offset of the hash name inside the call.
    pub hash_at: usize,
}

/// The signature `rule` reports on `call`, when both the hash and the padding are written
/// there. A padding held in a variable proves nothing.
pub(super) fn signature_of(rule: &str, call: Node<'_>, source: &[u8]) -> Option<RsaSignature> {
    if !SIGNATURE_RULES.contains(&rule) {
        return None;
    }
    let arguments = call
        .child_by_field_name("arguments")
        .filter(|list| list.named_child_count() <= MAX_ARGUMENTS)?;
    let mut cursor = arguments.walk();
    let members: Vec<_> = arguments
        .named_children(&mut cursor)
        .filter_map(value_of)
        .filter_map(|value| member(value, source))
        .collect();
    let of = |class: &str| members.iter().find(|(owner, ..)| *owner == class);
    let (_, hash, hash_node) = of("HashAlgorithmName")?;
    let (_, hash) = HASHES.iter().find(|(member, _)| member == hash)?;
    let suffix = match of("RSASignaturePadding")?.1 {
        "Pkcs1" => "withRSA",
        "Pss" => "withRSAandMGF1",
        _ => return None,
    };
    Some(RsaSignature {
        name: format!("{hash}{suffix}"),
        hash_at: hash_node.start_byte(),
    })
}

/// The class and member name of `value`, such as `RSASignaturePadding` and `Pss`, however
/// far the class is qualified.
fn member<'source, 'tree>(
    value: Node<'tree>,
    source: &'source [u8],
) -> Option<(&'source str, &'source str, Node<'tree>)> {
    if value.kind() != "member_access_expression" {
        return None;
    }
    let name = value.child_by_field_name("name")?;
    let owner = node_text(
        value.child_by_field_name("expression")?,
        source,
        MAX_NAME_BYTES,
    )?;
    let class = owner.rsplit(['.', ':']).next()?;
    Some((class, node_text(name, source, MAX_NAME_BYTES)?, name))
}

/// True for a hit of another rule on a hash that one of `claimed` signatures holds.
pub(super) fn is_claimed(rule: &str, value_at: Option<usize>, claimed: &BTreeSet<usize>) -> bool {
    !SIGNATURE_RULES.contains(&rule) && value_at.is_some_and(|at| claimed.contains(&at))
}

/// The value of an argument. A named one, `padding: x`, states its name before it.
fn value_of(argument: Node<'_>) -> Option<Node<'_>> {
    let last = argument.named_child_count().checked_sub(1)?;
    argument.named_child(u32::try_from(last).ok()?)
}
