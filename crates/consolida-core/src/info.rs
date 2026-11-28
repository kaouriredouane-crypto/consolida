//! Application identity, shared by every backend.

use serde::{Deserialize, Serialize};

/// Basic information about the running core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AppInfo {
    /// Product name.
    pub name: String,
    /// Version of `consolida-core` (kept equal to the application version).
    pub core_version: String,
    /// Schema version of the project file this core understands.
    pub schema_version: u32,
}

/// Current project file schema version.
pub const SCHEMA_VERSION: u32 = 0;

/// Returns the identity of the core.
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "Consolida".to_owned(),
        core_version: env!("CARGO_PKG_VERSION").to_owned(),
        schema_version: SCHEMA_VERSION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_reports_package_version() {
        let info = app_info();
        assert_eq!(info.name, "Consolida");
        assert_eq!(info.core_version, env!("CARGO_PKG_VERSION"));
    }
}
