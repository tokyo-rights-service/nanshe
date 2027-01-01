use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
#[derive(Default, Clone)]
#[cfg_attr(target_os = "macos", derive(serde::Deserialize))]
pub(crate) struct Tree {
    pub(crate) roots: Vec<PathBuf>,
    pub(crate) expanded: HashSet<PathBuf>,
}

#[cfg_attr(target_os = "macos", derive(serde::Serialize))]
pub(crate) struct Entry {
    pub(crate) path: PathBuf,
    pub(crate) depth: usize,
    pub(crate) dir: bool,
    pub(crate) error: Option<String>,
}

#[cfg(not(target_os = "macos"))]
impl Entry {
    pub(crate) fn name(&self) -> std::borrow::Cow<'_, str> {
        self.path
            .file_name()
            .unwrap_or(self.path.as_os_str())
            .to_string_lossy()
    }
}

#[cfg(windows)]
fn reparse(metadata: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
}

// Rows are snapshots. Never follow a link substituted for a file or one
// of its ancestors between listing the directory and activating the row.
pub(crate) fn check_path(path: &Path, dir: bool) -> std::io::Result<()> {
    for part in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
        let meta = part.symlink_metadata()?;
        #[cfg(windows)]
        if reparse(&meta) {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        let file = !dir && part == path;
        if (file && !meta.is_file()) || (!file && !meta.is_dir()) {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
    }
    Ok(())
}

fn children(parent: &Entry) -> std::io::Result<Vec<Entry>> {
    check_path(&parent.path, true)?;
    let mut entries = vec![];
    for item in parent.path.read_dir()? {
        let item = item?;
        #[cfg(windows)]
        if reparse(&item.metadata()?) {
            continue;
        }
        let kind = item.file_type()?;
        // Only list regular files and directories, skipping symlink entries.
        if kind.is_dir() || kind.is_file() {
            entries.push(Entry {
                path: item.path(),
                depth: parent.depth + 1,
                dir: kind.is_dir(),
                error: None,
            });
        }
    }
    entries.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| a.path.cmp(&b.path)));
    Ok(entries)
}

impl Tree {
    pub(crate) fn scan(self) -> Vec<Entry> {
        let mut stack: Vec<_> = self
            .roots
            .into_iter()
            .rev()
            .map(|path| Entry {
                path,
                depth: 0,
                dir: true,
                error: None,
            })
            .collect();
        let mut rows = Vec::new();
        while let Some(mut entry) = stack.pop() {
            if entry.dir && self.expanded.contains(&entry.path) {
                match children(&entry) {
                    Ok(entries) => stack.extend(entries.into_iter().rev()),
                    Err(e) => entry.error = Some(e.to_string()),
                }
            }
            rows.push(entry);
        }
        rows
    }
}
