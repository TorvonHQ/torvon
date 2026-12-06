//! A strict reader for the pages the HTML reporter writes.
//!
//! It accepts only the tags, attributes and values the reporter is meant to emit, so a tag that
//! can fetch something, run something or move the base of the page fails the test whatever its
//! spelling. The reporter writes double-quoted attributes only; anything else is refused.
#![allow(dead_code)] // each test crate uses a part of this module
#![allow(clippy::expect_used, clippy::panic)] // a refused page fails the test with its reason

use std::collections::BTreeSet;

const TAGS: &[&str] = &[
    "html", "head", "meta", "title", "style", "body", "nav", "main", "section", "h1", "h2", "h3",
    "div", "span", "small", "b", "i", "p", "a", "table", "thead", "tbody", "tr", "th", "td", "ul",
    "ol", "li", "details", "summary",
];

const ATTRIBUTES: &[&str] = &[
    "class",
    "id",
    "href",
    "lang",
    "charset",
    "name",
    "content",
    "http-equiv",
    "aria-label",
    "role",
    "tabindex",
    "colspan",
    "style",
];

const POLICY: &str =
    "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'";

/// Text that must not appear in the style sheet: nothing there may fetch or run anything.
const STYLE_FORBIDDEN: &[&str] = &[
    "url(",
    "@import",
    "@font-face",
    "image-set",
    "src:",
    "expression",
    "behavior",
    "javascript",
    "-moz-binding",
    "\\",
    "<",
    "@charset",
];

/// One tag with its attributes, in the order written.
pub struct Tag {
    pub name: String,
    pub closing: bool,
    pub attributes: Vec<(String, String)>,
}

impl Tag {
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Every tag of a page, read strictly. Panics with the reason when the page is not acceptable.
pub fn check(page: &str) -> Vec<Tag> {
    let tags = read_tags(page);
    for tag in &tags {
        check_tag(tag);
    }
    check_ids_and_links(&tags);
    tags
}

fn read_tags(page: &str) -> Vec<Tag> {
    let mut tags = Vec::new();
    let mut rest = page;
    while let Some(start) = rest.find('<') {
        assert_text_is_plain(&rest[..start]);
        rest = &rest[start..];
        if let Some(after) = rest.strip_prefix("<!doctype html>") {
            rest = after;
            continue;
        }
        let (tag, after) = read_tag(rest);
        rest = after;
        if tag.name == "style" && !tag.closing {
            let end = rest.find("</style>").expect("style is closed");
            check_style_body(&rest[..end]);
            rest = &rest[end..];
        }
        tags.push(tag);
    }
    assert_text_is_plain(rest);
    tags
}

/// Text between tags holds no raw `>` or `"`: the reporter escapes both.
fn assert_text_is_plain(text: &str) {
    assert!(!text.contains('>'), "raw `>` in text: {text:?}");
    assert!(!text.contains('"'), "raw quote in text: {text:?}");
}

fn read_tag(input: &str) -> (Tag, &str) {
    let mut rest = &input[1..];
    let closing = rest.starts_with('/');
    if closing {
        rest = &rest[1..];
    }
    let name_end = rest
        .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .expect("tag ends");
    let name = rest[..name_end].to_string();
    rest = &rest[name_end..];
    let mut attributes = Vec::new();
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix('>') {
            return (
                Tag {
                    name,
                    closing,
                    attributes,
                },
                after,
            );
        }
        let eq = rest.find("=\"").unwrap_or_else(|| {
            panic!("attribute without a double-quoted value in <{name} {rest:.40}")
        });
        let key = rest[..eq].to_string();
        assert!(
            key.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
            "odd attribute name `{key}`"
        );
        let value_start = eq + 2;
        let value_len = rest[value_start..].find('"').expect("attribute closed");
        attributes.push((key, rest[value_start..value_start + value_len].to_string()));
        rest = &rest[value_start + value_len + 1..];
    }
}

fn check_style_body(body: &str) {
    let lowered = body.to_ascii_lowercase();
    for token in STYLE_FORBIDDEN {
        assert!(
            !lowered.contains(token),
            "the style sheet contains `{token}`"
        );
    }
}

fn check_tag(tag: &Tag) {
    assert!(
        TAGS.contains(&tag.name.as_str()),
        "tag <{}> is not allowed",
        tag.name
    );
    for (key, value) in &tag.attributes {
        assert!(
            ATTRIBUTES.contains(&key.as_str()),
            "attribute `{key}` is not allowed"
        );
        match key.as_str() {
            "style" => assert!(is_width(value), "style `{value}` is not a plain width"),
            "href" => assert!(is_fragment(value), "href `{value}` leaves the page"),
            "id" => assert!(is_index_name(value), "id `{value}` is not an index name"),
            "class" => assert!(
                value
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == ' ' || c == '-'),
                "class `{value}`"
            ),
            _ => {}
        }
    }
    if tag.name == "meta" {
        check_meta(tag);
    }
}

fn check_meta(tag: &Tag) {
    let pairs: Vec<(&str, &str)> = tag
        .attributes
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let allowed: [&[(&str, &str)]; 3] = [
        &[("charset", "utf-8")],
        &[
            ("name", "viewport"),
            ("content", "width=device-width, initial-scale=1"),
        ],
        &[
            ("http-equiv", "Content-Security-Policy"),
            ("content", POLICY),
        ],
    ];
    assert!(
        allowed.contains(&pairs.as_slice()),
        "meta tag {pairs:?} is not one of the three allowed"
    );
}

/// `width:` then a number with at most one decimal digit, then `%`.
fn is_width(value: &str) -> bool {
    let Some(number) = value
        .strip_prefix("width:")
        .and_then(|v| v.strip_suffix('%'))
    else {
        return false;
    };
    let (whole, fraction) = number
        .split_once('.')
        .map_or((number, None), |(w, f)| (w, Some(f)));
    !whole.is_empty()
        && whole.len() <= 3
        && whole.chars().all(|c| c.is_ascii_digit())
        && whole.parse::<u32>().is_ok_and(|n| n <= 100)
        && fraction.is_none_or(|f| f.len() == 1 && f.chars().all(|c| c.is_ascii_digit()))
}

/// A name made of lower-case letters, a hyphen and an index, as `group-12`.
pub fn is_index_name(name: &str) -> bool {
    let Some((word, number)) = name.split_once('-') else {
        return false;
    };
    !word.is_empty()
        && word.chars().all(|c| c.is_ascii_lowercase())
        && !number.is_empty()
        && number.chars().all(|c| c.is_ascii_digit())
}

fn is_fragment(value: &str) -> bool {
    value.strip_prefix('#').is_some_and(is_index_name)
}

fn check_ids_and_links(tags: &[Tag]) {
    let mut ids = BTreeSet::new();
    for tag in tags.iter().filter(|tag| !tag.closing) {
        if let Some(id) = tag.attribute("id") {
            assert!(ids.insert(id.to_string()), "id `{id}` appears twice");
        }
    }
    for tag in tags {
        if let Some(href) = tag.attribute("href") {
            let target = href.trim_start_matches('#');
            assert!(ids.contains(target), "href `{href}` has no target");
        }
    }
}
