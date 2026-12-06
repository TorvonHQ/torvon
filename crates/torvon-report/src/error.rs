//! Why a report could not be built.

use std::fmt;

use torvon_cbom::ContractError;

/// Why a report could not be built or rendered. Names the cause only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportError {
    /// The scan result broke a rule of the CBOM contract.
    Contract(ContractError),
    /// A document could not be serialized. Carries no detail on purpose: the serializer's own
    /// message could repeat text from the scanned tree.
    Serialize,
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Contract(error) => {
                write!(f, "the scan result is not a valid CBOM content: {error}")
            }
            Self::Serialize => f.write_str("the report could not be serialized"),
        }
    }
}

impl std::error::Error for ReportError {}

impl From<ContractError> for ReportError {
    fn from(error: ContractError) -> Self {
        Self::Contract(error)
    }
}
