//! Reading a targets file.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_endpoint::{parse_target_file, sort_targets};

#[test]
fn comments_and_blank_lines_are_skipped_and_sni_follows_a_target() {
    let found =
        parse_target_file(b"# hosts\r\n\r\n  a.example:8443  \r\n192.0.2.1 sni=b.example\n");
    let shown: Vec<_> = found
        .iter()
        .map(|t| (t.host_port(), t.effective_sni(), t.invalid_reason()))
        .collect();
    assert_eq!(
        shown,
        [
            ("a.example:8443".to_string(), Some("a.example"), None),
            ("192.0.2.1:443".to_string(), Some("b.example"), None),
        ]
    );
}

#[test]
fn a_bad_line_is_kept_with_its_number_and_never_repeats_its_text() {
    let mut content = b"user:secret@a.example\nb.example extra\n".to_vec();
    content.extend(vec![b'a'; 1025]);
    content.extend(b"\n\xff\n");
    let found = parse_target_file(&content);
    let names: Vec<String> = found
        .iter()
        .map(torvon_endpoint::Target::host_port)
        .collect();
    assert_eq!(
        names,
        [1, 2, 3, 4].map(|n| format!("targets-file-line-{n}"))
    );
    assert!(found.iter().all(|t| t.invalid_reason().is_some()));
    assert!(!format!("{found:?}").contains("secret"));
}

#[test]
fn repeated_targets_collapse_but_each_bad_line_stays() {
    let found = sort_targets(parse_target_file(b"a.example\nA.example:443\n!\n!\n"));
    assert_eq!(found.len(), 3);
}
