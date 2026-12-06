use diesel::{Connection, SqliteConnection, sqlite::SqliteFunctionBehavior};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use thiserror::Error;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("./migrations");

#[derive(Debug, Clone, Error)]
pub enum DbError {
    #[error("Failed to initialize database connection: {0}")]
    ConnectionFailure(String),
    #[error("!!! Migraitons failed !!! // ${0}")]
    MigrationError(String),
}

/// Connects to the SQLite database at `database_url`.
/// **Enables foreign keys by default.** `DbError::ConnectionFailure`
/// will be returned on failure.
pub fn connect_sqlite(database_url: &str) -> Result<SqliteConnection, DbError> {
    let mut db = SqliteConnection::establish(database_url).map_err(|connection_error| {
        DbError::ConnectionFailure(format!(
            "url: '{}' // error: {}",
            database_url, connection_error
        ))
    })?;
    db.set_foreign_keys_enabled(true)
        .map_err(|_| DbError::ConnectionFailure("Failed to enable foreign keys.".into()))?;
    Ok(db)
}

/// Runs pending migrations against provided connection.
/// Runs all migrations in an outer transaction to ensure that
/// the database is left untouched if migrations fail halfway through.
pub fn apply_migrations(db: &mut SqliteConnection) -> Result<(), DbError> {
    db.transaction(|tx| tx.run_pending_migrations(MIGRATIONS).map(|_| ()))
        .map_err(|err| DbError::MigrationError(format!("{}", err)))
}

#[cfg(test)]
pub const SQLITE_IN_MEMORY_DB: &'static str = ":memory:";

#[cfg(test)]
pub fn create_test_database() -> SqliteConnection {
    let mut db = connect_sqlite(SQLITE_IN_MEMORY_DB).expect("Failed to create in-memory db.");
    apply_migrations(&mut db).unwrap();
    db
}

#[cfg(test)]
mod tests {

    pub fn test_migrations() {
        //TODO: verify that either all migrations succeed or fail
    }
}
