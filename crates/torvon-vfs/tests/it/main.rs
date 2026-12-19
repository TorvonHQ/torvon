//! Integration tests of `torvon-vfs`, linked as one binary.

#![allow(clippy::expect_used)] // integration tests fail loudly

mod directory_hostile;
mod directory_speed;
mod directory_walk;
mod output_directory;
mod skipped_entries;
