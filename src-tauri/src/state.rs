use crate::bilibili::BiliClient;
use crate::library::{LibraryStore, SettingsStore};
use crate::proxy::ProxyState;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

pub struct AppState {
    pub bili: Arc<BiliClient>,
    pub library: Arc<LibraryStore>,
    pub settings: Arc<SettingsStore>,
    pub proxy: ProxyState,
    pub proxy_base_url: String,
    pub click_through: AtomicBool,
}
