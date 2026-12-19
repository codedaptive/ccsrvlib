# Changelog

## 1.1.0

- ccsrv-db: `Db::vacuum()` gives the space of deleted rows back to the disk (WAL checkpoint TRUNCATE, VACUUM, checkpoint TRUNCATE).
