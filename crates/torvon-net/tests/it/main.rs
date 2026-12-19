//! Integration tests of `torvon-net`, linked as one binary.

#![allow(clippy::expect_used, clippy::panic)] // integration tests fail loudly

mod browser_default;
mod chain;
mod first_reply;
mod head_probe;
mod kx_groups;
mod large_client_hello;
mod no_http;
mod pool;
mod provider_capabilities;
mod server;
mod status;
