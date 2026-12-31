//! Check one ZIP at a time without printing entry names.
use dm_archive::{ZipNameVerdict, inspect_zip_names};
use std::{env, path::Path};

fn main() -> Result<(), &'static str> {
    let mut paths = env::args_os().skip(1).peekable();
    if paths.peek().is_none() {
        return Err("usage: probe_zip_names FILE.zip [...]");
    }
    for (i, path) in paths.enumerate() {
        let e = inspect_zip_names(Path::new(&path)).map_err(|_| "cannot read ZIP metadata")?;
        let verdict = match e.verdict() {
            ZipNameVerdict::InvalidDeclaration => "invalid explicit UTF-8",
            ZipNameVerdict::Unsupported => "unsupported or invalid bytes",
            ZipNameVerdict::Conflict => "conflicting encodings",
            ZipNameVerdict::Utf8 => "UTF-8",
            ZipNameVerdict::Cp932 => "CP932",
            ZipNameVerdict::Ambiguous => "ambiguous",
            ZipNameVerdict::NoInferenceNeeded => "no inference needed",
        };
        println!(
            "#{} {} | declared={} invalid_declared={} ASCII={} UTF8_only={} CP932_only={} both={} neither={}",
            i + 1,
            verdict,
            e.declared,
            e.invalid_declared,
            e.ascii,
            e.utf8_only,
            e.cp932_only,
            e.both,
            e.neither
        );
    }
    Ok(())
}
