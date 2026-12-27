use super::*;
#[cfg(target_os = "android")]
use keyring_android as keyring;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::Emitter;
use url::Url;

static BACKUP_LOCK: Mutex<()> = Mutex::new(());
static BACKUP_QUEUE: Mutex<BackupQueue> = Mutex::new(BackupQueue {
    revision: 0,
    pending: false,
    running: false,
    error: None,
});
const WEBDAV_SERVICE: &str = "com.scentkeep.app.webdav";
const WEBDAV_USER: &str = "backup";
const REFERENCES_BACKUP: &str = "scentkeep-references.json";

#[derive(Clone, Copy)]
enum BackupKind {
    Collection,
    References,
}

impl BackupKind {
    fn pending_path(self, app: &tauri::AppHandle) -> Result<PathBuf, String> {
        let name = match self {
            Self::Collection => "backup-pending",
            Self::References => "references-backup-pending",
        };
        Ok(app
            .path()
            .app_data_dir()
            .map_err(|error| error.to_string())?
            .join(name))
    }
}

const BACKUP_KINDS: [BackupKind; 2] = [BackupKind::Collection, BackupKind::References];

struct BackupQueue {
    revision: u64,
    pending: bool,
    running: bool,
    error: Option<String>,
}

impl BackupQueue {
    fn enqueue(&mut self) -> bool {
        let start_worker = !self.running;
        self.revision += 1;
        self.pending = true;
        self.running = true;
        self.error = None;
        start_worker
    }
}

#[derive(Clone, Serialize)]
pub(super) struct BackupStatus {
    state: &'static str,
    error: Option<String>,
}

fn queue_status(queue: &BackupQueue) -> BackupStatus {
    let state = if queue.error.is_some() {
        "error"
    } else if queue.running {
        "running"
    } else if queue.pending {
        "queued"
    } else {
        "idle"
    };
    BackupStatus {
        state,
        error: queue.error.clone(),
    }
}

fn emit_status(app: &tauri::AppHandle, status: BackupStatus) {
    let _ = app.emit("backup-status", status);
}

#[tauri::command]
pub(super) fn backup_status() -> Result<BackupStatus, String> {
    let queue = BACKUP_QUEUE.lock().map_err(|error| error.to_string())?;
    Ok(queue_status(&queue))
}

#[tauri::command]
pub(super) fn retry_backup(app: tauri::AppHandle) -> Result<(), String> {
    if has_pending_backup(&app) {
        enqueue_backups(&app, None)
    } else {
        after_change(&app)
    }
}

fn has_pending_backup(app: &tauri::AppHandle) -> bool {
    BACKUP_KINDS
        .iter()
        .any(|kind| kind.pending_path(app).is_ok_and(|path| path.exists()))
}

pub(super) fn resume_backups(app: &tauri::AppHandle) {
    if has_pending_backup(app) {
        if let Err(error) = enqueue_backups(app, None) {
            if let Ok(mut queue) = BACKUP_QUEUE.lock() {
                queue.error = Some(error);
                emit_status(app, queue_status(&queue));
            }
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WebdavBackup {
    url: String,
    username: String,
    #[serde(default)]
    needs_sync: bool,
    #[serde(default)]
    synced_at_ms: Option<i64>,
    #[serde(default)]
    etag: Option<String>,
}

fn webdav_setting_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("backup-webdav.json"))
}

fn configured_webdav(app: &tauri::AppHandle) -> Result<Option<WebdavBackup>, String> {
    let path = webdav_setting_path(app)?;
    if !path.exists() {
        return Ok(None);
    }
    let content = std::fs::read(path).map_err(|e| e.to_string())?;
    serde_json::from_slice(&content)
        .map(Some)
        .map_err(|e| e.to_string())
}

fn webdav_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(WEBDAV_SERVICE, WEBDAV_USER).map_err(|e| e.to_string())
}

fn webdav_url(value: &str) -> Result<Url, String> {
    let mut url = Url::parse(value.trim()).map_err(|_| "Enter a valid WebDAV HTTPS folder URL")?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(
            "Use an HTTPS WebDAV folder URL without credentials or query parameters".into(),
        );
    }
    if !url.path().ends_with('/') {
        url.set_path(&format!("{}/", url.path()));
    }
    Ok(url)
}

#[tauri::command]
pub(super) fn get_webdav_backup(app: tauri::AppHandle) -> Result<Option<WebdavBackup>, String> {
    configured_webdav(&app)
}

#[tauri::command]
pub(super) fn set_webdav_backup(
    app: tauri::AppHandle,
    url: String,
    username: String,
    password: String,
) -> Result<WebdavBackup, String> {
    let url = webdav_url(&url)?.to_string();
    let username = username.trim().to_owned();
    if username.is_empty() || password.is_empty() {
        return Err("Enter your WebDAV username and password".into());
    }
    let mut config = WebdavBackup {
        url,
        username,
        needs_sync: false,
        synced_at_ms: None,
        etag: None,
    };
    let _guard = BACKUP_LOCK.lock().map_err(|e| e.to_string())?;
    let snapshot_url = webdav_url(&config.url)?
        .join(SNAPSHOT)
        .map_err(|e| e.to_string())?;
    let response = webdav_client()?
        .get(snapshot_url)
        .basic_auth(&config.username, Some(&password))
        .send()
        .map_err(webdav_request_error)?;
    if response.status().is_success()
        || (response.status() == reqwest::StatusCode::NOT_FOUND
            && read_webdav(&webdav_url(&config.url)?, &config, &password)?.is_some())
    {
        config.needs_sync = true;
    } else if response.status() == reqwest::StatusCode::NOT_FOUND {
        reconcile(&app, &mut config, &password)?;
    } else {
        return Err(format!(
            "Could not connect WebDAV: HTTP {}",
            response.status()
        ));
    }
    webdav_entry()?
        .set_password(&password)
        .map_err(|e| format!("Could not save the WebDAV password in the system keyring: {e}"))?;
    let path = webdav_setting_path(&app)?;
    std::fs::create_dir_all(path.parent().ok_or("Invalid settings path")?)
        .map_err(|e| e.to_string())?;
    save_config(&app, &config)?;
    if !config.needs_sync && BackupKind::References.pending_path(&app)?.exists() {
        enqueue_backups(&app, None)?;
    }
    Ok(config)
}

#[tauri::command]
pub(super) fn disconnect_webdav_backup(app: tauri::AppHandle) -> Result<(), String> {
    let _guard = BACKUP_LOCK.lock().map_err(|e| e.to_string())?;
    let entry = webdav_entry()?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => {}
        Err(e) => return Err(format!("Could not remove the WebDAV password: {e}")),
    }
    let path = webdav_setting_path(&app)?;
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

const SNAPSHOT: &str = "scentkeep-backup.json";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    updated_at_ms: i64,
    fragrances_csv: String,
    notes_csv: String,
    references: Vec<references::Reference>,
    lists: Vec<lists::CustomList>,
    #[serde(default)]
    collection_dates: record_dates::CollectionDates,
}

pub(super) fn ensure_clock(conn: &Connection) -> Result<(), String> {
    if conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='backup_clock')",
            [],
            |row| row.get::<_, bool>(0),
        )
        .map_err(|e| e.to_string())?
    {
        return Ok(());
    }
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS backup_clock (id INTEGER PRIMARY KEY, changed INTEGER NOT NULL);
        INSERT OR IGNORE INTO backup_clock VALUES (1, 0);").map_err(|e| e.to_string())?;
    for table in [
        "fragrances",
        "note_images",
        "saved_references",
        "custom_lists",
        "list_members",
        "fragrance_notes",
    ] {
        for event in ["INSERT", "UPDATE", "DELETE"] {
            tx.execute_batch(&format!("CREATE TRIGGER IF NOT EXISTS clock_{table}_{event} AFTER {event} ON {table}
                BEGIN UPDATE backup_clock SET changed=max(changed+1,CAST(unixepoch('subsec')*1000 AS INTEGER)); END;")).map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())
}

fn changed(conn: &Connection) -> Result<i64, String> {
    conn.query_row("SELECT changed FROM backup_clock WHERE id=1", [], |row| {
        row.get(0)
    })
    .map_err(|e| e.to_string())
}

fn save_config(app: &tauri::AppHandle, config: &WebdavBackup) -> Result<(), String> {
    let path = webdav_setting_path(app)?;
    let temp = path.with_extension("tmp");
    std::fs::write(
        &temp,
        serde_json::to_vec(config).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    std::fs::rename(temp, path).map_err(|e| e.to_string())
}

fn reconcile(
    app: &tauri::AppHandle,
    config: &mut WebdavBackup,
    password: &str,
) -> Result<Option<csv_io::SyncReport>, String> {
    reconcile_database(
        &mut database(app)?,
        &webdav_url(&config.url)?,
        config,
        password,
    )
}

fn reconcile_database(
    conn: &mut Connection,
    base: &Url,
    config: &mut WebdavBackup,
    password: &str,
) -> Result<Option<csv_io::SyncReport>, String> {
    use reqwest::header::{ETAG, IF_MATCH, IF_NONE_MATCH, IF_UNMODIFIED_SINCE, LAST_MODIFIED};
    let client = webdav_client()?;
    let url = base.join(SNAPSHOT).map_err(|e| e.to_string())?;
    let mut get = client
        .get(url.clone())
        .basic_auth(&config.username, Some(password));
    if let Some(tag) = config.etag.as_ref().filter(|tag| !tag.starts_with("W/")) {
        get = get.header(IF_NONE_MATCH, tag);
    }
    let response = get.send().map_err(webdav_request_error)?;
    let status = response.status();
    let tag = response
        .headers()
        .get(ETAG)
        .and_then(|h| h.to_str().ok())
        .map(str::to_owned);
    let modified = response.headers().get(LAST_MODIFIED).cloned();
    let mut put = client
        .put(url)
        .basic_auth(&config.username, Some(password))
        .header("Content-Type", "application/json");
    let mut safe_upload = true;
    let mut report = None;
    let mut remote_stamp = config.synced_at_ms;

    if status == reqwest::StatusCode::NOT_FOUND {
        put = put.header(IF_NONE_MATCH, "*");
        if config.synced_at_ms.is_none() {
            if let Some(files) = read_webdav(base, config, password)? {
                report = Some(csv_io::sync_backup(
                    conn,
                    files
                        .collection
                        .as_ref()
                        .map(|(f, n)| (f.as_str(), n.as_str())),
                    files.references.as_deref(),
                )?);
            }
        }
        remote_stamp = None;
    } else {
        if status != reqwest::StatusCode::NOT_MODIFIED && !status.is_success() {
            return Err(format!("Could not read WebDAV snapshot: HTTP {status}"));
        }
        let validator = if status == reqwest::StatusCode::NOT_MODIFIED {
            config.etag.clone()
        } else {
            tag.clone()
        };
        if let Some(tag) = validator.as_ref().filter(|t| !t.starts_with("W/")) {
            put = put.header(IF_MATCH, tag);
        } else if let Some(date) = modified {
            put = put.header(IF_UNMODIFIED_SINCE, date);
        } else {
            safe_upload = false;
        }
        if status != reqwest::StatusCode::NOT_MODIFIED {
            let snapshot: Snapshot =
                serde_json::from_slice(&response.bytes().map_err(webdav_request_error)?)
                    .map_err(|e| format!("Invalid WebDAV snapshot: {e}"))?;
            let tx = conn
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(|e| e.to_string())?;
            let first_sync = config.synced_at_ms.is_none();
            let local_stamp = changed(&tx)?;
            let initial_merge = first_sync
                && tx
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM fragrances UNION ALL SELECT 1 FROM note_images
                    UNION ALL SELECT 1 FROM custom_lists UNION ALL SELECT 1 FROM saved_references)",
                        [],
                        |row| row.get::<_, bool>(0),
                    )
                    .map_err(|e| e.to_string())?;
            if first_sync
                || (snapshot.updated_at_ms >= local_stamp
                    && config.synced_at_ms != Some(snapshot.updated_at_ms))
            {
                report = Some(csv_io::apply_backup(
                    &tx,
                    Some((&snapshot.fragrances_csv, &snapshot.notes_csv)),
                    Some(&serde_json::to_string(&snapshot.references).map_err(|e| e.to_string())?),
                    !initial_merge,
                )?);
                lists::restore(&tx, &snapshot.lists)?;
                snapshot.collection_dates.restore(&tx).map_err(|e| e.to_string())?;
                let stamp = if initial_merge {
                    changed(&tx)?.max(snapshot.updated_at_ms.saturating_add(1))
                } else {
                    snapshot.updated_at_ms
                };
                tx.execute("UPDATE backup_clock SET changed=?", [stamp])
                    .map_err(|e| e.to_string())?;
            }
            tx.commit().map_err(|e| e.to_string())?;
            remote_stamp = Some(snapshot.updated_at_ms);
            config.etag = tag;
        }
    }
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut stamp = changed(&tx)?;
    if remote_stamp != Some(stamp) {
        if !safe_upload {
            return Err(
                "WebDAV did not supply a version or modification date for a safe upload".into(),
            );
        }
        if stamp == 0 {
            tx.execute(
                "UPDATE backup_clock SET changed=CAST(unixepoch('subsec')*1000 AS INTEGER)",
                [],
            )
            .map_err(|e| e.to_string())?;
            stamp = changed(&tx)?;
        }
        let snapshot = Snapshot {
            updated_at_ms: stamp,
            fragrances_csv: csv_io::fragrance_csv(&tx)?,
            notes_csv: csv_io::note_csv(&tx)?,
            lists: lists::load(&tx)?,
            references: references::load_references(&tx)?,
            collection_dates: record_dates::CollectionDates::load(&tx).map_err(|e| e.to_string())?,
        };
        tx.commit().map_err(|e| e.to_string())?;
        let result = put
            .body(serde_json::to_vec(&snapshot).map_err(|e| e.to_string())?)
            .send()
            .map_err(webdav_request_error)?;
        if !result.status().is_success() {
            return Err(format!(
                "WebDAV snapshot upload failed: HTTP {}",
                result.status()
            ));
        }
        config.etag = result
            .headers()
            .get(ETAG)
            .and_then(|h| h.to_str().ok())
            .map(str::to_owned);
    }
    config.synced_at_ms = Some(stamp);
    config.needs_sync = false;
    Ok(report)
}

fn webdav_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| e.to_string())
}

fn webdav_request_error(error: reqwest::Error) -> String {
    let error = error.without_url();
    let mut message = error.to_string();
    let mut cause = error.source();
    while let Some(source) = cause {
        message.push_str(": ");
        message.push_str(&source.to_string());
        cause = source.source();
    }
    message
}

struct WebdavFiles {
    collection: Option<(String, String)>,
    references: Option<String>,
}

fn read_webdav(
    base: &Url,
    config: &WebdavBackup,
    password: &str,
) -> Result<Option<WebdavFiles>, String> {
    let client = webdav_client()?;
    let download = |name| {
        let destination = base.join(name).map_err(|e| e.to_string())?;
        let response = client
            .get(destination)
            .basic_auth(&config.username, Some(password))
            .send()
            .map_err(|error| {
                format!(
                    "Could not read {name} from WebDAV: {}",
                    webdav_request_error(error)
                )
            })?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            Ok(None)
        } else if response.status().is_success() {
            response
                .text()
                .map(Some)
                .map_err(|error| format!("Could not read {name}: {}", webdav_request_error(error)))
        } else {
            Err(format!(
                "Could not read {name} from WebDAV: HTTP {}",
                response.status()
            ))
        }
    };
    let collection = match (download("scentkeep-fragrances.csv")?, download("scentkeep-notes.csv")?) {
        (None, None) => None,
        (Some(fragrances), Some(notes)) => Some((fragrances, notes)),
        _ => return Err("The WebDAV folder contains only one Scentkeep CSV backup file; both CSV files are required".into()),
    };
    let references = download(REFERENCES_BACKUP)?;
    Ok(
        (collection.is_some() || references.is_some()).then_some(WebdavFiles {
            collection,
            references,
        }),
    )
}

#[tauri::command]
pub(super) async fn sync_from_webdav(
    app: tauri::AppHandle,
) -> Result<Option<csv_io::SyncReport>, String> {
    tauri::async_runtime::spawn_blocking(move || sync_locked(&app))
        .await
        .map_err(|e| e.to_string())?
}

fn sync_locked(app: &tauri::AppHandle) -> Result<Option<csv_io::SyncReport>, String> {
    let _guard = BACKUP_LOCK.lock().map_err(|e| e.to_string())?;
    sync_snapshot(app)
}

fn sync_snapshot(app: &tauri::AppHandle) -> Result<Option<csv_io::SyncReport>, String> {
    let mut config = configured_webdav(app)?.ok_or("Connect WebDAV in Settings first")?;
    let password = webdav_entry()?
        .get_password()
        .map_err(|e| format!("Could not read WebDAV password: {e}"))?;
    let report = reconcile(app, &mut config, &password)?;
    save_config(app, &config)?;
    if report.is_some() {
        let _ = app.emit("webdav-restored", ());
        if let Some(folder) = configured_folder(app)? {
            write_backup_locked(app, &folder)?;
        }
    }
    Ok(report)
}

fn setting_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("backup-folder.txt"))
}

fn configured_folder(app: &tauri::AppHandle) -> Result<Option<PathBuf>, String> {
    let path = setting_path(app)?;
    if !path.exists() {
        return Ok(None);
    }
    let value = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    Ok(Some(PathBuf::from(value)))
}

#[tauri::command]
pub(super) fn get_backup_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    Ok(configured_folder(&app)?.map(|path| path.to_string_lossy().into_owned()))
}

#[tauri::command]
pub(super) fn set_backup_folder(app: tauri::AppHandle, folder: String) -> Result<(), String> {
    let folder = Path::new(folder.trim());
    if !folder.is_absolute() || !folder.is_dir() {
        return Err("Choose an existing backup folder".into());
    }
    // Create the first backup before remembering the folder, so an unwritable
    // location does not leave automatic backups apparently enabled.
    write_backup(&app, folder)?;
    let setting = setting_path(&app)?;
    std::fs::create_dir_all(setting.parent().ok_or("Invalid settings path")?)
        .map_err(|e| e.to_string())?;
    std::fs::write(setting, folder.to_string_lossy().as_bytes()).map_err(|e| e.to_string())
}

pub(super) fn after_change(app: &tauri::AppHandle) -> Result<(), String> {
    let has_local = configured_folder(app)?.is_some();
    let has_webdav = configured_webdav(app)?.is_some_and(|config| !config.needs_sync);
    if !has_local && !has_webdav {
        return Ok(());
    }
    enqueue_backups(app, Some(BackupKind::Collection))
}

pub(super) fn after_reference_change(app: &tauri::AppHandle) -> Result<(), String> {
    if configured_webdav(app)?.is_some() {
        enqueue_backups(app, Some(BackupKind::References))?;
    }
    Ok(())
}

fn enqueue_backups(app: &tauri::AppHandle, kind: Option<BackupKind>) -> Result<(), String> {
    let mut queue = BACKUP_QUEUE.lock().map_err(|error| error.to_string())?;
    if let Some(kind) = kind {
        let path = kind.pending_path(app)?;
        std::fs::create_dir_all(path.parent().ok_or("Invalid backup status path")?)
            .map_err(|error| error.to_string())?;
        std::fs::write(&path, b"pending").map_err(|error| {
            format!("Your change was saved, but backups could not be queued: {error}")
        })?;
    }
    let start_worker = queue.enqueue();
    let status = queue_status(&queue);
    drop(queue);
    emit_status(app, status);
    if start_worker {
        let worker_app = app.clone();
        if let Err(error) = std::thread::Builder::new()
            .name("scentkeep-backup".into())
            .spawn(move || run_backup_queue(worker_app))
        {
            let mut queue = BACKUP_QUEUE
                .lock()
                .map_err(|lock_error| lock_error.to_string())?;
            queue.running = false;
            queue.error = Some(format!("Could not start backup worker: {error}"));
            emit_status(app, queue_status(&queue));
            return Err(format!(
                "Your change was saved, but backups could not start: {error}"
            ));
        }
    }
    Ok(())
}

fn run_backup_queue(app: tauri::AppHandle) {
    loop {
        let revision = match BACKUP_QUEUE.lock() {
            Ok(mut queue) => {
                queue.pending = false;
                queue.revision
            }
            Err(_) => return,
        };
        emit_status(
            &app,
            BackupStatus {
                state: "running",
                error: None,
            },
        );
        let results = BACKUP_KINDS.map(|kind| run_pending_backup(&app, kind));
        let mut queue = match BACKUP_QUEUE.lock() {
            Ok(queue) => queue,
            Err(_) => return,
        };
        if queue.revision != revision {
            queue.pending = true;
            continue;
        }
        let mut errors = Vec::new();
        for result in results {
            match result {
                Ok(Some(path)) => {
                    if let Err(error) = std::fs::remove_file(path) {
                        errors.push(error.to_string());
                    }
                }
                Ok(None) => {}
                Err(error) => errors.push(error),
            }
        }
        queue.running = false;
        queue.pending = !errors.is_empty();
        queue.error = queue.pending.then(|| errors.join("; "));
        let status = queue_status(&queue);
        drop(queue);
        emit_status(&app, status);
        return;
    }
}

fn run_pending_backup(app: &tauri::AppHandle, kind: BackupKind) -> Result<Option<PathBuf>, String> {
    let path = kind.pending_path(app)?;
    if !path.exists() {
        return Ok(None);
    }
    match kind {
        BackupKind::Collection => perform_backups(app)?,
        BackupKind::References => {
            if !backup_references(app)
                .map_err(|error| format!("WebDAV references backup failed: {error}"))?
            {
                return Ok(None);
            }
        }
    }
    Ok(Some(path))
}

fn backup_references(app: &tauri::AppHandle) -> Result<bool, String> {
    let _guard = BACKUP_LOCK.lock().map_err(|error| error.to_string())?;
    let Some(_) = configured_webdav(app)?.filter(|config| !config.needs_sync) else {
        return Ok(false);
    };
    sync_snapshot(app)?;
    Ok(true)
}

fn perform_backups(app: &tauri::AppHandle) -> Result<(), String> {
    let _guard = BACKUP_LOCK.lock().map_err(|error| error.to_string())?;
    let mut errors = Vec::new();
    if let Some(folder) = configured_folder(app)? {
        if let Err(error) = write_backup_locked(app, &folder) {
            errors.push(format!("local CSV backup failed: {error}"));
        }
    }
    if let Some(config) = configured_webdav(app)? {
        if !config.needs_sync {
            let result = sync_snapshot(app);
            if let Err(error) = result {
                errors.push(format!("WebDAV backup failed: {error}"));
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

fn write_backup(app: &tauri::AppHandle, folder: &Path) -> Result<(), String> {
    let _guard = BACKUP_LOCK.lock().map_err(|e| e.to_string())?;
    write_backup_locked(app, folder)
}

fn write_backup_locked(app: &tauri::AppHandle, folder: &Path) -> Result<(), String> {
    if !folder.is_dir() {
        return Err(format!(
            "Backup folder is unavailable: {}",
            folder.display()
        ));
    }
    let conn = database(app)?;
    write_csv(
        folder.join("scentkeep-fragrances.csv"),
        csv_io::fragrance_csv(&conn)?,
    )?;
    write_csv(folder.join("scentkeep-notes.csv"), csv_io::note_csv(&conn)?)
}

fn write_csv(path: PathBuf, content: String) -> Result<(), String> {
    let temporary = path.with_extension(format!("csv.{}.tmp", std::process::id()));
    std::fs::write(&temporary, content).map_err(|e| e.to_string())?;
    if let Err(error) = std::fs::rename(&temporary, &path) {
        // Windows does not replace an existing destination with rename.
        if cfg!(windows) && path.exists() {
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
            std::fs::rename(&temporary, &path).map_err(|e| e.to_string())?;
        } else {
            let _ = std::fs::remove_file(&temporary);
            return Err(error.to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{BackupQueue, webdav_client, webdav_request_error, webdav_url};

    #[test]
    fn webdav_request_error_reports_the_cause_without_the_request_url() {
        let error = webdav_client()
            .unwrap()
            .get("ftp://example.com/private-backups")
            .send()
            .unwrap_err();
        let message = webdav_request_error(error);
        assert!(message.contains("URL scheme is not allowed"), "{message}");
        assert!(!message.contains("example.com"), "{message}");
        assert!(!message.contains("private-backups"), "{message}");
    }

    #[test]
    fn queued_changes_share_one_worker_and_keep_latest_revision() {
        let mut queue = BackupQueue {
            revision: 0,
            pending: false,
            running: false,
            error: None,
        };
        assert!(queue.enqueue());
        let first_revision = queue.revision;
        queue.pending = false;
        assert!(!queue.enqueue());
        assert!(queue.pending);
        assert!(queue.revision > first_revision);
    }

    #[test]
    fn two_devices_sync_list_and_priority_edits_and_skip_unchanged_snapshots() {
        use super::*;
        use std::io::{BufRead, BufReader, Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
        let server = std::thread::spawn(move || {
            let mut body = Vec::new();
            let mut version = 0;
            for method in [
                "GET", "GET", "GET", "GET", "PUT", "GET", "GET", "PUT", "GET", "GET", "PUT", "GET",
                "GET",
            ] {
                let (mut socket, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(&socket);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                assert!(line.starts_with(method), "{line}");
                let mut headers = String::new();
                loop {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    headers.push_str(&line.to_lowercase());
                }
                let tag = format!("\"{version}\"");
                let mut payload = &[][..];
                let status = if method == "PUT" {
                    if version == 0 {
                        assert!(headers.contains("if-none-match: *"));
                    } else {
                        assert!(headers.contains(&format!("if-match: {tag}")));
                    }
                    let size = headers
                        .lines()
                        .find_map(|h| h.strip_prefix("content-length: "))
                        .unwrap()
                        .parse()
                        .unwrap();
                    body.resize(size, 0);
                    reader.read_exact(&mut body).unwrap();
                    let snapshot: Snapshot = serde_json::from_slice(&body).unwrap();
                    assert!(snapshot.updated_at_ms > 0);
                    version += 1;
                    "201 Created"
                } else if version == 0 {
                    "404 Not Found"
                } else if headers.contains(&format!("if-none-match: {tag}")) {
                    "304 Not Modified"
                } else {
                    payload = body.as_slice();
                    "200 OK"
                };
                write!(socket, "HTTP/1.1 {status}\r\nETag: \"{version}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", payload.len()).unwrap();
                socket.write_all(payload).unwrap();
            }
        });

        let device = || {
            (
                initialize_database(Connection::open_in_memory().unwrap()).unwrap(),
                WebdavBackup {
                    url: base.to_string(),
                    username: "test".into(),
                    needs_sync: false,
                    synced_at_ms: None,
                    etag: None,
                },
            )
        };
        let (mut first, mut a) = device();
        let (mut second, mut b) = device();
        let csv = "collection,name,brand,year,audience,description,top_notes,heart_notes,base_notes,perfumer,bottle_rating,rating_count,image_url\nFresh,Rose Garden,Maison,2024,Unisex,Floral,[],[],[],Alex,,,\n";
        csv_io::sync_backup(
            &mut first,
            Some((csv, "name,image_url,parfumo_url,categories\n")),
            None,
        )
        .unwrap();
        first.execute_batch("INSERT INTO custom_lists (name) VALUES ('Summer'), ('Empty'); INSERT INTO list_members SELECT 'Summer',id FROM fragrances").unwrap();
        let sync = |db: &mut Connection, config: &mut WebdavBackup| {
            reconcile_database(db, &base, config, "test")
                .unwrap()
                .is_some()
        };
        assert!(!sync(&mut first, &mut a));
        assert!(sync(&mut second, &mut b));
        let memberships = |db: &Connection| serde_json::to_value(lists::load(db).unwrap()).unwrap();
        assert_eq!(memberships(&first), memberships(&second));
        second
            .execute("DELETE FROM custom_lists WHERE name='Summer'", [])
            .unwrap();
        assert!(!sync(&mut second, &mut b));
        assert!(sync(&mut first, &mut a));
        assert_eq!(memberships(&first), memberships(&second));
        let remaining = memberships(&first);
        assert_eq!(remaining.as_array().unwrap().len(), 1);
        assert_eq!(remaining[0]["name"], "Empty");
        assert_eq!(remaining[0]["members"], serde_json::json!([]));
        let fragrance = load_fragrances(&first).unwrap().pop().unwrap();
        write_fragrance_priority(&first, fragrance.id.unwrap(), None).unwrap();
        assert!(!sync(&mut first, &mut a));
        assert!(sync(&mut second, &mut b));
        let updated = load_fragrances(&first).unwrap().pop().unwrap();
        let restored = load_fragrances(&second).unwrap().pop().unwrap();
        assert_eq!(restored.priority, Some(1));
        assert_eq!(updated.dates.created_at, fragrance.dates.created_at);
        assert_eq!(restored.dates.created_at, updated.dates.created_at);
        assert!(updated.dates.modified_at.is_some());
        assert_eq!(restored.dates.modified_at, updated.dates.modified_at);
        assert!(!sync(&mut first, &mut a));
        assert_eq!(changed(&first).unwrap(), changed(&second).unwrap());
        server.join().unwrap();
    }

    #[test]
    fn webdav_url_keeps_uploads_inside_the_selected_folder() {
        let base = webdav_url("https://example.com/dav/My%20Backups").unwrap();
        assert_eq!(
            base.join("scentkeep-notes.csv").unwrap().as_str(),
            "https://example.com/dav/My%20Backups/scentkeep-notes.csv"
        );
        for invalid in [
            "http://example.com/dav/",
            "https://user:secret@example.com/dav/",
            "https://example.com/dav/?token=secret",
        ] {
            assert!(webdav_url(invalid).is_err());
        }
    }
}
