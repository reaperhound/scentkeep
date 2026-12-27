use rusqlite::{Connection, Row, TransactionBehavior};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RecordDates {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) modified_at: Option<String>,
}

impl RecordDates {
    pub(super) fn read(row: &Row<'_>, index: usize) -> rusqlite::Result<Self> {
        Ok(Self {
            created_at: row.get(index)?,
            modified_at: row.get(index + 1)?,
        })
    }
}

pub(super) fn for_fragrance(conn: &Connection, id: i64) -> Result<RecordDates, String> {
    conn.query_row(
        "SELECT created_at, modified_at FROM fragrances WHERE id = ?",
        [id],
        |row| RecordDates::read(row, 0),
    )
    .map_err(|error| error.to_string())
}

pub(super) fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    fn installed(conn: &Connection) -> rusqlite::Result<bool> {
        conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'trigger' AND name = 'date_list_members_delete')",
            [],
            |row| row.get(0),
        )
    }

    if installed(conn)? {
        return Ok(());
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if installed(&tx)? {
        return tx.commit();
    }

    const NOW: &str = "strftime('%Y-%m-%d %H:%M:%f', 'now')";
    for table in [
        "fragrances",
        "note_images",
        "custom_lists",
        "saved_references",
    ] {
        let creation = if table == "fragrances" {
            format!("created_at = {NOW}")
        } else {
            tx.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN created_at TEXT"))?;
            format!("created_at = COALESCE(NEW.created_at, {NOW})")
        };
        tx.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN modified_at TEXT"))?;
        // Watch content columns so restoring timestamps and the triggers' own writes
        // don't count as edits. Binary comparison also detects case-only renames.
        let columns = tx
            .prepare("SELECT name FROM pragma_table_info(?1) WHERE name NOT IN ('id', 'created_at', 'modified_at')")?
            .query_map([table], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let changed = columns
            .iter()
            .map(|column| format!("OLD.{column} COLLATE BINARY IS NOT NEW.{column} COLLATE BINARY"))
            .collect::<Vec<_>>()
            .join(" OR ");
        let columns = columns.join(", ");
        tx.execute_batch(&format!(
            "CREATE TRIGGER date_{table}_insert AFTER INSERT ON {table}
             BEGIN UPDATE {table} SET {creation} WHERE rowid = NEW.rowid; END;
             CREATE TRIGGER date_{table}_update AFTER UPDATE OF {columns} ON {table}
             WHEN {changed}
             BEGIN UPDATE {table} SET modified_at = {NOW} WHERE rowid = NEW.rowid; END;"
        ))?;
    }

    for (event, row) in [("insert", "NEW"), ("delete", "OLD")] {
        tx.execute_batch(&format!(
            "CREATE TRIGGER date_list_members_{event} AFTER {event} ON list_members
             BEGIN UPDATE custom_lists SET modified_at = {NOW} WHERE name = {row}.list_name; END;"
        ))?;
    }
    tx.commit()
}

// WebDAV carries dates separately so the CSV files remain readable by older versions.
#[derive(Default, Serialize, Deserialize)]
pub(super) struct CollectionDates {
    fragrances: Vec<(String, String, RecordDates)>,
    notes: Vec<(String, RecordDates)>,
}

impl CollectionDates {
    pub(super) fn load(conn: &Connection) -> rusqlite::Result<Self> {
        let fragrances = conn
            .prepare("SELECT name, brand, created_at, modified_at FROM fragrances")?
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, RecordDates::read(row, 2)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let notes = conn
            .prepare("SELECT name, created_at, modified_at FROM note_images")?
            .query_map([], |row| Ok((row.get(0)?, RecordDates::read(row, 1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(Self { fragrances, notes })
    }

    pub(super) fn restore(&self, conn: &Connection) -> rusqlite::Result<()> {
        use rusqlite::params;

        let mut fragrance = conn.prepare_cached(
            "UPDATE fragrances SET created_at = COALESCE(?3, created_at), modified_at = ?4
             WHERE name = ?1 AND brand = ?2",
        )?;
        for (name, brand, dates) in &self.fragrances {
            fragrance.execute(params![name, brand, dates.created_at, dates.modified_at])?;
        }
        let mut note = conn.prepare_cached(
            "UPDATE note_images SET created_at = ?2, modified_at = ?3 WHERE name = ?1",
        )?;
        for (name, dates) in &self.notes {
            note.execute(params![name, dates.created_at, dates.modified_at])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_keeps_known_creation_dates_and_tracks_edits() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE fragrances (id INTEGER PRIMARY KEY, name TEXT, created_at TEXT DEFAULT CURRENT_TIMESTAMP);
             CREATE TABLE note_images (name TEXT PRIMARY KEY COLLATE NOCASE);
             CREATE TABLE custom_lists (name TEXT PRIMARY KEY COLLATE NOCASE);
             CREATE TABLE saved_references (id INTEGER PRIMARY KEY, title TEXT);
             CREATE TABLE list_members (list_name TEXT, fragrance_id INTEGER);
             INSERT INTO fragrances VALUES (1, 'Rose', '2025-01-01 12:00:00');
             INSERT INTO note_images (name) VALUES ('Rose');"
        ).unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();

        let before = for_fragrance(&conn, 1).unwrap();
        assert_eq!(before.created_at.as_deref(), Some("2025-01-01 12:00:00"));
        assert!(before.modified_at.is_none());

        conn.execute_batch(
            "UPDATE fragrances SET name = 'Rose' WHERE id = 1;
             UPDATE note_images SET name = 'rose' WHERE name = 'Rose';
             INSERT INTO custom_lists (name) VALUES ('Everyday');
             INSERT INTO list_members VALUES ('Everyday', 1);",
        )
        .unwrap();
        assert!(for_fragrance(&conn, 1).unwrap().modified_at.is_none());

        let note = conn
            .query_row(
                "SELECT created_at, modified_at FROM note_images",
                [],
                |row| RecordDates::read(row, 0),
            )
            .unwrap();
        assert!(note.created_at.is_none());
        assert!(note.modified_at.is_some());

        let list = conn
            .query_row(
                "SELECT created_at, modified_at FROM custom_lists",
                [],
                |row| RecordDates::read(row, 0),
            )
            .unwrap();
        assert!(list.created_at.is_some());
        assert!(list.modified_at.is_some());

        conn.execute("UPDATE fragrances SET name = 'Iris' WHERE id = 1", [])
            .unwrap();
        let after = for_fragrance(&conn, 1).unwrap();
        assert_eq!(before.created_at, after.created_at);
        assert!(after.modified_at > before.created_at);
    }
}
