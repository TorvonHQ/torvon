//! FR-001 and the target edge cases of the spec: what a target may look like.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_endpoint::{parse_target, SniChoice, Target, TargetError, TargetOrigin};

fn parse(text: &str) -> Result<Target, TargetError> {
    parse_target(text, TargetOrigin::Argument(0))
}

fn ok(text: &str) -> Target {
    parse(text).expect("the text should parse")
}

#[test]
fn a_bare_host_gets_port_443_and_its_own_name_as_sni() {
    let target = ok("api.example.com");
    assert_eq!(target.host(), "api.example.com");
    assert_eq!(target.port(), 443);
    assert_eq!(target.sni(), &SniChoice::FromHost);
}

#[test]
fn a_host_with_a_port() {
    let target = ok("api.example.com:8443");
    assert_eq!((target.host(), target.port()), ("api.example.com", 8443));
}

#[test]
fn an_https_url_keeps_host_and_port_and_drops_scheme_and_path() {
    let target = ok("https://api.example.com:9443/v1/items?x=1#top");
    assert_eq!((target.host(), target.port()), ("api.example.com", 9443));
    let default_port = ok("HTTPS://api.example.com/");
    assert_eq!(default_port.port(), 443);
}

#[test]
fn an_ipv4_literal_has_no_sni_unless_one_is_given() {
    let target = ok("192.0.2.10:8443");
    assert_eq!(target.sni(), &SniChoice::None);
    let named = target.with_sni("api.example.com").expect("a valid name");
    assert_eq!(named.sni(), &SniChoice::Name("api.example.com".to_string()));
}

#[test]
fn an_ipv6_literal_is_accepted_with_brackets_with_or_without_a_port() {
    let plain = ok("[2001:db8::1]");
    assert_eq!((plain.host(), plain.port()), ("2001:db8::1", 443));
    assert_eq!(plain.sni(), &SniChoice::None);
    let with_port = ok("[2001:db8::1]:8443");
    assert_eq!(with_port.port(), 8443);
    assert_eq!(with_port.host_port(), "[2001:db8::1]:8443");
}

#[test]
fn an_ipv6_literal_without_brackets_is_refused() {
    assert_eq!(parse("2001:db8::1"), Err(TargetError::Ipv6NeedsBrackets));
}

#[test]
fn the_host_is_lower_cased_and_one_trailing_dot_is_dropped() {
    assert_eq!(ok("API.Example.COM.").host(), "api.example.com");
}

#[test]
fn a_scheme_a_user_or_an_empty_text_is_refused_with_its_reason() {
    assert_eq!(parse(""), Err(TargetError::Empty));
    assert_eq!(parse("   "), Err(TargetError::Empty));
    assert_eq!(parse("ftp://example.com"), Err(TargetError::Scheme));
    assert_eq!(parse("http://example.com"), Err(TargetError::Scheme));
    assert_eq!(parse("user@example.com"), Err(TargetError::UserInfo));
}

#[test]
fn a_port_that_is_not_1_to_65535_is_refused() {
    assert_eq!(parse("example.com:0"), Err(TargetError::Port));
    assert_eq!(parse("example.com:70000"), Err(TargetError::Port));
    assert_eq!(parse("example.com:abc"), Err(TargetError::Port));
    assert_eq!(parse("example.com:"), Err(TargetError::Port));
}

#[test]
fn what_is_not_a_host_is_refused() {
    assert_eq!(parse("exa mple.com"), Err(TargetError::Host));
    assert_eq!(parse("a..b.example"), Err(TargetError::Host));
    assert_eq!(parse("-bad.example"), Err(TargetError::Host));
    assert_eq!(parse("münchen.example"), Err(TargetError::Host));
    assert_eq!(parse("[not-an-address]"), Err(TargetError::Host));
    assert_eq!(parse("[2001:db8::1"), Err(TargetError::Host));
    assert_eq!(parse(":443"), Err(TargetError::Host));
}

#[test]
fn a_host_over_253_bytes_is_refused() {
    let long = format!("{}.example", "a".repeat(250));
    assert_eq!(parse(&long), Err(TargetError::Host));
    let label_too_long = format!("{}.example", "a".repeat(64));
    assert_eq!(parse(&label_too_long), Err(TargetError::Host));
}

#[test]
fn an_sni_must_be_a_host_name_not_an_address() {
    let target = ok("192.0.2.10");
    assert_eq!(target.clone().with_sni("192.0.2.11"), Err(TargetError::Sni));
    assert_eq!(target.clone().with_sni(""), Err(TargetError::Sni));
    assert_eq!(target.with_sni("bad name"), Err(TargetError::Sni));
}

#[test]
fn the_origin_is_kept_for_reporting() {
    let target = parse_target("example.com", TargetOrigin::File { line: 7 }).expect("valid");
    assert_eq!(target.origin(), &TargetOrigin::File { line: 7 });
}
