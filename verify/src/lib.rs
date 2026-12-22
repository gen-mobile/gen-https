//! What Kani checks (tools/kani_check.py). The source is the crate's own
//! file, not a copy.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

#[path = "../../src/url.rs"]
pub mod url;
