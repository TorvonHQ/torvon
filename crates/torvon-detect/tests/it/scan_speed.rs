//! 10,000 Java files of about 200 lines are scanned in under 10 seconds, and the walk
//! is never the slowest stage. Ignored by default; run it in release mode:
//!
//! `cargo test -p torvon-detect --release --test it scan_speed:: -- --ignored --nocapture`
#![allow(clippy::expect_used)] // the test fails loudly when setup fails

use crate::support;

use std::fmt::Write;
use std::fs;
use std::time::{Duration, Instant};

use support::detector;
use tempfile::TempDir;
use torvon_detect::{Detector, ScanOptions, SourceLanguage};
use torvon_vfs::{DirectorySource, ExcludeSet, FileSource, SkipNaming, WalkLimits};

const FILES: usize = 10_000;
const TARGET: Duration = Duration::from_secs(10);

/// A Java file of about 200 lines, with a weak key length in one file out of ten.
fn java_file(number: usize) -> String {
    let mut text = format!(
        "package p{};\nimport java.security.*;\npublic class C{number} {{\n",
        number % 50
    );
    for method in 0..22 {
        let _ = write!(
            text,
            "  // method {method}\n  public int m{method}(int a, String b) {{\n    int x = a + {method};\n    String t = b + \"v\" + x;\n    if (x > 3) {{ x = x * 2; }} else {{ x = x - 1; }}\n    for (int k = 0; k < x; k++) {{ t = t + k; }}\n    return t.length() + x;\n  }}\n"
        );
    }
    if number.is_multiple_of(10) {
        text.push_str("  void g(KeyPairGenerator kpg) { kpg.initialize(1024); }\n");
    }
    text.push_str("}\n");
    text
}

#[test]
#[ignore = "speed measurement: run by hand in release mode"]
fn ten_thousand_files_scan_within_the_target() {
    let dir = TempDir::new().expect("temp dir");
    for number in 0..FILES {
        let folder = dir.path().join(format!("d{}", number % 100));
        fs::create_dir_all(&folder).expect("make dir");
        fs::write(folder.join(format!("C{number}.java")), java_file(number)).expect("write");
    }
    let excludes = ExcludeSet::new(true, &[], None).expect("excludes");
    // Warm the cache: a first read of just-written files measures the disk, not the tool.
    let warm = DirectorySource::open(dir.path(), WalkLimits::default(), &excludes).expect("open");
    for file in warm.files() {
        let _ = warm.read(file);
    }
    let walk_started = Instant::now();
    let source = DirectorySource::open_naming(
        dir.path(),
        WalkLimits::default(),
        &excludes,
        SkipNaming::sources(&["java", "go"]),
    )
    .expect("open");
    let walk = walk_started.elapsed();
    let lines = fs::read_to_string(dir.path().join(&source.files()[0].path))
        .map_or(0, |text| text.lines().count());
    let scan_started = Instant::now();
    let outcome = detector()
        .scan(&source, &ScanOptions::default())
        .expect("scan");
    let scan = scan_started.elapsed();
    println!(
        "files={FILES} lines/file~{lines} walk={walk:?} scan(read+parse+match)={scan:?} findings={}",
        outcome.summary.findings_total()
    );
    assert_eq!(outcome.summary.files_analyzed as usize, FILES);
    assert_eq!(outcome.summary.findings_total() as usize, FILES / 10);
    assert!(walk < scan, "the walk must not be the slowest stage");
    assert!(scan + walk < TARGET, "over the target: {:?}", scan + walk);
}

/// A TypeScript file of about 200 lines, with a weak digest in one file out of ten.
fn ts_file(number: usize) -> String {
    let mut text = String::from("export interface Row { id: number; name: string }\n");
    if number.is_multiple_of(10) {
        text.push_str("import { createHash } from \"crypto\";\n");
    }
    for method in 0..22 {
        let _ = write!(
            text,
            "// method {method}\nexport function m{method}(a: number, b: string): number {{\n  let x = a + {method};\n  let t = b + \"v\" + x;\n  if (x > 3) {{ x = x * 2; }} else {{ x = x - 1; }}\n  for (let k = 0; k < x; k++) {{ t = t + k; }}\n  return t.length + x;\n}}\n"
        );
    }
    if number.is_multiple_of(10) {
        text.push_str("export const h = createHash(\"md5\");\n");
    }
    text
}

#[test]
#[ignore = "speed measurement: run by hand in release mode"]
fn ten_thousand_typescript_files_scan_within_the_target() {
    let dir = TempDir::new().expect("temp dir");
    for number in 0..FILES {
        let folder = dir.path().join(format!("d{}", number % 100));
        fs::create_dir_all(&folder).expect("make dir");
        fs::write(folder.join(format!("f{number}.ts")), ts_file(number)).expect("write");
    }
    let excludes = ExcludeSet::new(true, &[], None).expect("excludes");
    let warm = DirectorySource::open(dir.path(), WalkLimits::default(), &excludes).expect("open");
    for file in warm.files() {
        let _ = warm.read(file);
    }
    let walk_started = Instant::now();
    let source = DirectorySource::open_naming(
        dir.path(),
        WalkLimits::default(),
        &excludes,
        SkipNaming::sources(&SourceLanguage::all_extensions()),
    )
    .expect("open");
    let walk = walk_started.elapsed();
    let scan_started = Instant::now();
    let outcome = detector()
        .scan(&source, &ScanOptions::default())
        .expect("scan");
    let scan = scan_started.elapsed();
    println!(
        "files={FILES} walk={walk:?} scan(read+parse+match)={scan:?} findings={}",
        outcome.summary.findings_total()
    );
    assert_eq!(outcome.summary.files_analyzed as usize, FILES);
    assert_eq!(outcome.summary.findings_total() as usize, FILES / 10);
    assert!(scan + walk < TARGET, "over the target: {:?}", scan + walk);
}

/// A C# file of about 200 lines, with a weak digest in one file out of ten.
fn cs_file(number: usize) -> String {
    let mut text = format!(
        "using System;\nusing System.Security.Cryptography;\nnamespace P{};\npublic class C{number}\n{{\n",
        number % 50
    );
    for method in 0..22 {
        let _ = write!(
            text,
            "    // method {method}\n    public int M{method}(int a, string b)\n    {{\n        var x = a + {method};\n        var t = b + \"v\" + x;\n        if (x > 3) {{ x = x * 2; }} else {{ x = x - 1; }}\n        for (var k = 0; k < x; k++) {{ t = t + k; }}\n        return t.Length + x;\n    }}\n"
        );
    }
    if number.is_multiple_of(10) {
        text.push_str("    public object G() => SHA1.Create();\n");
    }
    text.push_str("}\n");
    text
}

#[test]
#[ignore = "speed measurement: run by hand in release mode"]
fn ten_thousand_csharp_files_scan_within_the_target() {
    let dir = TempDir::new().expect("temp dir");
    for number in 0..FILES {
        let folder = dir.path().join(format!("d{}", number % 100));
        fs::create_dir_all(&folder).expect("make dir");
        fs::write(folder.join(format!("C{number}.cs")), cs_file(number)).expect("write");
    }
    let excludes = ExcludeSet::new(true, &[], None).expect("excludes");
    let warm = DirectorySource::open(dir.path(), WalkLimits::default(), &excludes).expect("open");
    for file in warm.files() {
        let _ = warm.read(file);
    }
    let walk_started = Instant::now();
    let source = DirectorySource::open_naming(
        dir.path(),
        WalkLimits::default(),
        &excludes,
        SkipNaming::sources(&SourceLanguage::all_extensions()),
    )
    .expect("open");
    let walk = walk_started.elapsed();
    let scan_started = Instant::now();
    let outcome = detector()
        .scan(&source, &ScanOptions::default())
        .expect("scan");
    let scan = scan_started.elapsed();
    println!(
        "files={FILES} walk={walk:?} scan(read+parse+match)={scan:?} findings={}",
        outcome.summary.findings_total()
    );
    assert_eq!(outcome.summary.files_analyzed as usize, FILES);
    assert_eq!(outcome.summary.findings_total() as usize, FILES / 10);
    assert!(scan + walk < TARGET, "over the target: {:?}", scan + walk);
}

fn settings_file(number: usize) -> String {
    let protocol = if number.is_multiple_of(10) {
        "Tls11"
    } else {
        "Tls13"
    };
    let mut text = format!(
        "{{\n  \"Logging\": {{ \"LogLevel\": {{ \"Default\": \"Information\" }} }},\n  \"Kestrel\": {{ \"Endpoints\": {{ \"Https\": {{ \"Url\": \"https://*:{}\", \"SslProtocols\": [ \"{protocol}\" ] }} }} }},\n  \"Features\": {{\n",
        5000 + number % 1000
    );
    for key in 0..40 {
        let _ = writeln!(
            text,
            "    \"Feature{key}\": {{ \"Enabled\": true, \"Name\": \"f{number}-{key}\" }},"
        );
    }
    text.push_str("    \"Last\": 1\n  }\n}\n");
    text
}

fn web_config_file(number: usize) -> String {
    let validation = if number.is_multiple_of(10) {
        "MD5"
    } else {
        "HMACSHA256"
    };
    let mut text = format!(
        "<?xml version=\"1.0\"?>\n<configuration>\n  <system.web>\n    <machineKey validation=\"{validation}\" decryption=\"AES\" />\n  </system.web>\n  <appSettings>\n"
    );
    for key in 0..40 {
        let _ = writeln!(text, "    <add key=\"k{key}\" value=\"v{number}-{key}\" />");
    }
    text.push_str("  </appSettings>\n</configuration>\n");
    text
}

#[test]
#[ignore = "speed measurement: run by hand in release mode"]
fn ten_thousand_csharp_files_with_two_thousand_configuration_files_scan_within_the_target() {
    const CONFIG: usize = 2_000;
    let dir = TempDir::new().expect("temp dir");
    for number in 0..FILES {
        let folder = dir.path().join(format!("d{}", number % 100));
        fs::create_dir_all(&folder).expect("make dir");
        fs::write(folder.join(format!("C{number}.cs")), cs_file(number)).expect("write");
    }
    for number in 0..CONFIG / 2 {
        let folder = dir.path().join(format!("d{}", number % 100));
        let settings = folder.join(format!("appsettings.E{number}.json"));
        fs::write(settings, settings_file(number)).expect("write");
        let web = folder.join(format!("web.E{number}.config"));
        fs::write(web, web_config_file(number)).expect("write");
    }
    let excludes = ExcludeSet::new(true, &[], None).expect("excludes");
    let warm = DirectorySource::open(dir.path(), WalkLimits::default(), &excludes).expect("open");
    for file in warm.files() {
        let _ = warm.read(file);
    }
    let walk_started = Instant::now();
    let source = DirectorySource::open_naming(
        dir.path(),
        WalkLimits::default(),
        &excludes,
        torvon_detect::skip_naming(),
    )
    .expect("open");
    let walk = walk_started.elapsed();
    let scan_started = Instant::now();
    let outcome = detector()
        .scan(&source, &ScanOptions::default())
        .expect("scan");
    let scan = scan_started.elapsed();
    println!(
        "files={FILES} config={CONFIG} walk={walk:?} scan(read+parse+match)={scan:?} findings={}",
        outcome.summary.findings_total()
    );
    assert_eq!(outcome.summary.files_analyzed as usize, FILES);
    assert_eq!(outcome.summary.config_files as usize, CONFIG);
    assert!(scan + walk < TARGET, "over the target: {:?}", scan + walk);
}
