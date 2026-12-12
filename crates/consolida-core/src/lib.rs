//! `consolida-core` — the single source of truth for Consolida's business
//! computations (CLAUDE.md C6).
//!
//! This crate is pure: it performs no I/O. It is compiled natively (Tauri)
//! and to WebAssembly (browser demo mode, UI tests, share viewer).

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![deny(clippy::float_arithmetic)]

pub mod analytic;
pub mod api;
pub mod assets;
pub mod audit;
pub mod backup;
pub mod balance;
pub mod billing;
pub mod budget;
pub mod consolidation;
pub mod demo;
pub mod error;
pub mod ifrs;
pub mod ifrs_statements;
pub mod import;
pub mod info;
pub mod money;
pub mod pedagogy;
pub mod project;
pub mod receivables;
pub mod security;
pub mod share;
pub mod statements;
pub mod statutory;
pub mod treasury;

pub use error::AppError;
pub use info::{app_info, AppInfo};
pub use money::{allocate_largest_remainder, split_evenly, AllocationError, Money, MoneyError};

#[cfg(target_arch = "wasm32")]
mod wasm;
