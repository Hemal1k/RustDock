//! Reading and writing the files of the dock so that a crash or a power cut does not lose them.
//!
//! The package of the Store has to write into the existing files (a new file with the name of the old one would land in
//! its own copy of the folder), so nothing is renamed over them: each text goes first into a copy beside (`.bak`), then
//! into the file. Whichever of the two was cut off, the other one is whole.

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn beside(file: &Path, end: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(end);
    name.into()
}

fn put(file: &Path, text: &str) -> io::Result<()> {
    let mut f = File::create(file)?;
    f.write_all(text.as_bytes())?;
    // on the disk, not only in the memory of Windows
    f.sync_all()
}

/// Writes the text into the file, with a whole copy on the disk all the time.
pub fn write(file: &Path, text: &str) -> io::Result<()> {
    let copy = beside(file, ".bak");
    if put(&copy, text).is_err() {
        // a disk without room for it: the file itself matters more
        let _ = std::fs::remove_file(copy);
    }
    put(file, text)
}

/// What `read` makes of the file. One that is there but damaged is kept as `.bad`, and its copy is read instead. None
/// for a file that is not there, or when neither can be read.
pub fn load<T>(file: &Path, read: impl Fn(&str) -> Option<T>) -> Option<T> {
    let bytes = std::fs::read(file).ok()?;
    if let Some(value) = std::str::from_utf8(&bytes).ok().and_then(&read) {
        return Some(value);
    }
    let _ = std::fs::write(beside(file, ".bad"), &bytes);
    let copy = std::fs::read_to_string(beside(file, ".bak")).ok()?;
    let value = read(&copy)?;
    let _ = put(file, &copy);
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_comes_back_from_its_copy() {
        let folder = std::env::temp_dir().join(format!("rustdock-store-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("list.json");
        let read = |t: &str| crate::tray::read(t);
        assert_eq!(load(&file, read), None);
        write(&file, r#"["a"]"#).unwrap();
        assert_eq!(load(&file, read), Some(vec!["a".to_string()]));
        // cut off, and full of zeros as after a power cut
        for damaged in [&b"[\"a"[..], &[0; 40]] {
            std::fs::write(&file, damaged).unwrap();
            assert_eq!(load(&file, read), Some(vec!["a".to_string()]));
            assert_eq!(std::fs::read(beside(&file, ".bad")).unwrap(), damaged);
            assert_eq!(std::fs::read_to_string(&file).unwrap(), r#"["a"]"#);
        }
        // the copy is damaged too: nothing, but the file stays as it was
        std::fs::write(beside(&file, ".bak"), "[").unwrap();
        std::fs::write(&file, "[1").unwrap();
        assert_eq!(load(&file, read), None);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "[1");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
