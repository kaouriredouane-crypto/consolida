//! `consolida-store` — the encrypted project file (`.cbh`) for the desktop
//! application: SQLCipher database, key envelopes in a clear header,
//! versioned migrations and encrypted backups with rotation.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod backups;
pub mod container;
pub mod migrations;
pub mod sql;

pub use sql::SqlRepository;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreFailure {
    #[error("not a Consolida project file")]
    NotAProject,
    #[error("project file made by a newer version ({0})")]
    TooNew(u32),
    #[error("the project is locked")]
    Locked,
    #[error("input/output error: {0}")]
    Io(String),
}
