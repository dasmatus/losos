//! The administrator's token as the box keeps it in a file.

/// The admin token file.
pub struct AdminToken;

impl AdminToken {
    /// The token `file` holds, if the box made it or an operator wrote it
    /// deliberately: at least 32 characters of letters, digits and `_-.`,
    /// nothing else. Anything looser (a config dump, a note, a copied file)
    /// is not trusted as the administrator's secret.
    #[must_use]
    pub fn read(file: &str) -> Option<&str> {
        let token = file.trim();
        let shaped = token.len() >= 32
            && token
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'));
        shaped.then_some(token)
    }
}

#[cfg(test)]
mod tests;
