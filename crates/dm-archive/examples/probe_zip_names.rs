//! Read-only experiment. Check one ZIP at a time without printing entry names.
use std::{env, fs::File, path::Path};
use zip::{read::HasZipMetadata, result::ZipResult, ZipArchive};

#[derive(Default)]
struct Evidence {
    declared: usize,
    invalid_declared: usize,
    ascii: usize,
    utf8_only: usize,
    cp932_only: usize,
    both: usize,
    neither: usize,
}

impl Evidence {
    fn observe(&mut self, raw: &[u8], declared: bool) {
        let utf8 = std::str::from_utf8(raw).is_ok();
        // zip also marks validated Unicode Path overrides as UTF-8.
        if declared {
            self.declared += 1;
            self.invalid_declared += usize::from(!utf8);
        } else if raw.is_ascii() {
            self.ascii += 1;
        } else {
            let cp932 = encoding_rs::SHIFT_JIS
                .decode_without_bom_handling_and_without_replacement(raw)
                .is_some();
            match (utf8, cp932) {
                (true, false) => self.utf8_only += 1,
                (false, true) => self.cp932_only += 1,
                (true, true) => self.both += 1,
                (false, false) => self.neither += 1,
            }
        }
    }

    fn verdict(&self) -> &'static str {
        if self.invalid_declared > 0 {
            return "invalid explicit UTF-8";
        }
        if self.neither > 0 {
            return "unsupported or invalid bytes";
        }
        match (self.utf8_only > 0, self.cp932_only > 0) {
            (true, true) => "conflicting encodings",
            (true, false) => "UTF-8",
            (false, true) => "CP932",
            (false, false) if self.both > 0 => "ambiguous",
            (false, false) => "no inference needed",
        }
    }
}

fn inspect(path: &Path) -> ZipResult<Evidence> {
    let mut archive = ZipArchive::new(File::open(path)?)?;
    let mut evidence = Evidence::default();
    for i in 0..archive.len() {
        let entry = archive.by_index_raw(i)?;
        evidence.observe(entry.name_raw(), entry.get_metadata().is_utf8);
    }
    Ok(evidence)
}

fn main() -> Result<(), &'static str> {
    let mut paths = env::args_os().skip(1).peekable();
    if paths.peek().is_none() {
        return Err("usage: probe_zip_names FILE.zip [...]");
    }
    for (i, path) in paths.enumerate() {
        let e = inspect(Path::new(&path)).map_err(|_| "cannot read ZIP metadata")?;
        println!(
            "#{} {} | declared={} invalid_declared={} ASCII={} UTF8_only={} CP932_only={} both={} neither={}",
            i + 1, e.verdict(), e.declared, e.invalid_declared, e.ascii,
            e.utf8_only, e.cp932_only, e.both, e.neither
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_and_ascii_entries_do_not_vote() {
        let mut e = Evidence::default();
        e.observe("日本語.txt".as_bytes(), true);
        e.observe(b"readme.txt", false);
        assert_eq!(e.verdict(), "no inference needed");
        e.observe(b"\xc2\xa9", false);
        assert_eq!(e.verdict(), "ambiguous");
        e.observe("日本語.txt".as_bytes(), false);
        assert_eq!(e.verdict(), "UTF-8");
        e.observe(b"\x95\x5c.txt", false);
        assert_eq!(e.verdict(), "conflicting encodings");
    }

    #[test]
    fn check_real_zip_headers() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        for (file, expected) in [
            ("cp932.zip", "CP932"),
            ("unflagged-utf8.zip", "UTF-8"),
            ("unicode-path.zip", "no inference needed"),
            ("invalid-flagged-utf8.zip", "invalid explicit UTF-8"),
            ("invalid-filename.zip", "unsupported or invalid bytes"),
        ] {
            assert_eq!(
                inspect(&root.join(file)).unwrap().verdict(),
                expected,
                "{file}"
            );
        }
    }
}
