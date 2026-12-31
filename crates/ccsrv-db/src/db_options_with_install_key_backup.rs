use super::DbOptions;
use ccstorlib::persistence_kit::InstallKeyBackup;

impl DbOptions {
    pub fn with_install_key_backup(mut self, backup: InstallKeyBackup) -> Self {
        self.install_key_backup = Some(backup);
        self
    }
}
