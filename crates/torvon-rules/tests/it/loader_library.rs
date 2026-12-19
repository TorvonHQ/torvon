//! `[[library]]` tables: the known libraries of dependency manifests.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::toml_samples;

use toml_samples::{assert_problem, load, problems_of, valid_rule};
use torvon_cbom::PackageType;
use torvon_rules::ProblemKind::{
    BadId, BadValue, DuplicateId, MissingField, NoExamples, UnknownField,
};
use torvon_rules::{load_rules, RuleSet};

const ID: &str = "sample-library";

fn library(id: &str, package_type: &str, packages: &str) -> String {
    let manifest = match package_type {
        "maven" => "pom.xml",
        "nuget" => "a.csproj",
        _ => "package.json",
    };
    format!(
        "[[library]]\nid = \"{id}\"\npackage-type = \"{package_type}\"\nname = \"Sample\"\n\
         packages = [{packages}]\nrecommendation = \"Review it.\"\n\
         positive = [\"libraries/{id}/positive-01/{manifest}\"]\n\
         negative = [\"libraries/{id}/negative-01/{manifest}\"]\n"
    )
}

fn file(tables: &str) -> String {
    format!("schema = 1\n\n{tables}")
}

fn sample() -> String {
    file(&library(ID, "npm", "\"sample\", \"@scope/sample\""))
}

fn changed(from: &str, to: &str) -> String {
    let text = sample();
    assert!(text.contains(from), "{from}");
    text.replacen(from, to, 1)
}

#[test]
fn a_library_loads_and_is_not_counted_as_a_rule() {
    let set = load(&sample()).expect("valid");
    assert!(set.rules().is_empty());
    let found = &set.libraries()[0];
    assert_eq!(found.id, ID);
    assert_eq!(found.package_type, PackageType::Npm);
    assert_eq!(found.name, "Sample");
    assert_eq!(found.packages, ["sample", "@scope/sample"]);
}

#[test]
fn libraries_are_sorted_by_id_across_files() {
    let b = file(&library("b-library", "npm", "\"b\""));
    let a = file(&library("a-library", "nuget", "\"A.Package\""));
    let set = load_rules(&[("b.toml", b.as_bytes()), ("a.toml", a.as_bytes())]).expect("valid");
    let ids: Vec<&str> = set.libraries().iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["a-library", "b-library"]);
}

#[test]
fn each_field_is_required() {
    for (line, field) in [
        ("package-type = \"npm\"\n", "package-type"),
        ("name = \"Sample\"\n", "name"),
        ("packages = [\"sample\", \"@scope/sample\"]\n", "packages"),
        ("recommendation = \"Review it.\"\n", "recommendation"),
        (
            "positive = [\"libraries/sample-library/positive-01/package.json\"]\n",
            "positive",
        ),
        (
            "negative = [\"libraries/sample-library/negative-01/package.json\"]\n",
            "negative",
        ),
    ] {
        let problems = problems_of(&changed(line, ""));
        assert_problem(&problems, MissingField, ID, Some(field));
    }
}

#[test]
fn a_library_states_no_severity_or_other_rule_field() {
    for field in ["severity", "track", "status", "algorithm", "language"] {
        let text = changed("name = ", &format!("{field} = \"x\"\nname = "));
        assert_problem(&problems_of(&text), UnknownField, ID, Some(field));
    }
}

#[test]
fn bad_values_are_refused() {
    let bad_type = changed("\"npm\"", "\"pypi\"");
    assert_problem(&problems_of(&bad_type), BadValue, ID, Some("package-type"));
    let bad_id = changed("id = \"sample-library\"", "id = \"Bad Id\"");
    assert_problem(&problems_of(&bad_id), BadId, "Bad Id", Some("id"));
    let none = changed("[\"sample\", \"@scope/sample\"]", "[]");
    assert_problem(&problems_of(&none), BadValue, ID, Some("packages"));
    let no_examples = changed(
        "[\"libraries/sample-library/positive-01/package.json\"]",
        "[]",
    );
    assert_problem(&problems_of(&no_examples), NoExamples, ID, Some("positive"));
    for path in [
        "libraries/other/positive-01/a",
        "libraries/sample-library/positive-01",
    ] {
        let text = changed("libraries/sample-library/positive-01/package.json", path);
        assert_problem(&problems_of(&text), BadValue, ID, Some("positive"));
    }
}

#[test]
fn a_package_identifier_must_have_the_shape_of_its_type() {
    for (package_type, package) in [
        ("npm", ""),
        ("npm", "has space"),
        ("npm", "@scope"),
        ("npm", "a/b"),
        ("maven", "no-group"),
        ("maven", "g:a:v"),
        ("maven", "g:"),
        ("nuget", "A/B"),
    ] {
        let text = file(&library(ID, package_type, &format!("\"{package}\"")));
        assert_problem(&problems_of(&text), BadValue, ID, Some("packages"));
    }
}

#[test]
fn a_package_may_be_listed_once_and_nuget_ignores_letter_case() {
    let twice = file(&format!(
        "{}\n{}",
        library("one", "nuget", "\"Some.Package\""),
        library("two", "nuget", "\"some.package\"")
    ));
    assert_problem(&problems_of(&twice), DuplicateId, "two", Some("packages"));
    let in_one = file(&library(ID, "npm", "\"x\", \"x\""));
    assert_problem(&problems_of(&in_one), DuplicateId, ID, Some("packages"));
    let other_type = file(&format!(
        "{}\n{}",
        library("one", "npm", "\"same\""),
        library("two", "nuget", "\"same\"")
    ));
    assert_eq!(load(&other_type).expect("valid").libraries().len(), 2);
}

#[test]
fn an_id_is_unique_across_files() {
    let text = sample();
    let problems = load_rules(&[("a.toml", text.as_bytes()), ("b.toml", text.as_bytes())])
        .expect_err("duplicate");
    assert!(problems.iter().any(|p| p.kind == DuplicateId));
}

#[test]
fn a_blank_name_a_foreign_manifest_or_a_misplaced_case_is_refused() {
    for name in ["\"\"", "\"  \"", "\"a\\nb\""] {
        let text = changed("\"Sample\"", name);
        assert_problem(&problems_of(&text), BadValue, ID, Some("name"));
    }
    for (from, to) in [
        ("positive-01/package.json", "positive-01/pom.xml"),
        ("positive-01/package.json", "negative-01/package.json"),
    ] {
        let problems = problems_of(&changed(from, to));
        assert_problem(&problems, BadValue, ID, Some("positive"));
    }
}

#[test]
fn a_rule_and_a_library_may_not_share_an_id() {
    let text = file(&format!(
        "{}\n{}",
        valid_rule("shared-id"),
        library("shared-id", "npm", "\"x\"")
    ));
    assert_problem(&problems_of(&text), DuplicateId, "shared-id", Some("id"));
}

#[test]
fn a_library_without_an_id_is_named_as_a_library() {
    let text = changed("id = \"sample-library\"\n", "");
    assert_problem(&problems_of(&text), MissingField, "library #1", Some("id"));
}
