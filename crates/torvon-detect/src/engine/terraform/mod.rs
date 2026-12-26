//! Terraform: the resources of one file, the values of their arguments and the findings the
//! declaration rules make of them. No name of a provider, resource, argument or value is here.

mod blocks;
mod evaluate;
mod finding;
mod guard;
mod listener;
mod table;
mod value;

pub use evaluate::File;
pub use guard::refusal;
pub use table::Table;
