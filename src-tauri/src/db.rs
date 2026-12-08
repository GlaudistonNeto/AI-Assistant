use crate::errors::DbError;
use crate::models::{FileMetadata, Fragment};
use crate::retrieval::RetrievalResult;
use hnsw_rs::prelude::*;
use rusqlite::{params, types::Type};
use std::sync::Mutex;

type Result<T> = std::result::Result<T, DbError>;

const HNSW_MAX_CONNECTIONS: usize = 16;

const HNSW_MAX_ELEMENTS: usize = 100_000;
const HNSW_MAX_LAYER: usize = 16;
const HNSW_EF_CONSTRUCTION: usize = 200;
const HNSW_EF_SEARCH: usize = 64;

fn decode_vector(bytes: &[u8]) -> rusqlite::Result<Vec<f32>> {
    if !bytes.len().is_multiple_of(std::mem::size_of::<f32>()) {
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
        .as_chunks::<{ std::mem::size_of::<f32>() }>()
        .0
        .iter()
        .map(|chunk| f32::from_le_bytes(*chunk))
        .collect())
}

fn row_to_fragment(row: &rusqlite::Row) -> rusqlite::Result<Fragment> {
    let bytes: Vec<u8> = row.get(3)?;
    Ok(Fragment {
        id: Some(row.get(0)?),
        file_id: row.get(1)?,
        content: row.get(2)?,
        vector: decode_vector(&bytes)?,
        page: row.get(4)?,
        section: row.get(5)?,
        last_modified: row.get(6)?,
    })
}

fn row_to_file(row: &rusqlite::Row) -> rusqlite::Result<FileMetadata> {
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
}

const FILE_COLUMNS: &str =
    "id, path_text_not_null, name, size_integer_not_null, extension, permissions, owner, last_modified, hash, status, is_supported";
const FRAGMENT_COLUMNS: &str = "id, file_id, content, vector, page, section, last_modified";

pub struct Database {
    pool: r2d2::Pool<r2d2_sqlite::SqliteConnectionManager>,
    index: Mutex<Hnsw<f32, DistL2>>,
}

impl Database {
    pub fn new(path: &str) -> Result<Self> {
        let manager = r2d2_sqlite::SqliteConnectionManager::file(path);
        let pool = r2d2::Pool::builder()
            .max_size(16)
            .build(manager)
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        let db = Database {
            pool,
            index: Mutex::new(Hnsw::<f32, DistL2>::new(
                HNSW_MAX_CONNECTIONS,
                HNSW_MAX_ELEMENTS,
                HNSW_MAX_LAYER,
                HNSW_EF_CONSTRUCTION,
                DistL2 {},
            )),
        };
        db.create_tables()?;
        db.rebuild_index()?;
        Ok(db)
    }

    fn create_tables(&self) -> Result<()> {
        let conn = self
            .pool
            .get()
            .map_err(|e| {
                DbError::ConnectionError(format!("Failed to get connection from pool: {e}"))
            })?;
        
        println!("Creating database tables...");
        conn.execute(
            "CREATE TABLE IF NOT EXISTS file_metadata (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path_text_not_null TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                size_integer_not_null INTEGER NOT NULL,
                extension TEXT NOT NULL,
                permissions TEXT NOT NULL,
                owner TEXT NOT NULL,
                last_modified TEXT NOT NULL,
                hash TEXT NOT NULL,
                status TEXT NOT NULL,
                is_supported INTEGER NOT NULL
            )",
            [],
        ).map_err(|e| {
            DbError::QueryError(format!("Failed to create file_metadata table: {e}"))
        })?;
        conn.execute(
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
        ).map_err(|e| {
            DbError::QueryError(format!("Failed to create fragments table: {e}"))
        })?;
        Ok(())
    }

    /// Reloads every stored vector into the in-memory HNSW index.
    /// Needed because the index is not persisted between runs.
    fn rebuild_index(&self) -> Result<()> {
        let conn = self
            .pool
            .get()
            .map_err(|e| {
                DbError::ConnectionError(format!(
                    "Failed to get connection from pool during index rebuild: {e}"
                ))
            })?;
        
        println!("Rebuilding HNSW index...");
        let mut stmt = conn
            .prepare("SELECT id, vector FROM fragments ")
            .map_err(|e| {
                DbError::QueryError(format!(
                    "Failed to prepare statement for index rebuild: {e}"
                ))
            })?;
        let rows = stmt
            .query_map([], |row| {
                let id: i64 = row.get(0)?;
                let bytes: Vec<u8> = row.get(1)?;
                Ok((id, decode_vector(&bytes)?))
            })
            .map_err(|e| {
                DbError::QueryError(format!("Failed to map rows for index rebuild: {e}"))
            })?;

        let index = self.index.lock().map_err(|_| DbError::LockError("Failed to acquire index lock".to_string()))?;
        
        for row in rows {
            let (id, vector) = row.map_err(|e| {
                DbError::QueryError(format!("Error processing row during index rebuild: {e}"))
            })?;
            index.insert((&vector, id as usize));
        }
        
        println!("Index rebuild complete.");
        Ok(())
    }

    pub fn insert_fragment(&self, fragment: &Fragment) -> Result<()> {
        let vector_bytes: Vec<u8> = fragment
            .vector
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();

        let conn = self
            .pool
            .get()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;

        conn.execute(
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
        )
        .map_err(|e| DbError::QueryError(e.to_string()))?;
        let new_id = conn.last_insert_rowid() as usize;

        let index = self.index.lock().unwrap();
        index.insert((&fragment.vector, new_id));
        Ok(())
    }

    pub fn delete_file(&self, file_id: i64) -> Result<()> {
        // Fragments reference file_metadata, so they must go first.
        let conn = self
            .pool
            .get()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| DbError::QueryError(e.to_string()))?;
        tx.execute("DELETE FROM fragments WHERE file_id = ?1", params![file_id])
            .map_err(|e| DbError::QueryError(e.to_string()))?;
        tx.execute("DELETE FROM file_metadata WHERE id = ?1", params![file_id])
            .map_err(|e| DbError::QueryError(e.to_string()))?;
        tx.commit()
            .map_err(|e| DbError::QueryError(e.to_string()))?;
        // Note: hnsw_rs has no removal; stale ids are filtered out in
        // search because they no longer exist in SQLite.
        Ok(())
    }

    pub fn delete_fragments_by_file_id(&self, file_id: i64) -> Result<()> {
        let conn = self
            .pool
            .get()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        conn.execute("DELETE FROM fragments WHERE file_id = ?1", params![file_id])
            .map_err(|e| DbError::QueryError(e.to_string()))?;
        // Note: hnsw_rs has no removal; stale ids are filtered out in
        // search because they no longer exist in SQLite.
        Ok(())
    }

    /// Nearest-neighbour lookup returning full fragments, ordered by distance.
    pub fn search_fragment_records(
        &self,
        query_vector: &[f32],
        top_k: usize,
    ) -> Result<Vec<Fragment>> {
        let neighbours = {
            let index = self.index.lock().map_err(|e| DbError::LockError(e.to_string()))?;
            index.search(query_vector, top_k, HNSW_EF_SEARCH.max(top_k))
        };

        let conn = self.pool.get()?;
        let sql = format!("SELECT {} FROM fragments WHERE id = ?1", FRAGMENT_COLUMNS);
        let mut stmt = conn.prepare(&sql)?;

        let mut results = Vec::with_capacity(neighbours.len());
        for n in neighbours {
            let mut rows = stmt.query_map([n.d_id as i64], row_to_fragment)?;
            // No row means the id is stale (fragment was deleted): skip it.
            if let Some(fragment) = rows.next() {
                results.push(fragment?);
            }
        }
        Ok(results)
    }

    /// Same search, mapped to `RetrievalResult` for the retrieval module.
    pub fn search_fragments(
        &self,
        query_embedding: &[f32],
        top_k: usize,
    ) -> Result<Vec<RetrievalResult>> {
        Ok(self
            .search_fragment_records(query_embedding, top_k)?
            .into_iter()
            .map(|fragment| RetrievalResult {
                chunk_id: fragment.content,
                score: 1.0,
            })
            .collect())
    }

    pub fn get_all_fragments(&self) -> Result<Vec<Fragment>> {
        let conn = self.pool.get()?;
        let sql = format!("SELECT {} FROM fragments ", FRAGMENT_COLUMNS);
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], row_to_fragment)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn get_file_by_path(&self, path: &str) -> Result<Option<FileMetadata>> {
        let conn = self.pool.get()?;
        let sql = format!(
            "SELECT {} FROM file_metadata WHERE path_text_not_null = ?1",
            FILE_COLUMNS
        );
        let mut stmt = conn.prepare(&sql)?;
        let mut rows = stmt.query_map([path], row_to_file)?;
        Ok(rows.next().transpose()?)
    }

    pub fn insert_or_update_file(&self, meta: &FileMetadata) -> Result<()> {
        let conn = self.pool.get()?;
        conn.execute(
            "INSERT INTO file_metadata (path_text_not_null, name, size_integer_not_null, extension, permissions, owner, last_modified, hash, status, is_supported)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
            ON CONFLICT(path_text_not_null) DO UPDATE SET
                name=excluded.name,
                size_integer_not_null=excluded.size_integer_not_null,
                extension=excluded.extension,
                permissions=excluded.permissions,
                owner=excluded.owner,
                last_modified=excluded.last_modified,
                hash=excluded.hash,
                status=excluded.status,
                is_supported=excluded.is_supported ",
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
        let conn = self.pool.get()?;
        let sql = format!("SELECT {} FROM file_metadata ", FILE_COLUMNS);
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], row_to_file)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}
