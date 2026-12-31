use std::{fs::File, path::Path};
use zip::{ZipArchive, result::ZipResult};

/// PKWARE ZIP general purpose bit 11 (Language Encoding Flag / EFS): filenames are UTF-8.
const ZIP_UTF8_FLAG: u16 = 1 << 11;

pub(crate) fn is_utf8_flagged(flags: u16) -> bool {
    flags & ZIP_UTF8_FLAG != 0
}

#[derive(Debug, PartialEq, Eq)]
pub enum ZipNameVerdict {
    Utf8,
    Cp932,
    Ambiguous,
    NoInferenceNeeded,
    Conflict,
    Unsupported,
    InvalidDeclaration,
}

/// Aggregate filename evidence. Explicit Unicode and ASCII do not vote.
#[derive(Default)]
pub struct ZipNameReport {
    pub declared: usize,
    pub invalid_declared: usize,
    pub ascii: usize,
    pub utf8_only: usize,
    pub cp932_only: usize,
    pub both: usize,
    pub neither: usize,
}

impl ZipNameReport {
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

    pub fn verdict(&self) -> ZipNameVerdict {
        use ZipNameVerdict::*;
        if self.invalid_declared > 0 {
            return InvalidDeclaration;
        }
        if self.neither > 0 {
            return Unsupported;
        }
        match (self.utf8_only > 0, self.cp932_only > 0) {
            (true, true) => Conflict,
            (true, false) => Utf8,
            (false, true) => Cp932,
            (false, false) if self.both > 0 => Ambiguous,
            (false, false) => NoInferenceNeeded,
        }
    }
}

pub(crate) fn scan(archive: &mut ZipArchive<File>) -> ZipResult<ZipNameReport> {
    let mut evidence = ZipNameReport::default();
    for i in 0..archive.len() {
        let entry = archive.by_index_raw(i)?;
        evidence.observe(entry.name_raw(), is_utf8_flagged(entry.flags().as_u16()));
    }
    Ok(evidence)
}

/// Inspect entry headers without unpacking data or disclosing filenames.
pub fn inspect_zip_names(path: &Path) -> ZipResult<ZipNameReport> {
    scan(&mut ZipArchive::new(File::open(path)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_and_ascii_entries_do_not_vote() {
        let mut e = ZipNameReport::default();
        e.observe("日本語.txt".as_bytes(), true);
        e.observe(b"readme.txt", false);
        assert_eq!(e.verdict(), ZipNameVerdict::NoInferenceNeeded);
        e.observe(b"\xc2\xa9", false);
        assert_eq!(e.verdict(), ZipNameVerdict::Ambiguous);
        e.observe("日本語.txt".as_bytes(), false);
        assert_eq!(e.verdict(), ZipNameVerdict::Utf8);
        e.observe(b"\x95\x5c.txt", false);
        assert_eq!(e.verdict(), ZipNameVerdict::Conflict);
    }

    #[test]
    fn check_real_zip_headers() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        for (file, expected) in [
            ("cp932.zip", ZipNameVerdict::Cp932),
            ("unflagged-utf8.zip", ZipNameVerdict::Utf8),
            ("unicode-path.zip", ZipNameVerdict::NoInferenceNeeded),
            (
                "invalid-flagged-utf8.zip",
                ZipNameVerdict::InvalidDeclaration,
            ),
            ("invalid-filename.zip", ZipNameVerdict::Unsupported),
        ] {
            assert_eq!(
                inspect_zip_names(&root.join(file)).unwrap().verdict(),
                expected,
                "{file}"
            );
        }
    }
}
