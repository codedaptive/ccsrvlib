//! Creating the state dir.

use std::path::Path;

/// Creates `dir` and any missing parents private to the user: the lock names the server's pid and the socket
/// accepts every request a client sends. On unix each folder created here gets mode 0700 (the umask can only
/// narrow it). On Windows each folder created here is owned by the user, with a protected DACL allowing only the
/// user, inherited by every file and folder later created under it (`create_owner_only_dir_all`). An existing
/// folder keeps the mode or ACL its owner gave it. Elsewhere the folders get the default permissions.
pub fn ensure_state_dir(dir: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        ccsrv_owner_only::create_owner_only_dir_all(dir)
    }
    #[cfg(not(windows))]
    {
        let mut builder = std::fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(dir)
    }
}
