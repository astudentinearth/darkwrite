use diesel::{
    Connection, RunQueryDsl, SqliteConnection,
    deserialize::QueryableByName,
    migration::{MigrationSource, MigrationVersion},
    sql_types::{Bool, Text},
    sqlite::Sqlite,
};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use thiserror::Error;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("./migrations");

#[derive(Debug, Error)]
pub enum DbError {
    #[error("Failed to initialize database connection: {0}")]
    ConnectionFailure(String),
    #[error("!!! Migraitons failed !!! // ${0}")]
    MigrationError(String),
    #[error("This database belongs to a newer version of Darkwrite.")]
    Downgrade,
    #[error("Non-darkwrite database")]
    UnknownDb,
    #[error("Database error: {0}")]
    Other(#[from] Box<dyn std::error::Error + Send + Sync>),
}

impl From<diesel::result::Error> for DbError {
    fn from(value: diesel::result::Error) -> Self {
        DbError::Other(Box::new(value))
    }
}

pub type DbResult<T> = Result<T, DbError>;

/// Connects to the SQLite database at `database_url`.
/// **Enables foreign keys by default.** `DbError::ConnectionFailure`
/// will be returned on failure.
fn connect_sqlite(database_url: &str) -> Result<SqliteConnection, DbError> {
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

#[derive(QueryableByName)]
struct ExistsQuery {
    #[diesel(sql_type = Bool)]
    pub exists_result: bool,
}

/// Runs migrations against provided connection.
/// Runs all migrations in an outer transaction to ensure that
/// the database is left untouched if migrations fail halfway through.
fn apply_migrations(
    db: &mut SqliteConnection,
    migrations: impl MigrationSource<Sqlite>,
) -> Result<(), DbError> {
    db.transaction(|tx| tx.run_pending_migrations(migrations).map(|_| ()))
        .map_err(|err| DbError::MigrationError(format!("{}", err)))
}

/// Checks if a database is fresh. Returns `Ok(true)` if there are no
/// tables. Returns `Ok(false)` if there are any tables other than sqlite
/// specific tables and `'__diesel_schema_migrations'`. **This means
/// the database might not belong to Darkwrite.**
fn is_blank_database(db: &mut SqliteConnection) -> Result<bool, DbError> {
    diesel::sql_query(
        "SELECT EXISTS (
        SELECT 1
        FROM main.sqlite_schema
        WHERE name NOT GLOB 'sqlite_*'
            AND NAME <> '__diesel_schema_migrations'
      ) AS exists_result",
    )
    .get_result::<ExistsQuery>(db)
    .map(|r| !r.exists_result)
    .map_err(|e| DbError::Other(e.into()))
}

/// Checks if a database has migrations we don't recognize.
/// Returns `Ok(true)` if the database has migrations from the future.
/// Returns `DbError::UnknownDb` if the the database has tables without
/// any migrations.
fn is_database_from_future(
    db: &mut SqliteConnection,
    target: Vec<MigrationVersion<'_>>,
) -> Result<bool, DbError> {
    let existing_migrations = db.applied_migrations()?;

    // no migrations
    if existing_migrations.is_empty() && !is_blank_database(db)? {
        return Err(DbError::UnknownDb);
    }
    // is any migration not in our set of migrations?
    let result = existing_migrations
        .iter()
        .any(|migration| !target.contains(migration));

    Ok(result)
}

pub struct DwSqliteDb {
    pub conn: SqliteConnection,
}

impl std::fmt::Debug for DwSqliteDb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DwSqliteDb").finish()
    }
}

impl DwSqliteDb {
    pub fn connect(url: &str) -> Result<DwSqliteDb, DbError> {
        let conn = connect_sqlite(url)?;
        Ok(DwSqliteDb { conn: conn })
    }

    /// Migrates the database to the current Darkwrite version.
    /// # Errors
    /// - `DbError::Downgrade` if the database has migrations we don't recognize. We assume it's from the future.
    /// - `DbError::MigrationError` if migrations fail for whatever reason.
    /// - `DbError::Other` for errors we didn't expect.
    pub fn migrate(&mut self) -> Result<&mut Self, DbError> {
        let from_future = is_database_from_future(
            &mut self.conn,
            MigrationSource::<Sqlite>::migrations(&MIGRATIONS)?
                .iter()
                .map(|m| m.name().version().as_owned())
                .collect(),
        )?;
        if from_future {
            Err(DbError::Downgrade)
        } else {
            apply_migrations(&mut self.conn, MIGRATIONS)?;
            Ok(self)
        }
    }
}

#[cfg(test)]
const SQLITE_IN_MEMORY_DB: &'static str = ":memory:";

#[cfg(test)]
pub fn create_test_database() -> DwSqliteDb {
    let mut db = DwSqliteDb::connect(SQLITE_IN_MEMORY_DB).unwrap();
    db.migrate().unwrap();
    db
}

#[cfg(test)]
macro_rules! inject_test_db {
    ($dao:ident) => {
        $dao {
            conn: &mut create_test_database().conn,
        }
    };
}

#[cfg(test)]
pub(crate) use inject_test_db;

#[cfg(test)]
mod tests {
    use std::error::Error;

    use diesel::{Connection, RunQueryDsl, SqliteConnection};
    use diesel_migrations::RustMigrationSource;

    use super::*;
    use crate::test::TestResult;

    fn table_exists(name: &str, conn: &mut SqliteConnection) -> bool {
        diesel::sql_query(
            "SELECT EXISTS (
          SELECT 1 FROM main.sqlite_schema
          WHERE type = 'table' AND name = ?
          ) as exists_result",
        )
        .bind::<diesel::sql_types::Text, _>(name)
        .get_result::<ExistsQuery>(conn)
        .unwrap()
        .exists_result
    }

    fn get_test_migrations() -> RustMigrationSource<SqliteConnection> {
        let mut source = RustMigrationSource::<SqliteConnection>::new();
        source
            .add_migration("1", "test_1", |conn: &mut SqliteConnection| {
                diesel::sql_query("CREATE TABLE 'note' (id INTEGER PRIMARY KEY)")
                    .execute(conn)
                    .expect("only the last migration should fail");
                Ok(())
            })
            .unwrap();
        source
            .add_migration("2", "test_2", |conn: &mut SqliteConnection| {
                diesel::sql_query("CREATE TABLE 'file' (id INTEGER PRIMARY KEY)")
                    .execute(conn)
                    .expect("only the last migrations should fail");
                Ok(())
            })
            .unwrap();
        source
            .add_migration("3", "test_3", |conn: &mut SqliteConnection| {
                diesel::sql_query("DROP TABLE 'i_existed_before_migrations'")
                    .execute(conn)
                    .expect("only the last migration should fail");
                Ok(())
            })
            .unwrap();
        source
            .add_migration("4", "test_4", |conn: &mut SqliteConnection| {
                diesel::sql_query("SELECT 1 +").execute(conn)?;
                Ok(())
            })
            .unwrap();
        source
    }

    #[test]
    pub fn test_migrations() {
        let mut db = connect_sqlite(SQLITE_IN_MEMORY_DB).unwrap();
        let source = get_test_migrations();
        diesel::sql_query("CREATE TABLE 'i_existed_before_migrations' (id INTEGER PRIMARY KEY)")
            .execute(&mut db)
            .unwrap();

        let result = apply_migrations(&mut db, source);

        assert!(matches!(result.unwrap_err(), DbError::MigrationError(_)));

        assert!(
            !table_exists("note", &mut db),
            "table shouldn't have been created"
        );
        assert!(
            !table_exists("file", &mut db),
            "table shouldn't have been created"
        );
        assert!(
            table_exists("i_existed_before_migrations", &mut db),
            "original table is untouched"
        );
    }

    #[test]
    pub fn test_dwdatabase() -> TestResult {
        let mut db = DwSqliteDb::connect(SQLITE_IN_MEMORY_DB)?;
        db.migrate()?;
        Ok(())
    }

    #[test]
    pub fn test_downgrade_protection() -> TestResult {
        let mut other_source = RustMigrationSource::<SqliteConnection>::new();
        other_source.add_migration(
            "2020-11-25",
            "foreign migration",
            |conn: &mut SqliteConnection| {
                diesel::sql_query("CREATE TABLE IF NOT EXISTS 'asdf' (id TEXT PRIMARY KEY)")
                    .execute(conn)?;
                Ok(())
            },
        )?;
        let mut db = DwSqliteDb::connect(SQLITE_IN_MEMORY_DB)?;
        apply_migrations(&mut db.conn, other_source)?; // apply foreign migrations

        let result = db.migrate();
        assert!(matches!(result, Err(DbError::Downgrade)));
        Ok(())
    }
}
