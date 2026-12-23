use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{atomic::{AtomicU8, Ordering}, Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
    process::Command,
};
use tauri::{
    AppHandle, Emitter, Manager, State, Wry,
    webview::{DownloadEvent, NewWindowResponse, PageLoadEvent, PermissionResponse, Webview, WebviewBuilder},
    window::Window,
    LogicalPosition, LogicalSize, WebviewUrl,
};
use url::Url;

const CHROME_HEIGHT: f64 = 112.0;
const EXPANDED_CHROME_HEIGHT: f64 = 520.0;
const INITIAL_URL: &str = "https://example.com";

#[derive(Clone, Serialize)]
struct TabInfo {
    id: String,
    title: String,
    url: String,
    active: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct DownloadEntry {
    url: String,
    path: Option<String>,
    success: bool,
    finished_at: u64,
}

#[derive(Clone, Serialize, Deserialize)]
struct HistoryEntry {
    title: String,
    url: String,
    visited_at: u64,
}

#[derive(Clone, Serialize, Deserialize)]
struct BrowserSettings {
    home_page: String,
}
impl Default for BrowserSettings {
    fn default() -> Self { Self { home_page: "https://example.com/".into() } }
}

struct BrowserState {
    tabs: Vec<TabInfo>,
    next_id: u64,
}

type SharedState = Arc<Mutex<BrowserState>>;
type ChromeLayoutState = Arc<AtomicU8>;

const LAYOUT_NORMAL: u8 = 0;
const LAYOUT_PANEL: u8 = 1;
const LAYOUT_START: u8 = 2;

fn ensure_chrome(webview: &Webview<Wry>) -> Result<(), String> {
    if webview.label() == "chrome" { Ok(()) } else { Err("Browser controls are available only to RUSSER chrome.".into()) }
}

fn web_url(input: &str) -> Result<Url, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("Enter a web address.".into());
    }
    if input.chars().any(char::is_whitespace) {
        return Err("RUSSER Search is not indexed yet. The external search-provider fallback has been removed.".into());
    }
    let candidate = if input.contains("://") { input.to_owned() } else { format!("https://{input}") };
    russer_core::validate_web_url(&candidate).map_err(str::to_owned)?;
    let url = Url::parse(&candidate).map_err(|_| "That address is not valid.".to_string())?;
    match url.scheme() {
        "http" | "https" if url.host_str().is_some() => Ok(url),
        _ => Err("Only HTTP and HTTPS websites are supported.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_web_urls_and_searches_plain_text() {
        assert_eq!(web_url("https://example.com").unwrap().as_str(), "https://example.com/");
        assert!(web_url("rust browser").is_err());
    }

    #[test]
    fn rejects_unsupported_schemes() {
        assert!(web_url("javascript:alert(1)").is_err());
        assert!(web_url("file:///etc/passwd").is_err());
        assert!(web_url("  ").is_err());
    }
}

fn tab_builder(
    label: String,
    url: Url,
    state: SharedState,
    app: AppHandle,
    downloads: PathBuf,
    data_dir: PathBuf,
) -> WebviewBuilder<Wry> {
    let id = label.trim_start_matches("tab-").to_owned();
    let page_id = id.clone();
    let title_id = id;
    let page_state = state.clone();
    let page_app = app.clone();
    let history_path = data_dir.join("history.json");
    let download_history_path = data_dir.join("downloads.json");
    let title_history_path = history_path.clone();
    let title_state = state;
    let title_app = app.clone();
    let download_app = app;

    WebviewBuilder::new(label, WebviewUrl::External(url))
        .initialization_script(r#"
            document.addEventListener('keydown', event => {
                if (!(event.ctrlKey || event.metaKey)) return;
                const key = event.key.toLowerCase();
                if (key === 'l') {
                    event.preventDefault();
                    window.__TAURI__.core.invoke('focus_address').catch(() => {});
                } else if (key === 'f') {
                    event.preventDefault();
                    window.__TAURI__.core.invoke('focus_find').catch(() => {});
                }
            }, true);
        "#)
        .on_navigation(|url| matches!(url.scheme(), "http" | "https"))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_permission_request(|_, _| PermissionResponse::Deny)
        .on_page_load(move |_, payload| {
            match payload.event() {
                PageLoadEvent::Started => {
                    let _ = page_app.emit("russer://loading", page_id.clone());
                }
                PageLoadEvent::Finished => {
                    let (url, title) = if let Ok(mut browser) = page_state.lock() {
                        if let Some(tab) = browser.tabs.iter_mut().find(|tab| tab.id == page_id) {
                            tab.url = payload.url().to_string();
                            (tab.url.clone(), tab.title.clone())
                        } else { (payload.url().to_string(), payload.url().host_str().unwrap_or("Website").to_owned()) }
                    } else { (payload.url().to_string(), "Website".to_owned()) };
                    let mut history: Vec<HistoryEntry> = read_json(&history_path);
                    if history.first().map(|entry| entry.url.as_str()) != Some(url.as_str()) {
                        history.insert(0, HistoryEntry {
                            title, url, visited_at: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
                        });
                        history.truncate(500);
                        let _ = write_json(&history_path, &history);
                    }
                    let _ = page_app.emit("russer://page-loaded", page_id.clone());
                }
            }
        })
        .on_document_title_changed(move |_, title| {
            let current_url = if let Ok(mut browser) = title_state.lock() {
                browser.tabs.iter_mut().find(|tab| tab.id == title_id).map(|tab| {
                    tab.title = title.clone();
                    tab.url.clone()
                })
            } else { None };
            if let Some(url) = current_url {
                let mut history: Vec<HistoryEntry> = read_json(&title_history_path);
                if let Some(entry) = history.iter_mut().find(|entry| entry.url == url) {
                    entry.title = title.clone();
                    let _ = write_json(&title_history_path, &history);
                }
            }
            let _ = title_app.emit("russer://title-changed", ());
        })
        .on_download(move |_, event| {
            match event {
                DownloadEvent::Requested { url, destination } => {
                    let filename = url.path_segments()
                        .and_then(|mut segments| segments.next_back())
                        .filter(|name| !name.is_empty())
                        .unwrap_or("download")
                        .to_owned();
                    let safe_name: String = filename
                        .chars()
                        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
                        .take(120)
                        .collect();
                    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
                    *destination = downloads.join(format!("{stamp}-{safe_name}"));
                }
                DownloadEvent::Finished { url, path, success } => {
                    let mut entries: Vec<DownloadEntry> = read_json(&download_history_path);
                    entries.insert(0, DownloadEntry {
                        url: url.to_string(),
                        path: path.as_ref().map(|p| p.display().to_string()),
                        success,
                        finished_at: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(),
                    });
                    entries.truncate(200);
                    let _ = write_json(&download_history_path, &entries);
                    let _ = download_app.emit("russer://download-finished", success);
                }
                _ => {}
            }
            true
        })
}

fn content_bounds(window: &Window, mode: u8) -> (LogicalPosition<f64>, LogicalSize<f64>) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let size = window.inner_size().unwrap_or_default();
    let width = size.width as f64 / scale;
    let height = size.height as f64 / scale;
    let chrome_height = if mode == LAYOUT_NORMAL { CHROME_HEIGHT } else { EXPANDED_CHROME_HEIGHT };
    if mode == LAYOUT_START {
        (LogicalPosition::new(0.0, height), LogicalSize::new(width, 1.0))
    } else {
        (LogicalPosition::new(0.0, chrome_height), LogicalSize::new(width, (height - chrome_height).max(100.0)))
    }
}

fn apply_window_layout(window: &Window, mode: u8) {
    if let (Ok(size), Ok(scale)) = (window.inner_size(), window.scale_factor()) {
        let width = size.width as f64 / scale;
        let height = size.height as f64 / scale;
        let chrome_height = if mode == LAYOUT_NORMAL { CHROME_HEIGHT } else { EXPANDED_CHROME_HEIGHT };
        for view in window.webviews() {
            if view.label() == "chrome" {
                let _ = view.set_position(LogicalPosition::new(0.0, 0.0));
                let chrome_size = if mode == LAYOUT_START { height } else { chrome_height };
                let _ = view.set_size(LogicalSize::new(width, chrome_size));
            } else if mode == LAYOUT_START {
                let _ = view.set_position(LogicalPosition::new(0.0, height));
                let _ = view.set_size(LogicalSize::new(width, 1.0));
            } else {
                let _ = view.set_position(LogicalPosition::new(0.0, chrome_height));
                let _ = view.set_size(LogicalSize::new(width, (height - chrome_height).max(100.0)));
            }
        }
    }
}

#[tauri::command]
fn list_tabs(webview: Webview<Wry>, state: State<'_, SharedState>) -> Result<Vec<TabInfo>, String> {
    ensure_chrome(&webview)?;
    Ok(state.lock().map(|s| s.tabs.clone()).unwrap_or_default())
}

#[tauri::command]
fn set_chrome_panel(caller: Webview<Wry>, window: Window, layout: State<'_, ChromeLayoutState>, mode: String) -> Result<(), String> {
    ensure_chrome(&caller)?;
    let mode = match mode.as_str() {
        "normal" => LAYOUT_NORMAL,
        "panel" => LAYOUT_PANEL,
        "start" => LAYOUT_START,
        _ => return Err("Unknown browser layout mode.".into()),
    };
    layout.store(mode, Ordering::SeqCst);
    apply_window_layout(&window, mode);
    Ok(())
}

#[tauri::command]
fn focus_address(caller: Webview<Wry>, app: AppHandle) -> Result<(), String> {
    if !caller.label().starts_with("tab-") {
        return Err("This shortcut is available only from a website tab.".into());
    }
    app.get_webview("chrome")
        .ok_or("Browser toolbar is unavailable.")?
        .eval("document.getElementById('address').focus();document.getElementById('address').select()")
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn navigate(webview: Webview<Wry>, app: AppHandle, state: State<'_, SharedState>, tab_id: String, address: String) -> Result<(), String> {
    ensure_chrome(&webview)?;
    let url = web_url(&address)?;
    let view = app.get_webview(&format!("tab-{tab_id}")).ok_or("Tab no longer exists.")?;
    view.navigate(url.clone()).map_err(|e| e.to_string())?;
    if let Ok(mut browser) = state.lock() {
        if let Some(tab) = browser.tabs.iter_mut().find(|tab| tab.id == tab_id) {
            tab.url = url.to_string();
        }
    }
    Ok(())
}

#[tauri::command]
async fn create_tab(
    caller: Webview<Wry>,
    window: Window,
    app: AppHandle,
    state: State<'_, SharedState>,
    layout: State<'_, ChromeLayoutState>,
    address: Option<String>,
) -> Result<Vec<TabInfo>, String> {
    ensure_chrome(&caller)?;
    let settings_path = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from(".")).join("settings.json");
    let settings: BrowserSettings = read_json(&settings_path);
    let requested = address.as_deref().unwrap_or(&settings.home_page);
    let url = web_url(requested)?;
    let (id, label) = {
        let mut browser = state.lock().map_err(|_| "Browser state unavailable.")?;
        browser.next_id += 1;
        let id = browser.next_id.to_string();
        (id.clone(), format!("tab-{id}"))
    };
    let data_dir = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
    let downloads = app.path().download_dir().unwrap_or_else(|_| data_dir.join("downloads"));
    std::fs::create_dir_all(&downloads).map_err(|e| e.to_string())?;
    let builder = tab_builder(label, url.clone(), state.inner().clone(), app.clone(), downloads, data_dir);
    let (position, size) = content_bounds(&window, layout.load(Ordering::SeqCst));
    window.add_child(builder, position, size).map_err(|e| e.to_string())?;

    let mut browser = state.lock().map_err(|_| "Browser state unavailable.")?;
    for tab in &mut browser.tabs { tab.active = false; }
    browser.tabs.push(TabInfo { id: id.clone(), title: url.host_str().unwrap_or("New tab").to_owned(), url: url.to_string(), active: true });
    let tabs = browser.tabs.clone();
    drop(browser);
    for tab in &tabs {
        if let Some(view) = app.get_webview(&format!("tab-{}", tab.id)) {
            if tab.active { let _ = view.show(); } else { let _ = view.hide(); }
        }
    }
    Ok(tabs)
}

#[tauri::command]
async fn switch_tab(caller: Webview<Wry>, app: AppHandle, state: State<'_, SharedState>, tab_id: String) -> Result<Vec<TabInfo>, String> {
    ensure_chrome(&caller)?;
    let mut browser = state.lock().map_err(|_| "Browser state unavailable.")?;
    if !browser.tabs.iter().any(|tab| tab.id == tab_id) { return Err("That tab no longer exists.".into()); }
    for tab in &mut browser.tabs { tab.active = tab.id == tab_id; }
    let tabs = browser.tabs.clone();
    drop(browser);
    for tab in &tabs {
        if let Some(view) = app.get_webview(&format!("tab-{}", tab.id)) {
            if tab.active { let _ = view.show(); } else { let _ = view.hide(); }
        }
    }
    Ok(tabs)
}

#[tauri::command]
async fn close_tab(caller: Webview<Wry>, app: AppHandle, state: State<'_, SharedState>, tab_id: String) -> Result<Vec<TabInfo>, String> {
    ensure_chrome(&caller)?;
    let mut browser = state.lock().map_err(|_| "Browser state unavailable.")?;
    if browser.tabs.len() <= 1 { return Err("Keep at least one tab open.".into()); }
    let index = browser.tabs.iter().position(|tab| tab.id == tab_id).ok_or("Tab no longer exists.")?;
    let was_active = browser.tabs[index].active;
    let view = app.get_webview(&format!("tab-{tab_id}")).ok_or("Tab view no longer exists.")?;
    view.close().map_err(|e| e.to_string())?;
    browser.tabs.remove(index);
    if was_active {
        let next = browser.tabs[index.min(browser.tabs.len() - 1)].id.clone();
        for tab in &mut browser.tabs { tab.active = tab.id == next; }
    }
    let tabs = browser.tabs.clone();
    drop(browser);
    for tab in &tabs {
        if let Some(view) = app.get_webview(&format!("tab-{}", tab.id)) {
            if tab.active { let _ = view.show(); } else { let _ = view.hide(); }
        }
    }
    Ok(tabs)
}

#[tauri::command]
async fn go_back(caller: Webview<Wry>, app: AppHandle, tab_id: String) -> Result<(), String> {
    ensure_chrome(&caller)?;
    app.get_webview(&format!("tab-{tab_id}")).ok_or("Tab no longer exists.")?.eval("history.back()").map_err(|e| e.to_string())
}
#[tauri::command]
async fn go_forward(caller: Webview<Wry>, app: AppHandle, tab_id: String) -> Result<(), String> {
    ensure_chrome(&caller)?;
    app.get_webview(&format!("tab-{tab_id}")).ok_or("Tab no longer exists.")?.eval("history.forward()").map_err(|e| e.to_string())
}
#[tauri::command]
async fn reload_tab(caller: Webview<Wry>, app: AppHandle, tab_id: String) -> Result<(), String> {
    ensure_chrome(&caller)?;
    app.get_webview(&format!("tab-{tab_id}")).ok_or("Tab no longer exists.")?.reload().map_err(|e| e.to_string())
}
#[tauri::command]
async fn stop_tab(caller: Webview<Wry>, app: AppHandle, tab_id: String) -> Result<(), String> {
    ensure_chrome(&caller)?;
    app.get_webview(&format!("tab-{tab_id}")).ok_or("Tab no longer exists.")?.eval("window.stop()").map_err(|e| e.to_string())
}

#[tauri::command]
fn focus_find(caller: Webview<Wry>, app: AppHandle) -> Result<(), String> {
    if !caller.label().starts_with("tab-") {
        return Err("Find is available from a website tab.".into());
    }
    app.get_webview("chrome")
        .ok_or("Browser toolbar is unavailable.")?
        .eval("window.russerFindInPage && window.russerFindInPage(false)")
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn find_in_page(caller: Webview<Wry>, app: AppHandle, tab_id: String, query: String, backwards: bool) -> Result<(), String> {
    ensure_chrome(&caller)?;
    let query = query.trim();
    if query.is_empty() || query.chars().count() > 500 {
        return Err("Enter a search term of 1–500 characters.".into());
    }
    let encoded = serde_json::to_string(query).map_err(|e| e.to_string())?;
    let script = format!("window.find({encoded}, false, {backwards}, true, false, true, false);");
    app.get_webview(&format!("tab-{tab_id}"))
        .ok_or("Tab no longer exists.")?
        .eval(&script)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn clear_find(caller: Webview<Wry>, app: AppHandle, tab_id: String) -> Result<(), String> {
    ensure_chrome(&caller)?;
    app.get_webview(&format!("tab-{tab_id}"))
        .ok_or("Tab no longer exists.")?
        .eval("window.getSelection()?.removeAllRanges();")
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_bookmark(caller: Webview<Wry>, app: AppHandle, address: String, title: String) -> Result<(), String> {
    ensure_chrome(&caller)?;
    let url = web_url(&address)?;
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("bookmarks.json");
    let mut items: Vec<(String, String)> = read_json(&path);
    if !items.iter().any(|(saved, _)| saved == url.as_str()) { items.push((url.to_string(), title)); }
    write_json(&path, &items)
}
#[tauri::command]
fn remove_bookmark(caller: Webview<Wry>, app: AppHandle, address: String) -> Result<(), String> {
    ensure_chrome(&caller)?;
    let url = web_url(&address)?;
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("bookmarks.json");
    let mut items: Vec<(String, String)> = read_json(&path);
    items.retain(|(saved, _)| saved != url.as_str());
    write_json(&path, &items)
}
#[tauri::command]
fn list_bookmarks(caller: Webview<Wry>, app: AppHandle) -> Result<Vec<(String, String)>, String> {
    ensure_chrome(&caller)?;
    Ok(app.path().app_data_dir().map(|dir| read_json(&dir.join("bookmarks.json"))).unwrap_or_default())
}
#[tauri::command]
fn get_settings(caller: Webview<Wry>, app: AppHandle) -> Result<BrowserSettings, String> {
    ensure_chrome(&caller)?;
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("settings.json");
    Ok(read_json::<BrowserSettings>(&path))
}
#[tauri::command]
fn save_home_page(caller: Webview<Wry>, app: AppHandle, address: String) -> Result<(), String> {
    ensure_chrome(&caller)?;
    let url = web_url(&address)?;
    let settings = BrowserSettings { home_page: url.to_string() };
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("settings.json");
    write_json(&path, &settings)
}
#[tauri::command]
fn list_history(caller: Webview<Wry>, app: AppHandle) -> Result<Vec<HistoryEntry>, String> {
    ensure_chrome(&caller)?;
    Ok(app.path().app_data_dir().map(|dir| read_json(&dir.join("history.json"))).unwrap_or_default())
}
#[tauri::command]
fn clear_history(caller: Webview<Wry>, app: AppHandle) -> Result<(), String> {
    ensure_chrome(&caller)?;
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("history.json");
    write_json(&path, &Vec::<HistoryEntry>::new())
}
#[tauri::command]
fn list_downloads(caller: Webview<Wry>, app: AppHandle) -> Result<Vec<DownloadEntry>, String> {
    ensure_chrome(&caller)?;
    Ok(app.path().app_data_dir().map(|dir| read_json(&dir.join("downloads.json"))).unwrap_or_default())
}
#[tauri::command]
fn clear_downloads(caller: Webview<Wry>, app: AppHandle) -> Result<(), String> {
    ensure_chrome(&caller)?;
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("downloads.json");
    write_json(&path, &Vec::<DownloadEntry>::new())
}
#[tauri::command]
fn open_downloads(caller: Webview<Wry>, app: AppHandle) -> Result<(), String> {
    ensure_chrome(&caller)?;
    let path = app.path().download_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    let mut command = Command::new("explorer");
    #[cfg(target_os = "linux")]
    let mut command = Command::new("xdg-open");
    command.arg(path).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    std::fs::read(path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}
fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let parent = path.parent().ok_or("Invalid data path.")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    std::fs::write(&temp, bytes).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    if path.exists() { std::fs::remove_file(path).map_err(|e| e.to_string())?; }
    std::fs::rename(temp, path).map_err(|e| e.to_string())
}

fn main() {
    let state: SharedState = Arc::new(Mutex::new(BrowserState {
        next_id: 1,
        tabs: vec![TabInfo { id: "1".into(), title: "Example".into(), url: INITIAL_URL.into(), active: true }],
    }));

    let chrome_layout: ChromeLayoutState = Arc::new(AtomicU8::new(LAYOUT_NORMAL));

    tauri::Builder::default()
        .manage(state.clone())
        .manage(chrome_layout.clone())
        .invoke_handler(tauri::generate_handler![
            list_tabs, set_chrome_panel, navigate, create_tab, switch_tab, close_tab,
            go_back, go_forward, reload_tab, stop_tab, save_bookmark, remove_bookmark, list_bookmarks,
            list_history, clear_history, open_downloads, list_downloads, clear_downloads, get_settings, save_home_page, focus_address, focus_find, find_in_page, clear_find
        ])
        .setup(move |app| {
            let window = Window::builder(app, "main")
                .title("RUSSER").inner_size(1280.0, 820.0).min_inner_size(800.0, 560.0).build()?;
            window.add_child(
                WebviewBuilder::new("chrome", WebviewUrl::App("index.html".into())),
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(1280.0, CHROME_HEIGHT),
            )?;
            let app_handle = app.handle().clone();
            let data_dir = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
            std::fs::create_dir_all(&data_dir)?;
            let downloads = app.path().download_dir().unwrap_or_else(|_| data_dir.join("downloads"));
            std::fs::create_dir_all(&downloads)?;
            let settings_path = data_dir.join("settings.json");
            let settings: BrowserSettings = read_json(&settings_path);
            let initial_url = web_url(&settings.home_page).map_err(std::io::Error::other)?;
            let builder = tab_builder("tab-1".into(), initial_url, state.clone(), app_handle, downloads, data_dir);
            window.add_child(builder, LogicalPosition::new(0.0, CHROME_HEIGHT), LogicalSize::new(1280.0, 708.0))?;

            let resize_window = window.clone();
            let resize_layout = chrome_layout.clone();
            window.on_window_event(move |event| {
                if matches!(event, tauri::WindowEvent::Resized(_)) {
                    apply_window_layout(&resize_window, resize_layout.load(Ordering::SeqCst));
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run RUSSER");
}
