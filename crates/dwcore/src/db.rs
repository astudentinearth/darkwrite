use diesel::{
    Connection, SqliteConnection,
    migration::MigrationSource,
    sqlite::{Sqlite, SqliteFunctionBehavior},
};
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

/// Runs migrations against provided connection.
/// Runs all migrations in an outer transaction to ensure that
/// the database is left untouched if migrations fail halfway through.
pub fn apply_migrations(
    db: &mut SqliteConnection,
    migrations: impl MigrationSource<Sqlite>,
) -> Result<(), DbError> {
    db.transaction(|tx| tx.run_pending_migrations(migrations).map(|_| ()))
        .map_err(|err| DbError::MigrationError(format!("{}", err)))
}

#[cfg(test)]
pub const SQLITE_IN_MEMORY_DB: &'static str = ":memory:";

#[cfg(test)]
pub fn create_test_database() -> SqliteConnection {
    let mut db = connect_sqlite(SQLITE_IN_MEMORY_DB).expect("Failed to create in-memory db.");
    apply_migrations(&mut db, MIGRATIONS).expect("Migrate test database");
    db
}

#[cfg(test)]
mod tests {
    use diesel::{Connection, RunQueryDsl, SqliteConnection};
    use diesel_migrations::RustMigrationSource;

    use crate::db::{
        DbError, SQLITE_IN_MEMORY_DB, apply_migrations, connect_sqlite, create_test_database,
    };

    #[derive(diesel::QueryableByName)]
    struct TableExists {
        #[diesel(sql_type = diesel::sql_types::Bool)]
        table_exists: bool,
    }

    fn table_exists(name: &str, conn: &mut SqliteConnection) -> bool {
        diesel::sql_query(
            "SELECT EXISTS (
          SELECT 1 FROM main.sqlite_schema
          WHERE type = 'table' AND name = ?
          ) as table_exists",
        )
        .bind::<diesel::sql_types::Text, _>(name)
        .get_result::<TableExists>(conn)
        .unwrap()
        .table_exists
    }

    #[test]
    pub fn test_migrations() {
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

        let mut db = connect_sqlite(SQLITE_IN_MEMORY_DB).unwrap();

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
}
