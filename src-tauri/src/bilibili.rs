//! Bilibili guest access for public videos.
//!
//! The public web endpoints are unofficial and can change at any time. This
//! module isolates that reality behind a small, deterministic API:
//! `video()` resolves metadata and `resolve_audio()` resolves a playable AAC
//! stream. Nothing else in Spindle knows how Bilibili signs requests.

use md5::compute as md5_hex;
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use reqwest::header::{
    ACCEPT_ENCODING, COOKIE, RANGE, REFERER, SET_COOKIE, USER_AGENT,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;

const BILIBILI_REFERER: &str = "https://www.bilibili.com";
const DESKTOP_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";
const HOME_URL: &str = "https://www.bilibili.com/";
const SPI_URL: &str = "https://api.bilibili.com/x/frontend/finger/spi";
const NAV_URL: &str = "https://api.bilibili.com/x/web-interface/nav";
const VIEW_URL: &str = "https://api.bilibili.com/x/web-interface/wbi/view";
const PLAYURL_URL: &str = "https://api.bilibili.com/x/player/wbi/playurl";
const WBI_CACHE_TTL: Duration = Duration::from_secs(60 * 60);
const AAC_AUDIO_IDS: [i64; 3] = [30280, 30232, 30216];

const WBI_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');
const MIXIN_KEY_ENC_TAB: [usize; 64] = [
    46, 47, 18, 2, 53, 8, 23, 32, 15, 50, 10, 31, 58, 3, 45, 35, 27, 43, 5, 49, 33, 9, 42, 19, 29,
    28, 14, 39, 12, 38, 41, 13, 37, 48, 7, 16, 24, 55, 40, 61, 26, 17, 0, 1, 60, 51, 30, 4, 22, 25,
    54, 21, 56, 59, 6, 63, 57, 62, 11, 36, 20, 34, 44, 52,
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VideoPage {
    pub page: u32,
    pub cid: u64,
    pub title: String,
    pub duration_sec: u64,
}

#[derive(Clone, Debug)]
pub struct VideoMeta {
    pub bvid: String,
    pub title: String,
    pub uploader: String,
    pub cover_url: String,
    pub pages: Vec<VideoPage>,
}

#[derive(Clone, Debug)]
pub struct ResolvedAudio {
    pub url: String,
    pub audio_id: i64,
    pub quality: String,
}

#[derive(Clone)]
struct GuestIdentity {
    cookies: BTreeMap<String, String>,
}

impl GuestIdentity {
    fn cookie_header(&self) -> String {
        self.cookies
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join("; ")
    }
}

#[derive(Clone)]
struct CachedWbi {
    mixin_key: String,
    fetched_at: Instant,
}

pub struct BiliClient {
    client: reqwest::Client,
    media_client: reqwest::Client,
    identity: RwLock<Option<GuestIdentity>>,
    wbi: RwLock<Option<CachedWbi>>,
}

impl BiliClient {
    pub fn new() -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::limited(8))
            .build()
            .map_err(|error| format!("无法初始化网络客户端：{error}"))?;
        let media_client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::limited(8))
            .build()
            .map_err(|error| format!("无法初始化媒体客户端：{error}"))?;
        Ok(Self {
            client,
            media_client,
            identity: RwLock::new(None),
            wbi: RwLock::new(None),
        })
    }

    /// Resolve a public video's metadata and all of its parts.
    pub async fn video(&self, bvid: &str) -> Result<VideoMeta, String> {
        let bvid = normalize_bvid(bvid)?;
        let identity = self.guest_identity().await?;
        let cookie = identity.cookie_header();
        let params = BTreeMap::from([("bvid".to_owned(), bvid.clone())]);
        let body = self
            .signed_json(VIEW_URL, params, &cookie, "获取视频信息")
            .await?;
        let data = body
            .get("data")
            .ok_or_else(|| "B站没有返回视频信息".to_owned())?;

        let title = data
            .get("title")
            .and_then(|value| value.as_str())
            .unwrap_or("未命名视频")
            .trim()
            .to_owned();
        let uploader = data
            .get("owner")
            .and_then(|owner| owner.get("name"))
            .and_then(|value| value.as_str())
            .unwrap_or("未知作者")
            .trim()
            .to_owned();
        let cover_url = data
            .get("pic")
            .and_then(|value| value.as_str())
            .map(normalize_url)
            .unwrap_or_default();
        let fallback_cid = data.get("cid").and_then(|value| value.as_u64());
        let fallback_duration = data
            .get("duration")
            .and_then(|value| value.as_u64())
            .unwrap_or(0);

        let mut pages = Vec::new();
        if let Some(items) = data.get("pages").and_then(|value| value.as_array()) {
            for (index, page) in items.iter().enumerate() {
                let Some(cid) = page.get("cid").and_then(|value| value.as_u64()) else {
                    continue;
                };
                let page_title = page
                    .get("part")
                    .and_then(|value| value.as_str())
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .unwrap_or(&title)
                    .to_owned();
                pages.push(VideoPage {
                    page: page
                        .get("page")
                        .and_then(|value| value.as_u64())
                        .unwrap_or((index + 1) as u64) as u32,
                    cid,
                    title: page_title,
                    duration_sec: page
                        .get("duration")
                        .and_then(|value| value.as_u64())
                        .unwrap_or(fallback_duration),
                });
            }
        }
        if pages.is_empty() {
            let cid = fallback_cid.ok_or_else(|| "这个视频没有可播放的分P".to_owned())?;
            pages.push(VideoPage {
                page: 1,
                cid,
                title: title.clone(),
                duration_sec: fallback_duration,
            });
        }

        Ok(VideoMeta {
            bvid,
            title,
            uploader,
            cover_url,
            pages,
        })
    }

    /// Resolve the best public audio stream for one part.
    pub async fn resolve_audio(
        &self,
        bvid: &str,
        cid: u64,
        quality: &str,
    ) -> Result<ResolvedAudio, String> {
        let bvid = normalize_bvid(bvid)?;
        let identity = self.guest_identity().await?;
        let cookie = identity.cookie_header();
        let params = BTreeMap::from([
            ("bvid".to_owned(), bvid.clone()),
            ("cid".to_owned(), cid.to_string()),
            ("fnval".to_owned(), "4048".to_owned()),
            ("fnver".to_owned(), "0".to_owned()),
            ("qn".to_owned(), "0".to_owned()),
        ]);
        let body = self
            .signed_json(PLAYURL_URL, params, &cookie, "获取音频")
            .await?;
        let data = body
            .get("data")
            .ok_or_else(|| "B站没有返回音频信息".to_owned())?;

        let quality_ids = quality_candidates(quality);

        if let Some(audios) = data
            .get("dash")
            .and_then(|dash| dash.get("audio"))
            .and_then(|audio| audio.as_array())
        {
            let selected = quality_ids
                .iter()
                .find_map(|id| {
                    audios
                        .iter()
                        .find(|audio| audio.get("id").and_then(|v| v.as_i64()) == Some(*id))
                })
                .or_else(|| {
                    audios.iter().find(|audio| {
                        audio
                            .get("codecs")
                            .and_then(|value| value.as_str())
                            .is_some_and(|codecs| codecs.starts_with("mp4a"))
                    })
                });
            if let Some(audio) = selected {
                let id = audio.get("id").and_then(|value| value.as_i64()).unwrap_or(0);
                let candidates = stream_candidates(audio);
                let url = self.first_working_url(candidates).await?;
                return Ok(ResolvedAudio {
                    url,
                    audio_id: id,
                    quality: audio_quality_label(id),
                });
            }
        }

        // New uploads can briefly expose only a muxed durl stream.
        if let Some(durls) = data.get("durl").and_then(|value| value.as_array()) {
            if let Some(stream) = durls.first() {
                let candidates = stream_candidates(stream);
                let url = self.first_working_url(candidates).await?;
                return Ok(ResolvedAudio {
                    url,
                    audio_id: 0,
                    quality: "mixed".to_owned(),
                });
            }
        }

        Err("这个视频没有可用的音频流；它可能需要登录、付费或被版权限制。".to_owned())
    }

    pub async fn download_cover(&self, url: &str) -> Result<Vec<u8>, String> {
        let response = self
            .media_client
            .get(url)
            .header(REFERER, BILIBILI_REFERER)
            .header(USER_AGENT, DESKTOP_USER_AGENT)
            .header(ACCEPT_ENCODING, "identity")
            .send()
            .await
            .map_err(|error| format!("下载封面失败：{error}"))?;
        if !response.status().is_success() {
            return Err(format!("下载封面失败：HTTP {}", response.status()));
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|error| format!("读取封面失败：{error}"))?;
        if bytes.is_empty() || bytes.len() > 12 * 1024 * 1024 {
            return Err("封面文件为空或过大".to_owned());
        }
        Ok(bytes.to_vec())
    }

    async fn guest_identity(&self) -> Result<GuestIdentity, String> {
        if let Some(identity) = self.identity.read().await.clone() {
            return Ok(identity);
        }
        let identity = self.issue_guest_identity().await?;
        *self.identity.write().await = Some(identity.clone());
        Ok(identity)
    }

    async fn issue_guest_identity(&self) -> Result<GuestIdentity, String> {
        let mut cookies = BTreeMap::new();
        if let Ok(response) = self
            .client
            .get(HOME_URL)
            .header(ACCEPT_ENCODING, "identity")
            .header(USER_AGENT, DESKTOP_USER_AGENT)
            .header(REFERER, BILIBILI_REFERER)
            .send()
            .await
        {
            if response.status().as_u16() != 412 {
                for value in response.headers().get_all(SET_COOKIE) {
                    if let Ok(value) = value.to_str() {
                        if let Some((name, value)) = parse_set_cookie(value) {
                            if matches!(name.as_str(), "buvid3" | "buvid4" | "b_nut") {
                                cookies.insert(name, value);
                            }
                        }
                    }
                }
            }
        }

        if !cookies.contains_key("buvid3") || !cookies.contains_key("buvid4") {
            if let Ok(body) = self.api_get_json(SPI_URL, None).await {
                if body.get("code").and_then(|v| v.as_i64()) == Some(0) {
                    if let Some(data) = body.get("data") {
                        for (field, name) in [("b_3", "buvid3"), ("b_4", "buvid4")] {
                            if let Some(value) = data.get(field).and_then(|v| v.as_str()) {
                                if !value.is_empty() {
                                    cookies.entry(name.to_owned()).or_insert_with(|| value.to_owned());
                                }
                            }
                        }
                    }
                }
            }
        }

        if !cookies.contains_key("buvid3") {
            return Err("B站没有发放游客身份（buvid3）；可能是网络或风控问题，请稍后重试。".to_owned());
        }
        Ok(GuestIdentity { cookies })
    }

    async fn wbi_key(&self, force_refresh: bool) -> Result<String, String> {
        if !force_refresh {
            if let Some(cached) = self.wbi.read().await.clone() {
                if cached.fetched_at.elapsed() < WBI_CACHE_TTL {
                    return Ok(cached.mixin_key);
                }
            }
        }
        let cookie = self
            .guest_identity()
            .await
            .map(|identity| identity.cookie_header())
            .unwrap_or_default();
        let mut request = self
            .client
            .get(NAV_URL)
            .header(ACCEPT_ENCODING, "identity")
            .header(USER_AGENT, DESKTOP_USER_AGENT)
            .header(REFERER, BILIBILI_REFERER);
        if !cookie.is_empty() {
            request = request.header(COOKIE, &cookie);
        }
        let response = request
            .send()
            .await
            .map_err(|error| format!("获取 WBI 签名密钥失败：{error}"))?;
        if response.status().as_u16() == 412 {
            return Err("B站暂时拒绝了请求（412），请稍后重试。".to_owned());
        }
        let body: serde_json::Value = response
            .json()
            .await
            .map_err(|error| format!("解析 WBI 签名密钥失败：{error}"))?;
        let code = body.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
        if code != 0 && code != -101 {
            let message = body
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("未知错误");
            return Err(format!("获取 WBI 签名密钥失败（{code}）：{message}"));
        }
        let data = body
            .get("data")
            .ok_or_else(|| "WBI 签名密钥响应缺少 data".to_owned())?;
        let img_url = data
            .get("wbi_img")
            .and_then(|value| value.get("img_url"))
            .and_then(|v| v.as_str())
            .ok_or_else(|| "WBI 签名密钥缺少 img_url".to_owned())?;
        let sub_url = data
            .get("wbi_img")
            .and_then(|value| value.get("sub_url"))
            .and_then(|v| v.as_str())
            .ok_or_else(|| "WBI 签名密钥缺少 sub_url".to_owned())?;
        let mixin_key = gen_mixin_key(&format!("{}{}", key_from_url(img_url)?, key_from_url(sub_url)?))?;
        *self.wbi.write().await = Some(CachedWbi {
            mixin_key: mixin_key.clone(),
            fetched_at: Instant::now(),
        });
        Ok(mixin_key)
    }

    async fn signed_json(
        &self,
        endpoint: &str,
        params: BTreeMap<String, String>,
        cookie: &str,
        action: &str,
    ) -> Result<serde_json::Value, String> {
        let mut force_refresh = false;
        let mut last_error = String::new();
        for attempt in 0..2 {
            let key = self.wbi_key(force_refresh).await?;
            let query = sign_parameters(params.clone(), &key, unix_timestamp());
            let url = format!("{endpoint}?{query}");
            let body = match self.api_get_json(&url, Some(cookie)).await {
                Ok(body) => body,
                Err(error) => {
                    return Err(format!("{action}失败：{error}"));
                }
            };
            let code = body.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
            if code == 0 {
                return Ok(body);
            }
            let message = body
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("未知错误")
                .to_owned();
            let has_voucher = body
                .get("data")
                .and_then(|value| value.get("v_voucher"))
                .is_some();
            let refresh = message.to_ascii_lowercase().contains("wbi")
                || message.contains("签名")
                || has_voucher;
            last_error = format!("B站返回错误（{code}）：{message}");
            if attempt == 0 && refresh {
                force_refresh = true;
                continue;
            }
            return Err(format!("{action}失败：{last_error}"));
        }
        Err(format!("{action}失败：{last_error}"))
    }

    async fn api_get_json(
        &self,
        url: &str,
        cookie: Option<&str>,
    ) -> Result<serde_json::Value, String> {
        let mut last_error = String::new();
        for attempt in 0..2 {
            let mut request = self
                .client
                .get(url)
                .header(ACCEPT_ENCODING, "identity")
                .header(USER_AGENT, DESKTOP_USER_AGENT)
                .header(REFERER, BILIBILI_REFERER);
            if let Some(cookie) = cookie.filter(|value| !value.is_empty()) {
                request = request.header(COOKIE, cookie);
            }
            match request.send().await {
                Ok(response) => {
                    let status = response.status();
                    if status.as_u16() == 412 {
                        return Err("B站暂时拒绝了请求（412），请稍后重试。".to_owned());
                    }
                    if !status.is_success() {
                        return Err(format!("B站返回 HTTP {status}"));
                    }
                    return response
                        .json()
                        .await
                        .map_err(|error| format!("解析 B站响应失败：{error}"));
                }
                Err(error) => {
                    last_error = error.to_string();
                    if attempt == 0 {
                        tokio::time::sleep(Duration::from_millis(350)).await;
                        continue;
                    }
                }
            }
        }
        Err(format!("网络请求失败：{last_error}"))
    }

    async fn first_working_url(&self, candidates: Vec<String>) -> Result<String, String> {
        if candidates.is_empty() {
            return Err("B站没有返回可用的音频地址".to_owned());
        }
        let mut ordered = candidates;
        ordered.sort_by_key(|url| usize::from(is_volatile_mcdn_host(url)));
        ordered.dedup();
        let mut last_error = String::new();
        for url in ordered.into_iter().take(4) {
            match self.probe_audio_url(&url).await {
                Ok(()) => return Ok(url),
                Err(error) => last_error = error,
            }
        }
        Err(format!("音频流暂时无法连接：{last_error}"))
    }

    async fn probe_audio_url(&self, url: &str) -> Result<(), String> {
        let response = self
            .media_client
            .get(url)
            .header(ACCEPT_ENCODING, "identity")
            .header(USER_AGENT, DESKTOP_USER_AGENT)
            .header(REFERER, BILIBILI_REFERER)
            .header(RANGE, "bytes=0-2047")
            .send()
            .await
            .map_err(|error| format!("音频流连接失败：{error}"))?;
        let status = response.status();
        if status.as_u16() != 200 && status.as_u16() != 206 {
            return Err(format!("音频流返回 HTTP {status}"));
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|error| format!("读取音频流失败：{error}"))?;
        if bytes.is_empty() {
            return Err("音频流返回空数据".to_owned());
        }
        Ok(())
    }
}

pub fn sign_parameters(
    mut params: BTreeMap<String, String>,
    mixin_key: &str,
    wts: u64,
) -> String {
    params.insert("wts".to_owned(), wts.to_string());
    let query = params
        .into_iter()
        .map(|(key, value)| {
            let filtered: String = value
                .chars()
                .filter(|character| !"!'()*".contains(*character))
                .collect();
            format!(
                "{}={}",
                utf8_percent_encode(&key, WBI_ENCODE_SET),
                utf8_percent_encode(&filtered, WBI_ENCODE_SET)
            )
        })
        .collect::<Vec<_>>()
        .join("&");
    let digest = format!("{:x}", md5_hex(format!("{query}{mixin_key}")));
    format!("{query}&w_rid={digest}")
}

fn gen_mixin_key(raw_key: &str) -> Result<String, String> {
    let bytes = raw_key.as_bytes();
    if bytes.len() < 64 {
        return Err("WBI 组合密钥长度不足".to_owned());
    }
    Ok(MIXIN_KEY_ENC_TAB
        .iter()
        .take(32)
        .map(|index| bytes[*index] as char)
        .collect())
}

fn key_from_url(url: &str) -> Result<String, String> {
    let filename = url
        .rsplit('/')
        .next()
        .ok_or_else(|| "WBI 密钥 URL 无效".to_owned())?;
    filename
        .split('.')
        .next()
        .filter(|key| !key.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| "WBI 密钥为空".to_owned())
}

fn quality_candidates(quality: &str) -> [i64; 3] {
    match quality {
        "132k" => [30232, 30216, 30280],
        "64k" => [30216, 30232, 30280],
        _ => AAC_AUDIO_IDS,
    }
}

fn audio_quality_label(id: i64) -> String {
    match id {
        30280 => "AAC 192K".to_owned(),
        30232 => "AAC 132K".to_owned(),
        30216 => "AAC 64K".to_owned(),
        _ => "AAC".to_owned(),
    }
}

fn stream_candidates(stream: &serde_json::Value) -> Vec<String> {
    let mut urls = Vec::new();
    for key in ["baseUrl", "base_url", "url"] {
        if let Some(url) = stream.get(key).and_then(|v| v.as_str()) {
            if !url.trim().is_empty() {
                urls.push(url.to_owned());
            }
        }
    }
    for key in ["backupUrl", "backup_url"] {
        if let Some(list) = stream.get(key).and_then(|v| v.as_array()) {
            for url in list.iter().filter_map(|v| v.as_str()) {
                if !url.trim().is_empty() {
                    urls.push(url.to_owned());
                }
            }
        }
    }
    urls
}

fn is_volatile_mcdn_host(url: &str) -> bool {
    url.split_once("//")
        .and_then(|(_, rest)| rest.split('/').next())
        .map(|host| {
            let host = host.split('@').next().unwrap_or(host);
            host.contains("mcdn.")
        })
        .unwrap_or(false)
}

fn normalize_url(value: &str) -> String {
    if let Some(rest) = value.strip_prefix("//") {
        format!("https:{rest}")
    } else if let Some(rest) = value.strip_prefix("http://") {
        format!("https://{rest}")
    } else {
        value.to_owned()
    }
}

fn parse_set_cookie(value: &str) -> Option<(String, String)> {
    let first = value.split(';').next()?;
    let (name, value) = first.split_once('=')?;
    if name.is_empty() || value.is_empty() {
        return None;
    }
    Some((name.to_owned(), value.to_owned()))
}

fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Accept either a bare BV id or a full bilibili video URL and return the id.
pub fn normalize_bvid(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("请输入 BV 号或 B 站视频链接。".to_owned());
    }
    let bytes = trimmed.as_bytes();
    let mut found = None;
    if bytes.len() >= 12 {
        for index in 0..=bytes.len() - 12 {
            if &bytes[index..index + 2] == b"BV" {
                let candidate = &trimmed[index..index + 12];
                if candidate[2..].bytes().all(|byte| byte.is_ascii_alphanumeric()) {
                    found = Some(candidate.to_owned());
                    break;
                }
            }
        }
    }
    found.ok_or_else(|| "没有找到有效的 BV 号。请复制视频页面里的 BV 号或完整链接。".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_documented_mixin_key() {
        let raw = "7cd084941338484aae1ad9425b84077c4932caff0ff746eab6f01bf08b70ac45";
        assert_eq!(
            gen_mixin_key(raw).unwrap(),
            "ea1db124af3c7062474693fa704f4ff8"
        );
    }

    #[test]
    fn generates_documented_wbi_signature() {
        let mut params = BTreeMap::new();
        params.insert("foo".to_owned(), "114".to_owned());
        params.insert("bar".to_owned(), "514".to_owned());
        params.insert("zab".to_owned(), "1919810".to_owned());
        let signed = sign_parameters(params, "ea1db124af3c7062474693fa704f4ff8", 1_702_204_169);
        assert_eq!(
            signed,
            "bar=514&foo=114&wts=1702204169&zab=1919810&w_rid=8f6f2b5b3d485fe1886cec6a0be8c5d4"
        );
    }

    #[test]
    fn extracts_bvid_from_urls_and_bare_ids() {
        assert_eq!(normalize_bvid("BV1GJ411x7h7").unwrap(), "BV1GJ411x7h7");
        assert_eq!(
            normalize_bvid("https://www.bilibili.com/video/BV1GJ411x7h7/?share_source=copy").unwrap(),
            "BV1GJ411x7h7"
        );
        assert_eq!(
            normalize_bvid("【官方 MV】BV1GJ411x7h7 链接").unwrap(),
            "BV1GJ411x7h7"
        );
        assert!(normalize_bvid("av170001").is_err());
        assert!(normalize_bvid("BV123").is_err());
    }
}

#[cfg(test)]
mod live_probe {
    use super::*;

    #[tokio::test]
    #[ignore = "hits the live Bilibili public API; run explicitly with --ignored"]
    async fn resolves_a_real_video_and_audio_stream() {
        let client = BiliClient::new().expect("client");
        let meta = client.video("BV1GJ411x7h7").await.expect("video metadata");
        assert_eq!(meta.bvid, "BV1GJ411x7h7");
        assert!(!meta.pages.is_empty());
        let audio = client
            .resolve_audio(&meta.bvid, meta.pages[0].cid, "highest")
            .await
            .expect("audio stream");
        assert!(audio.url.starts_with("http"));
        assert!(meta.cover_url.starts_with("https://"));
    }
}
