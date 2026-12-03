use crate::models::{FileMetadata, Fragment};
use crate::retrieval::RetrievalResult;
use hnsw_rs::prelude::*;
use rusqlite::{params, types::Type, Connection, Result};
use std::sync::Mutex;

const HNSW_MAX_CONNECTIONS: usize = 16;
const HNSW_MAX_ELEMENTS: usize = 100_000;
const HNSW_MAX_LAYER: usize = 16;
const HNSW_EF_CONSTRUCTION: usize = 200;
const HNSW_EF_SEARCH: usize = 64;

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
    conn: Connection,
    index: Mutex<Hnsw<f32, DistL2>>,
}

impl Database {
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let db = Database {
            conn,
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
        self.conn.execute(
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

    /// Reloads every stored vector into the in-memory HNSW index.
    /// Needed because the index is not persisted between runs.
    fn rebuild_index(&self) -> Result<()> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, vector FROM fragments")?;
        let rows = stmt.query_map([], |row| {
            let id: i64 = row.get(0)?;
            let bytes: Vec<u8> = row.get(1)?;
            Ok((id, decode_vector(&bytes)?))
        })?;

        let index = self.index.lock().unwrap();
        for row in rows {
            let (id, vector) = row?;
            index.insert((&vector, id as usize));
        }
        Ok(())
    }

    pub fn insert_fragment(&self, fragment: &Fragment) -> Result<()> {
        let vector_bytes: Vec<u8> = fragment
            .vector
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();

        // Insert into SQLite first so we get the real row id for the index.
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
        let new_id = self.conn.last_insert_rowid() as usize;

        let index = self.index.lock().unwrap();
        index.insert((&fragment.vector, new_id));
        Ok(())
    }

    pub fn get_fragments_by_file_id(&self, file_id: i64) -> Result<Vec<Fragment>> {
        let sql = format!(
            "SELECT {} FROM fragments WHERE file_id = ?1",
            FRAGMENT_COLUMNS
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([file_id], row_to_fragment)?;
        rows.collect()
    }

    pub fn delete_fragments_by_file_id(&self, file_id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM fragments WHERE file_id = ?1",
            params![file_id],
        )?;
        tx.execute(
            "DELETE FROM file_metadata WHERE id = ?1",
            params![file_id],
        )?;
        tx.commit()?;
        // Note: hnsw_rs has no removal; stale ids are filtered out in
        // search_fragments because they no longer exist in SQLite.
        Ok(())
    }

    pub fn search_fragments(&self, query_vector: &[f32], top_k: usize) -> Result<Vec<Fragment>> {
        let neighbours = {
            let index = self.index.lock().unwrap();
            index.search(query_vector, top_k, HNSW_EF_SEARCH.max(top_k))
        };

        // Neighbours come back ordered by distance; keep that order.
        let sql = format!("SELECT {} FROM fragments WHERE id = ?1", FRAGMENT_COLUMNS);
        let mut stmt = self.conn.prepare(&sql)?;

        let mut results = Vec::with_capacity(neighbours.len());
        for n in neighbours {
            let mut rows = stmt.query_map([n.d_id as i64], row_to_fragment)?;
            if let Some(fragment) = rows.next() {
                results.push(fragment?);
            }
        }
        Ok(if results.is_empty() { None } else { Some(results[0].clone()) })
    }

       main
    pub fn delete_fragments_by_file_id(&self, file_id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM fragments WHERE file_id = ?1",
            params![file_id],
        )?;
        // Note: hnsw_rs has no removal; stale ids are filtered out in
        // search_fragments because they no longer exist in SQLite.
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
        let sql = format!(
            "SELECT {} FROM file_metadata WHERE path_text_not_null = ?1",
            FILE_COLUMNS
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let mut rows = stmt.query_map([path], row_to_file)?;
        rows.next().transpose()
    }

    pub fn insert_or_update_file(&self, meta: &FileMetadata) -> Result<()> {
        self.conn.execute(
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
        let sql = format!("SELECT {} FROM file_metadata", FILE_COLUMNS);
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], row_to_file)?;
        rows.collect()
    }

    pub fn search_fragments(&self, query_embedding: &[f32], top_k: usize) -> Result<Vec<RetrievalResult>> {
        let neighbours = {
            let index = self.index.lock().unwrap();
            index.search(query_embedding, top_k, HNSW_EF_SEARCH.max(top_k))
        };

        let sql = format!("SELECT {} FROM fragments WHERE id = ?1", FRAGMENT_COLUMNS);
        let mut stmt = self.conn.prepare(&sql)?;

        let mut results = Vec::with_capacity(neighbours.len());
        for n in neighbours {
            let mut rows = stmt.query_map([n.d_id as i64], row_to_fragment)?;
            if let Some(fragment_res) = rows.next() {
                if let Ok(fragment) = fragment_res {
                    results.push(RetrievalResult {
                        chunk_id: fragment.content.clone(),
                        score: 1.0,
                    });
                }
            }
        }
        Ok(results)

    }
}
