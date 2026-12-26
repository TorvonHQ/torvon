//! A serialized CBOM validates with the same validator and reads back equal.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::samples;

use samples::{fixed_stamp, sample_content, shuffled};
use torvon_cbom::{
    from_cbom_json, normalize, to_cbom_json, validate_cbom, AssetKind, CbomContent, CryptoAsset,
    Location, MaterialType, Mode, Primitive, Verdict,
};

#[test]
fn the_sample_cbom_validates_against_cyclonedx_1_6() {
    let text = to_cbom_json(&sample_content(), &fixed_stamp()).expect("serialize");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
}

#[test]
fn an_empty_cbom_validates() {
    let text = to_cbom_json(&CbomContent::default(), &fixed_stamp()).expect("serialize");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
}

#[test]
fn reading_back_gives_the_same_assets_and_findings() {
    let original = sample_content();
    let text = to_cbom_json(&original, &fixed_stamp()).expect("serialize");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(normalize(&read), normalize(&original));
}

#[test]
fn input_order_does_not_change_what_is_read_back() {
    let original = sample_content();
    let text = to_cbom_json(&shuffled(&original), &fixed_stamp()).expect("serialize");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(normalize(&read), normalize(&original));
}

#[test]
fn a_finding_that_points_nowhere_is_refused() {
    let mut content = sample_content();
    content.findings[0].asset = 99;
    assert!(to_cbom_json(&content, &fixed_stamp()).is_err());
}

#[test]
fn text_that_is_not_json_is_refused_without_quoting_it() {
    let error = from_cbom_json("FAKE-SECRET-DO-NOT-USE").expect_err("not JSON");
    assert!(!error.to_string().contains("FAKE"));
}

/// One AES asset with the given mode.
fn cipher(mode: Option<Mode>) -> CryptoAsset {
    CryptoAsset::new(
        AssetKind::Algorithm,
        "AES",
        Primitive::BlockCipher,
        None,
        vec![Location::new("src/A.java", Some(1))],
    )
    .expect("valid asset")
    .with_mode(mode)
}

fn only(assets: Vec<CryptoAsset>) -> CbomContent {
    CbomContent {
        assets,
        ..CbomContent::default()
    }
}

#[test]
fn a_mode_survives_writing_and_reading_and_writing_again() {
    let text = to_cbom_json(&only(vec![cipher(Some(Mode::Gcm))]), &fixed_stamp()).expect("write");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(read.assets[0].mode, Some(Mode::Gcm));
    assert_eq!(to_cbom_json(&read, &fixed_stamp()).expect("write"), text);
}

#[test]
fn assets_that_differ_only_in_mode_stay_two() {
    let content = only(vec![cipher(Some(Mode::Gcm)), cipher(Some(Mode::Cbc))]);
    assert_eq!(normalize(&content).assets.len(), 2);
}

#[test]
fn an_asset_without_a_mode_keeps_its_reference() {
    let text = to_cbom_json(&only(vec![cipher(None)]), &fixed_stamp()).expect("write");
    assert!(text.contains("torvon-asset-5399b1a5182357fc"), "{text}");
}

#[test]
fn a_written_name_survives_writing_and_reading() {
    let mut content = sample_content();
    content.findings[0].name_as_written = Some("sha1".to_string());
    let text = to_cbom_json(&content, &fixed_stamp()).expect("write");
    assert!(text.contains(":name-as-written"), "{text}");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(normalize(&read), normalize(&content));
}

#[test]
fn material_survives_writing_and_reading_and_validates() {
    let asset = CryptoAsset::new(
        AssetKind::Material,
        "initialization-vector",
        Primitive::Unknown,
        None,
        vec![Location::new("src/A.java", Some(1))],
    )
    .expect("valid asset")
    .with_material(Some(MaterialType::InitializationVector));
    let text = to_cbom_json(&only(vec![asset]), &fixed_stamp()).expect("write");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(read.assets[0].kind, AssetKind::Material);
    assert_eq!(to_cbom_json(&read, &fixed_stamp()).expect("write"), text);
}
