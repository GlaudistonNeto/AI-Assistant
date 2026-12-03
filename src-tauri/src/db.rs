use rusqlite::{params, types::Type, Connection, Result};
use crate::models::{FileMetadata, Fragment};


fn decode_vector(bytes: &[u8]) -> rusqlite::Result<Vec<f32>> {
    if bytes.len() % std::mem::size_of::<f32>() != 0 {
        return Err(rusqlite::Error::FromSqlConversionFailure(
            3,
            Type::Blob,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "embedding blob length is not divisible by 4",
            )),
        ));
    }

    Ok(bytes
        .chunks_exact(std::mem::size_of::<f32>())
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect())
}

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
                hash TEXT NOT NULL,
                status TEXT NOT NULL,
                is_supported INTEGER NOT NULL
            )",
            [],
        )?;
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS fragments (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                file_id INTEGER NOT NULL,
                content TEXT NOT NULL,
                vector BLOB NOT NULL,
                page INTEGER,
                section TEXT,
                last_modified TEXT NOT NULL,
                FOREIGN KEY(file_id) REFERENCES file_metadata(id)
            )",
            [],
        )?;
        Ok(())
    }

    pub fn insert_fragment(&self, fragment: &Fragment) -> Result<()> {
        let vector_bytes: Vec<u8> = fragment.vector.iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        self.conn.execute(
            "INSERT INTO fragments (file_id, content, vector, page, section, last_modified)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                fragment.file_id,
                fragment.content,
                vector_bytes,
                fragment.page,
                fragment.section,
                fragment.last_modified
            ],
        )?;
        Ok(())
    }

    pub fn delete_file(&self, file_id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM file_metadata WHERE id = ?1",
            params![file_id],
        )?;
        Ok(())
    }

    pub fn delete_fragments_by_file_id(&self, file_id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM fragments WHERE file_id = ?1",
            params![file_id],
        )?;
        Ok(())
    }

    pub fn get_all_fragments(&self) -> Result<Vec<Fragment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, file_id, content, vector, page, section, last_modified FROM fragments"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Fragment {
                id: Some(row.get(0)?),
                file_id: row.get(1)?,
                content: row.get(2)?,
                vector: {
                    let bytes: Vec<u8> = row.get(3)?;
                    decode_vector(&bytes)?
                },
                page: row.get(4)?,
                section: row.get(5)?,
                last_modified: row.get(6)?,
            })
        })?;

        rows.collect()
    }

    pub fn get_file_by_path(&self, path: &str) -> Result<Option<FileMetadata>> {
        let mut stmt = self.conn.prepare("SELECT id, path, name, size, extension, permissions, owner, last_modified, hash, status, is_supported FROM file_metadata WHERE path = ?1")?;
        let rows = stmt.query_map([path], |row| {
            Ok(FileMetadata {
                id: Some(row.get(0)?),
                path: row.get(1)?,
                name: row.get(2)?,
                size: row.get::<_, i64>(3)? as u64,
                extension: row.get(4)?,
                permissions: row.get(5)?,
                owner: row.get(6)?,
                last_modified: row.get(7)?,
                hash: row.get(8)?,
                status: row.get(9)?,
                is_supported: row.get::<_, i64>(10)? != 0,
            })
        })?;

        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(if results.is_empty() { None } else { Some(results[0].clone()) })
    }

    pub fn insert_or_update_file(&self, meta: &FileMetadata) -> Result<()> {
        self.conn.execute(
            "INSERT INTO file_metadata (path, name, size, extension, permissions, owner, last_modified, hash, status, is_supported)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
            ON CONFLICT(path) DO UPDATE SET
                name=excluded.name,
                size=excluded.size,
                extension=excluded.extension,
                permissions=excluded.permissions,
                owner=excluded.owner,
                last_modified=excluded.last_modified,
                hash=excluded.hash,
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
                meta.hash,
                meta.status,
                meta.is_supported as i64
            ],
        )?;
        Ok(())
    }

    pub fn get_all_files(&self) -> Result<Vec<FileMetadata>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, path, name, size, extension, permissions, owner, last_modified, hash, status, is_supported FROM file_metadata"
        )?;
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
                hash: row.get(8)?,
                status: row.get(9)?,
                is_supported: row.get::<_, i64>(10)? != 0,
            })
        })?;

        rows.collect()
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
            owner: Some("user".to_string()),
            last_modified: "2023-10-27".to_string(),
            hash: "".to_string(),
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
            owner: Some("user".to_string()),
            last_modified: "2023-10-27".to_string(),
            hash: "".to_string(),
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
            owner: Some("user".to_string()),
            last_modified: "2023-10-28".to_string(),
            hash: "".to_string(),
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
