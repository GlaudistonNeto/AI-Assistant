use thiserror::Error;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("Database connection failed: {0}")]
    ConnectionError(String),

    #[error("Failed to execute query: {0}")]
    QueryError(String),

    #[error("Data corruption detected: {0}")]
    DataCorruption(String),

    #[error("Row not found: {0}")]
    NotFound(String),

    #[error("Unknown database error: {0}")]
    Unknown(String),
}

impl From<rusqlite::Error> for DbError {
    fn from(err: rusqlite::Error) -> Self {
        DbError::QueryError(err.to_string())
    }
}

impl From<r2d2::Error> for DbError {
    fn from(err: r2d2::Error) -> Self {
        DbError::ConnectionError(err.to_string())
    }
}

#[derive(Error, Debug)]
pub enum McpError {
    #[error("MCP server connection failed: {0}")]
    ConnectionFailed(String),

    #[error("MCP request timed out: {0}")]
    Timeout(String),

    #[error("MCP server returned an error: {0}")]
    ServerResponseError(String),

    #[error("MCP transport error: {0}")]
    TransportError(String),

    #[error("Unknown MCP error: {0}")]
    Unknown(String),
}

impl From<anyhow::Error> for McpError {
    fn from(err: anyhow::Error) -> Self {
        McpError::Unknown(err.to_string())
    }
}
