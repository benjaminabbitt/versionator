//! What the tests of this crate share: a project directory with a configuration.

use std::path::Path;

use file_system::{Fs, Perms, Rooted};
use os::Mode;

/// A scratch filesystem holding `/p`, with `.versionator.yaml` when given.
pub(crate) fn project(config: Option<&str>) -> Rooted {
    let fs = Rooted::temp().unwrap();
    fs.create_dir_all(Path::new("/p"), Mode::DIR).unwrap();
    if let Some(text) = config {
        fs.write_atomic(
            Path::new("/p/.versionator.yaml"),
            text.as_bytes(),
            Perms::KeepOr(Mode::FILE),
        )
        .unwrap();
    }
    fs
}
