use rusqlite::Connection;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NoteUsage {
    fragrances: Vec<FragranceUsage>,
    pairings: Vec<NotePairing>,
}

#[derive(Debug, Serialize)]
struct FragranceUsage {
    id: i64,
    positions: Vec<NoteLayer>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
enum NoteLayer {
    Top,
    Heart,
    Base,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NotePairing {
    name: String,
    fragrance_ids: Vec<i64>,
}

#[tauri::command]
pub(crate) fn get_note_usage(app: tauri::AppHandle, name: String) -> Result<NoteUsage, String> {
    let conn = crate::database(&app)?;
    load_note_usage(&conn, name.trim()).map_err(|error| error.to_string())
}

fn load_note_usage(conn: &Connection, name: &str) -> rusqlite::Result<NoteUsage> {
    // The note-name index finds the matching fragrances. DISTINCT keeps each
    // companion once per fragrance and the selected note once per layer.
    let mut statement = conn.prepare(
        "WITH matching AS (
            SELECT DISTINCT fragrance_id FROM fragrance_notes WHERE note_name = ?1
        )
        SELECT DISTINCT fn.fragrance_id, ni.name,
            CASE WHEN ni.name = ?1 THEN fn.layer END AS selected_layer
        FROM matching
        JOIN fragrance_notes fn ON fn.fragrance_id = matching.fragrance_id
        JOIN note_images ni ON ni.name = fn.note_name
        ORDER BY fn.fragrance_id DESC,
            CASE selected_layer WHEN 'top' THEN 0 WHEN 'heart' THEN 1 WHEN 'base' THEN 2 ELSE 3 END",
    )?;
    let mut rows = statement.query([name])?;
    let mut fragrances: Vec<FragranceUsage> = Vec::new();
    let mut companions: HashMap<String, Vec<i64>> = HashMap::new();

    while let Some(row) = rows.next()? {
        let id = row.get(0)?;
        let layer: Option<String> = row.get(2)?;
        if let Some(layer) = layer {
            let position = match layer.as_str() {
                "top" => NoteLayer::Top,
                "heart" => NoteLayer::Heart,
                _ => NoteLayer::Base, // The schema limits layers to top, heart, and base.
            };
            match fragrances.last_mut() {
                Some(usage) if usage.id == id => usage.positions.push(position),
                _ => fragrances.push(FragranceUsage {
                    id,
                    positions: vec![position],
                }),
            }
        } else {
            companions.entry(row.get(1)?).or_default().push(id);
        }
    }

    let mut pairings: Vec<_> = companions
        .into_iter()
        .filter(|(_, ids)| ids.len() >= 2)
        .map(|(name, fragrance_ids)| NotePairing {
            name,
            fragrance_ids,
        })
        .collect();
    pairings.sort_by(|a, b| {
        b.fragrance_ids
            .len()
            .cmp(&a.fragrance_ids.len())
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });

    Ok(NoteUsage {
        fragrances,
        pairings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_shared_notes_once_per_fragrance_and_preserves_layer_order() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            r#"PRAGMA foreign_keys = ON;
            CREATE TABLE fragrances (id INTEGER PRIMARY KEY, top_notes TEXT, heart_notes TEXT, base_notes TEXT);
            CREATE TABLE note_images (name TEXT PRIMARY KEY COLLATE NOCASE, image_data_url TEXT NOT NULL);
            INSERT INTO note_images VALUES ('Vanilla', ''), ('Tonka Bean', '');
            INSERT INTO fragrances VALUES
                (1, '["Vanilla","vanilla","Tonka Bean"]', '["VANILLA","tonka bean","Benzoin","Cedar"]', '["Musk"]'),
                (2, '["Benzoin"]', '["Cedar"]', '["Vanilla","tonka bean"]'),
                (3, '["Vanilla"]', '["Benzoin"]', '[]'),
                (4, '["Rose","Tonka Bean","Musk"]', '[]', '[]');"#,
        )
        .unwrap();
        crate::ensure_fragrance_notes_schema(&mut conn).unwrap();

        let usage = load_note_usage(&conn, "vanilla").unwrap();
        assert_eq!(
            usage
                .fragrances
                .iter()
                .map(|usage| usage.id)
                .collect::<Vec<_>>(),
            vec![3, 2, 1]
        );
        assert_eq!(usage.fragrances[1].positions, vec![NoteLayer::Base]);
        assert_eq!(
            usage.fragrances[2].positions,
            vec![NoteLayer::Top, NoteLayer::Heart]
        );
        assert_eq!(
            usage
                .pairings
                .iter()
                .map(|pairing| (pairing.name.as_str(), pairing.fragrance_ids.as_slice()))
                .collect::<Vec<_>>(),
            vec![
                ("Benzoin", &[3, 2, 1][..]),
                ("Cedar", &[2, 1][..]),
                ("Tonka Bean", &[2, 1][..])
            ]
        );

        let unused = load_note_usage(&conn, "Orris").unwrap();
        assert!(unused.fragrances.is_empty());
        assert!(unused.pairings.is_empty());
    }
}
