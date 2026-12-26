//! A cryptographic asset found in a target: described, never copied.

use super::contract_error::ContractError;
use super::location::Location;
use super::material::MaterialType;
use super::mode::Mode;
use super::string_enum::string_enum;

string_enum! {
    /// The form an asset takes.
    AssetKind {
        /// A cryptographic algorithm.
        Algorithm => "algorithm",
        /// A key. Only its metadata is kept, never the key.
        Key => "key",
        /// A certificate. Only its metadata is kept, never the certificate.
        Certificate => "certificate",
        /// A protocol or protocol configuration.
        Protocol => "protocol",
        /// Related cryptographic material that is not a key, such as an IV. Never its value.
        Material => "material",
    }
}

string_enum! {
    /// What an algorithm is used for (the `CycloneDX` 1.6 primitive values).
    Primitive {
        /// Deterministic random bit generator.
        Drbg => "drbg",
        /// Message authentication code.
        Mac => "mac",
        /// Block cipher.
        BlockCipher => "block-cipher",
        /// Stream cipher.
        StreamCipher => "stream-cipher",
        /// Digital signature.
        Signature => "signature",
        /// Hash function.
        Hash => "hash",
        /// Public-key encryption.
        Pke => "pke",
        /// Extendable output function.
        Xof => "xof",
        /// Key derivation function.
        Kdf => "kdf",
        /// Key agreement.
        KeyAgree => "key-agree",
        /// Key encapsulation mechanism.
        Kem => "kem",
        /// Authenticated encryption.
        Ae => "ae",
        /// Combiner of several algorithms.
        Combiner => "combiner",
        /// Another primitive.
        Other => "other",
        /// Not classified.
        Unknown => "unknown",
    }
}

/// What only a component of a network endpoint scan carries. Such an asset is never merged with
/// another one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EndpointAsset {
    /// The stable reference of the component.
    pub bom_ref: String,
    /// Its `torvon:` properties as name and value, in the order written.
    pub properties: Vec<(String, String)>,
}

/// A cryptographic asset and every place it was seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CryptoAsset {
    /// The form of the asset.
    pub kind: AssetKind,
    /// Name as the rule catalog spells it. Never key bytes.
    pub algorithm: String,
    /// What the algorithm is for; `Unknown` for every kind but `Algorithm`.
    pub primitive: Primitive,
    /// Key size in bits, when detectable.
    pub key_size: Option<u32>,
    /// Block cipher mode, when the name states one; only on an algorithm.
    pub mode: Option<Mode>,
    /// What the material is; set exactly on a `Material` asset.
    pub material_type: Option<MaterialType>,
    /// Where it was seen; never empty.
    pub locations: Vec<Location>,
    /// Set only for a component of a network endpoint scan.
    pub endpoint: Option<EndpointAsset>,
}

impl CryptoAsset {
    /// Builds an asset, enforcing the contract rules.
    pub fn new(
        kind: AssetKind,
        algorithm: impl Into<String>,
        primitive: Primitive,
        key_size: Option<u32>,
        locations: Vec<Location>,
    ) -> Result<Self, ContractError> {
        let algorithm = algorithm.into();
        if algorithm.trim().is_empty() {
            return Err(ContractError::EmptyAlgorithm);
        }
        if locations.is_empty() {
            return Err(ContractError::NoLocation);
        }
        if kind != AssetKind::Algorithm && primitive != Primitive::Unknown {
            return Err(ContractError::PrimitiveWithoutAlgorithm);
        }
        Ok(Self {
            kind,
            algorithm,
            primitive,
            key_size,
            mode: None,
            material_type: None,
            locations,
            endpoint: None,
        })
    }

    /// The same asset with the mode its name states. Only an algorithm has one; any other
    /// asset stays without.
    #[must_use]
    pub fn with_mode(mut self, mode: Option<Mode>) -> Self {
        self.mode = mode.filter(|_| self.kind == AssetKind::Algorithm);
        self
    }

    /// The same asset with its kind of material. Only a material asset has one; any other
    /// asset stays without.
    #[must_use]
    pub fn with_material(mut self, material: Option<MaterialType>) -> Self {
        self.material_type = material.filter(|_| self.kind == AssetKind::Material);
        self
    }

    /// The same asset as a component of an endpoint scan.
    #[must_use]
    pub fn on_endpoint(mut self, endpoint: EndpointAsset) -> Self {
        self.endpoint = Some(endpoint);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{AssetKind, ContractError, CryptoAsset, Location, Primitive};

    fn place() -> Vec<Location> {
        vec![Location::new("a.java", Some(3))]
    }

    #[test]
    fn every_enum_value_round_trips_through_its_text() {
        for kind in AssetKind::ALL {
            assert_eq!(AssetKind::parse(kind.as_str()), Some(*kind));
        }
        for primitive in Primitive::ALL {
            assert_eq!(Primitive::parse(primitive.as_str()), Some(*primitive));
        }
        assert_eq!(AssetKind::parse("nope"), None);
    }

    #[test]
    fn a_valid_asset_is_built() {
        let asset = CryptoAsset::new(
            AssetKind::Algorithm,
            "RSA",
            Primitive::Pke,
            Some(2048),
            place(),
        );
        assert!(asset.is_ok());
    }

    #[test]
    fn an_empty_algorithm_is_rejected() {
        let asset = CryptoAsset::new(AssetKind::Algorithm, " ", Primitive::Pke, None, place());
        assert_eq!(asset, Err(ContractError::EmptyAlgorithm));
    }

    #[test]
    fn an_asset_without_a_location_is_rejected() {
        let asset = CryptoAsset::new(AssetKind::Algorithm, "RSA", Primitive::Pke, None, vec![]);
        assert_eq!(asset, Err(ContractError::NoLocation));
    }

    #[test]
    fn only_an_algorithm_has_a_primitive() {
        let asset = CryptoAsset::new(AssetKind::Key, "RSA", Primitive::Pke, None, place());
        assert_eq!(asset, Err(ContractError::PrimitiveWithoutAlgorithm));
        let key = CryptoAsset::new(
            AssetKind::Key,
            "RSA",
            Primitive::Unknown,
            Some(2048),
            place(),
        );
        assert!(key.is_ok());
    }
}
