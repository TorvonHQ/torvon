//! `scan endpoint` end to end against servers on `127.0.0.1` (spec 005, US1).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use torvon_command::torvon;
use torvon_net::test_server::{groups as kx_group, start, Identity, Options, TLS12_ONLY};

/// Runs `scan endpoint` against `port` and returns the exit code and standard output.
fn run(port: u16, args: &[&str]) -> (Option<i32>, String) {
    let output = torvon()
        .args(["scan", "endpoint", &format!("127.0.0.1:{port}")])
        .args(args)
        .output()
        .expect("run torvon");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8");
    (output.status.code(), stdout)
}

#[test]
fn a_hybrid_server_reads_as_hybrid_first() {
    let server = start(Options {
        groups: vec![kx_group::X25519MLKEM768, kx_group::X25519],
        ..Options::default()
    });
    let (code, text) = run(server.port, &["--format", "text", "--fail-on", "high"]);
    assert_eq!(code, Some(0), "{text}");
    let header = text.lines().next().unwrap_or_default();
    assert!(header.ends_with("· endpoint · 1 target"), "{text}");
    assert!(text.contains("negotiated     X25519MLKEM768"), "{text}");
    assert!(text.contains("kx-hybrid-mlkem"), "{text}");
    assert!(text.contains("The provider was not identified."), "{text}");
    assert!(text.contains("exit 0 (--fail-on high)"), "{text}");
    assert!(!text.to_lowercase().contains("no cdn"), "{text}");
}

#[test]
fn a_classical_server_says_what_to_do_and_fails_the_gate() {
    let server = start(Options::default());
    let (code, text) = run(server.port, &["--format", "text", "--fail-on", "high"]);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("  HIGH  kx-classical-only  "), "{text}");
    assert!(text.contains("    fix: Enable TLS 1.3 and a hybrid ML-KEM"));
    assert!(text.contains("exit 1 (--fail-on high)"), "{text}");
    let args = ["--format", "text", "--fail-on", "high", "--summary"];
    let (code, summary) = run(server.port, &args);
    assert_eq!(code, Some(1), "{summary}");
    assert!(!summary.contains("  Key exchange\n"), "{summary}");
}

#[test]
fn a_tls_1_2_server_is_classical_only_in_a_valid_cbom() {
    let server = start(Options {
        groups: vec![kx_group::X25519],
        versions: TLS12_ONLY,
        ..Options::default()
    });
    let (code, cbom) = run(server.port, &[]);
    assert_eq!(code, Some(0), "{cbom}");
    assert_eq!(
        torvon_cbom::validate_cbom(cbom.as_bytes()),
        torvon_cbom::Verdict::Valid
    );
    assert!(cbom.contains("\"kx-classical-only\""));
    assert!(cbom.contains("{\"name\":\"torvon:version:1.3\",\"value\":\"not-accepted\"}"));
}

#[test]
fn several_formats_are_written_to_the_directory() {
    let server = start(Options::default());
    let out = tempfile::tempdir().expect("a directory");
    let path = out.path().to_str().expect("UTF-8 path");
    let (code, stdout) = run(server.port, &["--format", "cbom,json,text", "--out", path]);
    assert_eq!(code, Some(0));
    assert!(stdout.is_empty());
    for name in [
        "torvon.cbom.json",
        "torvon.findings.json",
        "torvon-report.txt",
    ] {
        assert!(out.path().join(name).is_file(), "{name}");
    }
}

#[test]
fn the_json_report_states_the_tool_line_of_the_version_option() {
    let server = start(Options::default());
    let (_, json) = run(server.port, &["--format", "json"]);
    let version = torvon().arg("--version").output().expect("run torvon");
    let line = String::from_utf8(version.stdout).expect("UTF-8");
    let tool = format!("\"tool\":\"{}\"", line.trim());
    assert!(json.contains(&tool), "{json}");
}

#[test]
fn a_closed_port_is_not_measured_and_fails_only_with_strict() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    drop(listener);
    let (code, text) = run(port, &["--format", "text"]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("refused: "), "{text}");
    assert!(text.contains("Nothing was measured."), "{text}");
    let (code, text) = run(port, &["--format", "text", "--strict"]);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("failed by --strict"), "{text}");
}

#[test]
fn the_ca_file_decides_the_verdict_and_a_bad_one_is_exit_2() {
    let server = start(Options {
        identity: Identity::SignedByTestCa,
        ..Options::default()
    });
    let folder = tempfile::tempdir().expect("a directory");
    let ca = folder.path().join("ca.pem");
    std::fs::write(&ca, server.ca_pem.as_deref().expect("a test CA")).expect("write");
    let target = format!("localhost:{}", server.port);
    let scan = |args: &[&str]| {
        torvon()
            .args(["scan", "endpoint", &target, "--format", "text"])
            .args(args)
            .output()
            .expect("run torvon")
    };
    let trusted = scan(&["--ca-file", ca.to_str().expect("UTF-8 path")]);
    let text = String::from_utf8(trusted.stdout).expect("UTF-8");
    assert!(text.contains("chain          valid"), "{text}");
    let system = String::from_utf8(scan(&[]).stdout).expect("UTF-8");
    assert!(system.contains("chain          invalid"), "{system}");

    let junk = folder.path().join("junk.pem");
    std::fs::write(&junk, "no certificate here").expect("write");
    let missing = folder.path().join("missing.pem");
    for bad in [&junk, &missing] {
        let output = scan(&["--ca-file", bad.to_str().expect("UTF-8 path")]);
        assert_eq!(output.status.code(), Some(2));
        let message = String::from_utf8(output.stderr).expect("UTF-8");
        let name = bad.file_name().expect("a name").to_string_lossy();
        assert!(message.contains(name.as_ref()), "{message}");
    }
}

/// Runs `scan endpoint` over a targets file, with a fixed run date.
fn run_file(lines: &str, args: &[&str]) -> (Option<i32>, String) {
    let folder = tempfile::tempdir().expect("a directory");
    let file = folder.path().join("hosts.txt");
    std::fs::write(&file, lines).expect("write");
    let output = torvon()
        .args([
            "scan",
            "endpoint",
            "--targets",
            file.to_str().expect("UTF-8 path"),
        ])
        .args(args)
        .env("SOURCE_DATE_EPOCH", "1")
        .output()
        .expect("run torvon");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8");
    (output.status.code(), stdout)
}

#[test]
fn a_targets_file_gives_one_result_each_and_only_strict_fails_on_a_bad_line() {
    let hybrid = start(Options {
        groups: vec![kx_group::X25519MLKEM768],
        ..Options::default()
    });
    let classical = start(Options::default());
    let lines = format!(
        "# two servers and a typo\n127.0.0.1:{}\n127.0.0.1:{}\nnot a target\n",
        hybrid.port, classical.port
    );
    let (code, text) = run_file(&lines, &["--format", "text"]);
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("── targets-file-line-4") && text.contains("  invalid: "),
        "{text}"
    );
    assert!(text.contains("kx-hybrid-mlkem") && text.contains("kx-classical-only"));
    assert_eq!(run_file(&lines, &["--strict"]).0, Some(1));
    assert_eq!(run_file(&lines, &["--fail-on", "high"]).0, Some(1));
}

#[test]
fn two_runs_against_the_same_servers_are_byte_identical() {
    let servers = [start(Options::default()), start(Options::default())];
    let lines = format!(
        "127.0.0.1:{}\n127.0.0.1:{}\n",
        servers[0].port, servers[1].port
    );
    for format in ["cbom", "json", "text"] {
        let first = run_file(&lines, &["--format", format, "--concurrency", "2"]);
        let second = run_file(&lines, &["--format", format, "--concurrency", "1"]);
        assert_eq!(first, second, "{format}");
    }
    let (_, cbom) = run_file(&lines, &[]);
    assert_eq!(
        torvon_cbom::validate_cbom(cbom.as_bytes()),
        torvon_cbom::Verdict::Valid
    );
}

#[test]
fn verbose_adds_lines_on_stderr_and_changes_nothing_else() {
    let server = start(Options::default());
    let target = format!("127.0.0.1:{}", server.port);
    let go = |extra: &[&str]| {
        torvon()
            .args(["scan", "endpoint", &target, "--format", "text"])
            .args(extra)
            .output()
            .expect("run torvon")
    };
    let (plain, verbose) = (go(&[]), go(&["-v"]));
    assert_eq!(plain.stdout, verbose.stdout);
    assert_eq!(plain.status.code(), verbose.status.code());
    let lines = String::from_utf8(verbose.stderr).expect("UTF-8");
    let block: Vec<&str> = lines.lines().collect();
    assert!(
        block[0].starts_with(&format!("[1/1] {target} at 127.0.0.1: 13 probes in ")),
        "{lines}"
    );
    assert!(block[1].starts_with("  X25519MLKEM768 "), "{lines}");
    assert!(
        block[1..14].iter().all(|line| line.ends_with(" ms")),
        "{lines}"
    );
    assert!(!lines.contains("reading "), "{lines}");
    assert!(!String::from_utf8_lossy(&plain.stderr).contains(" probes in "));
}

#[test]
fn the_html_page_takes_the_run_date_from_source_date_epoch() {
    let server = start(Options::default());
    let lines = format!("127.0.0.1:{}\n", server.port);
    let (code, page) = run_file(&lines, &["--format", "html", "--fail-on", "high"]);
    assert_eq!(code, Some(1), "{page}");
    assert!(page.contains("1970-01-01T00:00:01Z"), "{page}");
    assert!(page.contains("Exit code 1 (--fail-on high)"), "{page}");
}

/// A server that negotiates a hybrid group, so no key exchange finding is high.
fn serving(identity: Identity) -> torvon_net::test_server::Server {
    start(Options {
        groups: vec![kx_group::X25519MLKEM768, kx_group::X25519],
        identity,
        ..Options::default()
    })
}

#[test]
fn a_public_certificate_from_a_p256_issuer_fails_the_gate() {
    let server = serving(Identity::P256Issuer { public: true });
    let (code, text) = run(server.port, &["--format", "text", "--fail-on", "high"]);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("cert-p256-issuer"), "{text}");
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("ca key "))
        .unwrap_or_default();
    assert!(
        line.contains("ca key         P-256, the issuer of the certificate"),
        "{text}"
    );
    assert!(line.ends_with("HIGH"), "{text}");
    let (_, cbom) = run(server.port, &[]);
    assert_eq!(
        torvon_cbom::validate_cbom(cbom.as_bytes()),
        torvon_cbom::Verdict::Valid
    );
    assert!(
        cbom.contains("{\"name\":\"torvon:p256-ca\",\"value\":\"issuer\"}"),
        "{cbom}"
    );
}

/// Scans a serving chain as text with `--fail-on high`, with and without its root trusted.
fn gated(server: &torvon_net::test_server::Server) -> [(Option<i32>, String); 2] {
    let folder = tempfile::tempdir().expect("a directory");
    let ca = folder.path().join("ca.pem");
    std::fs::write(&ca, server.ca_pem.as_deref().expect("a test CA")).expect("write");
    let args = ["--format", "text", "--fail-on", "high"];
    let trusted = [&args[..], &["--ca-file", ca.to_str().expect("UTF-8 path")]].concat();
    [run(server.port, &args), run(server.port, &trusted)]
}

#[test]
fn a_ca_not_identified_as_public_raises_no_alarm() {
    let server = serving(Identity::P256Issuer { public: false });
    for (code, text) in gated(&server) {
        assert_eq!(code, Some(0), "{text}");
        assert!(!text.contains("cert-p256-"), "{text}");
        assert!(
            text.contains("ecdsa P-256 (issuer), CA not identified as public"),
            "{text}"
        );
    }
}

#[test]
fn a_p256_ca_above_the_issuer_is_reported_without_failing_the_gate() {
    let server = serving(Identity::P256Root { public: true });
    let (code, text) = run(server.port, &["--format", "text", "--fail-on", "high"]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("cert-p256-upper-ca"), "{text}");
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("ca key "))
        .unwrap_or_default();
    assert!(
        line.contains("P-256 above the issuer, seen in a signature"),
        "{text}"
    );
    assert!(line.ends_with("MEDIUM"), "{text}");
}

#[test]
fn an_expired_leaf_is_a_finding_under_its_own_root() {
    let server = serving(Identity::ExpiredLeaf);
    let [_, (code, text)] = gated(&server);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("cert-expired"), "{text}");
}

#[test]
fn an_internal_ca_is_untrusted_only_against_a_given_ca_file() {
    let server = serving(Identity::P256Issuer { public: false });
    // A root with another name; one with the same name and another key reads as a bad signature.
    let other = serving(Identity::SignedByTestCa);
    let folder = tempfile::tempdir().expect("a directory");
    let ca = folder.path().join("other.pem");
    std::fs::write(&ca, other.ca_pem.as_deref().expect("a test CA")).expect("write");
    let (_, system) = run(server.port, &["--format", "text"]);
    assert!(!system.contains("cert-untrusted-issuer"), "{system}");
    let ca = ca.to_str().expect("UTF-8 path");
    let (_, given) = run(server.port, &["--format", "text", "--ca-file", ca]);
    assert!(given.contains("cert-untrusted-issuer"), "{given}");
}
