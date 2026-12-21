use crate::bilibili::VideoMeta;
use crate::library::{ImportOutcome, ReleaseView, Settings};
use crate::state::AppState;
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Manager, State};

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

/// The visible/interactive rectangle for each mode, in CSS pixels relative to
/// the fixed 760×660 outer window: (left, top, width, height).
///
/// The pet and shelf rectangles deliberately trim the empty left/right stage.
/// `left = 88` is the minimum that still contains the CD body (x=95),
/// the opened cassette lid (x≈105) and their shadows; the pet right edge
/// covers the cassette side keys / drop outline (x≈318) without the old
/// 400-wide stage blank. The shelf right edge keeps the panel (344..624) plus
/// its soft shadow. Y bounds are unchanged.
fn pet_window_mode_rect(mode: &str) -> Result<(f64, f64, f64, f64), String> {
    match mode {
        "pet" => Ok((88.0, 0.0, 236.0, 240.0)),
        "shelf" => Ok((88.0, 0.0, 560.0, 270.0)),
        "workspace" => Ok((0.0, 0.0, 760.0, 660.0)),
        other => Err(format!("未知的窗口模式：{other}")),
    }
}

#[cfg(windows)]
fn apply_window_region(
    window: &tauri::WebviewWindow,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
) -> Result<(), String> {
    use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};

    let scale = window.scale_factor().map_err(|error| error.to_string())?;
    let physical_left = (left * scale).round() as i32;
    let physical_top = (top * scale).round() as i32;
    let physical_right = ((left + width) * scale).round().max(physical_left as f64 + 1.0) as i32;
    let physical_bottom = ((top + height) * scale).round().max(physical_top as f64 + 1.0) as i32;
    let hwnd = window.hwnd().map_err(|error| error.to_string())?;
    let region = unsafe {
        CreateRectRgn(
            physical_left,
            physical_top,
            physical_right,
            physical_bottom,
        )
    };
    if region.is_invalid() {
        return Err("无法创建窗口区域。".to_owned());
    }
    let changed = unsafe { SetWindowRgn(hwnd, Some(region), true) };
    if changed == 0 {
        return Err("SetWindowRgn 失败。".to_owned());
    }
    Ok(())
}

#[cfg(not(windows))]
fn apply_window_region(
    _window: &tauri::WebviewWindow,
    _left: f64,
    _top: f64,
    _width: f64,
    _height: f64,
) -> Result<(), String> {
    Ok(())
}

/// The outer window is a fixed 760×660. The current mode is exposed by a
/// rectangular window region, so the WebView never resizes (and never flashes /
/// refreshes) when the shelf or a service workspace appears. Pet/shelf regions
/// are horizontally inset to the actual hardware/shelf instead of exposing the
/// empty left and right stage as clickable area.
pub(crate) fn apply_pet_window_mode(
    window: &tauri::WebviewWindow,
    mode: &str,
) -> Result<(), String> {
    let (left, top, width, height) = pet_window_mode_rect(mode)?;
    apply_window_region(window, left, top, width, height)
}

#[tauri::command]
pub fn set_pet_window_mode(
    app: AppHandle,
    request: PetWindowModeArgs,
) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "找不到主窗口。".to_owned())?;
    apply_pet_window_mode(&window, &request.mode)
}

/// Used by the tiny shelf to hide itself when the pointer leaves the visible
/// window region even if the WebView does not deliver a pointerleave event.
#[tauri::command]
pub fn is_cursor_inside_window(
    app: AppHandle,
    request: PetWindowModeArgs,
) -> Result<bool, String> {
    let (left, top, width, height) = pet_window_mode_rect(&request.mode)?;
    if app
        .state::<AppState>()
        .click_through
        .load(Ordering::SeqCst)
    {
        // In click-through mode the machine is deliberately inert; hovering
        // must not unexpectedly reveal the shelf.
        return Ok(false);
    }
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "找不到主窗口。".to_owned())?;
    if !window.is_visible().unwrap_or(false) {
        return Ok(false);
    }
    let cursor = window.cursor_position().map_err(|error| error.to_string())?;
    let position = window.outer_position().map_err(|error| error.to_string())?;
    let scale = window.scale_factor().map_err(|error| error.to_string())?;
    let min_x = position.x as f64 + left * scale;
    let max_x = min_x + width * scale;
    let min_y = position.y as f64 + top * scale;
    let max_y = min_y + height * scale;
    Ok(cursor.x >= min_x && cursor.x <= max_x && cursor.y >= min_y && cursor.y <= max_y)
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
