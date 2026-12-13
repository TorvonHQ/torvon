//! A rule with `imports` runs only in files that import one of its packages, and drops a hit
//! whose `@import_receiver` is bound by an import of another module.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_detect::{Limits, TreeSitterDetector};
use torvon_rules::load_rules;

const RULES: &str = r#"schema = 1

[[rule]]
id = "lib-sign-ts"
language = "ts"
pqc = "vulnerable"
family = "rsa"
severity = "high"
asset = "algorithm"
primitive = "signature"
algorithm = "RSA"
track = "B"
recommendation = "Plan the migration of this signature."
positive = ["ts/lib-sign-ts/positive-01.ts"]
negative = ["ts/lib-sign-ts/negative-01.ts"]

[rule.pattern]
kind = "query"
expression = '''(call_expression function: (member_expression object: (identifier) @import_receiver property: (property_identifier) @m) (#eq? @m "sign")) @finding'''
context_any = ["sign"]
imports = ["node-forge", "@noble/curves"]

[[rule]]
id = "lib-sign-js"
language = "js"
pqc = "vulnerable"
family = "rsa"
severity = "high"
asset = "algorithm"
primitive = "signature"
algorithm = "RSA"
track = "B"
recommendation = "Plan the migration of this signature."
positive = ["js/lib-sign-js/positive-01.js"]
negative = ["js/lib-sign-js/negative-01.js"]

[rule.pattern]
kind = "query"
expression = '''(call_expression function: (member_expression object: (identifier) @import_receiver property: (property_identifier) @m) (#eq? @m "sign")) @finding'''
context_any = ["sign"]
imports = ["node-forge", "@noble/curves"]
"#;

fn detector() -> TreeSitterDetector {
    let set = load_rules(&[("test.toml", RULES.as_bytes())]).expect("the rules load");
    TreeSitterDetector::new(&set).expect("the rules compile")
}

/// The lines of the findings in `source`, analyzed as the file `name`.
fn lines(detector: &TreeSitterDetector, name: &str, source: &str) -> Vec<u32> {
    detector
        .analyze_bytes(name, source.as_bytes(), &Limits::default())
        .expect("analyzed")
        .findings
        .iter()
        .map(|finding| finding.line)
        .collect()
}

#[test]
fn every_import_form_lets_the_rule_run() {
    let detector = detector();
    let forms = [
        "import forge from \"node-forge\";",
        "import * as forge from \"node-forge\";",
        "import { pki, md as digest } from \"node-forge\";",
        "import \"node-forge\";",
        "export { pki } from \"node-forge\";",
        "const forge = require(\"node-forge\");",
        "const { pki } = require(\"node-forge\");",
        "const forge = await import(\"node-forge\");",
        "import forge = require(\"node-forge\");",
        "import { ed25519 } from \"@noble/curves/ed25519.js\";",
    ];
    for form in forms {
        let source = format!("{form}\nkey.sign(data);\n");
        assert_eq!(lines(&detector, "a.ts", &source), [2], "{form}");
    }
}

#[test]
fn javascript_files_use_the_same_gate() {
    let detector = detector();
    let source = "const forge = require('node-forge');\nkey.sign(data);\n";
    assert_eq!(lines(&detector, "a.js", source), [2]);
    assert!(lines(&detector, "b.js", "key.sign(data);\n").is_empty());
}

#[test]
fn a_file_without_the_import_is_skipped() {
    let detector = detector();
    for source in [
        "key.sign(data);\n",
        "import x from \"@noble/curves-extra\";\nkey.sign(data);\n",
        "// import forge from \"node-forge\";\nkey.sign(data);\n",
        "const name = \"node-forge\";\nkey.sign(data);\n",
    ] {
        assert!(lines(&detector, "a.ts", source).is_empty(), "{source}");
    }
}

#[test]
fn a_receiver_imported_from_another_module_is_dropped() {
    let detector = detector();
    let source = "import forge from \"node-forge\";\n\
                  import jwt from \"jsonwebtoken\";\n\
                  const crypto = require(\"node:crypto\");\n\
                  jwt.sign(payload, secret);\n\
                  crypto.sign(null, data, key);\n\
                  key.sign(md);\n";
    assert_eq!(lines(&detector, "a.ts", source), [6]);
}

#[test]
fn a_receiver_imported_from_a_listed_module_is_kept() {
    let detector = detector();
    let source = "import { ed25519 } from \"@noble/curves/ed25519\";\n\
                  import * as forge from \"node-forge\";\n\
                  ed25519.sign(msg, secret);\n\
                  forge.sign(msg);\n";
    assert_eq!(lines(&detector, "a.ts", source), [3, 4]);
}

#[test]
fn many_bindings_of_one_long_module_name_stay_bounded() {
    let detector = detector();
    // A long module string bound by thousands of names: the source is over the kept length,
    // so nothing is copied per binding and the gate stays closed.
    let long = "a".repeat(200_000);
    let names = vec!["a"; 20_000].join(",");
    let source = format!("import {{{names}}} from \"{long}\";\nkey.sign(data);\n");
    assert!(lines(&detector, "a.ts", &source).is_empty());
    // Thousands of distinct imports before the listed one: past the entry limit it is not
    // recorded, and the scan still ends.
    let many = (0..6_000)
        .map(|n| format!("import \"m{n}\";"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let late = format!("{many}import forge from \"node-forge\";\nkey.sign(data);\n");
    assert!(lines(&detector, "a.ts", &late).is_empty());
    let early = format!("import forge from \"node-forge\";\n{many}key.sign(data);\n");
    assert_eq!(lines(&detector, "a.ts", &early), [6_002]);
}
