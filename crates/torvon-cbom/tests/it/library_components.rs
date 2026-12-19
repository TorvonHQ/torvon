//! Libraries declared in dependency manifests: `library` components of contract 1.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::samples;

use samples::fixed_stamp;
use serde_json::{json, Value};
use torvon_cbom::{
    from_cbom_json, normalize, to_cbom_json, validate_cbom, CbomContent, Context, ContractError,
    LibraryFinding, Location, PackageType, Relation, Verdict,
};

fn library(package_type: PackageType, package: &str, file: &str) -> LibraryFinding {
    LibraryFinding {
        rule_id: "some-library".to_string(),
        package_type,
        package: package.to_string(),
        resolved_version: None,
        version_spec: None,
        relation: Relation::Direct,
        location: Location::new(file, Some(3)),
        recommendation: "Review the use of this library.".to_string(),
        context: Context::Main,
    }
}

fn content(libraries: Vec<LibraryFinding>) -> CbomContent {
    CbomContent {
        libraries,
        ..CbomContent::default()
    }
}

fn written(content: &CbomContent) -> String {
    to_cbom_json(content, &fixed_stamp()).expect("serialize")
}

fn components(content: &CbomContent) -> Vec<Value> {
    let document: Value = serde_json::from_str(&written(content)).expect("JSON");
    document["components"].as_array().expect("array").clone()
}

fn property<'a>(component: &'a Value, field: &str) -> Option<&'a str> {
    component["properties"].as_array()?.iter().find(|entry| {
        entry["name"]
            .as_str()
            .is_some_and(|name| name.ends_with(&format!(":{field}")))
    })?["value"]
        .as_str()
}

#[test]
fn a_declared_library_is_a_valid_library_component() {
    let mut declared = library(PackageType::Maven, "org.example:crypto", "pom.xml");
    declared.version_spec = Some("[1.0,2.0)".to_string());
    let content = content(vec![declared]);
    let text = written(&content);
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let component = &components(&content)[0];
    assert_eq!(component["type"], "library");
    assert_eq!(component["group"], "org.example");
    assert_eq!(component["name"], "crypto");
    assert_eq!(component["purl"], "pkg:maven/org.example/crypto");
    assert!(component.get("version").is_none());
    assert!(component.get("cryptoProperties").is_none());
    assert_eq!(property(component, "severity"), Some("informational"));
    assert_eq!(property(component, "language"), Some("manifest"));
    assert_eq!(property(component, "package-type"), Some("maven"));
    assert_eq!(property(component, "relation"), Some("direct"));
    assert_eq!(property(component, "version-spec"), Some("[1.0,2.0)"));
    assert_eq!(property(component, "track"), None);
    assert_eq!(property(component, "status"), None);
}

#[test]
fn a_resolved_version_is_part_of_the_component_and_its_purl() {
    let mut locked = library(PackageType::Npm, "@scope/name", "package-lock.json");
    locked.resolved_version = Some("1.2.3+build".to_string());
    let component = &components(&content(vec![locked]))[0];
    assert_eq!(component["group"], "@scope");
    assert_eq!(component["name"], "name");
    assert_eq!(component["version"], "1.2.3+build");
    assert_eq!(component["purl"], "pkg:npm/%40scope/name@1.2.3%2Bbuild");
}

#[test]
fn one_component_collects_every_place_of_the_same_library() {
    let all = vec![
        library(PackageType::Nuget, "Some.Package", "b/b.csproj"),
        library(PackageType::Nuget, "Some.Package", "a/a.csproj"),
    ];
    let found = components(&content(all));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["purl"], "pkg:nuget/Some.Package");
    assert_eq!(
        found[0]["evidence"]["occurrences"],
        json!([{"location": "a/a.csproj", "line": 3}, {"location": "b/b.csproj", "line": 3}])
    );
}

#[test]
fn libraries_round_trip_whatever_the_input_order() {
    let mut transitive = library(PackageType::Npm, "plain", "yarn.lock");
    transitive.resolved_version = Some("2.0.0".to_string());
    transitive.relation = Relation::Transitive;
    transitive.context = Context::Test;
    let mut mixed = samples::sample_content();
    mixed.libraries = vec![
        transitive.clone(),
        library(PackageType::Maven, "g:a", "pom.xml"),
    ];
    let mut shuffled = mixed.clone();
    shuffled.libraries.reverse();
    assert_eq!(written(&mixed), written(&shuffled));
    let text = written(&mixed);
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(normalize(&read), normalize(&mixed));
}

#[test]
fn a_library_component_of_another_tool_is_ignored() {
    let document = json!({"components": [{"type": "library", "name": "left-pad"}]});
    let read = from_cbom_json(&document.to_string()).expect("read");
    assert!(read.libraries.is_empty());
}

#[test]
fn a_library_needs_a_rule_id_and_a_well_formed_name() {
    let mut unnamed = library(PackageType::Npm, "x", "package.json");
    unnamed.rule_id = String::new();
    assert_eq!(
        content(vec![unnamed]).check(),
        Err(ContractError::EmptyRuleId)
    );
    for (package_type, package) in [
        (PackageType::Npm, ""),
        (PackageType::Maven, "no-group"),
        (PackageType::Maven, ":a"),
        (PackageType::Npm, "@scope/"),
        (PackageType::Npm, "@scope"),
        (PackageType::Npm, "@/x"),
    ] {
        let bad = content(vec![library(package_type, package, "f")]);
        assert_eq!(bad.check(), Err(ContractError::BadPackageName), "{package}");
    }
}

#[test]
fn version_text_that_looks_like_an_address_is_refused() {
    for text in [
        "",
        "git+https://u:t@host/r.git",
        "file:../x",
        "a@1",
        &"1".repeat(1025),
    ] {
        let mut declared = library(PackageType::Npm, "x", "package.json");
        declared.version_spec = Some(text.to_string());
        let mut locked = library(PackageType::Npm, "x", "package-lock.json");
        locked.resolved_version = Some(text.to_string());
        for bad in [declared, locked] {
            assert_eq!(
                content(vec![bad]).check(),
                Err(ContractError::BadVersionText)
            );
        }
    }
}

#[test]
fn a_hostile_library_component_is_an_error() {
    let text = written(&content(vec![library(PackageType::Nuget, "A", "a.csproj")]));
    let good: Value = serde_json::from_str(&text).expect("JSON");
    for (key, value) in [
        ("version", json!(7)),
        ("version", json!("")),
        ("group", json!("g")),
        ("name", json!("n".repeat(2000))),
    ] {
        let mut bad = good.clone();
        bad["components"][0][key] = value;
        assert!(from_cbom_json(&bad.to_string()).is_err(), "{key}");
    }
    let mut repeated = good.clone();
    let first = repeated["components"][0].clone();
    repeated["components"] = json!([first, first]);
    assert!(from_cbom_json(&repeated.to_string()).is_err());
}

#[test]
fn validate_refuses_a_library_group_without_its_package_type() {
    let text = written(&content(vec![library(PackageType::Nuget, "A", "a.csproj")]));
    let without = text.replace(":package-type", ":something-else");
    assert!(matches!(
        validate_cbom(without.as_bytes()),
        Verdict::Invalid { .. }
    ));
}

#[test]
fn the_written_component_has_exactly_this_shape() {
    let mut mixed = samples::sample_content();
    let after = mixed.findings.len();
    mixed.libraries = vec![library(PackageType::Maven, "g:a", "pom.xml")];
    let found = components(&mixed);
    let mut last = found.last().expect("a component").clone();
    assert!(last["bom-ref"]
        .as_str()
        .is_some_and(|r| r.starts_with("torvon-library-") && r.len() == 31));
    last["bom-ref"] = json!("ref");
    let entry = |field: &str, value: &str| json!({"name": format!("torvon:finding:{after}:{field}"), "value": value});
    assert_eq!(
        last,
        json!({
            "type": "library", "bom-ref": "ref", "group": "g", "name": "a",
            "purl": "pkg:maven/g/a",
            "evidence": {"occurrences": [{"location": "pom.xml", "line": 3}]},
            "properties": [
                entry("rule-id", "some-library"),
                entry("severity", "informational"),
                entry("language", "manifest"),
                entry("file", "pom.xml"),
                entry("line", "3"),
                entry("recommendation", "Review the use of this library."),
                entry("context", "main"),
                entry("package-type", "maven"),
                entry("relation", "direct"),
            ],
        })
    );
}
