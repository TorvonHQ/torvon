//! A finding as a report lists it, and the order of the list.

use torvon_cbom::{
    AssetKind, CbomContent, Context, CryptoAsset, Family, Finding, Mode, Pqc, Primitive, Severity,
    Status, Track,
};
use torvon_rules::Language;

/// Most findings a report lists. The counts still cover all of them.
pub const MAX_LISTED_FINDINGS: usize = 100_000;

/// One finding with the facts of its asset. Holds no source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindingView {
    /// Identifier of the rule that fired.
    pub rule: String,
    /// The form of the asset.
    pub asset: AssetKind,
    /// What the algorithm is for; `Unknown` unless the asset is an algorithm.
    pub primitive: Primitive,
    /// Name of the algorithm as the rule catalogue spells it.
    pub algorithm: String,
    /// Block cipher mode, when the name states one.
    pub mode: Option<Mode>,
    /// The name as the source writes it, when it differs from `algorithm`.
    pub name_as_written: Option<String>,
    /// Key size in bits, when known.
    pub key_size: Option<u32>,
    /// How serious it is.
    pub severity: Severity,
    /// Production code or test code.
    pub context: Context,
    /// Language identifier of the scanned file.
    pub language: String,
    /// Path relative to the scanned root, `/` separated.
    pub file: String,
    /// Line, 1-based, when known.
    pub line: Option<u32>,
    /// What to do, in the rule's words.
    pub recommendation: String,
    /// Post-quantum classification.
    pub pqc: Pqc,
    /// Algorithm family of a vulnerable finding.
    pub family: Option<Family>,
    /// Migration track, when the rule states one.
    pub track: Option<Track>,
    /// Exposure, when the rule states one.
    pub status: Option<Status>,
}

/// The position of a language in the catalogue order (`java`, `go`, `csharp`, `ts`, `js`,
/// `python`); a language the catalogue does not know sorts after all of them.
pub(super) fn language_rank(language: &str) -> usize {
    Language::parse(language)
        .and_then(|known| {
            Language::ALL
                .iter()
                .position(|candidate| *candidate == known)
        })
        .unwrap_or(Language::ALL.len())
}

type Pair<'a> = (&'a Finding, &'a CryptoAsset);

/// Every field a report shows, so that two findings that differ in anything come out in the
/// same order whatever order the scan listed them in. A tuple compares at most twelve fields,
/// so the key is nested: severity, vulnerable first, then the place and the rest.
type SortKey<'a> = (Severity, bool, Place<'a>, Facts<'a>);

type Place<'a> = (usize, &'a str, &'a str, Option<u32>, &'a str);

type Facts<'a> = (
    AssetKind,
    &'a str,
    Primitive,
    (Option<u32>, Option<Mode>),
    Context,
    (&'a str, &'a Option<String>),
    (Pqc, Option<Family>, Option<Track>, Option<Status>),
);

fn sort_key<'a>((finding, asset): &Pair<'a>) -> SortKey<'a> {
    (
        finding.severity,
        finding.pqc != Pqc::Vulnerable,
        (
            language_rank(&finding.language),
            &finding.language,
            finding.place.path(),
            finding.place.line(),
            &finding.rule_id,
        ),
        (
            asset.kind,
            &asset.algorithm,
            asset.primitive,
            (asset.key_size, asset.mode),
            finding.context,
            (&finding.recommendation, &finding.name_as_written),
            (finding.pqc, finding.family, finding.track, finding.status),
        ),
    )
}

fn view((finding, asset): Pair<'_>) -> FindingView {
    FindingView {
        rule: finding.rule_id.clone(),
        asset: asset.kind,
        primitive: asset.primitive,
        algorithm: asset.algorithm.clone(),
        mode: asset.mode,
        name_as_written: finding.name_as_written.clone(),
        key_size: asset.key_size,
        severity: finding.severity,
        context: finding.context,
        language: finding.language.clone(),
        file: finding.place.path().to_string(),
        line: finding.place.line(),
        recommendation: finding.recommendation.clone(),
        pqc: finding.pqc,
        // A CBOM read from elsewhere may lack the family of a vulnerable finding.
        family: (finding.pqc == Pqc::Vulnerable).then(|| finding.family.unwrap_or(Family::Unknown)),
        track: finding.track,
        status: finding.status,
    }
}

/// The first `limit` findings in report order, and how many were left out. The order is total:
/// severity (most serious first), quantum-vulnerable first, language in catalogue order, file, line, rule id, then every
/// other field shown, so it does not depend on how the scan listed them. Only the findings kept
/// are copied.
///
/// A finding whose asset is missing is skipped; `CbomContent::check` rules that out first.
pub(super) fn sorted(content: &CbomContent, limit: usize) -> (Vec<FindingView>, usize) {
    let mut pairs: Vec<Pair<'_>> = content
        .findings
        .iter()
        .filter_map(|finding| Some((finding, content.assets.get(finding.asset)?)))
        .collect();
    pairs.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
    let left_out = pairs.len().saturating_sub(limit);
    pairs.truncate(limit);
    (pairs.into_iter().map(view).collect(), left_out)
}
