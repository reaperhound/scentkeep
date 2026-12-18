use reqwest::header::{ACCEPT, ORIGIN, REFERER};
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, time::Duration};
#[cfg(target_os = "linux")]
use tauri::Manager;
use url::Url;

const ORIGIN_URL: &str = "https://www.fragrantica.com";
const AJAX_URL: &str = "https://www.fragrantica.com/ajax.php";
const NOTES_URL: &str = "https://www.fragrantica.com/notes/";
const BLOCKED: &str = "Fragrantica blocked the note lookup.";
const RATE_LIMITED: &str = "Fragrantica is rate limiting requests. Wait a moment and retry.";
const BATCH_SIZE: usize = 2;
#[cfg(target_os = "linux")]
const BROWSER: &str = "fragrantica-notes";

#[derive(Default)]
pub(crate) struct CategoryLookup {
    pub categories: HashMap<String, Vec<String>>,
    error: Option<String>,
    checked: usize,
    failed: Vec<String>,
    last_failure: Option<String>,
}

pub(crate) async fn lookup_categories(
    app: &tauri::AppHandle,
    names: Vec<String>,
) -> CategoryLookup {
    lookup_notes(app, names, false).await
}

async fn lookup_notes(
    app: &tauri::AppHandle,
    names: Vec<String>,
    continue_on_failure: bool,
) -> CategoryLookup {
    let mut result = CategoryLookup::default();
    if names.is_empty() {
        return result;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = app;
    let http = match reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.url().origin().ascii_serialization() == ORIGIN_URL
                && attempt.previous().len() < 5
            {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .timeout(Duration::from_secs(8))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            result.error = Some(format!("Could not start the Fragrantica lookup: {error}"));
            return result;
        }
    };
    let client = Client {
        http,
        #[cfg(target_os = "linux")]
        browser: app.get_webview_window(BROWSER),
    };
    for name in names {
        match client.lookup_note(&name).await {
            Ok(categories) if !categories.is_empty() => {
                result.categories.insert(name, categories);
            }
            Ok(_) => {}
            Err(error) if !continue_on_failure || error == BLOCKED || error == RATE_LIMITED => {
                result.error = Some(error);
                break;
            }
            Err(error) => {
                result.failed.push(name);
                result.last_failure = Some(error);
            }
        }
        result.checked += 1;
    }
    result
}

struct Client {
    http: reqwest::Client,
    #[cfg(target_os = "linux")]
    browser: Option<tauri::WebviewWindow>,
}

impl Client {
    async fn lookup_note(&self, name: &str) -> Result<Vec<String>, String> {
        let response = self.read(AJAX_URL, Some(name)).await?;
        let Some(url) = note_url_from_response(&response, name)? else {
            return Ok(Vec::new());
        };
        let page = self.read(url.as_str(), None).await?;
        Ok(crate::parfumo::clean_categories(
            name,
            category_from_page(&page).into_iter().collect(),
        ))
    }

    async fn read(&self, url: &str, query: Option<&str>) -> Result<String, String> {
        #[cfg(target_os = "linux")]
        if let Some(window) = &self.browser {
            return read_in_browser(window.clone(), url, query).await;
        }

        let request = if let Some(name) = query {
            self.http
                .post(url)
                .header(ACCEPT, "application/json")
                .header(ORIGIN, ORIGIN_URL)
                .header(REFERER, NOTES_URL)
                .form(&[("action", "autocompleteSastojci_improved"), ("name", name)])
        } else {
            self.http.get(url)
        };
        let response = request
            .send()
            .await
            .map_err(|error| format!("Could not reach Fragrantica: {error}"))?;
        check_status(
            response.status().as_u16(),
            response.headers().contains_key("cf-mitigated"),
        )?;
        response
            .text()
            .await
            .map_err(|error| format!("Could not read the Fragrantica response: {error}"))
    }
}

#[cfg(target_os = "linux")]
async fn read_in_browser(
    window: tauri::WebviewWindow,
    url: &str,
    query: Option<&str>,
) -> Result<String, String> {
    use crate::parfumo::evaluate_browser_script;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_REQUEST: AtomicU64 = AtomicU64::new(0);
    let id = NEXT_REQUEST.fetch_add(1, Ordering::Relaxed);
    let url = serde_json::to_string(url).map_err(|error| error.to_string())?;
    let query = serde_json::to_string(&query).map_err(|error| error.to_string())?;
    let start = format!(
        r#"(() => {{
            if (location.origin !== '{ORIGIN_URL}') return '';
            const responses = window.__scentkeepFragranticaResponses ??= new Map();
            const name = {query};
            const controller = new AbortController();
            const timeout = setTimeout(() => controller.abort(), 8000);
            const options = {{mode: 'same-origin', credentials: 'same-origin', signal: controller.signal}};
            if (name !== null) {{
                options.method = 'POST';
                options.headers = {{Accept: 'application/json'}};
                options.body = new URLSearchParams({{action: 'autocompleteSastojci_improved', name}});
            }}
            fetch({url}, options).then(async response => {{
                responses.set({id}, JSON.stringify({{
                    status: response.status,
                    challenged: response.headers.has('cf-mitigated'),
                    body: await response.text()
                }}));
            }}).catch(() => {{
                responses.set({id}, JSON.stringify({{status: 0, challenged: false, body: ''}}));
            }}).finally(() => {{
                clearTimeout(timeout);
                setTimeout(() => responses.delete({id}), 12000);
            }});
            return 'started';
        }})()"#
    );
    let poll = format!(
        "(() => {{ const responses = window.__scentkeepFragranticaResponses; const response = responses?.get({id}); responses?.delete({id}); return response ?? ''; }})()"
    );
    #[derive(Deserialize)]
    struct BrowserResponse {
        status: u16,
        challenged: bool,
        body: String,
    }
    tauri::async_runtime::spawn_blocking(move || {
        if evaluate_browser_script(&window, &start)? != "started" {
            return Err(BLOCKED.into());
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            let response = evaluate_browser_script(&window, &poll)?;
            if !response.is_empty() {
                let response: BrowserResponse =
                    serde_json::from_str(&response).map_err(|error| error.to_string())?;
                if response.status == 0 {
                    return Err("The Fragrantica browser request failed or timed out.".into());
                }
                check_status(response.status, response.challenged)?;
                return Ok(response.body);
            }
            if std::time::Instant::now() >= deadline {
                return Err("The Fragrantica browser request timed out.".into());
            }
            std::thread::sleep(Duration::from_millis(75));
        }
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(target_os = "linux")]
fn show_browser(app: &tauri::AppHandle) -> Result<(), String> {
    use tauri::{WebviewUrl, WebviewWindowBuilder};

    let window = if let Some(window) = app.get_webview_window(BROWSER) {
        window
    } else {
        let data_dir = app
            .path()
            .app_data_dir()
            .map_err(|error| error.to_string())?
            .join("fragrantica-webview");
        let url = Url::parse(NOTES_URL).map_err(|error| error.to_string())?;
        WebviewWindowBuilder::new(app, BROWSER, WebviewUrl::External(url))
            .title("Fragrantica notes")
            .inner_size(1050.0, 740.0)
            .data_directory(data_dir)
            .on_navigation(|url| url.origin().ascii_serialization() == ORIGIN_URL)
            .build()
            .map_err(|error| error.to_string())?
    };
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

fn check_status(status: u16, challenged: bool) -> Result<(), String> {
    if status == 403 || challenged {
        return Err(BLOCKED.into());
    }
    if status == 429 {
        return Err(RATE_LIMITED.into());
    }
    if !(200..300).contains(&status) {
        return Err(format!("Fragrantica note lookup failed (HTTP {status})."));
    }
    Ok(())
}

#[derive(Deserialize)]
struct NoteSuggestion {
    name: String,
    url: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum NoteSuggestions {
    List(Vec<NoteSuggestion>),
    Indexed(HashMap<String, NoteSuggestion>),
}

fn note_url_from_response(body: &str, name: &str) -> Result<Option<Url>, String> {
    let key = |text: &str| {
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let expected = key(name);
    let suggestions: NoteSuggestions = serde_json::from_str(body)
        .map_err(|_| "Fragrantica returned an invalid note lookup response.".to_string())?;
    let suggestions = match suggestions {
        NoteSuggestions::List(list) => list,
        NoteSuggestions::Indexed(indexed) => {
            let mut ranked: Vec<_> = indexed
                .into_iter()
                .filter_map(|(index, note)| Some((index.parse::<usize>().ok()?, note)))
                .collect();
            ranked.sort_by_key(|(index, _)| *index);
            ranked.into_iter().map(|(_, note)| note).collect()
        }
    };
    Ok(suggestions.into_iter().find_map(|suggestion| {
        if key(&suggestion.name) != expected {
            return None;
        }
        let url = Url::parse(&suggestion.url).ok()?;
        (url.origin().ascii_serialization() == ORIGIN_URL
            && url.path().starts_with("/notes/")
            && url.path().ends_with(".html"))
        .then_some(url)
    }))
}

fn category_from_page(body: &str) -> Option<String> {
    let page = Html::parse_document(body);
    let group = Selector::parse("p, div, h2, h3, h4, span, li, td").expect("valid selector");
    let links = Selector::parse("a").expect("valid selector");
    let mut category = None;
    for element in page.select(&group) {
        let text = element.text().collect::<Vec<_>>().join(" ");
        let Some((label, value)) = text.split_once(':') else {
            continue;
        };
        if !label.trim().eq_ignore_ascii_case("Group") || value.trim().is_empty() {
            continue;
        }
        category = element
            .select(&links)
            .next()
            .map(|link| link.text().collect::<Vec<_>>().join(" "))
            .or_else(|| Some(value.trim().to_owned()));
    }
    category
}

#[derive(Serialize)]
pub(crate) struct RefreshResult {
    checked: usize,
    updated: usize,
    failed: Vec<String>,
    #[serde(rename = "lastFailure")]
    last_failure: Option<String>,
    error: Option<String>,
}

#[tauri::command]
pub(crate) fn note_metadata_candidates(
    app: tauri::AppHandle,
    replace_existing: bool,
) -> Result<Vec<(String, String)>, String> {
    let conn = crate::database(&app)?;
    let mut statement = conn
        .prepare(
            "SELECT name, categories FROM note_images
             WHERE (categories != '[]') = ?1 ORDER BY name",
        )
        .map_err(|error| error.to_string())?;
    statement
        .query_map([replace_existing], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(|error| error.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) async fn refresh_note_metadata_batch(
    app: tauri::AppHandle,
    notes: Vec<(String, String)>,
    interactive: bool,
) -> Result<RefreshResult, String> {
    if notes.len() > BATCH_SIZE {
        return Err(format!(
            "Send up to {BATCH_SIZE} notes per Fragrantica lookup."
        ));
    }
    let names = notes.iter().map(|(name, _)| name.clone()).collect();
    let found = lookup_notes(&app, names, true).await;
    #[cfg(target_os = "linux")]
    let error = if interactive && found.error.as_deref() == Some(BLOCKED) {
        Some(match show_browser(&app) {
            Ok(()) => "Complete any browser check in the Fragrantica window, then return here and retry the category lookup.".into(),
            Err(error) => format!("{BLOCKED} Could not open the Fragrantica browser: {error}"),
        })
    } else {
        found.error
    };
    #[cfg(not(target_os = "linux"))]
    let _ = interactive;
    #[cfg(not(target_os = "linux"))]
    let error = found.error;
    let mut updated = 0;
    if !found.categories.is_empty() {
        let mut conn = crate::database(&app)?;
        let transaction = conn.transaction().map_err(|error| error.to_string())?;
        updated = apply_categories(&transaction, notes, &found.categories)?;
        transaction.commit().map_err(|error| error.to_string())?;
        if updated > 0 {
            crate::backup::after_change(&app)?;
        }
    }
    Ok(RefreshResult {
        checked: found.checked,
        updated,
        failed: found.failed,
        last_failure: found.last_failure,
        error,
    })
}

fn apply_categories(
    conn: &rusqlite::Connection,
    notes: Vec<(String, String)>,
    found: &HashMap<String, Vec<String>>,
) -> Result<usize, String> {
    let mut updated = 0;
    let mut update = conn
        .prepare(
            "UPDATE note_images SET categories = ?2
         WHERE name = ?1 AND categories = ?3 AND categories != ?2",
        )
        .map_err(|error| error.to_string())?;
    for (name, saved_categories) in notes {
        let Some(categories) = found.get(&name) else {
            continue;
        };
        let categories = serde_json::to_string(categories).map_err(|error| error.to_string())?;
        updated += update
            .execute(rusqlite::params![name, categories, saved_categories])
            .map_err(|error| error.to_string())?;
    }
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_matched_categories_and_preserves_edits_made_during_lookup() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(
            r#"CREATE TABLE note_images (name TEXT PRIMARY KEY, categories TEXT, image_data_url TEXT);
            INSERT INTO note_images VALUES
                ('Amber', '["Old category"]', 'parfumo-amber.jpg'),
                ('Ambergris', '["Manual edit"]', ''),
                ('Oud', '["Woods"]', '');"#,
        )
        .unwrap();
        let saved = vec![
            ("Amber".into(), r#"["Old category"]"#.into()),
            ("Ambergris".into(), r#"["Old category"]"#.into()),
            ("Oud".into(), r#"["Woods"]"#.into()),
        ];
        let found = HashMap::from([
            ("Amber".into(), vec!["Musk, Amber, Animalic Smells".into()]),
            (
                "Ambergris".into(),
                vec!["Musk, Amber, Animalic Smells".into()],
            ),
        ]);
        assert_eq!(apply_categories(&conn, saved, &found).unwrap(), 1);

        let note = |name: &str| {
            conn.query_row(
                "SELECT categories, image_data_url FROM note_images WHERE name = ?1",
                [name],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .unwrap()
        };
        assert_eq!(
            note("Amber"),
            (
                r#"["Musk, Amber, Animalic Smells"]"#.into(),
                "parfumo-amber.jpg".into()
            )
        );
        assert_eq!(note("Ambergris").0, r#"["Manual edit"]"#);
        assert_eq!(note("Oud").0, r#"["Woods"]"#);
    }

    #[test]
    fn matches_the_exact_note_in_fragranticas_indexed_response() {
        let response = r#"{
            "0": {"id": 524, "name": "Ambergris", "url": "https://www.fragrantica.com/notes/note-524.html"},
            "1": {"id": 54, "name": "Amber", "url": "https://www.fragrantica.com/notes/note-54.html",
                  "image": "https://fimgs.net/mdimg/sastojci/m.54.jpg"}
        }"#;
        let url = note_url_from_response(response, " amber ")
            .unwrap()
            .unwrap();
        assert_eq!(url.path(), "/notes/note-54.html");
        assert!(note_url_from_response(response, "Am").unwrap().is_none());
    }

    #[test]
    fn rejects_note_links_from_other_sites() {
        let response = r#"[{"name":"Amber","url":"https://example.com/notes/note-54.html"}]"#;
        assert!(note_url_from_response(response, "Amber").unwrap().is_none());
    }

    #[test]
    fn extracts_the_group_without_splitting_its_commas() {
        let body = r#"
            <a href="/notes/#citrus">Citrus Smells</a>
            <p><b>Group:</b> <a href="/notes/#amber">MUSK, AMBER, ANIMALIC SMELLS</a></p>
            <p>Balsamic and sweet.</p>
        "#;
        assert_eq!(
            category_from_page(body).as_deref(),
            Some("MUSK, AMBER, ANIMALIC SMELLS")
        );
        assert_eq!(category_from_page("<p>Balsamic and sweet.</p>"), None);
    }
}
