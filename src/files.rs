//! Writing files without risking what was there before.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

pub fn write_safely(path: &Path, text: &str) -> io::Result<()> {
    let temporary = path.with_added_extension("tmp");
    let result = write_to_disk(&temporary, text).and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn write_to_disk(path: &Path, text: &str) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn empty_folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("oblique-test-{name}"));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir(&folder).unwrap();
        folder
    }

    #[test]
    fn replaces_the_old_contents() {
        let folder = empty_folder("replace");
        let path = folder.join("a.ipynb");
        write_safely(&path, "old").unwrap();
        write_safely(&path, "new").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    }

    #[test]
    fn keeps_the_old_file_if_writing_fails() {
        let folder = empty_folder("fail");
        let path = folder.join("a.ipynb");
        write_safely(&path, "old").unwrap();

        // A folder in the temporary file's place makes writing it fail.
        fs::create_dir(folder.join("a.ipynb.tmp")).unwrap();

        assert!(write_safely(&path, "new").is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    }
}
