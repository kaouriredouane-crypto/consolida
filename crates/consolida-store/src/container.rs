//! The `.cbh` container (ARCHITECTURE §6.1, choice made in phase 1): an
//! uncompressed zip holding
//! - `header.json`: format version and the key envelopes (in clear: they
//!   are useless without a password or the recovery key);
//! - `db.sqlcipher`: the SQLCipher database (AES-256), opened by the data
//!   key that the envelopes protect.
//!
//! While a project is open, the database lives in a private working copy
//! (encrypted as well); the container is rewritten atomically
//! (temporary file + rename) after every change.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use consolida_core::security::crypto::Envelope;
use serde::{Deserialize, Serialize};

use crate::StoreFailure;

pub const FORMAT: &str = "consolida-project";
pub const FORMAT_VERSION: u32 = 1;
const HEADER: &str = "header.json";
const DATABASE: &str = "db.sqlcipher";
/// Limits against malicious files (zip bombs, ARCHITECTURE §7).
const MAX_HEADER: u64 = 1 << 20;
const MAX_DATABASE: u64 = 4 << 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Header {
    pub format: String,
    pub format_version: u32,
    pub app_version: String,
    pub envelopes: Vec<Envelope>,
}

impl Header {
    pub fn new() -> Self {
        Self {
            format: FORMAT.to_owned(),
            format_version: FORMAT_VERSION,
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            envelopes: Vec::new(),
        }
    }
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}

fn io(e: impl std::fmt::Display) -> StoreFailure {
    StoreFailure::Io(e.to_string())
}

/// Reads the header and extracts the database to `db_out`.
pub fn read(container: &Path, db_out: &Path) -> Result<Header, StoreFailure> {
    let file = File::open(container).map_err(io)?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| StoreFailure::NotAProject)?;
    let header: Header = {
        let entry = zip.by_name(HEADER).map_err(|_| StoreFailure::NotAProject)?;
        if entry.size() > MAX_HEADER {
            return Err(StoreFailure::NotAProject);
        }
        let mut text = String::new();
        entry.take(MAX_HEADER).read_to_string(&mut text).map_err(io)?;
        serde_json::from_str(&text).map_err(|_| StoreFailure::NotAProject)?
    };
    if header.format != FORMAT {
        return Err(StoreFailure::NotAProject);
    }
    if header.format_version > FORMAT_VERSION {
        return Err(StoreFailure::TooNew(header.format_version));
    }
    let mut entry = zip.by_name(DATABASE).map_err(|_| StoreFailure::NotAProject)?;
    if entry.size() > MAX_DATABASE {
        return Err(StoreFailure::NotAProject);
    }
    let mut out = File::create(db_out).map_err(io)?;
    std::io::copy(&mut (&mut entry).take(MAX_DATABASE), &mut out).map_err(io)?;
    out.sync_all().map_err(io)?;
    Ok(header)
}

/// Reads only the header (to list envelopes before unlocking).
pub fn read_header(container: &Path) -> Result<Header, StoreFailure> {
    let file = File::open(container).map_err(io)?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| StoreFailure::NotAProject)?;
    let entry = zip.by_name(HEADER).map_err(|_| StoreFailure::NotAProject)?;
    let mut text = String::new();
    entry.take(MAX_HEADER).read_to_string(&mut text).map_err(io)?;
    serde_json::from_str(&text).map_err(|_| StoreFailure::NotAProject)
}

/// Writes the container atomically: `<target>.tmp`, flush, rename.
pub fn write(target: &Path, header: &Header, db: &Path) -> Result<(), StoreFailure> {
    let tmp: PathBuf = {
        let mut name = target.file_name().map(|n| n.to_os_string()).unwrap_or_default();
        name.push(".tmp");
        target.with_file_name(name)
    };
    {
        let file = File::create(&tmp).map_err(io)?;
        let mut zip = zip::ZipWriter::new(file);
        let options =
            zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file(HEADER, options).map_err(io)?;
        zip.write_all(serde_json::to_string_pretty(header).map_err(io)?.as_bytes())
            .map_err(io)?;
        zip.start_file(DATABASE, options.large_file(true)).map_err(io)?;
        let mut source = File::open(db).map_err(io)?;
        std::io::copy(&mut source, &mut zip).map_err(io)?;
        let file = zip.finish().map_err(io)?;
        file.sync_all().map_err(io)?;
    }
    fs::rename(&tmp, target).map_err(io)?;
    Ok(())
}
