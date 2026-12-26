//! The Torvon CBOM contract: the types every producer and consumer agrees on.
//!
//! Boundary: types and their own rules only. No serde, no `CycloneDX` knowledge,
//! no file access. The mapping to a document lives in `mapping/`.

mod string_enum;

mod cbom_content;
mod contract_error;
mod contract_version;
mod coverage;
mod crypto_asset;
mod finding;
mod library;
mod location;
mod material;
mod mode;
mod place;
mod pqc;

pub use cbom_content::CbomContent;
pub use contract_error::ContractError;
pub use contract_version::CONTRACT_VERSION;
pub use coverage::{
    Coverage, IncompleteEntry, IncompleteReason, MAX_INCOMPLETE_ENTRIES, MAX_INCOMPLETE_PATH_BYTES,
};
pub use crypto_asset::{AssetKind, CryptoAsset, EndpointAsset, Primitive};
pub use finding::{Context, Finding, Severity, Status, Track};
pub use library::{LibraryFinding, PackageType, Relation};
pub use location::Location;
pub use material::MaterialType;
pub use mode::Mode;
pub use place::{EndpointRef, Place};
pub use pqc::{Family, Pqc};
