use super::*;

#[derive(Serialize, Deserialize)]
pub(super) struct CustomList {
    name: String,
    members: Vec<(String, String)>,
    #[serde(flatten)]
    dates: RecordDates,
}

pub(super) fn load(conn: &Connection) -> Result<Vec<CustomList>, String> {
    let mut query = conn.prepare("SELECT l.name, f.name, f.brand, l.created_at, l.modified_at FROM custom_lists l
        LEFT JOIN list_members m ON l.name = m.list_name LEFT JOIN fragrances f ON f.id = m.fragrance_id
        ORDER BY l.name COLLATE NOCASE, f.name, f.brand").map_err(|e| e.to_string())?;
    let rows = query
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, Option<String>>(2)?,
                RecordDates::read(r, 3)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    let mut lists: Vec<CustomList> = Vec::new();
    for row in rows {
        let (name, fragrance, brand, dates) = row.map_err(|e| e.to_string())?;
        if lists.last().is_none_or(|list| list.name != name) {
            lists.push(CustomList {
                name,
                members: vec![],
                dates,
            });
        }
        if let (Some(name), Some(brand)) = (fragrance, brand) {
            lists.last_mut().unwrap().members.push((name, brand));
        }
    }
    Ok(lists)
}

pub(super) fn restore(conn: &Connection, lists: &[CustomList]) -> Result<(), String> {
    for list in lists {
        let inserted = conn
            .execute(
                "INSERT OR IGNORE INTO custom_lists (name) VALUES (?)",
                [&list.name],
            )
            .map_err(|e| e.to_string())?;
        for (name, brand) in &list.members {
            let id: i64 = conn
                .query_row(
                    "SELECT id FROM fragrances WHERE name = ?1 AND brand = ?2",
                    params![name, brand],
                    |row| row.get(0),
                )
                .map_err(|_| {
                    format!("Missing fragrance in list {}: {name} by {brand}", list.name)
                })?;
            conn.execute(
                "INSERT OR IGNORE INTO list_members VALUES (?,?)",
                params![list.name, id],
            )
            .map_err(|e| e.to_string())?;
        }
        if inserted > 0 {
            conn.execute(
                "UPDATE custom_lists SET created_at = ?, modified_at = ? WHERE name = ?",
                params![list.dates.created_at, list.dates.modified_at, list.name],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub(super) fn custom_lists(app: tauri::AppHandle) -> Result<Vec<CustomList>, String> {
    load(&database(&app)?)
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub(super) enum ListEdit {
    Create,
    Delete,
    Rename { name: String },
    Member { id: i64, included: bool },
}

fn valid_name(name: &str) -> Result<&str, String> {
    let name = name.trim();
    if name.is_empty() {
        Err("Enter a list name".into())
    } else {
        Ok(name)
    }
}

#[tauri::command]
pub(super) fn edit_list(
    app: tauri::AppHandle,
    list: String,
    edit: ListEdit,
) -> Result<Vec<CustomList>, String> {
    let conn = database(&app)?;
    let list = valid_name(&list)?;
    match edit {
        ListEdit::Create => conn.execute("INSERT INTO custom_lists (name) VALUES (?)", [list]),
        ListEdit::Rename { name } => conn.execute(
            "UPDATE custom_lists SET name = ? WHERE name = ?",
            [valid_name(&name)?, list],
        ),
        ListEdit::Delete => conn.execute("DELETE FROM custom_lists WHERE name = ?", [list]),
        ListEdit::Member { id, included: true } => conn.execute(
            "INSERT OR IGNORE INTO list_members VALUES (?,?)",
            params![list, id],
        ),
        ListEdit::Member {
            id,
            included: false,
        } => conn.execute(
            "DELETE FROM list_members WHERE list_name = ? AND fragrance_id = ?",
            params![list, id],
        ),
    }
    .map_err(|e| {
        if e.to_string().contains("UNIQUE constraint failed") {
            "A list with that name already exists".into()
        } else {
            e.to_string()
        }
    })?;
    backup::after_change(&app)?;
    load(&conn)
}
