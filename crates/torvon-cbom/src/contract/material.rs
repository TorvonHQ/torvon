//! Related cryptographic material that is not a key: what it is, never its value.

use super::string_enum::string_enum;

string_enum! {
    /// The kind of material (values of `CycloneDX` 1.6).
    MaterialType {
        /// An initialization vector.
        InitializationVector => "initialization-vector",
        /// A number used once.
        Nonce => "nonce",
        /// A password.
        Password => "password",
        /// A symmetric key given as material to another call.
        SecretKey => "secret-key",
        /// Other material, such as algorithm parameters.
        Other => "other",
    }
}
