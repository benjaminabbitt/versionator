use coded_diagnostic::Diagnostic;
use std::path::Path;

use file_system::{Fs, Perms, Rooted};
use os::Mode;

use super::*;

fn put(fs: &Rooted, path: &str, text: &str) {
    let path = Path::new(path);
    fs.create_dir_all(path.parent().unwrap(), Mode::DIR)
        .unwrap();
    fs.write_atomic(path, text.as_bytes(), Perms::KeepOr(Mode::FILE))
        .unwrap();
}

#[test]
fn test_the_version_file_in_the_directory_is_found() {
    let fs = Rooted::temp().unwrap();
    put(&fs, "/p/VERSION", "1.0.0\n");
    let found = VersionFile::new(&fs).find(Path::new("/p"), None).unwrap();
    assert_eq!(found, Some(Path::new("/p/VERSION").to_path_buf()));
}

#[test]
fn test_the_nearest_version_file_above_is_found() {
    let fs = Rooted::temp().unwrap();
    put(&fs, "/p/VERSION", "1.0.0");
    put(&fs, "/p/a/VERSION", "2.0.0");
    fs.create_dir_all(Path::new("/p/a/b/c"), Mode::DIR).unwrap();
    let found = VersionFile::new(&fs)
        .find(Path::new("/p/a/b/c"), None)
        .unwrap();
    assert_eq!(found, Some(Path::new("/p/a/VERSION").to_path_buf()));
}

#[test]
fn test_the_walk_looks_in_the_stop_directory_and_no_higher() {
    let fs = Rooted::temp().unwrap();
    put(&fs, "/VERSION", "9.0.0");
    put(&fs, "/repo/VERSION", "1.0.0");
    fs.create_dir_all(Path::new("/repo/sub"), Mode::DIR)
        .unwrap();
    let files = VersionFile::new(&fs);
    let sub = Path::new("/repo/sub");
    let repo = Path::new("/repo");
    assert_eq!(
        files.find(sub, Some(repo)).unwrap(),
        Some(Path::new("/repo/VERSION").to_path_buf())
    );
}

#[test]
fn test_above_the_stop_directory_is_not_searched() {
    let fs = Rooted::temp().unwrap();
    put(&fs, "/VERSION", "9.0.0");
    fs.create_dir_all(Path::new("/repo/sub"), Mode::DIR)
        .unwrap();
    let files = VersionFile::new(&fs);
    assert_eq!(
        files
            .find(Path::new("/repo/sub"), Some(Path::new("/repo")))
            .unwrap(),
        None
    );
    assert_eq!(
        files.find(Path::new("/repo/sub"), None).unwrap(),
        Some(Path::new("/VERSION").to_path_buf()),
        "without a repository the walk goes to the top"
    );
}

#[test]
fn test_finding_never_creates_the_file() {
    let fs = Rooted::temp().unwrap();
    fs.create_dir_all(Path::new("/p"), Mode::DIR).unwrap();
    assert_eq!(
        VersionFile::new(&fs).find(Path::new("/p"), None).unwrap(),
        None
    );
    assert!(!fs.exists(Path::new("/p/VERSION")).unwrap());
}

#[test]
fn test_reading_gives_the_text_as_it_is() {
    let fs = Rooted::temp().unwrap();
    put(&fs, "/p/VERSION", "1.2.3\n");
    assert_eq!(
        VersionFile::new(&fs).read(Path::new("/p/VERSION")).unwrap(),
        "1.2.3\n"
    );
}

#[test]
fn test_a_file_that_cannot_be_read_is_a_failure_naming_it() {
    let fs = Rooted::temp().unwrap();
    let error = VersionFile::new(&fs)
        .read(Path::new("/nope/VERSION"))
        .unwrap_err();
    assert!(!error.declined);
    assert_eq!(error.cause.code(), "versionator-version-file-read-failed");
}

#[test]
fn test_text_is_written_with_its_directories_and_read_back() {
    let fs = Rooted::temp().unwrap();
    let files = TextFile::new(&fs);
    files
        .write(Path::new("/out/deep/_v.py"), "x = 1\n")
        .unwrap();
    assert_eq!(files.read(Path::new("/out/deep/_v.py")).unwrap(), "x = 1\n");
}

#[test]
fn test_a_file_that_cannot_be_written_is_a_failure_naming_it() {
    let fs = Rooted::temp().unwrap();
    put(&fs, "/blocker", "a file");
    let error = TextFile::new(&fs)
        .write(Path::new("/blocker/x"), "t")
        .unwrap_err();
    assert_eq!(error.cause.code(), "versionator-version-file-write-failed");
}

#[test]
fn test_a_file_that_is_there_exists_and_one_that_is_not_does_not() {
    let fs = Rooted::temp().unwrap();
    put(&fs, "/p/a", "x");
    let files = TextFile::new(&fs);
    assert!(files.exists(Path::new("/p/a")).unwrap());
    assert!(!files.exists(Path::new("/p/b")).unwrap());
}
