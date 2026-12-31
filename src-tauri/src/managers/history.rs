use anyhow::{anyhow, Result};
use chrono::{DateTime, Local, Utc};
use log::{debug, error, info, warn};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use rusqlite_migration::{MigrationDefinitionError, Migrations, M};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};
use tauri::AppHandle;
use tauri_specta::Event;

use crate::home::details::count_words;
use crate::home::stats::{week_stats, DayTotal, WeekStats};
use crate::home::TakeDetails;
use crate::language_detection::{LanguageDecision, LanguageSource};
use chrono::NaiveDate;

/// How long to wait for another program that holds the database: at launch,
/// and on a later try, which can come from the menu bar and must be quick.
const LAUNCH_PATIENCE: Duration = Duration::from_secs(2);
const RETRY_PATIENCE: Duration = Duration::from_millis(250);

/// Database migrations for transcription history.
/// Each migration is applied in order. The library tracks which migrations
/// have been applied using SQLite's user_version pragma.
///
/// Note: For users upgrading from tauri-plugin-sql, migrate_from_tauri_plugin_sql()
/// converts the old _sqlx_migrations table tracking to the user_version pragma,
/// ensuring migrations don't re-run on existing databases.
static MIGRATIONS: &[M] = &[
    M::up(
        "CREATE TABLE IF NOT EXISTS transcription_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            file_name TEXT NOT NULL,
            timestamp INTEGER NOT NULL,
            saved BOOLEAN NOT NULL DEFAULT 0,
            title TEXT NOT NULL,
            transcription_text TEXT NOT NULL
        );",
    ),
    M::up("ALTER TABLE transcription_history ADD COLUMN post_processed_text TEXT;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN post_process_prompt TEXT;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN post_process_requested BOOLEAN NOT NULL DEFAULT 0;"),
];

/// Nullable columns added outside [`MIGRATIONS`], each with the statement
/// that adds it; see [`HistoryManager::apply_migrations`].
const ADDED_COLUMNS: &[(&str, &str)] = &[
    (
        "source_name",
        "ALTER TABLE transcription_history ADD COLUMN source_name TEXT",
    ),
    (
        "language",
        "ALTER TABLE transcription_history ADD COLUMN language TEXT",
    ),
    (
        "language_source",
        "ALTER TABLE transcription_history ADD COLUMN language_source TEXT",
    ),
    // --- Home (Kalima) ---
    (
        "duration_ms",
        "ALTER TABLE transcription_history ADD COLUMN duration_ms INTEGER",
    ),
    (
        "word_count",
        "ALTER TABLE transcription_history ADD COLUMN word_count INTEGER",
    ),
    (
        "app_name",
        "ALTER TABLE transcription_history ADD COLUMN app_name TEXT",
    ),
    (
        "app_id",
        "ALTER TABLE transcription_history ADD COLUMN app_id TEXT",
    ),
    (
        "model_id",
        "ALTER TABLE transcription_history ADD COLUMN model_id TEXT",
    ),
    (
        "model_name",
        "ALTER TABLE transcription_history ADD COLUMN model_name TEXT",
    ),
    (
        "processing_ms",
        "ALTER TABLE transcription_history ADD COLUMN processing_ms INTEGER",
    ),
    (
        "style_name",
        "ALTER TABLE transcription_history ADD COLUMN style_name TEXT",
    ),
    (
        "tidied_by",
        "ALTER TABLE transcription_history ADD COLUMN tidied_by TEXT",
    ),
    (
        "sent_to_cloud",
        "ALTER TABLE transcription_history ADD COLUMN sent_to_cloud INTEGER",
    ),
    (
        "use_said",
        "ALTER TABLE transcription_history ADD COLUMN use_said INTEGER",
    ),
    (
        "raw_transcription_text",
        "ALTER TABLE transcription_history ADD COLUMN raw_transcription_text TEXT",
    ),
    (
        "no_speech",
        "ALTER TABLE transcription_history ADD COLUMN no_speech INTEGER",
    ),
];

/// Home's week line: words and talking time per local day, totals only.
/// Kept apart from the entries so trimming old history doesn't change them;
/// only "Delete all history" clears them.
const WORD_TOTALS_TABLE: &str = "CREATE TABLE IF NOT EXISTS word_totals (
    day TEXT PRIMARY KEY,
    words INTEGER NOT NULL DEFAULT 0,
    talk_ms INTEGER NOT NULL DEFAULT 0
)";

/// Every column a [`HistoryEntry`] is read from.
const ENTRY_COLUMNS: &str = "id, file_name, timestamp, saved, title, transcription_text, \
    post_processed_text, post_process_prompt, post_process_requested, source_name, language, \
    language_source, duration_ms, word_count, app_name, app_id, model_id, model_name, \
    processing_ms, style_name, tidied_by, sent_to_cloud, use_said, raw_transcription_text, \
    no_speech";

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct PaginatedHistory {
    pub entries: Vec<HistoryEntry>,
    pub has_more: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type, tauri_specta::Event)]
#[serde(tag = "action")]
pub enum HistoryUpdatePayload {
    #[serde(rename = "added")]
    Added { entry: HistoryEntry },
    #[serde(rename = "updated")]
    Updated { entry: HistoryEntry },
    #[serde(rename = "deleted")]
    Deleted { id: i64 },
    /// Every entry and recording was deleted.
    #[serde(rename = "cleared")]
    Cleared,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, Type)]
pub struct HistoryEntry {
    pub id: i64,
    pub file_name: String,
    pub timestamp: i64,
    pub saved: bool,
    pub title: String,
    pub transcription_text: String,
    pub post_processed_text: Option<String>,
    pub post_process_prompt: Option<String>,
    pub post_process_requested: bool,
    /// The name of the file this entry was transcribed from; `None` for a
    /// dictation.
    pub source_name: Option<String>,
    /// The language it was transcribed in, when known.
    pub language: Option<String>,
    /// How that language was chosen; `None` before it was recorded.
    pub language_source: Option<LanguageSource>,
    // --- Home (Kalima) --- `None` on entries from before these were kept.
    /// How long the recording is.
    pub duration_ms: Option<i64>,
    /// The entry's contribution to the daily word totals, when counting was on.
    pub word_count: Option<i64>,
    /// The app the words went to.
    pub app_name: Option<String>,
    /// That app's bundle id (or path), to draw its icon by.
    pub app_id: Option<String>,
    /// The model that heard it, by id and by name.
    pub model_id: Option<String>,
    pub model_name: Option<String>,
    /// From releasing the keys to the text being ready.
    pub processing_ms: Option<i64>,
    /// The style it was tidied in, if it was.
    pub style_name: Option<String>,
    /// Who tidied it (a provider's name), if anyone did.
    pub tidied_by: Option<String>,
    /// Whether the text went to a cloud provider for tidy-up.
    pub sent_to_cloud: Option<bool>,
    /// Show and paste what was said instead of the tidied text.
    pub use_said: bool,
    /// Words heard before the Dictionary ran, when it changed the transcript.
    pub raw_transcription_text: Option<String>,
    /// The model ran and found nothing said, so there is no text to wait for.
    pub no_speech: bool,
}

/// How the pipeline starts the saved prompt of a voice edit.
const VOICE_EDIT_PROMPT: &str = "Voice edit: ";

impl HistoryEntry {
    /// A voice edit keeps the spoken instruction as what was heard, and the
    /// text it changed as `transcription_text`.
    pub fn is_voice_edit(&self) -> bool {
        self.post_process_prompt
            .as_deref()
            .is_some_and(|prompt| prompt.starts_with(VOICE_EDIT_PROMPT))
    }

    pub fn said_text(&self) -> &str {
        self.raw_transcription_text
            .as_deref()
            .unwrap_or(&self.transcription_text)
    }

    /// The text Home shows and pastes for this entry.
    pub fn shown_text(&self) -> &str {
        if self.use_said {
            self.said_text()
        } else {
            self.post_processed_text
                .as_deref()
                .filter(|text| !text.trim().is_empty())
                .unwrap_or(&self.transcription_text)
        }
    }

    fn apply_details(&mut self, details: TakeDetails) {
        self.duration_ms = details.duration_ms.or(self.duration_ms);
        if let Some(app) = details.app {
            // A take in a browser tab is the site's: Home shows Gmail, not Chrome.
            match app.site.as_deref() {
                Some(site) => {
                    self.app_name = Some(crate::kalima_styles::site_label(site));
                    self.app_id = Some(crate::kalima_styles::site_key(site));
                }
                None => {
                    self.app_name = Some(app.name);
                    self.app_id = Some(app.bundle_id);
                }
            }
        }
        self.model_id = details.model_id;
        self.model_name = details.model_name;
        self.processing_ms = details.processing_ms;
        self.style_name = details.style_name;
        self.tidied_by = details.tidied_by;
        self.sent_to_cloud = details.sent_to_cloud;
        self.raw_transcription_text = details.raw_transcription_text;
    }
}

pub struct HistoryManager {
    app_handle: AppHandle,
    recordings_dir: PathBuf,
    db_path: PathBuf,
    /// The database was opened and is up to date.
    ready: Mutex<bool>,
}

/// The local date of a unix `timestamp`, for the week's totals.
fn local_day(timestamp: i64) -> NaiveDate {
    DateTime::from_timestamp(timestamp, 0)
        .map(|utc| utc.with_timezone(&Local).date_naive())
        .unwrap_or_else(|| Local::now().date_naive())
}

/// A word count worth keeping: `None` when there are no words.
fn word_count_of(text: &str) -> Option<i64> {
    let words = count_words(text);
    (words > 0).then_some(i64::from(words))
}

/// A transcription's language as its two columns.
fn split_language(language: Option<LanguageDecision>) -> (Option<String>, Option<LanguageSource>) {
    match language {
        Some(decision) => (decision.language, Some(decision.source)),
        None => (None, None),
    }
}

impl HistoryManager {
    pub fn new(app_handle: &AppHandle) -> Result<Self> {
        // Create recordings directory in app data dir
        let app_data_dir = crate::portable::app_data_dir(app_handle)?;
        let recordings_dir = app_data_dir.join("recordings");
        let db_path = app_data_dir.join("history.db");

        // Ensure recordings directory exists
        if let Err(e) = fs::create_dir_all(&recordings_dir) {
            error!("Couldn't create {}: {e}", recordings_dir.display());
        }
        // Not in a command without a window: it can run beside the app, which
        // may be working on such a take right now.
        if !crate::settings_file::READ_ONLY.load(std::sync::atomic::Ordering::Relaxed) {
            bring_back_pending(&recordings_dir);
        }

        let manager = Self {
            app_handle: app_handle.clone(),
            recordings_dir,
            db_path,
            ready: Mutex::new(false),
        };

        // Initialize database and run migrations synchronously. A locked,
        // damaged or unreadable one is left as it is: the app starts, Home
        // says it couldn't load history, and each use tries again.
        if let Err(e) = manager.ensure_ready(LAUNCH_PATIENCE) {
            error!("Couldn't open {}: {e:#}", manager.db_path.display());
        }

        Ok(manager)
    }

    /// Prepares the database once; a failure is tried again on the next use.
    fn ensure_ready(&self, patience: Duration) -> Result<()> {
        let mut ready = self.ready.lock().unwrap_or_else(|e| e.into_inner());
        if !*ready {
            let counting = crate::settings::get_settings(&self.app_handle).count_words_for_home;
            Self::init_database(&self.db_path, &self.recordings_dir, counting, patience)?;
            *ready = true;
        }
        Ok(())
    }

    fn init_database(
        db_path: &Path,
        recordings_dir: &Path,
        counting: bool,
        patience: Duration,
    ) -> Result<()> {
        info!("Initializing database at {:?}", db_path);

        let mut conn = Connection::open(db_path)?;
        conn.busy_timeout(patience)?;

        // Handle migration from tauri-plugin-sql to rusqlite_migration
        // tauri-plugin-sql used _sqlx_migrations table, rusqlite_migration uses user_version pragma
        Self::migrate_from_tauri_plugin_sql(&conn)?;

        // Validate migrations in debug builds
        #[cfg(debug_assertions)]
        Migrations::new(MIGRATIONS.to_vec())
            .validate()
            .expect("Invalid migrations");

        // Get current version before migration
        let version_before: i32 =
            conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        debug!("Database version before migration: {}", version_before);

        Self::apply_migrations(&mut conn, Some((recordings_dir, counting)))?;

        // Get version after migration
        let version_after: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

        if version_after > version_before {
            info!(
                "Database migrated from version {} to {}",
                version_before, version_after
            );
        } else {
            debug!("Database already at latest version {}", version_after);
        }

        Ok(())
    }

    /// Bring the schema up to date. A newer Handy's database opens as is:
    /// migrations only add columns, and every query names its columns.
    /// Returns what this run added (columns, and `word_totals`), for
    /// [`Self::backfill`].
    fn apply_migrations(
        conn: &mut Connection,
        existing_recordings: Option<(&Path, bool)>,
    ) -> Result<Vec<&'static str>> {
        match Migrations::new(MIGRATIONS.to_vec()).to_latest(conn) {
            Err(rusqlite_migration::Error::MigrationDefinition(
                MigrationDefinitionError::DatabaseTooFarAhead,
            )) => {
                warn!("history.db is from a newer version of Handy; opening it without migrating")
            }
            other => other?,
        }

        // Not a migration: a higher user_version makes released builds refuse
        // the database, while an extra nullable column is invisible to them.
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut added = Vec::new();
        for (column, add) in ADDED_COLUMNS {
            if !Self::has_column(&tx, column)? {
                tx.execute(add, [])?;
                info!("Added the {column} column to transcription history");
                added.push(*column);
            }
        }

        let has_totals: bool = tx.query_row(
            "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type = 'table' AND name = 'word_totals'",
            [],
            |row| row.get(0),
        )?;
        if !has_totals {
            tx.execute(WORD_TOTALS_TABLE, [])?;
            added.push("word_totals");
        }

        if let Some((recordings_dir, counting)) = existing_recordings {
            Self::backfill(&tx, recordings_dir, &added, counting)?;
        }
        tx.commit()?;
        Ok(added)
    }

    /// Fill what Home needs for entries saved before it was kept: the
    /// length of each recording, its word count, and the week's totals.
    /// Runs in the same transaction that creates the columns and totals.
    fn backfill(
        conn: &Connection,
        recordings_dir: &Path,
        added: &[&str],
        counting: bool,
    ) -> Result<()> {
        if added.contains(&"duration_ms") {
            let rows: Vec<(i64, String)> = conn
                .prepare("SELECT id, file_name FROM transcription_history")?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<std::result::Result<_, _>>()?;
            for (id, file_name) in rows {
                let Ok(reader) = hound::WavReader::open(recordings_dir.join(&file_name)) else {
                    continue;
                };
                let rate = reader.spec().sample_rate.max(1) as i64;
                let ms = reader.duration() as i64 * 1000 / rate;
                conn.execute(
                    "UPDATE transcription_history SET duration_ms = ?1 WHERE id = ?2",
                    params![ms, id],
                )?;
            }
        }
        if counting && added.contains(&"word_count") {
            let rows: Vec<(i64, String)> = conn
                .prepare(
                    "SELECT id, COALESCE(post_processed_text, transcription_text)
                         FROM transcription_history WHERE source_name IS NULL",
                )?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<std::result::Result<_, _>>()?;
            for (id, text) in rows {
                let words = count_words(&text);
                conn.execute(
                    "UPDATE transcription_history SET word_count = ?1 WHERE id = ?2",
                    params![(words > 0).then_some(words), id],
                )?;
            }
        }
        if counting && added.contains(&"word_totals") {
            let rows: Vec<(i64, Option<i64>, Option<i64>)> = conn
                .prepare(
                    "SELECT timestamp, word_count, duration_ms FROM transcription_history
                         WHERE source_name IS NULL AND word_count IS NOT NULL",
                )?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                .collect::<std::result::Result<_, _>>()?;
            for (timestamp, words, talk_ms) in rows {
                Self::add_to_totals(
                    conn,
                    local_day(timestamp),
                    words.unwrap_or(0),
                    talk_ms.unwrap_or(0),
                )?;
            }
        }
        Ok(())
    }

    /// Add a take's words and talking time to its day's totals.
    fn add_to_totals(conn: &Connection, day: NaiveDate, words: i64, talk_ms: i64) -> Result<()> {
        if words == 0 && talk_ms == 0 {
            return Ok(());
        }
        conn.execute(
            "INSERT INTO word_totals (day, words, talk_ms) VALUES (?1, MAX(?2, 0), MAX(?3, 0))
             ON CONFLICT(day) DO UPDATE SET
                 words = MAX(words + ?2, 0),
                 talk_ms = MAX(talk_ms + ?3, 0)",
            params![day.to_string(), words, talk_ms],
        )?;
        Ok(())
    }

    fn read_totals(conn: &Connection) -> Result<Vec<DayTotal>> {
        let mut stmt = conn.prepare("SELECT day, words, talk_ms FROM word_totals")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?;
        let mut totals = Vec::new();
        for row in rows {
            let (day, words, talk_ms) = row?;
            if let Ok(day) = day.parse::<NaiveDate>() {
                totals.push(DayTotal {
                    day,
                    words: words.max(0) as u64,
                    talk_ms: talk_ms.max(0) as u64,
                });
            }
        }
        Ok(totals)
    }

    /// The week line's numbers, or `None` when "Count words for Home" is off.
    pub fn week_stats(&self) -> Result<Option<WeekStats>> {
        if !crate::settings::get_settings(&self.app_handle).count_words_for_home {
            return Ok(None);
        }
        let conn = self.get_connection()?;
        let totals = Self::read_totals(&conn)?;
        Ok(Some(week_stats(&totals, Local::now().date_naive())))
    }

    /// How many entries "Delete all history" would remove.
    pub fn count_entries(&self) -> Result<u32> {
        let conn = self.get_connection()?;
        Ok(
            conn.query_row("SELECT COUNT(*) FROM transcription_history", [], |row| {
                row.get(0)
            })?,
        )
    }

    /// Delete every entry, every recording and the week's totals. Returns
    /// how many entries there were.
    pub fn delete_all(&self) -> Result<u32> {
        self.take_in_unsaved()?;
        let mut conn = self.get_connection()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let files: Vec<(i64, String)> = tx
            .prepare("SELECT id, file_name FROM transcription_history")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<std::result::Result<_, _>>()?;
        let mut removed = Vec::new();
        for (id, file_name) in &files {
            let path = self.recordings_dir.join(file_name);
            if let Err(e) = fs::remove_file(&path) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    error!("Failed to delete recording {}: {}", file_name, e);
                    continue;
                }
            }
            tx.execute("DELETE FROM transcription_history WHERE id = ?1", [id])?;
            removed.push(*id);
        }
        if removed.len() == files.len() {
            tx.execute("DELETE FROM word_totals", [])?;
        }
        tx.commit()?;
        crate::tray::update_tray_menu(&self.app_handle);
        if removed.len() != files.len() {
            for id in removed {
                if let Err(e) = (HistoryUpdatePayload::Deleted { id }).emit(&self.app_handle) {
                    error!("Failed to emit history-updated event: {}", e);
                }
            }
            return Err(anyhow!("Some recordings could not be deleted"));
        }

        // What no entry points to goes too, however old.
        for path in unsaved_files(&self.recordings_dir)
            .into_iter()
            .chain(files_ending(&self.recordings_dir, PENDING))
        {
            if let Err(e) = fs::remove_file(&path) {
                error!("Failed to delete {}: {e}", path.display());
            }
        }
        Self::remove_orphans(
            &self.recordings_dir,
            &Default::default(),
            SystemTime::UNIX_EPOCH,
        );

        info!("Deleted all history ({} entries)", removed.len());
        if let Err(e) = HistoryUpdatePayload::Cleared.emit(&self.app_handle) {
            error!("Failed to emit history-updated event: {}", e);
        }
        Ok(removed.len() as u32)
    }

    /// Show (and paste) what was said instead of the tidied text, or back.
    pub async fn set_use_said(&self, id: i64, use_said: bool) -> Result<HistoryEntry> {
        let conn = self.get_connection()?;
        let updated = conn.execute(
            "UPDATE transcription_history SET use_said = ?1 WHERE id = ?2",
            params![use_said, id],
        )?;
        if updated == 0 {
            return Err(anyhow!("History entry {} not found", id));
        }
        let entry = self
            .get_entry_by_id(id)
            .await?
            .ok_or_else(|| anyhow!("History entry {} not found", id))?;
        if let Err(e) = (HistoryUpdatePayload::Updated {
            entry: entry.clone(),
        })
        .emit(&self.app_handle)
        {
            error!("Failed to emit history-updated event: {}", e);
        }
        Ok(entry)
    }

    fn has_column(conn: &Connection, name: &str) -> Result<bool> {
        Ok(conn.query_row(
            "SELECT COUNT(*) > 0 FROM pragma_table_info('transcription_history') WHERE name = ?1",
            [name],
            |row| row.get(0),
        )?)
    }

    /// Migrate from tauri-plugin-sql's migration tracking to rusqlite_migration's.
    /// tauri-plugin-sql used a _sqlx_migrations table, while rusqlite_migration uses
    /// SQLite's user_version pragma. This function checks if the old system was in use
    /// and sets the user_version accordingly so migrations don't re-run.
    fn migrate_from_tauri_plugin_sql(conn: &Connection) -> Result<()> {
        // Check if the old _sqlx_migrations table exists
        let has_sqlx_migrations: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='_sqlx_migrations'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if !has_sqlx_migrations {
            return Ok(());
        }

        // Check current user_version
        let current_version: i32 =
            conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

        if current_version > 0 {
            // Already migrated to rusqlite_migration system
            return Ok(());
        }

        // Get the highest version from the old migrations table
        let old_version: i32 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM _sqlx_migrations WHERE success = 1",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if old_version > 0 {
            info!(
                "Migrating from tauri-plugin-sql (version {}) to rusqlite_migration",
                old_version
            );

            // Set user_version to match the old migration state
            conn.pragma_update(None, "user_version", old_version)?;

            // Optionally drop the old migrations table (keeping it doesn't hurt)
            // conn.execute("DROP TABLE IF EXISTS _sqlx_migrations", [])?;

            info!(
                "Migration tracking converted: user_version set to {}",
                old_version
            );
        }

        Ok(())
    }

    fn get_connection(&self) -> Result<Connection> {
        self.ensure_ready(RETRY_PATIENCE)?;
        Ok(Connection::open(&self.db_path)?)
    }

    fn map_history_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<HistoryEntry> {
        Ok(HistoryEntry {
            id: row.get("id")?,
            file_name: row.get("file_name")?,
            timestamp: row.get("timestamp")?,
            saved: row.get("saved")?,
            title: row.get("title")?,
            transcription_text: row.get("transcription_text")?,
            post_processed_text: row.get("post_processed_text")?,
            post_process_prompt: row.get("post_process_prompt")?,
            post_process_requested: row.get("post_process_requested")?,
            source_name: row.get("source_name")?,
            language: row.get("language")?,
            language_source: row
                .get::<_, Option<String>>("language_source")?
                .as_deref()
                .and_then(LanguageSource::parse),
            duration_ms: row.get("duration_ms")?,
            word_count: row.get("word_count")?,
            app_name: row.get("app_name")?,
            app_id: row.get("app_id")?,
            model_id: row.get("model_id")?,
            model_name: row.get("model_name")?,
            processing_ms: row.get("processing_ms")?,
            style_name: row.get("style_name")?,
            tidied_by: row.get("tidied_by")?,
            sent_to_cloud: row.get("sent_to_cloud")?,
            use_said: row.get::<_, Option<bool>>("use_said")?.unwrap_or(false),
            raw_transcription_text: row.get("raw_transcription_text")?,
            no_speech: row.get::<_, Option<bool>>("no_speech")?.unwrap_or(false),
        })
    }

    pub fn recordings_dir(&self) -> &std::path::Path {
        &self.recordings_dir
    }

    /// Save a new history entry to the database.
    /// The WAV file should already have been written to the recordings directory.
    #[allow(clippy::too_many_arguments)]
    pub fn save_entry(
        &self,
        file_name: String,
        transcription_text: String,
        post_process_requested: bool,
        post_processed_text: Option<String>,
        post_process_prompt: Option<String>,
        language: Option<LanguageDecision>,
        details: TakeDetails,
    ) -> Result<HistoryEntry> {
        let (language, language_source) = split_language(language);
        let mut entry = HistoryEntry {
            file_name,
            timestamp: Utc::now().timestamp(),
            transcription_text,
            post_processed_text,
            post_process_prompt,
            post_process_requested,
            language,
            language_source,
            ..Default::default()
        };
        entry.apply_details(details);
        if crate::settings::get_settings(&self.app_handle).count_words_for_home {
            entry.word_count = word_count_of(entry.shown_text());
        }
        let entry = match self.insert_entry(entry.clone()) {
            Ok(entry) => entry,
            Err(e) => {
                if crate::settings::get_history_limit(&self.app_handle) > 0 {
                    Self::keep_unsaved(&self.recordings_dir, &entry)?;
                }
                return Err(e);
            }
        };
        crate::kalima_shortcuts::note_saved(entry.id);

        self.cleanup_old_entries()?;

        Ok(entry)
    }

    /// The entry to give a dictation that a quit or a crash cuts short while
    /// it is worked on: its recording and nothing written yet, so Home offers
    /// to try again. See [`PendingTake`].
    pub fn pending_take(
        &self,
        file_name: &str,
        post_process_requested: bool,
        details: TakeDetails,
    ) -> PendingTake {
        let mut entry = HistoryEntry {
            file_name: file_name.to_string(),
            timestamp: Utc::now().timestamp(),
            post_process_requested,
            ..Default::default()
        };
        entry.apply_details(details);
        PendingTake {
            path: pending_path(&self.recordings_dir, file_name),
            entry: serde_json::to_vec(&entry).unwrap_or_default(),
        }
    }

    /// Save the entry for a file whose audio is already at `file_name`.
    /// Retention never removes it (only deleting it does); never
    /// post-processed.
    pub fn save_file_entry(
        &self,
        file_name: String,
        source_name: String,
        duration_ms: i64,
    ) -> Result<HistoryEntry> {
        self.insert_entry(HistoryEntry {
            file_name,
            timestamp: Utc::now().timestamp(),
            source_name: Some(source_name),
            duration_ms: Some(duration_ms),
            ..Default::default()
        })
    }

    /// Writes down a dictation the database didn't take, beside its recording,
    /// for [`Self::insert_unsaved`].
    fn keep_unsaved(recordings_dir: &Path, entry: &HistoryEntry) -> Result<()> {
        let path = unsaved_path(recordings_dir, &entry.file_name);
        fs::write(&path, serde_json::to_vec(entry)?)?;
        warn!("The database is unavailable: kept {}", path.display());
        Ok(())
    }

    /// Puts what [`Self::keep_unsaved`] kept into the database.
    fn insert_unsaved(conn: &mut Connection, recordings_dir: &Path) -> Result<Vec<HistoryEntry>> {
        let mut added = Vec::new();
        for path in unsaved_files(recordings_dir) {
            let read = fs::read(&path)
                .map_err(anyhow::Error::from)
                .and_then(|json| Ok(serde_json::from_slice::<HistoryEntry>(&json)?));
            let mut entry = match read {
                Ok(entry) => entry,
                Err(e) => {
                    warn!("Couldn't read {}: {e}", path.display());
                    continue;
                }
            };
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let known: bool = tx.query_row(
                "SELECT COUNT(*) > 0 FROM transcription_history WHERE file_name = ?1",
                [&entry.file_name],
                |row| row.get(0),
            )?;
            if !known {
                Self::add_entry(&tx, &mut entry)?;
                tx.commit()?;
                added.push(entry);
            }
            if let Err(e) = fs::remove_file(&path) {
                warn!("Couldn't remove {}: {e}", path.display());
            }
        }
        Ok(added)
    }

    fn take_in_unsaved(&self) -> Result<()> {
        let mut conn = self.get_connection()?;
        for entry in Self::insert_unsaved(&mut conn, &self.recordings_dir)? {
            info!("Saved a dictation the database didn't take before");
            if let Err(e) = (HistoryUpdatePayload::Added { entry }).emit(&self.app_handle) {
                error!("Failed to emit history-updated event: {}", e);
            }
        }
        Ok(())
    }

    /// Insert the entry and its daily stats before announcing it.
    fn insert_entry(&self, mut entry: HistoryEntry) -> Result<HistoryEntry> {
        let mut conn = self.get_connection()?;
        let tx = conn.transaction()?;
        Self::add_entry(&tx, &mut entry)?;
        tx.commit()?;

        debug!("Saved history entry with id {}", entry.id);

        // Emit typed event for real-time frontend updates
        if let Err(e) = (HistoryUpdatePayload::Added {
            entry: entry.clone(),
        })
        .emit(&self.app_handle)
        {
            error!("Failed to emit history-updated event: {}", e);
        }

        Ok(entry)
    }

    /// Adds the entry and its daily stats, and gives it its id and title.
    fn add_entry(tx: &Connection, entry: &mut HistoryEntry) -> Result<()> {
        entry.title = Self::format_timestamp_title(entry.timestamp);
        tx.execute(
            "INSERT INTO transcription_history (
                file_name,
                timestamp,
                saved,
                title,
                transcription_text,
                post_processed_text,
                post_process_prompt,
                post_process_requested,
                source_name,
                language,
                language_source,
                duration_ms,
                word_count,
                app_name,
                app_id,
                model_id,
                model_name,
                processing_ms,
                style_name,
                tidied_by,
                sent_to_cloud,
                use_said,
                raw_transcription_text
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
                ?17, ?18, ?19, ?20, ?21, ?22, ?23)",
            params![
                &entry.file_name,
                entry.timestamp,
                entry.saved,
                &entry.title,
                &entry.transcription_text,
                &entry.post_processed_text,
                &entry.post_process_prompt,
                entry.post_process_requested,
                &entry.source_name,
                &entry.language,
                entry.language_source.map(LanguageSource::as_str),
                entry.duration_ms,
                entry.word_count,
                &entry.app_name,
                &entry.app_id,
                &entry.model_id,
                &entry.model_name,
                entry.processing_ms,
                &entry.style_name,
                &entry.tidied_by,
                entry.sent_to_cloud,
                entry.use_said,
                &entry.raw_transcription_text,
            ],
        )?;
        entry.id = tx.last_insert_rowid();
        if let Some(words) = entry.word_count {
            Self::add_to_totals(
                tx,
                local_day(entry.timestamp),
                words,
                entry.duration_ms.unwrap_or(0),
            )?;
        }
        Ok(())
    }

    /// Update an existing history entry with new transcription results (used by retry).
    pub fn update_transcription(
        &self,
        id: i64,
        transcription_text: String,
        post_processed_text: Option<String>,
        post_process_prompt: Option<String>,
        language: Option<LanguageDecision>,
        details: TakeDetails,
    ) -> Result<HistoryEntry> {
        let (language, language_source) = split_language(language);
        let mut conn = self.get_connection()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (old_words, timestamp, dictation, old_duration): (Option<i64>, i64, bool, Option<i64>) =
            tx.query_row(
                "SELECT word_count, timestamp, source_name IS NULL, duration_ms
                 FROM transcription_history WHERE id = ?1",
                params![id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?
            .ok_or_else(|| anyhow!("History entry {} not found", id))?;
        let counting =
            dictation && crate::settings::get_settings(&self.app_handle).count_words_for_home;
        let word_count = if counting {
            word_count_of(
                post_processed_text
                    .as_deref()
                    .unwrap_or(&transcription_text),
            )
        } else {
            old_words
        };
        let mut facts = HistoryEntry::default();
        facts.apply_details(details);
        tx.execute(
            "UPDATE transcription_history
             SET transcription_text = ?1,
                 post_processed_text = ?2,
                 post_process_prompt = ?3,
                 language = ?4,
                 language_source = ?5,
                 word_count = ?6,
                 model_id = ?7,
                 model_name = ?8,
                 processing_ms = ?9,
                 style_name = ?10,
                 tidied_by = ?11,
                 sent_to_cloud = ?12,
                 duration_ms = COALESCE(duration_ms, ?13),
                 raw_transcription_text = ?14,
                 use_said = NULL,
                 no_speech = NULL
             WHERE id = ?15",
            params![
                transcription_text,
                post_processed_text,
                post_process_prompt,
                language,
                language_source.map(LanguageSource::as_str),
                word_count,
                facts.model_id,
                facts.model_name,
                facts.processing_ms,
                facts.style_name,
                facts.tidied_by,
                facts.sent_to_cloud,
                facts.duration_ms,
                facts.raw_transcription_text,
                id
            ],
        )?;

        if counting {
            let delta = word_count.unwrap_or(0) - old_words.unwrap_or(0);
            let old_talk = old_words.and(old_duration).unwrap_or(0);
            let new_talk = word_count
                .and(old_duration.or(facts.duration_ms))
                .unwrap_or(0);
            Self::add_to_totals(&tx, local_day(timestamp), delta, new_talk - old_talk)?;
        }

        let entry = tx.query_row(
            &format!("SELECT {ENTRY_COLUMNS} FROM transcription_history WHERE id = ?1"),
            params![id],
            Self::map_history_entry,
        )?;
        tx.commit()?;

        debug!("Updated transcription for history entry {}", id);

        if let Err(e) = (HistoryUpdatePayload::Updated {
            entry: entry.clone(),
        })
        .emit(&self.app_handle)
        {
            error!("Failed to emit history-updated event: {}", e);
        }

        Ok(entry)
    }

    /// Records that an entry without text has no speech in it, so Home stops
    /// offering to write it. Returns `false`, changing nothing, when the
    /// entry already has text.
    pub fn mark_no_speech(&self, id: i64) -> Result<bool> {
        let conn = self.get_connection()?;
        if !Self::mark_no_speech_with_conn(&conn, id)? {
            return Ok(false);
        }
        let entry = conn.query_row(
            &format!("SELECT {ENTRY_COLUMNS} FROM transcription_history WHERE id = ?1"),
            params![id],
            Self::map_history_entry,
        )?;
        if let Err(e) = (HistoryUpdatePayload::Updated { entry }).emit(&self.app_handle) {
            error!("Failed to emit history-updated event: {}", e);
        }
        Ok(true)
    }

    fn mark_no_speech_with_conn(conn: &Connection, id: i64) -> Result<bool> {
        let updated = conn.execute(
            "UPDATE transcription_history SET no_speech = 1
             WHERE id = ?1 AND TRIM(transcription_text) = ''",
            params![id],
        )?;
        Ok(updated > 0)
    }

    /// "Keep history" caps how many dictations are kept; "Keep recordings"
    /// decides how long their audio stays. Both always apply.
    pub fn cleanup_old_entries(&self) -> Result<()> {
        use crate::settings::RecordingRetentionPeriod as Period;
        if let Err(e) = self.take_in_unsaved() {
            warn!("Couldn't save the dictations kept beside their recordings: {e}");
        }
        let limit = crate::settings::get_history_limit(&self.app_handle);
        self.cleanup_by_count(limit)?;

        let now = Utc::now().timestamp();
        const DAY: i64 = 24 * 60 * 60;
        // Recordings of dictations from before this go; `None` keeps them as
        // long as their dictation.
        let cutoff = match crate::settings::get_recording_retention_period(&self.app_handle) {
            Period::PreserveLimit => None,
            // "Don't keep": a recording goes once its dictation worked. A
            // failed one stays, so it can be tried again.
            Period::Never => Some(now + 1),
            Period::Days3 => Some(now - 3 * DAY),
            Period::Weeks2 => Some(now - 14 * DAY),
            Period::Months3 => Some(now - 90 * DAY),
        };
        if let Some(cutoff) = cutoff {
            self.cleanup_recordings_before(cutoff)?;
        }
        self.cleanup_orphan_recordings()?;
        Ok(())
    }

    /// Deletes dictation recordings no history entry points to: takes that
    /// were cancelled or dropped after their audio was written. Nothing can
    /// play them, so they only fill the disk. A file stays for a few minutes
    /// first, in case its take is still being transcribed.
    ///
    /// Recordings from before the first entry are left alone: those of a
    /// history that was lost (its damaged file moved away, or emptied) are all
    /// that remains of it.
    fn cleanup_orphan_recordings(&self) -> Result<()> {
        Self::sweep_orphans(&self.get_connection()?, &self.recordings_dir)
    }

    fn sweep_orphans(conn: &Connection, recordings_dir: &Path) -> Result<()> {
        let first: Option<i64> = conn.query_row(
            "SELECT MIN(timestamp) FROM transcription_history",
            [],
            |r| r.get(0),
        )?;
        let Some(first) = first else {
            return Ok(());
        };
        let known: std::collections::HashSet<String> = conn
            .prepare("SELECT file_name FROM transcription_history")?
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<std::result::Result<_, _>>()?;
        let since = SystemTime::UNIX_EPOCH + Duration::from_secs(first.max(0) as u64);
        Self::remove_orphans(recordings_dir, &known, since);
        Ok(())
    }

    fn remove_orphans(
        recordings_dir: &Path,
        known: &std::collections::HashSet<String>,
        since: SystemTime,
    ) {
        const GRACE: Duration = Duration::from_secs(10 * 60);
        let Ok(dir) = fs::read_dir(recordings_dir) else {
            return;
        };
        let mut removed = 0;
        for entry in dir.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !is_orphan_candidate(&name)
                || known.contains(&name)
                || unsaved_path(recordings_dir, &name).exists()
                || pending_path(recordings_dir, &name).exists()
            {
                continue;
            }
            let removable = entry
                .metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|t| t >= since && t.elapsed().is_ok_and(|age| age >= GRACE));
            if removable && fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
        }
        if removed > 0 {
            info!("Removed {removed} recordings of cancelled takes");
        }
    }

    /// Deletes the audio of unsaved dictations from before `cutoff` that have
    /// text. The dictations themselves stay in history.
    fn cleanup_recordings_before(&self, cutoff: i64) -> Result<()> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT file_name FROM transcription_history
             WHERE saved = 0 AND source_name IS NULL AND timestamp < ?1
               AND TRIM(transcription_text) != ''",
        )?;
        let files = stmt
            .query_map(params![cutoff], |row| row.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut removed = 0;
        for file_name in files {
            let path = self.recordings_dir.join(&file_name);
            if !path.exists() {
                continue;
            }
            match fs::remove_file(&path) {
                Ok(()) => removed += 1,
                Err(e) => error!("Failed to delete recording {}: {}", file_name, e),
            }
        }
        if removed > 0 {
            debug!("Deleted {} old recordings", removed);
        }
        Ok(())
    }

    fn delete_entries_and_files(&self, entries: &[(i64, String)]) -> Result<usize> {
        if entries.is_empty() {
            return Ok(0);
        }

        let conn = self.get_connection()?;
        let mut deleted_count = 0;

        for (id, file_name) in entries {
            // Delete database entry
            let removed = conn.execute(
                "DELETE FROM transcription_history WHERE id = ?1",
                params![id],
            )?;
            if removed == 0 {
                continue;
            }

            // Delete WAV file
            let file_path = self.recordings_dir.join(file_name);
            if file_path.exists() {
                if let Err(e) = fs::remove_file(&file_path) {
                    error!("Failed to delete WAV file {}: {}", file_name, e);
                } else {
                    debug!("Deleted old WAV file: {}", file_name);
                    deleted_count += 1;
                }
            }
            if let Err(e) = (HistoryUpdatePayload::Deleted { id: *id }).emit(&self.app_handle) {
                error!("Failed to emit history-updated event: {}", e);
            }
        }

        Ok(deleted_count)
    }

    fn cleanup_by_count(&self, limit: usize) -> Result<()> {
        let conn = self.get_connection()?;

        // Unsaved dictations, newest first. Transcribed files are only ever
        // deleted explicitly, and don't count toward the limit.
        let mut stmt = conn.prepare(
            "SELECT id, file_name FROM transcription_history WHERE saved = 0 AND source_name IS NULL ORDER BY timestamp DESC"
        )?;

        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, i64>("id")?, row.get::<_, String>("file_name")?))
        })?;

        let mut entries: Vec<(i64, String)> = Vec::new();
        for row in rows {
            entries.push(row?);
        }

        if entries.len() > limit {
            let entries_to_delete = &entries[limit..];
            let deleted_count = self.delete_entries_and_files(entries_to_delete)?;

            if deleted_count > 0 {
                debug!("Cleaned up {} old history entries by count", deleted_count);
            }
        }

        Ok(())
    }

    pub async fn get_history_entries(
        &self,
        cursor: Option<i64>,
        limit: Option<usize>,
    ) -> Result<PaginatedHistory> {
        let conn = self.get_connection()?;
        let limit = limit.map(|l| l.min(100));

        let mut entries: Vec<HistoryEntry> = match (cursor, limit) {
            (Some(cursor_id), Some(lim)) => {
                let fetch_count = (lim + 1) as i64;
                let mut stmt = conn.prepare(&format!(
                    "SELECT {ENTRY_COLUMNS}
                     FROM transcription_history
                     WHERE id < ?1
                     ORDER BY id DESC
                     LIMIT ?2"
                ))?;
                let result = stmt
                    .query_map(params![cursor_id, fetch_count], Self::map_history_entry)?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                result
            }
            (None, Some(lim)) => {
                let fetch_count = (lim + 1) as i64;
                let mut stmt = conn.prepare(&format!(
                    "SELECT {ENTRY_COLUMNS}
                     FROM transcription_history
                     ORDER BY id DESC
                     LIMIT ?1"
                ))?;
                let result = stmt
                    .query_map(params![fetch_count], Self::map_history_entry)?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                result
            }
            (_, None) => {
                let mut stmt = conn.prepare(&format!(
                    "SELECT {ENTRY_COLUMNS}
                     FROM transcription_history
                     ORDER BY id DESC"
                ))?;
                let result = stmt
                    .query_map([], Self::map_history_entry)?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                result
            }
        };

        let has_more = limit.is_some_and(|lim| entries.len() > lim);
        if has_more {
            entries.pop();
        }

        Ok(PaginatedHistory { entries, has_more })
    }

    #[cfg(test)]
    fn get_latest_entry_with_conn(conn: &Connection) -> Result<Option<HistoryEntry>> {
        let mut stmt = conn.prepare(&format!(
            "SELECT {ENTRY_COLUMNS}
             FROM transcription_history
             ORDER BY timestamp DESC
             LIMIT 1"
        ))?;

        let entry = stmt.query_row([], Self::map_history_entry).optional()?;
        Ok(entry)
    }

    /// Get the latest dictation with non-empty transcription text. Files are
    /// left out: a long file's transcript is never the "last transcript".
    pub fn get_latest_completed_entry(&self) -> Result<Option<HistoryEntry>> {
        let conn = self.get_connection()?;
        Self::get_latest_completed_entry_with_conn(&conn)
    }

    fn get_latest_completed_entry_with_conn(conn: &Connection) -> Result<Option<HistoryEntry>> {
        let mut stmt = conn.prepare(&format!(
            "SELECT {ENTRY_COLUMNS}
             FROM transcription_history
             WHERE transcription_text != '' AND source_name IS NULL
             ORDER BY timestamp DESC
             LIMIT 1"
        ))?;

        let entry = stmt.query_row([], Self::map_history_entry).optional()?;
        Ok(entry)
    }

    /// Whether "Paste the last dictation" has anything to paste.
    pub fn has_completed_entry(&self) -> bool {
        match self.get_latest_completed_entry() {
            Ok(entry) => entry.is_some(),
            Err(e) => {
                warn!("Couldn't look for the last dictation: {e}");
                true
            }
        }
    }

    pub async fn toggle_saved_status(&self, id: i64) -> Result<()> {
        let conn = self.get_connection()?;

        // Get current saved status
        let current_saved: bool = conn.query_row(
            "SELECT saved FROM transcription_history WHERE id = ?1",
            params![id],
            |row| row.get("saved"),
        )?;

        let new_saved = !current_saved;

        conn.execute(
            "UPDATE transcription_history SET saved = ?1 WHERE id = ?2",
            params![new_saved, id],
        )?;

        debug!("Toggled saved status for entry {}: {}", id, new_saved);

        // The whole entry, so a listener can't get out of step by flipping it.
        if let Some(entry) = self.get_entry_by_id(id).await? {
            if let Err(e) = (HistoryUpdatePayload::Updated { entry }).emit(&self.app_handle) {
                error!("Failed to emit history-updated event: {}", e);
            }
        }

        Ok(())
    }

    pub fn get_audio_file_path(&self, file_name: &str) -> PathBuf {
        self.recordings_dir.join(file_name)
    }

    pub async fn get_entry_by_id(&self, id: i64) -> Result<Option<HistoryEntry>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(&format!(
            "SELECT {ENTRY_COLUMNS}
             FROM transcription_history
             WHERE id = ?1"
        ))?;

        let entry = stmt.query_row([id], Self::map_history_entry).optional()?;

        Ok(entry)
    }

    pub async fn delete_entry(&self, id: i64) -> Result<()> {
        let conn = self.get_connection()?;

        // Get the entry to find the file name
        if let Some(entry) = self.get_entry_by_id(id).await? {
            // Delete the audio file first
            let file_path = self.get_audio_file_path(&entry.file_name);
            if file_path.exists() {
                if let Err(e) = fs::remove_file(&file_path) {
                    error!("Failed to delete audio file {}: {}", entry.file_name, e);
                    // Continue with database deletion even if file deletion fails
                }
            }
        }

        // Delete from database
        conn.execute(
            "DELETE FROM transcription_history WHERE id = ?1",
            params![id],
        )?;

        debug!("Deleted history entry with id: {}", id);

        // Emit history updated event
        if let Err(e) = (HistoryUpdatePayload::Deleted { id }).emit(&self.app_handle) {
            error!("Failed to emit history-updated event: {}", e);
        }
        // The menu greys out "Paste the last dictation" with none left.
        crate::tray::update_tray_menu(&self.app_handle);

        Ok(())
    }

    fn format_timestamp_title(timestamp: i64) -> String {
        if let Some(utc_datetime) = DateTime::from_timestamp(timestamp, 0) {
            // Convert UTC to local timezone
            let local_datetime = utc_datetime.with_timezone(&Local);
            local_datetime.format("%B %e, %Y - %l:%M%p").to_string()
        } else {
            format!("Recording {}", timestamp)
        }
    }
}

/// Where a dictation the database didn't take is written down.
fn unsaved_path(recordings_dir: &Path, file_name: &str) -> PathBuf {
    recordings_dir.join(format!("{file_name}.unsaved"))
}

/// Every such file, oldest first: the names carry the time.
fn unsaved_files(recordings_dir: &Path) -> Vec<PathBuf> {
    files_ending(recordings_dir, "unsaved")
}

fn files_ending(recordings_dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(recordings_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == extension))
        .collect();
    paths.sort();
    paths
}

const PENDING: &str = "pending";

/// Where a dictation that is still being worked on is written down.
fn pending_path(recordings_dir: &Path, file_name: &str) -> PathBuf {
    recordings_dir.join(format!("{file_name}.{PENDING}"))
}

/// A dictation being worked on. A file beside its recording says so until this
/// is dropped, which happens however the work ends, a cancel included. Left
/// behind by a quit or a crash, it brings the take back at the next launch.
pub struct PendingTake {
    path: PathBuf,
    entry: Vec<u8>,
}

impl PendingTake {
    /// Writes that file: to be called once the recording is on disk.
    pub fn writer(&self) -> impl FnOnce() + Send + 'static {
        let (path, entry) = (self.path.clone(), self.entry.clone());
        move || {
            if let Err(e) = fs::write(&path, entry) {
                warn!("Couldn't write {}: {e}", path.display());
            }
        }
    }
}

impl Drop for PendingTake {
    fn drop(&mut self) {
        // The work itself crashed: its take comes back too.
        if !std::thread::panicking() {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// At launch, before anything is dictated: the takes the last run left
/// unfinished get into history the way [`HistoryManager::keep_unsaved`]'s do.
fn bring_back_pending(recordings_dir: &Path) {
    for pending in files_ending(recordings_dir, PENDING) {
        // handy-<ms>.wav.pending
        let recording = pending.with_extension("");
        let unsaved = recording.with_extension("wav.unsaved");
        let done = if recording.exists() && !unsaved.exists() {
            info!("Bringing back {}, cut short last time", recording.display());
            // A power cut can leave the file empty: its name says enough.
            let readable = fs::read(&pending)
                .is_ok_and(|json| serde_json::from_slice::<HistoryEntry>(&json).is_ok());
            if !readable {
                if let Some(entry) = entry_named_after(&recording) {
                    let _ = fs::write(&pending, entry);
                }
            }
            fs::rename(&pending, &unsaved)
        } else {
            fs::remove_file(&pending)
        };
        if let Err(e) = done {
            warn!("Couldn't take in {}: {e}", pending.display());
        }
    }
}

/// The entry of a recording that nothing but its name is known of.
fn entry_named_after(recording: &Path) -> Option<Vec<u8>> {
    let file_name = recording.file_name()?.to_str()?;
    let ms: i64 = file_name
        .strip_prefix("handy-")?
        .strip_suffix(".wav")?
        .parse()
        .ok()?;
    serde_json::to_vec(&HistoryEntry {
        file_name: file_name.to_string(),
        timestamp: ms / 1000,
        ..Default::default()
    })
    .ok()
}

/// A dictation's own recording (`handy-<ms>.wav`), the only kind the orphan
/// sweep may delete.
fn is_orphan_candidate(name: &str) -> bool {
    name.strip_prefix("handy-")
        .and_then(|rest| rest.strip_suffix(".wav"))
        .is_some_and(|ms| !ms.is_empty() && ms.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{params, Connection};

    /// A database as Kalima found it before Home: every migration applied and
    /// the three columns added outside them, then opened by this version.
    fn setup_conn() -> Connection {
        let mut conn = old_conn();
        HistoryManager::apply_migrations(&mut conn, None).expect("migrate");
        conn
    }

    fn old_conn() -> Connection {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        conn.pragma_update(None, "user_version", MIGRATIONS.len() as i32)
            .expect("set version");
        conn.execute_batch(
            "CREATE TABLE transcription_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                file_name TEXT NOT NULL,
                timestamp INTEGER NOT NULL,
                saved BOOLEAN NOT NULL DEFAULT 0,
                title TEXT NOT NULL,
                transcription_text TEXT NOT NULL,
                post_processed_text TEXT,
                post_process_prompt TEXT,
                post_process_requested BOOLEAN NOT NULL DEFAULT 0,
                source_name TEXT,
                language TEXT,
                language_source TEXT
            );",
        )
        .expect("create transcription_history table");
        conn
    }

    fn insert_entry(conn: &Connection, timestamp: i64, text: &str, post_processed: Option<&str>) {
        conn.execute(
            "INSERT INTO transcription_history (
                file_name,
                timestamp,
                saved,
                title,
                transcription_text,
                post_processed_text,
                post_process_prompt,
                post_process_requested
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                format!("handy-{}.wav", timestamp),
                timestamp,
                false,
                format!("Recording {}", timestamp),
                text,
                post_processed,
                Option::<String>::None,
                false,
            ],
        )
        .expect("insert history entry");
    }

    fn user_version(conn: &Connection) -> i32 {
        conn.pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("read user_version")
    }

    #[test]
    fn migrating_adds_columns_without_raising_the_version() {
        let mut conn = Connection::open_in_memory().expect("open in-memory db");
        HistoryManager::apply_migrations(&mut conn, None).expect("migrate");
        for (column, _) in ADDED_COLUMNS {
            assert!(HistoryManager::has_column(&conn, column).expect("read table info"));
        }
        assert_eq!(user_version(&conn), MIGRATIONS.len() as i32);

        // Opening it again changes nothing.
        HistoryManager::apply_migrations(&mut conn, None).expect("migrate again");
        assert_eq!(user_version(&conn), MIGRATIONS.len() as i32);
    }

    /// What a launch does with a database it can't open: report it, touch
    /// nothing, and open it once whatever was wrong is over.
    #[test]
    fn a_database_that_cannot_be_opened_is_reported_and_left_alone() {
        let dir = tempfile::tempdir().expect("temp dir");
        let db = dir.path().join("history.db");
        let open =
            || HistoryManager::init_database(&db, dir.path(), true, Duration::from_millis(20));
        open().expect("a new one");
        insert_entry(&Connection::open(&db).unwrap(), 100, "kept", None);

        let other = Connection::open(&db).unwrap();
        other.execute_batch("BEGIN EXCLUSIVE").unwrap();
        assert!(open().is_err(), "locked by another program");
        other.execute_batch("ROLLBACK").unwrap();
        open().expect("no longer locked");
        let kept = HistoryManager::get_latest_entry_with_conn(&other).unwrap();
        assert_eq!(kept.unwrap().transcription_text, "kept");
        drop(other);

        let damaged = b"not a database at all, but someone's words".repeat(200);
        std::fs::write(&db, &damaged).unwrap();
        assert!(open().is_err(), "damaged");
        assert_eq!(std::fs::read(&db).unwrap(), damaged);

        std::fs::remove_file(&db).unwrap();
        std::fs::create_dir(&db).unwrap();
        assert!(open().is_err(), "not a file");
        assert!(db.is_dir());
    }

    #[test]
    fn a_database_from_a_newer_handy_still_opens() {
        let mut conn = Connection::open_in_memory().expect("open in-memory db");
        HistoryManager::apply_migrations(&mut conn, None).expect("migrate");
        conn.execute(
            "ALTER TABLE transcription_history ADD COLUMN from_the_future TEXT",
            [],
        )
        .expect("add newer column");
        conn.pragma_update(None, "user_version", MIGRATIONS.len() as i32 + 3)
            .expect("set newer version");

        HistoryManager::apply_migrations(&mut conn, None).expect("open newer database");
        insert_entry(&conn, 100, "still works", None);
        let entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");
        assert_eq!(entry.transcription_text, "still works");
    }

    #[test]
    fn reads_the_language_and_ignores_an_unknown_source() {
        let conn = setup_conn();
        let latest = |source: &str| {
            conn.execute(
                "INSERT INTO transcription_history (file_name, timestamp, title, transcription_text, language, language_source)
                 VALUES ('a.wav', (SELECT COUNT(*) FROM transcription_history), 'a', 'hallo', 'de', ?1)",
                [source],
            )
            .expect("insert entry");
            HistoryManager::get_latest_entry_with_conn(&conn)
                .unwrap()
                .unwrap()
        };
        let entry = latest("detected");
        assert_eq!(entry.language.as_deref(), Some("de"));
        assert_eq!(entry.language_source, Some(LanguageSource::Detected));
        assert_eq!(latest("from_the_future").language_source, None);
    }

    #[test]
    fn get_latest_entry_returns_none_when_empty() {
        let conn = setup_conn();
        let entry = HistoryManager::get_latest_entry_with_conn(&conn).expect("fetch latest entry");
        assert!(entry.is_none());
    }

    #[test]
    fn get_latest_entry_returns_newest_entry() {
        let conn = setup_conn();
        insert_entry(&conn, 100, "first", None);
        insert_entry(&conn, 200, "second", Some("processed"));

        let entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");

        assert_eq!(entry.timestamp, 200);
        assert_eq!(entry.transcription_text, "second");
        assert_eq!(entry.post_processed_text.as_deref(), Some("processed"));
    }

    #[test]
    fn get_latest_completed_entry_skips_empty_entries() {
        let conn = setup_conn();
        insert_entry(&conn, 100, "completed", None);
        insert_entry(&conn, 200, "", None);

        let entry = HistoryManager::get_latest_completed_entry_with_conn(&conn)
            .expect("fetch latest completed entry")
            .expect("completed entry exists");

        assert_eq!(entry.timestamp, 100);
        assert_eq!(entry.transcription_text, "completed");
    }

    #[test]
    fn get_latest_completed_entry_skips_files() {
        let conn = setup_conn();
        insert_entry(&conn, 100, "dictated", None);
        conn.execute(
            "INSERT INTO transcription_history (file_name, timestamp, saved, title, transcription_text, source_name)
             VALUES ('handy-file-1.wav', 200, 1, 'file', 'from a file', 'talk.mp3')",
            [],
        )
        .expect("insert file entry");

        let entry = HistoryManager::get_latest_completed_entry_with_conn(&conn)
            .expect("fetch latest completed entry")
            .expect("completed entry exists");

        assert_eq!(entry.transcription_text, "dictated");
    }

    #[test]
    fn an_older_database_gains_homes_numbers_and_keeps_its_rows() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut conn = old_conn();
        insert_entry(&conn, 1_796_699_422, "Let's meet on Thursday.", None);
        insert_entry(&conn, 1_796_699_500, "", None);
        // 1.5 s of audio for the first one; the second has no recording.
        crate::audio_toolkit::save_wav_file(
            dir.path().join("handy-1796699422.wav"),
            &vec![0.0f32; 24_000],
        )
        .expect("write wav");

        let added =
            HistoryManager::apply_migrations(&mut conn, Some((dir.path(), true))).expect("migrate");
        assert!(added.contains(&"duration_ms"));
        assert!(added.contains(&"word_totals"));

        let entries: Vec<HistoryEntry> = conn
            .prepare(&format!(
                "SELECT {ENTRY_COLUMNS} FROM transcription_history ORDER BY id"
            ))
            .unwrap()
            .query_map([], HistoryManager::map_history_entry)
            .unwrap()
            .collect::<std::result::Result<_, _>>()
            .unwrap();
        assert_eq!(entries[0].transcription_text, "Let's meet on Thursday.");
        assert_eq!(entries[0].duration_ms, Some(1500));
        assert_eq!(entries[0].word_count, Some(4));
        assert_eq!(entries[0].app_name, None);
        assert_eq!(entries[0].sent_to_cloud, None);
        assert!(!entries[0].use_said);
        assert_eq!(entries[1].duration_ms, None);
        assert_eq!(entries[1].word_count, None);

        let totals = HistoryManager::read_totals(&conn).expect("totals");
        assert_eq!(totals.len(), 1);
        assert_eq!(totals[0].day, local_day(1_796_699_422));
        assert_eq!(totals[0].words, 4);
        assert_eq!(totals[0].talk_ms, 1500);

        // A second start adds nothing and counts nothing twice.
        let again = HistoryManager::apply_migrations(&mut conn, Some((dir.path(), true)))
            .expect("migrate again");
        assert!(again.is_empty());
        assert_eq!(HistoryManager::read_totals(&conn).unwrap()[0].words, 4);
        assert_eq!(user_version(&conn), MIGRATIONS.len() as i32);
    }

    #[test]
    fn day_totals_add_up_and_never_go_below_zero() {
        let conn = setup_conn();
        let day: NaiveDate = "2026-12-08".parse().unwrap();
        HistoryManager::add_to_totals(&conn, day, 10, 4_000).unwrap();
        HistoryManager::add_to_totals(&conn, day, 5, 1_000).unwrap();
        // A retry that wrote fewer words takes the difference back.
        HistoryManager::add_to_totals(&conn, day, -3, 0).unwrap();
        let totals = HistoryManager::read_totals(&conn).unwrap();
        assert_eq!(
            totals,
            vec![DayTotal {
                day,
                words: 12,
                talk_ms: 5_000
            }]
        );
        HistoryManager::add_to_totals(&conn, day, -100, 0).unwrap();
        assert_eq!(HistoryManager::read_totals(&conn).unwrap()[0].words, 0);
    }

    #[test]
    fn shown_text_is_the_tidied_text_unless_you_chose_your_own() {
        let mut entry = HistoryEntry {
            transcription_text: "um hi sara".into(),
            post_processed_text: Some("Hi Sara,".into()),
            ..Default::default()
        };
        assert_eq!(entry.shown_text(), "Hi Sara,");
        entry.use_said = true;
        assert_eq!(entry.shown_text(), "um hi sara");
        entry.post_processed_text = None;
        entry.use_said = false;
        assert_eq!(entry.shown_text(), "um hi sara");
    }

    #[test]
    fn only_an_entry_without_text_is_marked_as_having_no_speech() {
        let conn = setup_conn();
        insert_entry(&conn, 100, "words", None);
        insert_entry(&conn, 200, "", None);
        assert!(!HistoryManager::mark_no_speech_with_conn(&conn, 1).unwrap());
        assert!(HistoryManager::mark_no_speech_with_conn(&conn, 2).unwrap());
        let marked: Vec<bool> = conn
            .prepare(&format!(
                "SELECT {ENTRY_COLUMNS} FROM transcription_history ORDER BY id"
            ))
            .unwrap()
            .query_map([], HistoryManager::map_history_entry)
            .unwrap()
            .map(|entry| entry.unwrap().no_speech)
            .collect();
        assert_eq!(marked, [false, true]);
    }

    #[test]
    fn a_voice_edit_is_told_by_its_prompt() {
        let mut entry = HistoryEntry {
            post_process_prompt: Some("Voice edit: make it shorter".into()),
            ..Default::default()
        };
        assert!(entry.is_voice_edit());
        entry.post_process_prompt = Some("Fix this voice edit: x".into());
        assert!(!entry.is_voice_edit());
        entry.post_process_prompt = None;
        assert!(!entry.is_voice_edit());
    }

    /// A dictation made while the database is locked or damaged gets into
    /// history once it opens, once, and its recording outlives the sweep.
    #[test]
    fn a_dictation_the_database_did_not_take_is_kept_and_saved_later() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut conn = setup_conn();
        insert_entry(&conn, 100, "before", None);
        let wav = dir.path().join("handy-200.wav");
        old_recording(&wav, 200);
        let entry = HistoryEntry {
            file_name: "handy-200.wav".into(),
            timestamp: 200,
            transcription_text: "said meanwhile".into(),
            word_count: Some(2),
            ..Default::default()
        };
        HistoryManager::keep_unsaved(dir.path(), &entry).unwrap();
        HistoryManager::sweep_orphans(&conn, dir.path()).unwrap();
        assert!(wav.exists());

        // One that was cut short while being written stays as well.
        let cut = dir.path().join("handy-300.wav.unsaved");
        std::fs::write(&cut, b"{\"id\":0,").unwrap();

        let added = HistoryManager::insert_unsaved(&mut conn, dir.path()).unwrap();
        assert_eq!(added.len(), 1);
        assert!(!added[0].title.is_empty());
        let last = HistoryManager::get_latest_entry_with_conn(&conn).unwrap();
        assert_eq!(last.unwrap().transcription_text, "said meanwhile");
        assert!(cut.exists());
        assert!(!unsaved_path(dir.path(), "handy-200.wav").exists());

        // Its file couldn't be removed: not saved twice.
        HistoryManager::keep_unsaved(dir.path(), &entry).unwrap();
        let added = HistoryManager::insert_unsaved(&mut conn, dir.path()).unwrap();
        assert!(added.is_empty());
        HistoryManager::sweep_orphans(&conn, dir.path()).unwrap();
        assert!(wav.exists());
    }

    /// A take that a quit or a crash cut short comes back without words, to
    /// try again; one that ended, cancelled or not, doesn't.
    #[test]
    fn only_a_take_cut_short_comes_back_at_launch() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut conn = setup_conn();
        insert_entry(&conn, 100, "before", None);
        let take = |ms: u64| {
            let name = format!("handy-{ms}.wav");
            old_recording(&dir.path().join(&name), ms);
            let entry = HistoryEntry {
                file_name: name.clone(),
                timestamp: ms as i64,
                duration_ms: Some(4_000),
                ..Default::default()
            };
            let pending = PendingTake {
                path: pending_path(dir.path(), &name),
                entry: serde_json::to_vec(&entry).unwrap(),
            };
            pending.writer()();
            pending
        };

        let cancelled = take(200);
        // While it is worked on, however long, its recording stays.
        HistoryManager::sweep_orphans(&conn, dir.path()).unwrap();
        assert!(dir.path().join("handy-200.wav").exists());
        drop(cancelled);
        // The app goes away without dropping anything.
        std::mem::forget(take(300));
        std::mem::forget(take(400));
        std::fs::remove_file(dir.path().join("handy-400.wav")).unwrap();

        bring_back_pending(dir.path());
        let added = HistoryManager::insert_unsaved(&mut conn, dir.path()).unwrap();
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].file_name, "handy-300.wav");
        assert_eq!(added[0].transcription_text, "");
        assert_eq!(added[0].duration_ms, Some(4_000));
        assert!(files_ending(dir.path(), PENDING).is_empty());

        HistoryManager::sweep_orphans(&conn, dir.path()).unwrap();
        assert!(dir.path().join("handy-300.wav").exists());
        assert!(!dir.path().join("handy-200.wav").exists());
        // The next launch has nothing left to bring back.
        bring_back_pending(dir.path());
        assert!(HistoryManager::insert_unsaved(&mut conn, dir.path())
            .unwrap()
            .is_empty());
    }

    #[test]
    fn a_take_whose_note_was_cut_short_too_comes_back() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut conn = setup_conn();
        let wav = dir.path().join("handy-1734230000123.wav");
        old_recording(&wav, 1_734_230_000);
        std::fs::write(pending_path(dir.path(), "handy-1734230000123.wav"), b"").unwrap();
        bring_back_pending(dir.path());
        let added = HistoryManager::insert_unsaved(&mut conn, dir.path()).unwrap();
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].file_name, "handy-1734230000123.wav");
        assert_eq!(added[0].timestamp, 1_734_230_000);
        assert!(wav.exists());
    }

    fn old_recording(path: &Path, timestamp: u64) {
        let file = std::fs::File::create(path).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(timestamp))
            .unwrap();
    }

    /// With a new, empty database (the damaged one moved away) nothing says
    /// which recordings belonged to a dictation, so all of them stay.
    #[test]
    fn the_recordings_of_a_lost_history_are_not_swept() {
        let dir = tempfile::tempdir().expect("temp dir");
        let conn = setup_conn();
        let lost = dir.path().join("handy-1.wav");
        let cancelled = dir.path().join("handy-2.wav");
        old_recording(&lost, 1_000);
        HistoryManager::sweep_orphans(&conn, dir.path()).unwrap();
        assert!(lost.exists());

        insert_entry(&conn, 2_000, "the first one since", None);
        old_recording(&cancelled, 3_000);
        HistoryManager::sweep_orphans(&conn, dir.path()).unwrap();
        assert!(lost.exists());
        assert!(!cancelled.exists());

        // "Delete all history" means these too.
        HistoryManager::remove_orphans(dir.path(), &Default::default(), SystemTime::UNIX_EPOCH);
        assert!(!lost.exists());
    }

    #[test]
    fn only_dictation_recordings_can_be_swept() {
        assert!(is_orphan_candidate("handy-1734230000000.wav"));
        assert!(!is_orphan_candidate("handy-.wav"));
        assert!(!is_orphan_candidate("meeting.wav"));
        assert!(!is_orphan_candidate("handy-123.wav.part"));
        assert!(!is_orphan_candidate("handy-12a.wav"));
    }
}
