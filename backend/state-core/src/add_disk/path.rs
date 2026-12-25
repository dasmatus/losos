//! The name of a disk the box passes to `pvcreate`.

/// A disk's device path, `/dev/sdb`.
pub struct DiskPath;

impl DiskPath {
    /// Whether `path` is `/dev/` and a kernel name of lower-case letters and
    /// digits, nothing else (no `..`, no `/dev/mapper`).
    #[must_use]
    pub fn is_valid(path: &str) -> bool {
        path.strip_prefix("/dev/").is_some_and(|name| {
            !name.is_empty()
                && name.len() <= 32
                && name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
    }

    /// Whether the owner typed the disk's name, `sdb` for `/dev/sdb`. Only
    /// surrounding spaces are forgiven, no other spelling is.
    #[must_use]
    pub fn is_confirmed(path: &str, typed: &str) -> bool {
        path.strip_prefix("/dev/")
            .is_some_and(|name| !name.is_empty() && typed.trim() == name)
    }
}
