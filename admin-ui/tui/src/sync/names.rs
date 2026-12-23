//! Which names the two sides can both hold, and the name of a second copy.

/// Questions about one name in a path.
pub(super) struct Name;

impl Name {
    /// Whether the box's `name` can be a file here. A name that could lead
    /// out of the folder never can.
    pub(super) fn fits(name: &str) -> bool {
        !matches!(name, "" | "." | "..")
            && !name.contains(['/', '\\', '\0'])
            && !Name::ours(name)
            && (!cfg!(windows) || Name::fits_windows(name))
    }

    fn fits_windows(name: &str) -> bool {
        let stem = name.split('.').next().unwrap_or_default();
        let device = ["CON", "PRN", "AUX", "NUL"]
            .iter()
            .any(|taken| stem.eq_ignore_ascii_case(taken))
            || (stem.len() == 4
                && stem.ends_with(|end: char| end.is_ascii_digit())
                && ["COM", "LPT"].iter().any(|port| {
                    stem.get(..3)
                        .is_some_and(|start| start.eq_ignore_ascii_case(port))
                }));
        !device
            && !name.contains(['<', '>', ':', '"', '|', '?', '*'])
            && !name.contains(|mark: char| mark.is_control())
            && !name.ends_with(['.', ' '])
    }

    /// Whether `name` is a download of ours that has not finished, or what a
    /// desktop leaves in every folder.
    pub(super) fn ours(name: &str) -> bool {
        name.starts_with(".losos-part-")
            || matches!(name, ".DS_Store" | "Thumbs.db" | "desktop.ini")
    }

    /// Where the download of a file goes until it is whole.
    pub(super) fn part(name: &str) -> String {
        use sha2::Digest;
        let digest = hex::encode(sha2::Sha256::digest(name));
        format!(".losos-part-{}", &digest[..16])
    }

    /// `path` for the copy of this computer when both sides changed it:
    /// `notes (thinkpad 2026-12-22 16.30).md`.
    pub(super) fn second(path: &str, device: &str, when: &str) -> String {
        let (folder, name) = path
            .rsplit_once('/')
            .map_or(("", path), |(folder, name)| (folder, name));
        let device: String = device
            .chars()
            .filter(|letter| letter.is_alphanumeric() || matches!(letter, '-' | '_' | ' '))
            .collect();
        let (stem, end) = match name.rsplit_once('.') {
            Some((stem, end)) if !stem.is_empty() => (stem, format!(".{end}")),
            _ => (name, String::new()),
        };
        let slash = if folder.is_empty() { "" } else { "/" };
        format!("{folder}{slash}{stem} ({device} {when}){end}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_never_leads_out_of_the_folder() {
        for name in ["", ".", "..", "a/b", "a\\b", "a\0b", ".losos-part-1"] {
            assert!(!Name::fits(name), "{name:?}");
        }
        assert!(Name::fits("správa č. 1.txt"));
    }

    #[test]
    fn windows_has_names_of_its_own() {
        for name in ["nul", "COM1.txt", "a:b", "a?", "end.", "end "] {
            assert!(!Name::fits_windows(name), "{name:?}");
        }
        assert!(Name::fits_windows("console.txt") && Name::fits_windows("com.txt"));
        assert!(Name::fits_windows("čo10") && Name::fits_windows("letter"));
    }

    #[test]
    fn a_second_copy_keeps_its_folder_and_its_ending() {
        let second = |path| Name::second(path, "think/pad", "2026-12-22 16.30");
        assert_eq!(
            second("a/b.tar.gz"),
            "a/b.tar (thinkpad 2026-12-22 16.30).gz"
        );
        assert_eq!(second(".profile"), ".profile (thinkpad 2026-12-22 16.30)");
    }
}
