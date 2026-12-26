use laravel::config::Section;

/// Where this instance keeps its data. The other folders (`exports/`, `uploads/`, posters) are found
/// from the database.
#[derive(Clone, Section)]
pub struct Paths {
    /// The database that was opened. `configure_for_sqlite` always sets it.
    #[env("DOCLIP_DB_PATH")]
    pub database: Option<String>,
}
