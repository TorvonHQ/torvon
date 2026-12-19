//! Known libraries in `pom.xml` and in a Gradle version catalog: version as written or
//! resolved from the same file, never guessed.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fs;

use support::scan;
use torvon_cbom::LibraryFinding;
use torvon_detect::ScanOutcome;

fn scan_file(name: &str, text: &str) -> ScanOutcome {
    let tree = tempfile::tempdir().expect("temporary folder");
    fs::write(tree.path().join(name), text).expect("file written");
    scan(tree.path())
}

fn facts(found: &LibraryFinding) -> (&str, Option<&str>, Option<u32>) {
    (
        found.package.as_str(),
        found.version_spec.as_deref(),
        found.location.line,
    )
}

#[test]
fn a_pom_resolves_a_property_once_and_never_guesses() {
    let outcome = scan_file(
        "pom.xml",
        "<project>\n<properties><v>1.77</v><two>1.0</two><two>2.0</two><u>${v}</u></properties>\n<dependencies>\n\
         <dependency><groupId>com.auth0</groupId><artifactId>java-jwt</artifactId><version>${v}</version></dependency>\n\
         <dependency><groupId>org.jasypt</groupId><artifactId>jasypt</artifactId><version>${two}</version></dependency>\n\
         <dependency><groupId>org.apache.santuario</groupId><artifactId>xmlsec</artifactId><version>${u}</version></dependency>\n\
         <!-- <dependency><groupId>io.jsonwebtoken</groupId><artifactId>jjwt</artifactId></dependency> -->\n\
         </dependencies>\n</project>\n",
    );
    let found: Vec<_> = outcome.content.libraries.iter().map(facts).collect();
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found.contains(&("com.auth0:java-jwt", Some("1.77"), Some(4))));
    assert!(found.contains(&("org.jasypt:jasypt", None, Some(5))));
    assert!(found.contains(&("org.apache.santuario:xmlsec", None, Some(6))));
}

#[test]
fn a_version_catalog_reads_the_three_entry_forms() {
    let outcome = scan_file(
        "libs.versions.toml",
        "[versions]\njwt = \"4.4.0\"\n[libraries]\n\
         a = \"org.jasypt:jasypt:1.9.3\"\n\
         b = { module = \"com.auth0:java-jwt\", version.ref = \"jwt\" }\n\
         c = { group = \"org.apache.santuario\", name = \"xmlsec\", version = { strictly = \"3.0\" } }\n",
    );
    let found: Vec<_> = outcome.content.libraries.iter().map(facts).collect();
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found.contains(&("org.jasypt:jasypt", Some("1.9.3"), Some(4))));
    assert!(found.contains(&("com.auth0:java-jwt", Some("4.4.0"), Some(5))));
    assert!(found.contains(&("org.apache.santuario:xmlsec", None, Some(6))));
}

#[test]
fn a_broken_catalog_is_named_and_no_other_text_is_kept() {
    let broken = scan_file("libs.versions.toml", "[libraries\n");
    assert!(broken.summary.gate(None, true));
    let marked = scan_file(
        "pom.xml",
        "<project><repositories><repository><url>https://u:TORVONMARKER@h</url></repository></repositories>\
         <properties><v>TORVONMARKER</v></properties><dependencies><dependency><groupId>org.jasypt</groupId>\
         <artifactId>jasypt</artifactId><version>${v}</version></dependency></dependencies></project>",
    );
    assert_eq!(marked.content.libraries.len(), 1);
    assert!(!format!("{:?}", marked.content).contains("TORVONMARKER"));
}
