//! Internal low-level utilities and helpers for `rapidquery`.
//!
//! - [`write`]: Lightweight [`write::RqWrite`] output trait - faster alternative to `std::fmt::Write`
//!   using `itoa` and `zmij`.
//!
//! - [`template`]: Compile-time parsed `{key}` string templates that write directly into an
//!   [`write::RqWrite`] sink.
//!
//! - [`repr`]: Python `repr(...)` formatting builder.
//!
//! - [`pyutils`]: PyO3 aliases and utilities.
//!
//! - [`json`]: Cached JSON dumper selecting `orjson` when available or stdlib `json` otherwise.

#![allow(unsafe_op_in_unsafe_fn)]

pub mod json;
pub mod pyutils;
pub mod repr;
pub mod template;
pub mod write;
