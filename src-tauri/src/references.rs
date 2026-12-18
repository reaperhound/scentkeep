use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use url::Url;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReferenceDraft {
    title: String,
    url: String,
    note: String,
    thumbnail: String,
    tags: Vec<String>,
}

#[derive(Serialize)]
pub(crate) struct Reference {
    id: i64,
    #[serde(flatten)]
    draft: ReferenceDraft,
}

fn web_url(value: &str) -> bool {
    Url::parse(value).is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
}

#[tauri::command]
pub(crate) fn list_references(app: tauri::AppHandle) -> Result<Vec<Reference>, String> {
    let conn = super::database(&app)?;
    let mut statement = conn
        .prepare(
            "SELECT id, title, url, note, thumbnail, tags FROM saved_references ORDER BY id DESC",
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
            ))
        })
        .map_err(|error| error.to_string())?;

    rows.map(|row| {
        let (id, title, url, note, thumbnail, tags) = row.map_err(|error| error.to_string())?;
        Ok(Reference {
            id,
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

#[tauri::command]
pub(crate) fn save_reference(
    app: tauri::AppHandle,
    id: Option<i64>,
    mut draft: ReferenceDraft,
) -> Result<Reference, String> {
    draft.title = draft.title.trim().to_owned();
    draft.url = draft.url.trim().to_owned();
    draft.note = draft.note.trim().to_owned();
    draft.thumbnail = draft.thumbnail.trim().to_owned();
    if draft.title.is_empty() {
        return Err("Enter a title.".into());
    }
    if !web_url(&draft.url) {
        return Err("Enter a valid web link.".into());
    }
    if !draft.thumbnail.is_empty()
        && super::validate_image_url(&draft.thumbnail).is_err()
        && !(draft.thumbnail.starts_with("data:image/jpeg;base64,")
            && draft.thumbnail.len() <= 512_000)
    {
        return Err("Choose an image or enter a valid image link.".into());
    }

    let mut seen = HashSet::new();
    draft.tags = draft
        .tags
        .iter()
        .map(|tag| tag.trim())
        .filter(|tag| !tag.is_empty() && seen.insert(tag.to_lowercase()))
        .map(str::to_owned)
        .collect();
    let tags = serde_json::to_string(&draft.tags).map_err(|error| error.to_string())?;
    let conn = super::database(&app)?;
    let id = if let Some(id) = id {
        let updated = conn.execute(
            "UPDATE saved_references SET title = ?1, url = ?2, note = ?3, thumbnail = ?4, tags = ?5 WHERE id = ?6",
            params![draft.title, draft.url, draft.note, draft.thumbnail, tags, id],
        ).map_err(|error| error.to_string())?;
        if updated == 0 {
            return Err("This reference was deleted.".into());
        }
        id
    } else {
        conn.execute(
            "INSERT INTO saved_references (title, url, note, thumbnail, tags) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![draft.title, draft.url, draft.note, draft.thumbnail, tags],
        ).map_err(|error| error.to_string())?;
        conn.last_insert_rowid()
    };
    Ok(Reference { id, draft })
}

#[tauri::command]
pub(crate) fn delete_reference(app: tauri::AppHandle, id: i64) -> Result<(), String> {
    super::database(&app)?
        .execute("DELETE FROM saved_references WHERE id = ?1", [id])
        .map_err(|error| error.to_string())?;
    Ok(())
}
