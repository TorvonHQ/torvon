//! Arguments of `torvon rules list`.

use super::choices::Lang;
use clap::Args;

/// Options of `rules list`.
#[derive(Debug, Clone, Args)]
pub struct RulesListArgs {
    /// Only rules for these languages.
    #[arg(short, long, value_name = "LANGS", value_delimiter = ',')]
    pub lang: Vec<Lang>,
}
