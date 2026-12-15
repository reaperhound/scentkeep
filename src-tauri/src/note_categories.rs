use serde::Serialize;
use std::collections::{BTreeMap, HashSet};

#[derive(Serialize)]
pub(crate) struct CategorySuggestion {
    label: String,
    draft: String,
    caret: usize,
}

#[tauri::command]
pub(crate) async fn suggest_note_categories(
    app: tauri::AppHandle,
    name: String,
    draft: String,
    caret: usize,
) -> Result<Vec<CategorySuggestion>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let conn = crate::database(&app)?;
        let mut statement = conn
            .prepare("SELECT categories FROM note_images WHERE categories != '[]' ORDER BY name")
            .map_err(|error| error.to_string())?;
        let saved = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|error| error.to_string())?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|error| error.to_string())?;
        let categories = saved
            .iter()
            .filter_map(|json| serde_json::from_str::<Vec<String>>(json).ok())
            .flatten();
        Ok(suggestions(&name, &draft, caret, categories))
    })
    .await
    .map_err(|error| error.to_string())?
}

fn suggestions(
    name: &str,
    draft: &str,
    caret: usize,
    categories: impl Iterator<Item = String>,
) -> Vec<CategorySuggestion> {
    // The webview reports caret offsets in UTF-16 code units.
    let active = draft
        .encode_utf16()
        .take(caret)
        .filter(|unit| *unit == u16::from(b','))
        .count();
    let parts: Vec<_> = draft.split(',').map(str::trim).collect();
    let query = parts[active].to_lowercase();
    let used: HashSet<_> = parts
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != active)
        .map(|(_, part)| part.to_lowercase())
        .collect();
    let mut matches = BTreeMap::new();
    for category in categories {
        let label = category.trim();
        let key = label.to_lowercase();
        if !label.is_empty()
            && !label.contains(',')
            && !label.eq_ignore_ascii_case(name)
            && key != query
            && key.contains(&query)
            && !used.contains(&key)
        {
            matches
                .entry((!key.starts_with(&query), key))
                .or_insert_with(|| label.to_owned());
        }
    }
    matches
        .into_values()
        .take(6)
        .map(|label| {
            let mut parts = parts.clone();
            parts[active] = &label;
            let caret = parts[..=active].join(", ").encode_utf16().count();
            let draft = parts.join(", ");
            CategorySuggestion {
                label,
                draft,
                caret,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::suggestions;

    #[test]
    fn ranks_matches_and_replaces_only_the_active_category_at_a_utf16_offset() {
        let draft = "🌿 Green notes, wo, Citrus";
        let caret = "🌿 Green notes, wo".encode_utf16().count();
        let saved = ["Dry woods", "Woods", "woods", "Woody notes", "Citrus"]
            .into_iter()
            .map(str::to_owned);
        let matches = suggestions("Woody notes", draft, caret, saved);
        assert_eq!(
            matches
                .iter()
                .map(|item| item.label.as_str())
                .collect::<Vec<_>>(),
            ["Woods", "Dry woods"]
        );
        assert_eq!(matches[0].draft, "🌿 Green notes, Woods, Citrus");
        assert_eq!(
            matches[0].caret,
            "🌿 Green notes, Woods".encode_utf16().count()
        );
    }

    #[test]
    fn offers_unused_categories_after_a_comma() {
        let draft = "CITRUS, ";
        let saved = ["Citrus", "Flowers", "Green notes"]
            .into_iter()
            .map(str::to_owned);
        let matches = suggestions("Rose", draft, draft.len(), saved);
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].draft, "CITRUS, Flowers");
    }
}
