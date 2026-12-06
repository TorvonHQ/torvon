//! The `CycloneDX` 1.6 schema, embedded and compiled once. Nothing is fetched.

use jsonschema::{Retrieve, Uri, Validator};
use serde_json::Value;
use std::sync::OnceLock;

const BOM_SCHEMA: &str = include_str!("../../schemas/bom-1.6.schema.json");
const SPDX_SCHEMA: &str = include_str!("../../schemas/spdx.schema.json");
const JSF_SCHEMA: &str = include_str!("../../schemas/jsf-0.82.schema.json");

/// Serves the two schemas that `bom-1.6` refers to; every other reference fails.
struct EmbeddedSchemas;

impl Retrieve for EmbeddedSchemas {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        let text = match uri.as_str() {
            "http://cyclonedx.org/schema/spdx.schema.json" => SPDX_SCHEMA,
            "http://cyclonedx.org/schema/jsf-0.82.schema.json" => JSF_SCHEMA,
            _ => return Err("reference outside the embedded schemas".into()),
        };
        Ok(serde_json::from_str(text)?)
    }
}

/// The compiled `CycloneDX` 1.6 validator, or `None` if the embedded schema is broken.
pub fn bom_validator() -> Option<&'static Validator> {
    static VALIDATOR: OnceLock<Option<Validator>> = OnceLock::new();
    VALIDATOR.get_or_init(compile).as_ref()
}

fn compile() -> Option<Validator> {
    let schema: Value = serde_json::from_str(BOM_SCHEMA).ok()?;
    jsonschema::options()
        .with_retriever(EmbeddedSchemas)
        .build(&schema)
        .ok()
}

#[cfg(test)]
mod tests {
    use super::{bom_validator, BOM_SCHEMA, JSF_SCHEMA, SPDX_SCHEMA};
    use sha2::{Digest, Sha256};
    use std::fmt::Write;

    fn sha256_hex(text: &str) -> String {
        Sha256::digest(text.as_bytes())
            .iter()
            .fold(String::new(), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            })
    }

    #[test]
    fn embedded_files_match_the_recorded_checksums() {
        let readme = include_str!("../../schemas/README.md");
        for schema in [BOM_SCHEMA, SPDX_SCHEMA, JSF_SCHEMA] {
            let digest = sha256_hex(schema);
            assert!(readme.contains(&digest), "checksum {digest} not recorded");
        }
    }

    #[test]
    fn the_schema_compiles_offline() {
        assert!(bom_validator().is_some());
    }
}
