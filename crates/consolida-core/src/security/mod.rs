//! Security primitives (CLAUDE.md §7, ARCHITECTURE §6): permissions,
//! key envelopes, password policy and login throttling. Pure code: the
//! host provides the clock; randomness comes from the OS (`getrandom`).

pub mod crypto;
pub mod password;
pub mod permissions;
pub mod throttle;
