use super::*;
use csv::{ReaderBuilder, StringRecord, WriterBuilder};

const FRAGRANCE_HEADERS: [&str; 21] = [
    "collection",
    "name",
    "brand",
    "year",
    "audience",
    "description",
    "top_notes",
    "heart_notes",
    "base_notes",
    "perfumer",
    "bottle_rating",
    "rating_count",
    "image_url",
    "shelf",
    "bottles_owned",
    "bottles_finished",
    "favourite",
    "price_bought",
    "current_price",
    "concentration",
    "ratings",
];
const NOTE_HEADERS: [&str; 4] = ["name", "image_url", "parfumo_url", "categories"];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ImportReport {
    imported: usize,
    duplicates: Vec<String>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SyncReport {
    fragrances_added: usize,
    fragrances_updated: usize,
    notes_added: usize,
    notes_updated: usize,
    references_added: usize,
}

#[derive(Serialize, Deserialize)]
struct FragranceRow {
    collection: String,
    name: String,
    brand: String,
    year: i32,
    audience: String,
    description: String,
    top_notes: String,
    heart_notes: String,
    base_notes: String,
    perfumer: String,
    bottle_rating: Option<f64>,
    rating_count: Option<i32>,
    image_url: String,
    #[serde(default = "default_shelf")]
    shelf: String,
    #[serde(default)]
    bottles_owned: i32,
    #[serde(default)]
    bottles_finished: i32,
    #[serde(default)]
    favourite: bool,
    #[serde(default)]
    price_bought: Option<f64>,
    #[serde(default)]
    current_price: Option<f64>,
    #[serde(default)]
    concentration: String,
    #[serde(default)]
    ratings: String,
}

// Keep the existing CSV columns so older Scentkeep versions can still read the backup.
#[derive(Default, Serialize, Deserialize)]
struct BackupRatings {
    #[serde(flatten)]
    ratings: Ratings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    priority: Option<u32>,
}

#[derive(Serialize, Deserialize)]
struct NoteRow {
    name: String,
    image_url: String,
    #[serde(default)]
    parfumo_url: String,
    #[serde(default)]
    categories: String,
}

fn notes_from_cell(value: &str) -> Result<Vec<String>, String> {
    if value.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(value)
        .map_err(|_| "Note columns must contain JSON arrays, such as [\"Rose\",\"Musk\"]".into())
}

impl TryFrom<FragranceRow> for Fragrance {
    type Error = String;

    fn try_from(row: FragranceRow) -> Result<Self, Self::Error> {
        let backup_ratings = if row.ratings.is_empty() {
            BackupRatings::default()
        } else {
            serde_json::from_str(&row.ratings).map_err(|e| e.to_string())?
        };
        Ok(Self {
            id: None,
            created_at: String::new(),
            collection: row.collection,
            name: row.name,
            brand: row.brand,
            year: row.year,
            audience: row.audience,
            concentration: row.concentration,
            description: row.description,
            top_notes: notes_from_cell(&row.top_notes)?,
            heart_notes: notes_from_cell(&row.heart_notes)?,
            base_notes: notes_from_cell(&row.base_notes)?,
            perfumer: row.perfumer,
            bottle_rating: row.bottle_rating,
            ratings: backup_ratings.ratings,
            rating_count: row.rating_count,
            priority: backup_ratings.priority,
            image_url: row.image_url,
            shelf: row.shelf,
            bottles_owned: row.bottles_owned,
            bottles_finished: row.bottles_finished,
            favourite: row.favourite,
            price_bought: row.price_bought,
            current_price: row.current_price,
        })
    }
}

fn validate_headers(headers: &StringRecord, expected: &[&str]) -> Result<(), String> {
    let actual: HashSet<_> = headers.iter().collect();
    if headers.len() != expected.len() || !expected.iter().all(|header| actual.contains(header)) {
        return Err(format!(
            "Unsupported CSV columns. Expected exactly: {}",
            expected.join(", ")
        ));
    }
    Ok(())
}

fn reader(content: &str) -> csv::Reader<&[u8]> {
    ReaderBuilder::new().from_reader(content.trim_start_matches('\u{feff}').as_bytes())
}

fn csv_string(writer: csv::Writer<Vec<u8>>) -> Result<String, String> {
    String::from_utf8(writer.into_inner().map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

pub(super) fn fragrance_csv(conn: &Connection) -> Result<String, String> {
    let mut writer = WriterBuilder::new()
        .has_headers(false)
        .from_writer(Vec::new());
    writer
        .write_record(FRAGRANCE_HEADERS)
        .map_err(|e| e.to_string())?;
    for fragrance in load_fragrances(conn)? {
        writer
            .serialize(FragranceRow {
                collection: fragrance.collection,
                name: fragrance.name,
                brand: fragrance.brand,
                year: fragrance.year,
                audience: fragrance.audience,
                concentration: fragrance.concentration,
                description: fragrance.description,
                top_notes: serde_json::to_string(&fragrance.top_notes)
                    .map_err(|e| e.to_string())?,
                heart_notes: serde_json::to_string(&fragrance.heart_notes)
                    .map_err(|e| e.to_string())?,
                base_notes: serde_json::to_string(&fragrance.base_notes)
                    .map_err(|e| e.to_string())?,
                perfumer: fragrance.perfumer,
                bottle_rating: fragrance.ratings.overall().or(fragrance.bottle_rating),
                rating_count: fragrance.rating_count,
                image_url: fragrance.image_url,
                shelf: fragrance.shelf,
                bottles_owned: fragrance.bottles_owned,
                bottles_finished: fragrance.bottles_finished,
                favourite: fragrance.favourite,
                price_bought: fragrance.price_bought,
                current_price: fragrance.current_price,
                ratings: serde_json::to_string(&BackupRatings {
                    ratings: fragrance.ratings,
                    priority: fragrance.priority,
                })
                .map_err(|e| e.to_string())?,
            })
            .map_err(|e| e.to_string())?;
    }
    csv_string(writer)
}

fn parse_fragrances(content: &str) -> Result<Vec<(usize, Fragrance)>, String> {
    let mut reader = reader(content);
    let headers = reader
        .headers()
        .map_err(|e| format!("Invalid CSV header: {e}"))?
        .clone();
    if headers.len() == 13 {
        validate_headers(&headers, &FRAGRANCE_HEADERS[..13])?;
    } else if headers.len() == 19 {
        validate_headers(&headers, &FRAGRANCE_HEADERS[..19])?;
    } else if headers.len() == 20 {
        validate_headers(&headers, &FRAGRANCE_HEADERS[..20])?;
    } else {
        validate_headers(&headers, &FRAGRANCE_HEADERS)?;
    }
    let mut incoming = Vec::new();
    for (index, row) in reader.deserialize::<FragranceRow>().enumerate() {
        let row = row.map_err(|e| format!("CSV row {} is invalid: {e}", index + 2))?;
        let fragrance =
            Fragrance::try_from(row).map_err(|e| format!("CSV row {}: {e}", index + 2))?;
        validate_fragrance(&fragrance).map_err(|e| format!("CSV row {}: {e}", index + 2))?;
        incoming.push((index + 2, fragrance));
    }
    Ok(incoming)
}

fn import_fragrances(conn: &mut Connection, content: &str) -> Result<ImportReport, String> {
    let incoming = parse_fragrances(content)?;
    let transaction = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|e| e.to_string())?;
    let mut existing = HashSet::new();
    {
        let mut statement = transaction
            .prepare("SELECT name, brand FROM fragrances")
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (name, brand) = row.map_err(|e| e.to_string())?;
            existing.insert((name.trim().to_lowercase(), brand.trim().to_lowercase()));
        }
    }
    let mut report = ImportReport {
        imported: 0,
        duplicates: Vec::new(),
    };
    for (row, fragrance) in incoming {
        let key = (
            fragrance.name.trim().to_lowercase(),
            fragrance.brand.trim().to_lowercase(),
        );
        if !existing.insert(key) {
            report.duplicates.push(format!(
                "{} — {} (row {row})",
                fragrance.brand.trim(),
                fragrance.name.trim()
            ));
            continue;
        }
        insert_fragrance(&transaction, &fragrance)?;
        report.imported += 1;
    }
    transaction.commit().map_err(|e| e.to_string())?;
    Ok(report)
}

pub(super) fn note_csv(conn: &Connection) -> Result<String, String> {
    let mut writer = WriterBuilder::new()
        .has_headers(false)
        .from_writer(Vec::new());
    writer
        .write_record(NOTE_HEADERS)
        .map_err(|e| e.to_string())?;
    for note in load_note_images(conn)? {
        writer
            .serialize(NoteRow {
                name: note.name,
                image_url: note.image_url,
                parfumo_url: note.parfumo_url,
                categories: serde_json::to_string(&note.categories).map_err(|e| e.to_string())?,
            })
            .map_err(|e| e.to_string())?;
    }
    csv_string(writer)
}

fn parse_notes(content: &str) -> Result<Vec<(usize, NoteRow)>, String> {
    let mut reader = reader(content);
    let headers = reader
        .headers()
        .map_err(|e| format!("Invalid CSV header: {e}"))?
        .clone();
    let legacy = (headers.len() == 2
        && headers.iter().collect::<HashSet<_>>() == ["name", "image_url"].into_iter().collect())
        || (headers.len() == 3
            && headers.iter().collect::<HashSet<_>>()
                == ["name", "image_url", "parfumo_url"].into_iter().collect());
    if !legacy {
        validate_headers(&headers, &NOTE_HEADERS)?;
    }
    let mut incoming = Vec::new();
    for (index, row) in reader.deserialize::<NoteRow>().enumerate() {
        let row = row.map_err(|e| format!("CSV row {} is invalid: {e}", index + 2))?;
        if row.name.trim().is_empty() {
            return Err(format!("CSV row {}: Enter a note name", index + 2));
        }
        if !row.image_url.trim().is_empty() {
            validate_image_url(&row.image_url)
                .map_err(|e| format!("CSV row {}: {e}", index + 2))?;
        }
        if !row.parfumo_url.trim().is_empty() && parfumo::parfumo_link(&row.parfumo_url).is_empty()
        {
            return Err(format!("CSV row {}: Enter a valid Parfumo link", index + 2));
        }
        if !row.categories.trim().is_empty()
            && serde_json::from_str::<Vec<String>>(&row.categories).is_err()
        {
            return Err(format!(
                "CSV row {}: Categories must be a JSON array",
                index + 2
            ));
        }
        incoming.push((index + 2, row));
    }
    Ok(incoming)
}

fn import_notes(conn: &mut Connection, content: &str) -> Result<ImportReport, String> {
    let incoming = parse_notes(content)?;
    let transaction = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|e| e.to_string())?;
    let mut existing = HashSet::new();
    {
        let mut statement = transaction
            .prepare("SELECT name FROM note_images")
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        for row in rows {
            existing.insert(row.map_err(|e| e.to_string())?.trim().to_lowercase());
        }
    }
    let mut report = ImportReport {
        imported: 0,
        duplicates: Vec::new(),
    };
    for (row, note) in incoming {
        if !existing.insert(note.name.trim().to_lowercase()) {
            report
                .duplicates
                .push(format!("{} (row {row})", note.name.trim()));
            continue;
        }
        transaction
            .execute(
                "INSERT INTO note_images (name, image_data_url, parfumo_url, categories) VALUES (?1, ?2, ?3, ?4)",
                params![note.name.trim(), note.image_url.trim(), note.parfumo_url.trim(), if note.categories.trim().is_empty() { "[]" } else { note.categories.trim() }],
            )
            .map_err(|e| e.to_string())?;
        report.imported += 1;
    }
    transaction.commit().map_err(|e| e.to_string())?;
    Ok(report)
}

pub(super) fn sync_backup(
    conn: &mut Connection,
    collection: Option<(&str, &str)>,
    references_json: Option<&str>,
) -> Result<SyncReport, String> {
    let transaction = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|e| e.to_string())?;
    let report = apply_backup(&transaction, collection, references_json, false)?;
    transaction.commit().map_err(|e| e.to_string())?;
    Ok(report)
}

pub(super) fn apply_backup(
    transaction: &rusqlite::Transaction<'_>,
    collection: Option<(&str, &str)>,
    references_json: Option<&str>,
    replace: bool,
) -> Result<SyncReport, String> {
    let (fragrances, notes) = match collection {
        Some((fragrances_csv, notes_csv)) => {
            (parse_fragrances(fragrances_csv)?, parse_notes(notes_csv)?)
        }
        None => Default::default(),
    };
    if replace {
        let incoming: HashSet<_> = fragrances
            .iter()
            .map(|(_, f)| (f.name.trim().to_lowercase(), f.brand.trim().to_lowercase()))
            .collect();
        for f in load_fragrances(transaction)? {
            if !incoming.contains(&(f.name.trim().to_lowercase(), f.brand.trim().to_lowercase())) {
                transaction
                    .execute("DELETE FROM fragrances WHERE id = ?", [f.id])
                    .map_err(|e| e.to_string())?;
            }
        }
        transaction
            .execute_batch(
                "DELETE FROM note_images; DELETE FROM saved_references; DELETE FROM custom_lists;",
            )
            .map_err(|e| e.to_string())?;
    }
    let mut fragrance_ids = HashMap::new();
    for saved in load_fragrances(&transaction)? {
        fragrance_ids.insert(
            (
                saved.name.trim().to_lowercase(),
                saved.brand.trim().to_lowercase(),
            ),
            saved.id.unwrap(),
        );
    }
    let mut note_names = HashSet::new();
    {
        let mut statement = transaction
            .prepare("SELECT name FROM note_images")
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        for row in rows {
            note_names.insert(row.map_err(|e| e.to_string())?.trim().to_lowercase());
        }
    }
    let mut report = SyncReport {
        fragrances_added: 0,
        fragrances_updated: 0,
        notes_added: 0,
        notes_updated: 0,
        references_added: 0,
    };
    for (_, fragrance) in fragrances {
        let key = (
            fragrance.name.trim().to_lowercase(),
            fragrance.brand.trim().to_lowercase(),
        );
        if let Some(id) = fragrance_ids.get(&key) {
            transaction.execute("UPDATE fragrances SET collection = ?1, name = ?2, brand = ?3, year = ?4, audience = ?5, description = ?6, top_notes = ?7, heart_notes = ?8, base_notes = ?9, perfumer = ?10, bottle_rating = ?11, rating_count = ?12, image_url = ?13, shelf = ?14, bottles_owned = ?15, bottles_finished = ?16, favourite = ?17, price_bought = ?18, current_price = ?19, concentration = ?20, ratings = ?22, priority = COALESCE(?23, priority) WHERE id = ?21", params![
                fragrance.collection.trim(), fragrance.name.trim(), fragrance.brand.trim(), fragrance.year,
                fragrance.audience, fragrance.description.trim(),
                serde_json::to_string(&fragrance.top_notes).map_err(|e| e.to_string())?,
                serde_json::to_string(&fragrance.heart_notes).map_err(|e| e.to_string())?,
                serde_json::to_string(&fragrance.base_notes).map_err(|e| e.to_string())?,
                fragrance.perfumer.trim(), fragrance.ratings.overall().or(fragrance.bottle_rating), fragrance.rating_count, fragrance.image_url.trim(),
                fragrance.shelf, fragrance.bottles_owned, fragrance.bottles_finished, fragrance.favourite,
                fragrance.price_bought, fragrance.current_price, fragrance.concentration.trim(), id, serde_json::to_string(&fragrance.ratings).map_err(|e| e.to_string())?, fragrance.priority
            ]).map_err(|e| e.to_string())?;
            replace_fragrance_notes(
                &transaction,
                *id,
                [
                    &fragrance.top_notes,
                    &fragrance.heart_notes,
                    &fragrance.base_notes,
                ],
            )?;
            report.fragrances_updated += 1;
        } else {
            let id = insert_fragrance(&transaction, &fragrance)?;
            fragrance_ids.insert(key, id);
            report.fragrances_added += 1;
        }
        note_names.extend(
            fragrance
                .top_notes
                .iter()
                .chain(&fragrance.heart_notes)
                .chain(&fragrance.base_notes)
                .map(|name| name.trim().to_lowercase())
                .filter(|name| !name.is_empty()),
        );
    }
    for (_, note) in notes {
        if note_names.insert(note.name.trim().to_lowercase()) {
            transaction.execute("INSERT INTO note_images (name, image_data_url, parfumo_url, categories) VALUES (?1, ?2, ?3, ?4)",
                params![note.name.trim(), note.image_url.trim(), note.parfumo_url.trim(), if note.categories.trim().is_empty() { "[]" } else { note.categories.trim() }]).map_err(|e| e.to_string())?;
            report.notes_added += 1;
        } else {
            transaction.execute("UPDATE note_images SET image_data_url = ?2, parfumo_url = ?3, categories = ?4 WHERE name = ?1 COLLATE NOCASE",
                params![note.name.trim(), note.image_url.trim(), note.parfumo_url.trim(), if note.categories.trim().is_empty() { "[]" } else { note.categories.trim() }]).map_err(|e| e.to_string())?;
            report.notes_updated += 1;
        }
    }
    if let Some(json) = references_json {
        report.references_added = references::merge_backup(&transaction, json)
            .map_err(|error| format!("Could not import the References backup: {error}"))?;
    }
    Ok(report)
}

#[tauri::command]
pub(super) fn export_fragrances_csv(app: tauri::AppHandle, path: String) -> Result<(), String> {
    if !path.to_lowercase().ends_with(".csv") {
        return Err("Choose a .csv filename".into());
    }
    let content = fragrance_csv(&database(&app)?)?;
    std::fs::write(path, content).map_err(|e| e.to_string())
}

#[tauri::command]
pub(super) fn import_fragrances_csv(
    app: tauri::AppHandle,
    content: String,
) -> Result<ImportReport, String> {
    let report = import_fragrances(&mut database(&app)?, &content)?;
    if report.imported > 0 {
        backup::after_change(&app)?;
    }
    Ok(report)
}

#[tauri::command]
pub(super) fn export_notes_csv(app: tauri::AppHandle, path: String) -> Result<(), String> {
    if !path.to_lowercase().ends_with(".csv") {
        return Err("Choose a .csv filename".into());
    }
    let content = note_csv(&database(&app)?)?;
    std::fs::write(path, content).map_err(|e| e.to_string())
}

#[tauri::command]
pub(super) fn import_notes_csv(
    app: tauri::AppHandle,
    content: String,
) -> Result<ImportReport, String> {
    let report = import_notes(&mut database(&app)?, &content)?;
    if report.imported > 0 {
        backup::after_change(&app)?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE fragrances (
            id INTEGER PRIMARY KEY, collection TEXT, name TEXT, brand TEXT, year INTEGER,
            audience TEXT, description TEXT, top_notes TEXT, heart_notes TEXT, base_notes TEXT,
            perfumer TEXT, bottle_rating REAL, ratings TEXT NOT NULL DEFAULT '{}', rating_count INTEGER, image_url TEXT,
            shelf TEXT NOT NULL DEFAULT 'Collection', bottles_owned INTEGER NOT NULL DEFAULT 0,
            bottles_finished INTEGER NOT NULL DEFAULT 0, favourite INTEGER NOT NULL DEFAULT 0,
            price_bought REAL, current_price REAL, concentration TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            priority INTEGER NOT NULL DEFAULT 0
        ); CREATE TABLE note_images (name TEXT PRIMARY KEY COLLATE NOCASE, image_data_url TEXT NOT NULL, parfumo_url TEXT NOT NULL DEFAULT '', categories TEXT NOT NULL DEFAULT '[]');
        CREATE TABLE fragrance_notes (
            fragrance_id INTEGER NOT NULL REFERENCES fragrances(id) ON DELETE CASCADE,
            note_name TEXT NOT NULL COLLATE NOCASE REFERENCES note_images(name) ON UPDATE CASCADE ON DELETE CASCADE,
            layer TEXT NOT NULL CHECK (layer IN ('top', 'heart', 'base')),
            position INTEGER NOT NULL,
            PRIMARY KEY (fragrance_id, layer, position)
        ); CREATE TABLE saved_references (
            id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, url TEXT NOT NULL,
            note TEXT NOT NULL, thumbnail TEXT NOT NULL, tags TEXT NOT NULL
        );").unwrap();
        conn
    }

    #[test]
    fn fragrance_csv_round_trip_and_duplicate_report() {
        let mut conn = test_db();
        let content = concat!(
            "collection,name,brand,year,audience,description,top_notes,heart_notes,base_notes,perfumer,bottle_rating,rating_count,image_url,shelf,bottles_owned,bottles_finished,favourite,price_bought,current_price\n",
            "Fresh,Rose Garden,Maison,2024,Unisex,Floral,\"[\"\"Rose\"\"]\",[],[],Alex,8.5,2,,Collection,1,0,false,50,\n",
            "Fresh, rose garden ,MAISON,2024,Unisex,Floral,[],[],[],Alex,,,,Collection,0,0,false,,\n"
        );
        let report = import_fragrances(&mut conn, content).unwrap();
        assert_eq!(report.imported, 1);
        assert_eq!(report.duplicates.len(), 1);
        assert!(report.duplicates[0].contains("row 3"));
        let repeated = import_fragrances(&mut conn, content).unwrap();
        assert_eq!(repeated.imported, 0);
        assert_eq!(repeated.duplicates.len(), 2);
        let saved = load_fragrances(&conn).unwrap().pop().unwrap();
        assert_eq!(saved.priority, Some(0));
        let id = saved.id.unwrap();
        assert_eq!(write_fragrance_priority(&conn, id, None).unwrap(), 1);
        assert_eq!(write_fragrance_priority(&conn, id, None).unwrap(), 2);
        assert_eq!(write_fragrance_priority(&conn, id, Some(7)).unwrap(), 7);
        assert_eq!(write_fragrance_priority(&conn, id, None).unwrap(), 8);
        let exported = fragrance_csv(&conn).unwrap();
        let mut next = test_db();
        assert_eq!(import_fragrances(&mut next, &exported).unwrap().imported, 1);
        let restored = load_fragrances(&next).unwrap().pop().unwrap();
        assert_eq!(restored.top_notes, vec!["Rose"]);
        assert_eq!(restored.priority, Some(8));
    }

    #[test]
    fn webdav_sync_preserves_priority_from_legacy_csv_and_restores_explicit_zero() {
        let legacy = concat!(
            "collection,name,brand,year,audience,description,top_notes,heart_notes,base_notes,perfumer,bottle_rating,rating_count,image_url\n",
            "Fresh,Rose,Maison,2024,Unisex,,[],[],[],,,,\n"
        );
        let notes = "name,image_url\n";
        let mut target = test_db();
        import_fragrances(&mut target, legacy).unwrap();
        let id = load_fragrances(&target).unwrap()[0].id.unwrap();
        write_fragrance_priority(&target, id, Some(5)).unwrap();
        sync_backup(&mut target, Some((legacy, notes)), None).unwrap();
        assert_eq!(load_fragrances(&target).unwrap()[0].priority, Some(5));

        let mut source = test_db();
        import_fragrances(&mut source, legacy).unwrap();
        let backup = fragrance_csv(&source).unwrap();
        sync_backup(&mut target, Some((&backup, notes)), None).unwrap();
        assert_eq!(load_fragrances(&target).unwrap()[0].priority, Some(0));
    }

    #[test]
    fn unsupported_structure_and_bad_rows_do_not_write_anything() {
        let mut conn = test_db();
        assert!(
            import_fragrances(&mut conn, "name,brand\nRose,Maison\n")
                .unwrap_err()
                .contains("Unsupported CSV columns")
        );
        let content = concat!(
            "collection,name,brand,year,audience,description,top_notes,heart_notes,base_notes,perfumer,bottle_rating,rating_count,image_url,shelf,bottles_owned,bottles_finished,favourite,price_bought,current_price\n",
            "Fresh,Rose,Maison,2024,Unisex,,[],[],[],,,,,Collection,0,0,false,,\n",
            "Fresh,Jasmine,Maison,invalid,Unisex,,[],[],[],,,,,Collection,0,0,false,,\n"
        );
        assert!(
            import_fragrances(&mut conn, content)
                .unwrap_err()
                .contains("row 3")
        );
        assert!(load_fragrances(&conn).unwrap().is_empty());
    }

    #[test]
    fn note_csv_round_trip_and_duplicate_report() {
        let mut conn = test_db();
        let report = import_notes(
            &mut conn,
            "name,image_url\nRose,https://example.com/rose.png\n rose ,\n",
        )
        .unwrap();
        assert_eq!(report.imported, 1);
        assert_eq!(report.duplicates.len(), 1);
        let repeated = import_notes(&mut conn, "name,image_url\nROSE,\n").unwrap();
        assert_eq!(repeated.imported, 0);
        assert_eq!(repeated.duplicates.len(), 1);
        let exported = note_csv(&conn).unwrap();
        let mut next = test_db();
        assert_eq!(import_notes(&mut next, &exported).unwrap().imported, 1);
        assert!(exported.contains("https://example.com/rose.png"));
    }

    #[test]
    fn webdav_sync_merges_both_files_and_rejects_partial_data() {
        let mut source = test_db();
        let first = concat!(
            "collection,name,brand,year,audience,description,top_notes,heart_notes,base_notes,perfumer,bottle_rating,rating_count,image_url,shelf,bottles_owned,bottles_finished,favourite,price_bought,current_price\n",
            "Fresh,Rose,Maison,2024,Unisex,Original,\"[\"\"Rose\"\"]\",[],[],,,,,Collection,0,0,false,,\n"
        );
        import_fragrances(&mut source, first).unwrap();
        import_notes(
            &mut source,
            "name,image_url\nRose,https://example.com/old.png\n",
        )
        .unwrap();
        let mut target = test_db();
        sync_backup(
            &mut target,
            Some((
                &fragrance_csv(&source).unwrap(),
                &note_csv(&source).unwrap(),
            )),
            None,
        )
        .unwrap();
        source
            .execute(
                "UPDATE fragrances SET description = 'Updated' WHERE name = 'Rose'",
                [],
            )
            .unwrap();
        source.execute("UPDATE note_images SET image_data_url = 'https://example.com/new.png' WHERE name = 'Rose'", []).unwrap();
        let report = sync_backup(
            &mut target,
            Some((
                &fragrance_csv(&source).unwrap(),
                &note_csv(&source).unwrap(),
            )),
            None,
        )
        .unwrap();
        assert_eq!(report.fragrances_updated, 1);
        assert_eq!(report.notes_updated, 1);
        assert_eq!(load_fragrances(&target).unwrap()[0].description, "Updated");
        assert!(note_csv(&target).unwrap().contains("new.png"));
        assert!(
            sync_backup(
                &mut target,
                Some((
                    &fragrance_csv(&source).unwrap(),
                    "name,image_url\nRose,not-a-url\n"
                )),
                None,
            )
            .is_err()
        );
        assert_eq!(load_fragrances(&target).unwrap()[0].description, "Updated");
    }

    #[test]
    fn webdav_sync_imports_references_without_overwriting_local_ids() {
        let mut target = test_db();
        target.execute(
            "INSERT INTO saved_references VALUES (1, 'Local', 'https://example.com/', '', '', '[]')",
            [],
        ).unwrap();
        let remote = serde_json::json!([{
            "id": 1,
            "title": "Remote",
            "url": "https://example.com/",
            "note": "A review",
            "thumbnail": "https://example.com/image.jpg",
            "tags": ["Reviews"]
        }]);
        let json = remote.to_string();

        assert_eq!(
            sync_backup(&mut target, None, Some(&json))
                .unwrap()
                .references_added,
            1
        );
        assert_eq!(
            sync_backup(&mut target, None, Some(&json))
                .unwrap()
                .references_added,
            0
        );
        assert_eq!(
            sync_backup(&mut target, None, Some("[]"))
                .unwrap()
                .references_added,
            0
        );
        let saved: serde_json::Value =
            serde_json::from_str(&references::backup_json(&target).unwrap()).unwrap();
        let mut imported = remote[0].clone();
        imported["id"] = 2.into();
        assert_eq!(saved[0], imported);
        assert_eq!(saved[1]["title"], "Local");
    }

    #[test]
    fn invalid_references_backup_rolls_back_the_collection_import() {
        let mut target = test_db();
        let fragrances = fragrance_csv(&target).unwrap();
        let notes = "name,image_url\nRose,https://example.com/rose.png\n";
        assert!(sync_backup(&mut target, Some((&fragrances, notes)), Some("invalid")).is_err());
        assert!(!note_csv(&target).unwrap().contains("Rose"));
    }
}
