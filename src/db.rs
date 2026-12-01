use rusqlite::{params, Connection, Result};
use crate::models::FileMetadata;


pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Database { conn };
        db.create_tables()?;
        Ok(db)
    }

    fn create_tables(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS file_metadata (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                size INTEGER NOT NULL,
                extension TEXT NOT NULL,
                permissions TEXT NOT NULL,
                owner TEXT NOT NULL,
                last_modified TEXT NOT NULL,
                status TEXT NOT NULL,
                is_supported INTEGER NOT NULL
            )",
            [],
        )?;
        Ok(())
    }

    pub fn insert_or_update_file(&self, meta: &FileMetadata) -> Result<()> {
        self.conn.execute(
            "INSERT INTO file_metadata (path, name, size, extension, permissions, owner, last_modified, status, is_supported)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            ON CONFLICT(path) DO UPDATE SET
                name=excluded.name,
                size=excluded.size,
                extension=excluded.extension,
                permissions=excluded.permissions,
                owner=excluded.owner,
                last_modified=excluded.last_modified,
                status=excluded.status,
                is_supported=excluded.is_supported",
            params![
                meta.path,
                meta.name,
                meta.size as i64,
                meta.extension,
                meta.permissions,
                meta.owner,
                meta.last_modified,
                meta.status,
                meta.is_supported as i64
            ],
        )?;
        Ok(())
    }

    pub fn get_all_files(&self) -> Result<Vec<FileMetadata>> {
        let mut stmt = self.conn.prepare("SELECT id, path, name, size, extension, permissions, owner, last_modified, status, is_supported FROM file_metadata")?;
        let rows = stmt.query_map([], |row| {
            Ok(FileMetadata {
                id: Some(row.get(0)?),
                path: row.get(1)?,
                name: row.get(2)?,
                size: row.get::<_, i64>(3)? as u64,
                extension: row.get(4)?,
                permissions: row.get(5)?,
                owner: row.get(6)?,
                last_modified: row.get(7)?,
                status: row.get(8)?,
                is_supported: row.get::<_, i64>(9)? != 0,
            })
        })?;

        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_persistence() -> Result<()> {
        // Usa banco de dados em memória para testes
        let db = Database::new(":memory:")?;

        let meta = FileMetadata {
            id: None,
            path: "/test/path".to_string(),
            name: "test_file".to_string(),
            size: 1024,
            extension: "txt".to_string(),
            permissions: "755".to_string(),
            owner: "user".to_string(),
            last_modified: "2023-10-27".to_string(),
            status: "indexed".to_string(),
            is_supported: true,
        };

        db.insert_or_update_file(&meta)?;

        let files = db.get_all_files()?;
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "/test/path");
        assert_eq!(files[0].name, "test_file");

        Ok(())
    }

    #[test]
    fn test_db_update_on_conflict() -> Result<()> {
        let db = Database::new(":memory:")?;

        let meta1 = FileMetadata {
            id: None,
            path: "/test/path".to_string(),
            name: "original".to_string(),
            size: 1024,
            extension: "txt".to_string(),
            permissions: "755".to_string(),
            owner: "user".to_string(),
            last_modified: "2023-10-27".to_string(),
            status: "indexed".to_string(),
            is_supported: true,
        };

        db.insert_or_update_file(&meta1)?;

        let meta2 = FileMetadata {
            id: None,
            path: "/test/path".to_string(),
            name: "updated".to_string(),
            size: 2048,
            extension: "txt".to_string(),
            permissions: "755".to_string(),
            owner: "user".to_string(),
            last_modified: "2023-10-28".to_string(),
            status: "indexed".to_string(),
            is_supported: true,
        };

        db.insert_or_update_file(&meta2)?;

        let files = db.get_all_files()?;
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, "updated");
        assert_eq!(files[0].size, 2048);

        Ok(())
    }
}
