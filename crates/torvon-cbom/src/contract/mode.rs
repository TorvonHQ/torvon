//! The block cipher mode an asset states.

use super::string_enum::string_enum;

string_enum! {
    /// Mode of a symmetric cipher (the `CycloneDX` 1.6 values).
    Mode {
        /// Cipher block chaining.
        Cbc => "cbc",
        /// Electronic codebook.
        Ecb => "ecb",
        /// Counter with CBC-MAC.
        Ccm => "ccm",
        /// Galois/counter.
        Gcm => "gcm",
        /// Cipher feedback.
        Cfb => "cfb",
        /// Output feedback.
        Ofb => "ofb",
        /// Counter.
        Ctr => "ctr",
        /// Another mode.
        Other => "other",
        /// Not classified.
        Unknown => "unknown",
    }
}
