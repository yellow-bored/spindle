//! Persistent library and settings.
//!
//! Data is intentionally plain JSON so a user can back up or inspect it. Writes
//! go through a temporary file and keep the previous version as `.bak`.

use crate::bilibili::VideoMeta;
use md5::compute as md5_hex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const LIBRARY_VERSION: u32 = 1;
const SETTINGS_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub title: String,
    pub bvid: String,
    pub cid: u64,
    pub page: Option<u32>,
    pub duration_sec: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredRelease {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub kind: String,
    #[serde(default)]
    pub cover_file: Option<String>,
    #[serde(default)]
    pub cover_remote: Option<String>,
    #[serde(default)]
    pub bvid: Option<String>,
    pub tracks: Vec<Track>,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseView {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub kind: String,
    pub cover_url: String,
    pub cover_remote: Option<String>,
    pub bvid: Option<String>,
    pub tracks: Vec<Track>,
    pub created_at: u64,
    pub updated_at: u64,
}

impl StoredRelease {
    pub fn view(&self, base_url: &str) -> ReleaseView {
        let cover_url = match self.cover_file.as_deref() {
            Some(file) if !file.is_empty() => format!("{base_url}/covers/{file}"),
            _ => self.cover_remote.clone().unwrap_or_default(),
        };
        ReleaseView {
            id: self.id.clone(),
            title: self.title.clone(),
            artist: self.artist.clone(),
            kind: self.kind.clone(),
            cover_url,
            cover_remote: self.cover_remote.clone(),
            bvid: self.bvid.clone(),
            tracks: self.tracks.clone(),
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryView {
    pub releases: Vec<ReleaseView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOutcome {
    pub release: ReleaseView,
    pub duplicate: bool,
    pub added_tracks: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub active_family: String,
    pub skin_by_family: BTreeMap<String, String>,
    pub volume: f64,
    pub quality: String,
    pub always_on_top: bool,
    pub auto_play_on_drop: bool,
    pub ui_sounds: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let mut skin_by_family = BTreeMap::new();
        skin_by_family.insert("cassette".to_owned(), "classic-cassette".to_owned());
        skin_by_family.insert("cd".to_owned(), "classic-cd".to_owned());
        skin_by_family.insert("vinyl".to_owned(), "classic-turntable".to_owned());
        Self {
            active_family: "cassette".to_owned(),
            skin_by_family,
            volume: 0.8,
            quality: "highest".to_owned(),
            always_on_top: true,
            auto_play_on_drop: false,
            ui_sounds: true,
        }
    }
}

impl Settings {
    pub fn sanitized(mut self) -> Self {
        let defaults = Settings::default();
        if !matches!(self.active_family.as_str(), "cassette" | "cd" | "vinyl") {
            self.active_family = defaults.active_family;
        }
        for family in ["cassette", "cd", "vinyl"] {
            let value = self.skin_by_family.get(family).cloned().unwrap_or_default();
            if value.trim().is_empty() || value.len() > 80 {
                self.skin_by_family
                    .insert(family.to_owned(), defaults.skin_by_family[family].clone());
            }
        }
        self.skin_by_family.retain(|family, _| {
            matches!(family.as_str(), "cassette" | "cd" | "vinyl")
        });
        if !self.volume.is_finite() {
            self.volume = defaults.volume;
        }
        self.volume = self.volume.clamp(0.0, 1.0);
        if !matches!(self.quality.as_str(), "highest" | "192k" | "132k" | "64k") {
            self.quality = defaults.quality;
        }
        self
    }
}

#[derive(Serialize, Deserialize)]
struct LibraryFile {
    version: u32,
    releases: Vec<StoredRelease>,
}

impl Default for LibraryFile {
    fn default() -> Self {
        Self {
            version: LIBRARY_VERSION,
            releases: Vec::new(),
        }
    }
}

pub struct LibraryStore {
    covers_dir: PathBuf,
    library_path: PathBuf,
    inner: Mutex<LibraryFile>,
}

impl LibraryStore {
    pub fn open(data_dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(data_dir).map_err(|error| format!("无法创建数据目录：{error}"))?;
        let covers_dir = data_dir.join("covers");
        fs::create_dir_all(&covers_dir).map_err(|error| format!("无法创建封面缓存目录：{error}"))?;
        let library_path = data_dir.join("library.json");
        let library = if library_path.exists() {
            let bytes = fs::read(&library_path).map_err(|error| format!("读取曲库失败：{error}"))?;
            let file: LibraryFile = serde_json::from_slice(&bytes)
                .map_err(|error| format!("曲库文件损坏，Spindle 不会覆盖它。错误：{error}"))?;
            if file.version > LIBRARY_VERSION {
                return Err(format!(
                    "曲库来自更新版本的 Spindle（版本 {}），当前版本无法打开。",
                    file.version
                ));
            }
            file
        } else {
            let file = LibraryFile::default();
            write_json_atomic(&library_path, &file)?;
            file
        };
        Ok(Self {
            covers_dir,
            library_path,
            inner: Mutex::new(library),
        })
    }

    pub fn covers_dir(&self) -> &Path {
        &self.covers_dir
    }

    pub fn list(&self, base_url: &str) -> LibraryView {
        let guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        LibraryView {
            releases: guard
                .releases
                .iter()
                .map(|release| release.view(base_url))
                .collect(),
        }
    }

    pub fn find_duplicate(&self, meta: &VideoMeta, base_url: &str) -> Option<ReleaseView> {
        let guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        guard
            .releases
            .iter()
            .find(|release| is_exact_import(release, meta))
            .map(|release| release.view(base_url))
    }

    pub fn get_release(&self, release_id: &str) -> Option<StoredRelease> {
        let guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        guard
            .releases
            .iter()
            .find(|release| release.id == release_id)
            .cloned()
    }

    pub fn insert_import(
        &self,
        meta: &VideoMeta,
        cover_file: Option<String>,
    ) -> Result<StoredRelease, String> {
        let mut guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        let now = now_ms();
        let tracks = tracks_from_meta(meta);
        let kind = if tracks.len() > 1 { "album" } else { "single" };
        let release = StoredRelease {
            id: format!("rel_{}", uuid::Uuid::new_v4().simple()),
            title: meta.title.clone(),
            artist: meta.uploader.clone(),
            kind: kind.to_owned(),
            cover_file,
            cover_remote: if meta.cover_url.is_empty() {
                None
            } else {
                Some(meta.cover_url.clone())
            },
            bvid: Some(meta.bvid.clone()),
            tracks,
            created_at: now,
            updated_at: now,
        };
        guard.releases.push(release.clone());
        guard.version = LIBRARY_VERSION;
        self.persist(&guard)?;
        Ok(release)
    }

    pub fn add_import_to_release(
        &self,
        release_id: &str,
        meta: &VideoMeta,
        cover_file: Option<String>,
    ) -> Result<(StoredRelease, usize), String> {
        let mut guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        let index = guard
            .releases
            .iter()
            .position(|release| release.id == release_id)
            .ok_or_else(|| "找不到要修改的唱片。".to_owned())?;
        let mut added = 0;
        {
            let release = &mut guard.releases[index];
            for track in tracks_from_meta(meta) {
                let exists = release.tracks.iter().any(|existing| {
                    existing.bvid == track.bvid && existing.cid == track.cid
                });
                if !exists {
                    release.tracks.push(track);
                    added += 1;
                }
            }
            if added > 0 {
                if release.cover_file.is_none() && release.cover_remote.is_none() {
                    release.cover_file = cover_file;
                    if release.cover_remote.is_none() && !meta.cover_url.is_empty() {
                        release.cover_remote = Some(meta.cover_url.clone());
                    }
                }
                if release.titles_are_placeholder() {
                    release.title = meta.title.clone();
                }
                if release.artist.trim().is_empty() {
                    release.artist = meta.uploader.clone();
                }
                if release.kind != "custom" {
                    release.kind = if release.tracks.len() > 1 {
                        "album".to_owned()
                    } else {
                        "single".to_owned()
                    };
                }
                release.updated_at = now_ms();
            }
        }
        if added > 0 {
            guard.version = LIBRARY_VERSION;
            self.persist(&guard)?;
        }
        let release = guard.releases[index].clone();
        Ok((release, added))
    }

    pub fn create_release(
        &self,
        title: &str,
        artist: &str,
    ) -> Result<StoredRelease, String> {
        let mut guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        let now = now_ms();
        let title = title.trim();
        let artist = artist.trim();
        let release = StoredRelease {
            id: format!("rel_{}", uuid::Uuid::new_v4().simple()),
            title: if title.is_empty() {
                "未命名唱片".to_owned()
            } else {
                title.to_owned()
            },
            artist: if artist.is_empty() {
                "未知作者".to_owned()
            } else {
                artist.to_owned()
            },
            kind: "custom".to_owned(),
            cover_file: None,
            cover_remote: None,
            bvid: None,
            tracks: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        guard.releases.push(release.clone());
        guard.version = LIBRARY_VERSION;
        self.persist(&guard)?;
        Ok(release)
    }

    pub fn update_meta(
        &self,
        release_id: &str,
        title: Option<String>,
        artist: Option<String>,
    ) -> Result<StoredRelease, String> {
        let mut guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        let index = guard
            .releases
            .iter()
            .position(|release| release.id == release_id)
            .ok_or_else(|| "找不到要修改的唱片。".to_owned())?;
        {
            let release = &mut guard.releases[index];
            if let Some(title) = title {
                let title = title.trim();
                if title.is_empty() {
                    return Err("唱片标题不能为空。".to_owned());
                }
                if title.chars().count() > 160 {
                    return Err("唱片标题太长了。".to_owned());
                }
                release.title = title.to_owned();
            }
            if let Some(artist) = artist {
                let artist = artist.trim();
                if artist.chars().count() > 120 {
                    return Err("作者名太长了。".to_owned());
                }
                release.artist = if artist.is_empty() {
                    "未知作者".to_owned()
                } else {
                    artist.to_owned()
                };
            }
            release.updated_at = now_ms();
        }
        self.persist(&guard)?;
        Ok(guard.releases[index].clone())
    }

    pub fn delete_release(&self, release_id: &str) -> Result<(), String> {
        let mut guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        let before = guard.releases.len();
        guard.releases.retain(|release| release.id != release_id);
        if guard.releases.len() == before {
            return Err("找不到要删除的唱片。".to_owned());
        }
        self.persist(&guard)?;
        Ok(())
    }

    pub fn remove_track(&self, release_id: &str, track_id: &str) -> Result<StoredRelease, String> {
        let mut guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        let index = guard
            .releases
            .iter()
            .position(|release| release.id == release_id)
            .ok_or_else(|| "找不到要修改的唱片。".to_owned())?;
        {
            let release = &mut guard.releases[index];
            release.tracks.retain(|track| track.id != track_id);
            if release.kind != "custom" {
                release.kind = if release.tracks.len() > 1 {
                    "album".to_owned()
                } else {
                    "single".to_owned()
                };
            }
            release.updated_at = now_ms();
        }
        self.persist(&guard)?;
        Ok(guard.releases[index].clone())
    }

    pub fn reorder_tracks(
        &self,
        release_id: &str,
        track_ids: &[String],
    ) -> Result<StoredRelease, String> {
        let mut guard = self.inner.lock().unwrap_or_else(|poison| poison.into_inner());
        let index = guard
            .releases
            .iter()
            .position(|release| release.id == release_id)
            .ok_or_else(|| "找不到要修改的唱片。".to_owned())?;
        {
            let release = &mut guard.releases[index];
            if track_ids.len() != release.tracks.len() {
                return Err("排序列表与曲目数量不一致。".to_owned());
            }
            let mut reordered = Vec::with_capacity(release.tracks.len());
            for id in track_ids {
                let Some(track) = release.tracks.iter().find(|track| &track.id == id) else {
                    return Err("排序列表包含不存在的曲目。".to_owned());
                };
                if reordered.iter().any(|existing: &Track| &existing.id == id) {
                    return Err("排序列表包含重复曲目。".to_owned());
                }
                reordered.push(track.clone());
            }
            release.tracks = reordered;
            release.updated_at = now_ms();
        }
        self.persist(&guard)?;
        Ok(guard.releases[index].clone())
    }

    /// Store a cover file under a content-addressed name and return its name.
    pub fn store_cover(&self, remote_url: &str, bytes: &[u8]) -> Result<String, String> {
        let extension = detect_cover_extension(bytes);
        let filename = format!("{:x}.{extension}", md5_hex(remote_url.as_bytes()));
        let path = self.covers_dir.join(&filename);
        if !path.exists() {
            fs::write(&path, bytes).map_err(|error| format!("写入封面缓存失败：{error}"))?;
        }
        Ok(filename)
    }

    fn persist(&self, guard: &LibraryFile) -> Result<(), String> {
        write_json_atomic(&self.library_path, guard)
    }
}

fn is_exact_import(release: &StoredRelease, meta: &VideoMeta) -> bool {
    if release.bvid.as_deref() != Some(meta.bvid.as_str()) || release.kind == "custom" {
        return false;
    }
    release.tracks.len() == meta.pages.len()
        && release.tracks.iter().zip(meta.pages.iter()).all(|(track, page)| {
            track.bvid == meta.bvid && track.cid == page.cid
        })
}

trait PlaceholderTitle {
    fn titles_are_placeholder(&self) -> bool;
}

impl PlaceholderTitle for StoredRelease {
    fn titles_are_placeholder(&self) -> bool {
        matches!(
            self.title.as_str(),
            "" | "未命名唱片" | "Untitled record" | "未命名视频"
        )
    }
}

fn tracks_from_meta(meta: &VideoMeta) -> Vec<Track> {
    meta.pages
        .iter()
        .map(|page| Track {
            id: format!("tr_{}", uuid::Uuid::new_v4().simple()),
            title: page.title.clone(),
            bvid: meta.bvid.clone(),
            cid: page.cid,
            page: Some(page.page),
            duration_sec: page.duration_sec,
        })
        .collect()
}

fn detect_cover_extension(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "jpg"
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else if bytes.starts_with(b"GIF8") {
        "gif"
    } else {
        "jpg"
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

// ---------------------------------------------------------------------------
// Settings store
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
struct SettingsFile {
    version: u32,
    settings: Settings,
}

pub struct SettingsStore {
    path: PathBuf,
    inner: Mutex<Settings>,
}

impl SettingsStore {
    pub fn open(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join("settings.json");
        let settings = if path.exists() {
            match fs::read(&path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<SettingsFile>(&bytes).ok())
            {
                Some(file) if file.version <= SETTINGS_VERSION => file.settings.sanitized(),
                _ => Settings::default(),
            }
        } else {
            Settings::default()
        };
        let store = Self {
            path,
            inner: Mutex::new(settings.clone()),
        };
        if !store.path.exists() {
            store.persist(&settings)?;
        }
        Ok(store)
    }

    pub fn get(&self) -> Settings {
        self.inner
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    pub fn save(&self, settings: Settings) -> Result<Settings, String> {
        let settings = settings.sanitized();
        self.persist(&settings)?;
        *self.inner.lock().unwrap_or_else(|poison| poison.into_inner()) = settings.clone();
        Ok(settings)
    }

    fn persist(&self, settings: &Settings) -> Result<(), String> {
        write_json_atomic(
            &self.path,
            &SettingsFile {
                version: SETTINGS_VERSION,
                settings: settings.clone(),
            },
        )
    }
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|error| format!("序列化数据失败：{error}"))?;
    let tmp = path.with_extension("json.tmp");
    let bak = path.with_extension("json.bak");
    fs::write(&tmp, &bytes).map_err(|error| format!("写入临时文件失败：{error}"))?;
    if path.exists() {
        fs::copy(path, &bak).map_err(|error| format!("备份旧文件失败：{error}"))?;
        #[cfg(windows)]
        {
            if let Err(error) = fs::remove_file(path) {
                if error.kind() != std::io::ErrorKind::NotFound {
                    return Err(format!("替换数据文件失败：{error}"));
                }
            }
        }
    }
    if let Err(error) = fs::rename(&tmp, path) {
        // Best effort: restore the previous file if the rename failed.
        if bak.exists() {
            let _ = fs::copy(&bak, path);
        }
        return Err(format!("保存数据文件失败：{error}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bilibili::VideoPage;

    fn meta() -> VideoMeta {
        VideoMeta {
            bvid: "BV1GJ411x7h7".to_owned(),
            title: "测试视频".to_owned(),
            uploader: "测试作者".to_owned(),
            cover_url: "https://example.com/cover.jpg".to_owned(),
            pages: vec![VideoPage {
                page: 1,
                cid: 137649199,
                title: "测试视频".to_owned(),
                duration_sec: 213,
            }],
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "spindle-test-{name}-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn covers_are_content_addressed_and_extension_is_detected() {
        assert_eq!(detect_cover_extension(&[0xFF, 0xD8, 0xFF, 0x00]), "jpg");
        assert_eq!(detect_cover_extension(b"\x89PNG\r\n\x1a\n"), "png");
        assert_eq!(detect_cover_extension(b"RIFFxxxxWEBP"), "webp");
    }

    #[test]
    fn import_insert_and_duplicate_detection() {
        let dir = temp_dir("library");
        let store = LibraryStore::open(&dir).unwrap();
        let video = meta();
        assert!(store.find_duplicate(&video, "http://127.0.0.1:9999").is_none());
        let inserted = store.insert_import(&video, Some("cover.jpg".to_owned())).unwrap();
        assert_eq!(inserted.tracks.len(), 1);
        assert!(store.find_duplicate(&video, "http://127.0.0.1:9999").is_some());
        let view = store.list("http://127.0.0.1:9999");
        assert_eq!(view.releases.len(), 1);
        assert!(view.releases[0].cover_url.ends_with("/covers/cover.jpg"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn add_and_reorder_tracks_are_persisted() {
        let dir = temp_dir("reorder");
        let store = LibraryStore::open(&dir).unwrap();
        let video = meta();
        let release = store.insert_import(&video, None).unwrap();
        let mut second = video.clone();
        second.pages = vec![VideoPage {
            page: 1,
            cid: 999,
            title: "第二首".to_owned(),
            duration_sec: 100,
        }];
        let (updated, added) = store.add_import_to_release(&release.id, &second, None).unwrap();
        assert_eq!(added, 1);
        assert_eq!(updated.tracks.len(), 2);
        let ids: Vec<String> = updated.tracks.iter().rev().map(|track| track.id.clone()).collect();
        let reordered = store.reorder_tracks(&release.id, &ids).unwrap();
        assert_eq!(reordered.tracks[0].cid, 999);
        let second_store = LibraryStore::open(&dir).unwrap();
        assert_eq!(second_store.list("").releases[0].tracks.len(), 2);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn metadata_creation_removal_and_deletion_are_persisted() {
        let dir = temp_dir("crud");
        let store = LibraryStore::open(&dir).unwrap();
        let video = meta();
        let release = store.insert_import(&video, None).unwrap();
        let updated = store
            .update_meta(&release.id, Some("新标题".to_owned()), Some("新作者".to_owned()))
            .unwrap();
        assert_eq!(updated.title, "新标题");
        assert_eq!(updated.artist, "新作者");
        assert!(store.update_meta(&release.id, Some(" ".to_owned()), None).is_err());

        let blank = store.create_release("自制唱片", "我").unwrap();
        assert_eq!(blank.kind, "custom");
        assert!(blank.tracks.is_empty());
        let (with_track, added) = store.add_import_to_release(&blank.id, &video, None).unwrap();
        assert_eq!(added, 1);
        assert_eq!(with_track.kind, "custom");

        let without_track = store.remove_track(&with_track.id, &with_track.tracks[0].id).unwrap();
        assert!(without_track.tracks.is_empty());
        store.delete_release(&without_track.id).unwrap();
        assert!(store.get_release(&without_track.id).is_none());
        assert_eq!(store.list("").releases.len(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn settings_are_sanitized() {
        let settings = Settings {
            active_family: "nope".to_owned(),
            volume: 9.0,
            quality: "nope".to_owned(),
            ..Settings::default()
        }
        .sanitized();
        assert_eq!(settings.active_family, "cassette");
        assert_eq!(settings.quality, "highest");
        assert_eq!(settings.volume, 1.0);
    }
}
