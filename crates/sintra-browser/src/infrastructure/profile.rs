//! The browser profile directory: cookies, sign-ins and site data. Only
//! Sintra's user may read it.

use crate::domain::error::BrowserError;
use std::path::Path;

/// Creates `dir` if needed and makes it owner-only (0700 on Unix).
pub fn ensure_private_dir(dir: &Path) -> Result<(), BrowserError> {
    let failed = |e: std::io::Error| {
        BrowserError::Launch(format!("cannot prepare the profile {}: {e}", dir.display()))
    };
    std::fs::create_dir_all(dir).map_err(failed)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).map_err(failed)?;
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::ensure_private_dir;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn the_profile_is_owner_only() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("browser-profile");
        std::fs::create_dir(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        ensure_private_dir(&dir).unwrap();
        let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}
