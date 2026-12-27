//! Why a contract value cannot be built. Messages name fields, never content.

use std::fmt;

/// A contract value broke one of its own rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractError {
    /// An asset needs an algorithm name.
    EmptyAlgorithm,
    /// An asset needs at least one location.
    NoLocation,
    /// Only an asset of kind algorithm has a primitive.
    PrimitiveWithoutAlgorithm,
    /// A material asset states what the material is.
    MaterialWithoutType,
    /// A finding needs a rule id.
    EmptyRuleId,
    /// A finding points at an asset that does not exist.
    UnknownAsset,
    /// A library identifier is empty or lacks its group.
    BadPackageName,
    /// A library version is empty, too long or looks like an address.
    BadVersionText,
    /// More incomplete entries than the contract allows.
    TooManyIncomplete,
    /// An incomplete entry names a path longer than the contract allows.
    IncompletePathTooLong,
    /// An incomplete entry names no file.
    EmptyIncompletePath,
    /// Only a quantum-vulnerable finding has an algorithm family.
    FamilyWithoutVulnerable,
    /// A searched language is unknown or named twice.
    BadSearchedLanguage,
    /// A not-measured sentence is empty or too long, or there are too many.
    BadNotMeasured,
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadSearchedLanguage => "a searched language is unknown or repeated",
            Self::BadNotMeasured => "the not-measured list is outside the contract limits",
            Self::FamilyWithoutVulnerable => "only a quantum-vulnerable finding has a family",
            Self::EmptyAlgorithm => "an asset needs an algorithm name",
            Self::NoLocation => "an asset needs at least one location",
            Self::PrimitiveWithoutAlgorithm => "only an algorithm asset has a primitive",
            Self::EmptyRuleId => "a finding needs a rule id",
            Self::MaterialWithoutType => "a material asset needs its type of material",
            Self::UnknownAsset => "a finding points at an asset that does not exist",
            Self::BadPackageName => "a library needs a well formed package identifier",
            Self::BadVersionText => "a library version is not acceptable version text",
            Self::TooManyIncomplete => "more incomplete entries than the contract allows",
            Self::IncompletePathTooLong => "an incomplete entry has a path that is too long",
            Self::EmptyIncompletePath => "an incomplete entry needs a path",
        })
    }
}

impl std::error::Error for ContractError {}
