use super::DbError;
use std::fmt;

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::Missing(path) => write!(f, "no database at {}", path.display()),
            DbError::Newer { path, found, ours } => write!(
                f,
                "the database {} has schema {found}, newer than this program's {ours}; install the newer program",
                path.display()
            ),
            DbError::Older { path, found, ours } => write!(
                f,
                "the database {} has schema {found}, older than this program's {ours}; run a command that writes first",
                path.display()
            ),
            DbError::NotLocal { path, file_system } => write!(
                f,
                "{} is on a {file_system} file system; keep the database on a local disk",
                path.display()
            ),
            DbError::EncryptionOff { path, why } => write!(
                f,
                "encryption is set to Off for {}, but {why}; open it with DbEncryption::FileDecides or move the file \
                 and key aside",
                path.display()
            ),
            DbError::KeyBackup(why) => write!(f, "install key backup: {why}"),
            DbError::Busy(why) => write!(f, "the database stayed busy for 30 seconds ({why})"),
            DbError::Backend(why) => write!(f, "database error: {why}"),
        }
    }
}
