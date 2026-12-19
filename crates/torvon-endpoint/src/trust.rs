//! Where the trust anchors of a chain validation come from (FR-013).

/// The source of the trust anchors of a run. No output records it in this release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustSource {
    /// The operating system's trust store.
    System,
    /// A file given with `--ca-file`.
    File,
}

impl TrustSource {
    /// The fixed word written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::File => "file",
        }
    }
}
