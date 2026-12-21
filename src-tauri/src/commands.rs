use crate::bilibili::VideoMeta;
use crate::library::{ImportOutcome, ReleaseView, Settings};
use crate::state::AppState;
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, State};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bootstrap {
    pub library: crate::library::LibraryView,
    pub settings: Settings,
    pub proxy_base_url: String,
    pub version: String,
    pub click_through: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioResolution {
    pub url: String,
    pub audio_id: i64,
    pub quality: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportArgs {
    pub bvid: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportIntoArgs {
    pub release_id: String,
    pub bvid: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveAudioArgs {
    pub bvid: String,
    pub cid: u64,
    pub quality: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateReleaseArgs {
    pub release_id: String,
    pub title: Option<String>,
    pub artist: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReleaseArgs {
    pub title: String,
    pub artist: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseIdArgs {
    pub release_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveTrackArgs {
    pub release_id: String,
    pub track_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReorderTracksArgs {
    pub release_id: String,
    pub track_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSettingsArgs {
    pub settings: Settings,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlagArgs {
    pub enabled: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PetWindowModeArgs {
    pub mode: String,
}

#[tauri::command]
pub fn bootstrap(state: State<'_, AppState>) -> Result<Bootstrap, String> {
    Ok(Bootstrap {
        library: state.library.list(&state.proxy_base_url),
        settings: state.settings.get(),
        proxy_base_url: state.proxy_base_url.clone(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        click_through: state.click_through.load(Ordering::SeqCst),
    })
}

#[tauri::command]
pub async fn import_bv(
    state: State<'_, AppState>,
    request: ImportArgs,
) -> Result<ImportOutcome, String> {
    let meta = state.bili.video(&request.bvid).await?;
    if let Some(existing) = state
        .library
        .find_duplicate(&meta, &state.proxy_base_url)
    {
        return Ok(ImportOutcome {
            release: existing,
            duplicate: true,
            added_tracks: 0,
        });
    };
    let cover_file = fetch_cover(&state, &meta).await;
    let release = state.library.insert_import(&meta, cover_file)?;
    Ok(ImportOutcome {
        added_tracks: release.tracks.len(),
        release: release.view(&state.proxy_base_url),
        duplicate: false,
    })
}

#[tauri::command]
pub async fn import_bv_into(
    state: State<'_, AppState>,
    request: ImportIntoArgs,
) -> Result<ImportOutcome, String> {
    let meta = state.bili.video(&request.bvid).await?;
    let existing = state
        .library
        .get_release(&request.release_id)
        .ok_or_else(|| "找不到要追加曲目的唱片。".to_owned())?;
    let new_tracks = meta
        .pages
        .iter()
        .filter(|page| {
            !existing
                .tracks
                .iter()
                .any(|track| track.bvid == meta.bvid && track.cid == page.cid)
        })
        .count();
    let needs_cover = existing.cover_file.is_none() && existing.cover_remote.is_none();
    let cover_file = if new_tracks > 0 && needs_cover {
        fetch_cover(&state, &meta).await
    } else {
        None
    };
    let (release, added) = state
        .library
        .add_import_to_release(&request.release_id, &meta, cover_file)?;
    Ok(ImportOutcome {
        release: release.view(&state.proxy_base_url),
        duplicate: false,
        added_tracks: added,
    })
}

#[tauri::command]
pub fn create_release(
    state: State<'_, AppState>,
    request: CreateReleaseArgs,
) -> Result<ReleaseView, String> {
    let release = state
        .library
        .create_release(&request.title, &request.artist)?;
    Ok(release.view(&state.proxy_base_url))
}

#[tauri::command]
pub fn update_release(
    state: State<'_, AppState>,
    request: UpdateReleaseArgs,
) -> Result<ReleaseView, String> {
    let release = state
        .library
        .update_meta(&request.release_id, request.title, request.artist)?;
    Ok(release.view(&state.proxy_base_url))
}

#[tauri::command]
pub fn delete_release(
    state: State<'_, AppState>,
    request: ReleaseIdArgs,
) -> Result<(), String> {
    state.library.delete_release(&request.release_id)
}

#[tauri::command]
pub fn remove_track(
    state: State<'_, AppState>,
    request: RemoveTrackArgs,
) -> Result<ReleaseView, String> {
    let release = state
        .library
        .remove_track(&request.release_id, &request.track_id)?;
    Ok(release.view(&state.proxy_base_url))
}

#[tauri::command]
pub fn reorder_tracks(
    state: State<'_, AppState>,
    request: ReorderTracksArgs,
) -> Result<ReleaseView, String> {
    let release = state
        .library
        .reorder_tracks(&request.release_id, &request.track_ids)?;
    Ok(release.view(&state.proxy_base_url))
}

#[tauri::command]
pub async fn resolve_audio(
    state: State<'_, AppState>,
    request: ResolveAudioArgs,
) -> Result<AudioResolution, String> {
    if !matches!(request.quality.as_str(), "highest" | "192k" | "132k" | "64k") {
        return Err("未知的音质选项。".to_owned());
    }
    let resolved = state
        .bili
        .resolve_audio(&request.bvid, request.cid, &request.quality)
        .await?;
    let token = state.proxy.register_stream(resolved.url).await;
    Ok(AudioResolution {
        url: format!("{}/audio/{}", state.proxy_base_url, token),
        audio_id: resolved.audio_id,
        quality: resolved.quality,
    })
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    request: SaveSettingsArgs,
) -> Result<Settings, String> {
    let settings = state.settings.save(request.settings)?;
    if let Some(window) = app.get_webview_window("main") {
        window
            .set_always_on_top(settings.always_on_top)
            .map_err(|error| format!("设置窗口置顶失败：{error}"))?;
    }
    Ok(settings)
}

#[tauri::command]
pub fn set_always_on_top(
    app: AppHandle,
    request: FlagArgs,
) -> Result<bool, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "找不到主窗口。".to_owned())?;
    window
        .set_always_on_top(request.enabled)
        .map_err(|error| format!("设置窗口置顶失败：{error}"))?;
    Ok(request.enabled)
}

#[tauri::command]
pub fn set_click_through(
    app: AppHandle,
    request: FlagArgs,
) -> Result<bool, String> {
    set_click_through_value(&app, request.enabled)
}

#[tauri::command]
pub fn get_click_through(state: State<'_, AppState>) -> bool {
    state.click_through.load(Ordering::SeqCst)
}

#[tauri::command]
pub fn show_window(app: AppHandle) -> Result<(), String> {
    show_main(&app)
}

#[tauri::command]
pub fn hide_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

/// Resize the transparent pet window while keeping its right edge and top
/// anchored. The frontend uses this to reveal the compact shelf and service
/// workspace without leaving a permanently large window on the desktop.
#[tauri::command]
pub fn set_pet_window_mode(
    app: AppHandle,
    request: PetWindowModeArgs,
) -> Result<(), String> {
    let (width, height) = match request.mode.as_str() {
        "pet" => (400.0_f64, 240.0_f64),
        "shelf" => (720.0_f64, 260.0_f64),
        "workspace" => (760.0_f64, 660.0_f64),
        other => return Err(format!("未知的窗口模式：{other}")),
    };
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "找不到主窗口。".to_owned())?;
    let scale = window.scale_factor().map_err(|error| error.to_string())?;
    let current_pos = window.outer_position().map_err(|error| error.to_string())?;
    let current_size = window.outer_size().map_err(|error| error.to_string())?;
    let new_width = (width * scale).round() as i32;
    let new_height = (height * scale).round() as i32;
    let right = current_pos.x + current_size.width as i32;
    let mut new_x = right - new_width;
    let mut new_y = current_pos.y;

    // Keep the whole window reachable when expanding near a monitor edge.
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());
    if let Some(monitor) = monitor {
        let monitor_x = monitor.position().x;
        let monitor_y = monitor.position().y;
        let monitor_w = monitor.size().width as i32;
        let monitor_h = monitor.size().height as i32;
        let bottom_margin = (48.0 * scale).round() as i32;
        new_x = new_x.clamp(monitor_x, monitor_x + monitor_w - new_width);
        new_y = new_y.clamp(
            monitor_y,
            monitor_y + monitor_h - new_height - bottom_margin,
        );
    }

    window
        .set_size(LogicalSize::new(width, height))
        .map_err(|error| format!("调整窗口尺寸失败：{error}"))?;
    window
        .set_position(PhysicalPosition::new(new_x, new_y))
        .map_err(|error| format!("调整窗口位置失败：{error}"))?;
    Ok(())
}

/// Used by the tiny shelf to hide itself when the pointer leaves the window even
/// if the WebView does not deliver a pointerleave event (common on transparent
/// Windows WebView2 windows).
#[tauri::command]
pub fn is_cursor_inside_window(app: AppHandle) -> Result<bool, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "找不到主窗口。".to_owned())?;
    let cursor = window.cursor_position().map_err(|error| error.to_string())?;
    let position = window.outer_position().map_err(|error| error.to_string())?;
    let size = window.outer_size().map_err(|error| error.to_string())?;
    Ok(cursor.x >= position.x as f64
        && cursor.x <= (position.x + size.width as i32) as f64
        && cursor.y >= position.y as f64
        && cursor.y <= (position.y + size.height as i32) as f64)
}

#[tauri::command]
pub fn start_drag(window: tauri::WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|error| error.to_string())
}

pub fn show_main(app: &AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "找不到主窗口。".to_owned())?;
    let _ = window.unminimize();
    window.show().map_err(|error| error.to_string())?;
    let _ = window.set_focus();
    Ok(())
}

pub fn set_click_through_value(app: &AppHandle, enabled: bool) -> Result<bool, String> {
    let state = app.state::<AppState>();
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "找不到主窗口。".to_owned())?;
    window
        .set_ignore_cursor_events(enabled)
        .map_err(|error| format!("切换鼠标穿透失败：{error}"))?;
    state.click_through.store(enabled, Ordering::SeqCst);
    Ok(enabled)
}

pub fn toggle_click_through(app: &AppHandle) -> Result<bool, String> {
    let state = app.state::<AppState>();
    let next = !state.click_through.load(Ordering::SeqCst);
    set_click_through_value(app, next)
}

async fn fetch_cover(state: &State<'_, AppState>, meta: &VideoMeta) -> Option<String> {
    if meta.cover_url.is_empty() {
        return None;
    }
    match state.bili.download_cover(&meta.cover_url).await {
        Ok(bytes) => match state.library.store_cover(&meta.cover_url, &bytes) {
            Ok(file) => Some(file),
            Err(error) => {
                eprintln!("[cover] {error}");
                None
            }
        },
        Err(error) => {
            eprintln!("[cover] {error}");
            None
        }
    }
}
