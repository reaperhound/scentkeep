use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use url::Url;

use super::RecordDates;

#[derive(Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReferenceDraft {
    title: String,
    url: String,
    note: String,
    thumbnail: String,
    tags: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Reference {
    id: i64,
    #[serde(flatten)]
    dates: RecordDates,
    #[serde(flatten)]
    draft: ReferenceDraft,
}

fn web_url(value: &str) -> bool {
    Url::parse(value).is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
}

#[tauri::command]
pub(crate) fn list_references(app: tauri::AppHandle) -> Result<Vec<Reference>, String> {
    load_references(&super::database(&app)?)
}

#[cfg(test)]
pub(super) fn backup_json(conn: &Connection) -> Result<String, String> {
    serde_json::to_string(&load_references(conn)?).map_err(|error| error.to_string())
}

pub(super) fn merge_backup(transaction: &Transaction<'_>, json: &str) -> Result<usize, String> {
    let incoming: Vec<Reference> = serde_json::from_str(json).map_err(|error| error.to_string())?;
    let mut local_counts = HashMap::new();
    for reference in load_references(transaction)? {
        *local_counts.entry(reference.draft).or_insert(0usize) += 1;
    }
    let mut added = 0;
    // Snapshots are newest first. Insert older entries first to preserve that order.
    for mut reference in incoming.into_iter().rev() {
        reference.draft.normalize()?;
        // Numeric IDs are assigned by each installation. Match the saved content.
        if let Some(count) = local_counts
            .get_mut(&reference.draft)
            .filter(|count| **count > 0)
        {
            *count -= 1;
        } else {
            let id = insert_reference(transaction, &reference.draft)?;
            transaction
                .execute(
                    "UPDATE saved_references SET created_at = ?, modified_at = ? WHERE id = ?",
                    params![reference.dates.created_at, reference.dates.modified_at, id],
                )
                .map_err(|error| error.to_string())?;
            added += 1;
        }
    }
    Ok(added)
}

pub(super) fn load_references(conn: &Connection) -> Result<Vec<Reference>, String> {
    let mut statement = conn
        .prepare(
            "SELECT id, title, url, note, thumbnail, tags, created_at, modified_at FROM saved_references ORDER BY id DESC",
        )
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                RecordDates::read(row, 6)?,
            ))
        })
        .map_err(|error| error.to_string())?;

    rows.map(|row| {
        let (id, title, url, note, thumbnail, tags, dates) =
            row.map_err(|error| error.to_string())?;
        Ok(Reference {
            id,
            dates,
            draft: ReferenceDraft {
                title,
                url,
                note,
                thumbnail,
                tags: serde_json::from_str(&tags).map_err(|error| error.to_string())?,
            },
        })
    })
    .collect()
}

impl ReferenceDraft {
    fn normalize(&mut self) -> Result<(), String> {
        self.title = self.title.trim().to_owned();
        self.url = self.url.trim().to_owned();
        self.note = self.note.trim().to_owned();
        self.thumbnail = self.thumbnail.trim().to_owned();
        if self.title.is_empty() {
            return Err("Enter a title.".into());
        }
        if !web_url(&self.url) {
            return Err("Enter a valid web link.".into());
        }
        if !self.thumbnail.is_empty()
            && super::validate_image_url(&self.thumbnail).is_err()
            && !(self.thumbnail.starts_with("data:image/jpeg;base64,")
                && self.thumbnail.len() <= 512_000)
        {
            return Err("Choose an image or enter a valid image link.".into());
        }

        let mut seen = HashSet::new();
        self.tags = self
            .tags
            .iter()
            .map(|tag| tag.trim())
            .filter(|tag| !tag.is_empty() && seen.insert(tag.to_lowercase()))
            .map(str::to_owned)
            .collect();
        Ok(())
    }
}

fn insert_reference(conn: &Connection, draft: &ReferenceDraft) -> Result<i64, String> {
    let tags = serde_json::to_string(&draft.tags).map_err(|error| error.to_string())?;
    conn.execute(
        "INSERT INTO saved_references (title, url, note, thumbnail, tags) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![draft.title, draft.url, draft.note, draft.thumbnail, tags],
    ).map_err(|error| error.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub(crate) fn save_reference(
    app: tauri::AppHandle,
    id: Option<i64>,
    mut draft: ReferenceDraft,
) -> Result<Reference, String> {
    draft.normalize()?;
    let mut conn = super::database(&app)?;
    let conn_tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|error| error.to_string())?;
    let id = if let Some(id) = id {
        let tags = serde_json::to_string(&draft.tags).map_err(|error| error.to_string())?;
        let updated = conn_tx.execute(
            "UPDATE saved_references SET title = ?1, url = ?2, note = ?3, thumbnail = ?4, tags = ?5 WHERE id = ?6",
            params![draft.title, draft.url, draft.note, draft.thumbnail, tags, id],
        ).map_err(|error| error.to_string())?;
        if updated == 0 {
            return Err("This reference was deleted.".into());
        }
        id
    } else {
        insert_reference(&conn_tx, &draft)?
    };
    let dates = conn_tx
        .query_row(
            "SELECT created_at, modified_at FROM saved_references WHERE id = ?",
            [id],
            |row| RecordDates::read(row, 0),
        )
        .map_err(|error| error.to_string())?;
    conn_tx.commit().map_err(|error| error.to_string())?;
    super::backup::after_reference_change(&app)?;
    Ok(Reference { id, dates, draft })
}

#[tauri::command]
pub(crate) fn delete_reference(app: tauri::AppHandle, id: i64) -> Result<(), String> {
    let deleted = super::database(&app)?
        .execute("DELETE FROM saved_references WHERE id = ?1", [id])
        .map_err(|error| error.to_string())?;
    if deleted > 0 {
        super::backup::after_reference_change(&app)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn backup_reflects_reference_edits_and_deletion_of_the_last_row() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE saved_references (
                id INTEGER PRIMARY KEY, title TEXT, url TEXT, note TEXT, thumbnail TEXT, tags TEXT, created_at TEXT, modified_at TEXT
            );",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO saved_references (id, title, url, note, thumbnail, tags) VALUES (1, ?1, ?2, ?3, ?4, ?5)",
            params![
                "Original title",
                "https://example.com/",
                "Reference note",
                "data:image/jpeg;base64,dGVzdA==",
                r#"["review","video"]"#,
            ],
        )
        .unwrap();
        conn.execute("UPDATE saved_references SET title = 'Edited title'", [])
            .unwrap();

        let backup: Value = serde_json::from_str(&backup_json(&conn).unwrap()).unwrap();
        assert_eq!(
            backup,
            json!([{
                "id": 1,
                "title": "Edited title",
                "url": "https://example.com/",
                "note": "Reference note",
                "thumbnail": "data:image/jpeg;base64,dGVzdA==",
                "tags": ["review", "video"],
            }])
        );

        conn.execute("DELETE FROM saved_references", []).unwrap();
        assert_eq!(backup_json(&conn).unwrap(), "[]");
    }
}
