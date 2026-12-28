//! Files for the command line and the app, so that both have the same care for the user's work.
//!
//! A file is read up to a size limit. A file is written beside its place and takes its name at the end, so that a full
//! disk or a crash never leaves a cut-off file under the name.

#![forbid(unsafe_code)]

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

/// Larger files are refused before they are read into memory.
pub const MAX_BYTES: u64 = 64 * 1024 * 1024;

/// Reads a text up to [`MAX_BYTES`].
///
/// # Errors
///
/// Where it cannot be read, is larger, or is not UTF-8.
pub fn read_text(from: impl Read) -> io::Result<String> {
    let refuse = |reason: String| io::Error::new(io::ErrorKind::InvalidData, reason);
    let mut bytes = Vec::new();
    from.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(refuse(format!("larger than {} MiB", MAX_BYTES / 1024 / 1024)));
    }
    String::from_utf8(bytes).map_err(|_| refuse("not UTF-8 text".to_owned()))
}

/// Reads a text file up to [`MAX_BYTES`].
///
/// # Errors
///
/// As [`read_text`].
pub fn read(path: &Path) -> io::Result<String> {
    read_text(File::open(path)?)
}

/// Writes a file whole or not at all: a file beside it gets the text and takes the name at the end. A program that is
/// killed in between can leave an empty file where there was none.
///
/// # Errors
///
/// Where it cannot be written, or exists and `overwrite` is false. What was there before stays.
pub fn write(path: &Path, text: &str, overwrite: bool) -> io::Result<()> {
    let create = |path: &Path| OpenOptions::new().write(true).create_new(true).open(path);
    if !overwrite {
        // Takes the name, and fails when a file has appeared since the first look. From here on the empty file is ours.
        create(path)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}.part", std::process::id()));
    let part = path.with_file_name(name);
    let written = create(&part).and_then(|mut file| {
        let done = file.write_all(text.as_bytes()).and_then(|()| file.sync_all());
        // Windows renames no open file.
        drop(file);
        let done = done.and_then(|()| fs::rename(&part, path));
        if done.is_err() {
            // What is left of the unfinished file is of no use; the first error is the one to report.
            let _ = fs::remove_file(&part);
        }
        done
    });
    if written.is_err() && !overwrite {
        let _ = fs::remove_file(path);
    }
    written
}

/// Whether two paths lead to one file.
#[must_use]
pub fn is_same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Whether two outputs would land in one file, also when it does not exist yet or is spelled in two ways.
#[must_use]
pub fn is_same_target(a: &Path, b: &Path) -> bool {
    if a == b || is_same_file(a, b) {
        return true;
    }
    let place = |path: &Path| {
        let folder = match path.parent() {
            Some(folder) if !folder.as_os_str().is_empty() => folder,
            _ => Path::new("."),
        };
        let name = path.file_name()?.to_string_lossy().into_owned();
        // These systems take names that differ only in capitals for one file.
        let name = if cfg!(any(windows, target_os = "macos")) {
            name.to_lowercase()
        } else {
            name
        };
        Some((folder.canonicalize().ok()?, name))
    };
    place(a).is_some_and(|a| Some(a) == place(b))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// An empty folder of this test.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("coypu-designer-files-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir(&folder).unwrap();
        folder
    }

    fn names(folder: &Path) -> Vec<String> {
        let entries = fs::read_dir(folder).unwrap();
        let mut names: Vec<_> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_file_is_written_whole_and_replaced_only_on_request() {
        let folder = folder("whole");
        let path = folder.join("a.txt");
        write(&path, "one", false).unwrap();
        assert_eq!(
            write(&path, "two", false).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(read(&path).unwrap(), "one");
        write(&path, "two", true).unwrap();
        assert_eq!(read(&path).unwrap(), "two");
        assert_eq!(names(&folder), ["a.txt"], "nothing else is left");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_failed_write_leaves_the_old_file() {
        let folder = folder("failed");
        let path = folder.join("a.txt");
        // A folder with a file in it cannot be replaced by a file.
        fs::create_dir(&path).unwrap();
        fs::write(path.join("inside"), "old").unwrap();
        assert!(write(&path, "new", true).is_err());
        assert_eq!(names(&folder), ["a.txt"]);
        assert_eq!(names(&path), ["inside"]);
        assert!(write(&folder.join("missing").join("a.txt"), "new", false).is_err());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_is_no_text_is_refused() {
        assert_eq!(
            read_text(&b"\xff\xfe"[..]).unwrap_err().to_string(),
            "not UTF-8 text"
        );
        let endless = io::repeat(b'a');
        assert_eq!(read_text(endless).unwrap_err().to_string(), "larger than 64 MiB");
    }

    #[test]
    fn one_place_in_two_spellings_is_found() {
        let folder = folder("spelling");
        let (a, b) = (folder.join("new.json"), folder.join(".").join("new.json"));
        assert!(is_same_target(&a, &b));
        assert!(!is_same_target(&a, &folder.join("other.json")));
        assert!(!is_same_file(&a, &b), "it does not exist yet");
        fs::remove_dir_all(folder).unwrap();
    }
}
