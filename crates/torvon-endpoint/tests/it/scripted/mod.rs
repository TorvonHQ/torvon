//! A `HandshakeProbe` double that replays a fixture of `corpus/endpoint/probe/`, and counts
//! what it was asked.
#![allow(dead_code)] // each test file uses a different part of the double

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use torvon_endpoint::{
    builtin_groups, parse_target, Acceptance, Behaviour, ChainValidation, FirstReplyProbe,
    HandshakeProbe, LegacyReply, LegacyRequest, NoProbeProgress, Outcome, Position, ProbeRequest,
    ProbeResult, Scanner, TargetOrigin, TlsVersion,
};

#[derive(serde::Deserialize, Default)]
pub struct Fixture {
    pub expect_class: String,
    #[serde(default)]
    pub expect_also: Vec<String>,
    #[serde(default)]
    pub absent_classes: Vec<String>,
    #[serde(default)]
    pub tls_version: Option<String>,
    pub answers: BTreeMap<String, String>,
    /// The group an offer of more than one group completes with.
    #[serde(default)]
    pub negotiates: Option<String>,
    /// What the legacy checks answer; a check that is not listed is refused.
    #[serde(default)]
    pub legacy: BTreeMap<String, String>,
}

pub fn fixture(name: &str) -> Fixture {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/endpoint/probe")
        .join(format!("{name}.toml"));
    let text = std::fs::read_to_string(path).expect("fixture");
    toml::from_str(&text).expect("a probe fixture")
}

/// Answers each offer the way the fixture's server would.
pub struct Scripted {
    pub fixture: Fixture,
    /// The offers received, in order.
    pub offers: Mutex<Vec<Vec<String>>>,
    /// When set, every probe ends with this outcome.
    pub always: Option<Outcome>,
}

impl Scripted {
    pub fn new(fixture: Fixture) -> Self {
        Self {
            fixture,
            offers: Mutex::default(),
            always: None,
        }
    }
}

fn completed(group: &str, version: TlsVersion) -> Outcome {
    Outcome::Completed {
        negotiated_group: group.to_string(),
        version,
        chain: Vec::new(),
        validation: ChainValidation::Valid,
        client_auth_requested: false,
        response_headers: Vec::new(),
    }
}

fn behaviour(word: &str) -> Behaviour {
    match word {
        "reset" => Behaviour::Reset,
        "timeout" => Behaviour::Timeout,
        "closed" => Behaviour::Closed,
        _ => Behaviour::Alert,
    }
}

impl HandshakeProbe for Scripted {
    fn probe(&self, request: &ProbeRequest<'_>) -> Outcome {
        self.offers
            .lock()
            .expect("lock")
            .push(request.groups.clone());
        if let Some(outcome) = &self.always {
            return outcome.clone();
        }
        let version = match self.fixture.tls_version.as_deref() {
            Some("TLS 1.2") => TlsVersion::Tls12,
            _ => TlsVersion::Tls13,
        };
        if version == TlsVersion::Tls12 && !request.allow_tls12 {
            return Outcome::Refused(Behaviour::Alert);
        }
        let answer = |group: &String| self.fixture.answers.get(group).map(String::as_str);
        // A path that drops a large ClientHello drops any offer that carries that key share.
        if let Some(word) = request
            .groups
            .iter()
            .filter_map(answer)
            .find(|word| matches!(*word, "reset" | "timeout" | "closed"))
        {
            return Outcome::Refused(behaviour(word));
        }
        let preferred = self.fixture.negotiates.as_deref();
        if let Some(group) = preferred.filter(|_| request.groups.len() > 1) {
            return completed(group, version);
        }
        match request
            .groups
            .iter()
            .find(|g| answer(g) == Some("accepted"))
        {
            Some(group) => completed(group, version),
            None => Outcome::Refused(Behaviour::Alert),
        }
    }
}

impl FirstReplyProbe for Scripted {
    fn first_reply(&self, request: &LegacyRequest<'_>) -> LegacyReply {
        let answer = match self
            .fixture
            .legacy
            .get(request.offer.name())
            .map(String::as_str)
        {
            Some("accepted") => Acceptance::Accepted,
            Some("silent") => Acceptance::NotMeasured("the offer was not answered"),
            _ => Acceptance::NotAccepted,
        };
        answer.into()
    }
}

/// Scans `example.com` against `probe`.
pub fn scan(probe: &Scripted) -> ProbeResult {
    let table = builtin_groups().expect("the table loads");
    let target = parse_target("example.com", TargetOrigin::Argument(0)).expect("a target");
    let scanner = Scanner {
        table: &table,
        probe,
        first_reply: probe,
        progress: &NoProbeProgress,
        timeout: Duration::from_secs(1),
        http_probe: false,
        trust: torvon_endpoint::TrustSource::System,
    };
    let addresses = ["192.0.2.1".parse().expect("an address")];
    scanner.scan(target, &addresses, Position { index: 1, count: 1 })
}
