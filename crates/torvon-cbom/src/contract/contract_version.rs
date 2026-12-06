//! The version of this contract, written into every CBOM.

/// Version of the Torvon CBOM contract. Once released, a change to a `torvon:` name or meaning
/// bumps it.
pub const CONTRACT_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    use super::CONTRACT_VERSION;

    #[test]
    fn the_contract_is_at_version_one() {
        assert_eq!(CONTRACT_VERSION, 1);
    }
}
