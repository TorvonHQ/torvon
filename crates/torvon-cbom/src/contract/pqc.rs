//! Post-quantum classification of a finding.

use super::string_enum::string_enum;

string_enum! {
    /// What a finding means for the post-quantum migration.
    Pqc {
        /// The match proves an algorithm a quantum computer could break.
        Vulnerable => "vulnerable",
        /// A post-quantum algorithm is in use.
        PostQuantum => "post-quantum",
        /// A classical and a post-quantum algorithm combined.
        Hybrid => "hybrid",
        /// Not marked. It does not mean safe.
        NotFlagged => "not-flagged",
    }
}

string_enum! {
    /// Algorithm family of a vulnerable finding.
    Family {
        /// RSA.
        Rsa => "rsa",
        /// Every elliptic-curve use.
        EllipticCurve => "elliptic-curve",
        /// Finite-field Diffie-Hellman.
        DiffieHellman => "diffie-hellman",
        /// DSA.
        Dsa => "dsa",
        /// `ElGamal`.
        Elgamal => "elgamal",
        /// The match does not prove one family.
        Unknown => "unknown",
    }
}

impl Family {
    /// True for a family whose strength is read from a key size in bits, on one scale: an
    /// elliptic curve size is not.
    #[must_use]
    pub const fn is_sized_by_bits(self) -> bool {
        matches!(self, Self::Rsa | Self::Dsa | Self::DiffieHellman)
    }
}
