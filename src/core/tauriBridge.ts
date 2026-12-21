import { invoke } from '@tauri-apps/api/core';
import type { AppBridge } from './bridge';
import type {
  AudioQuality,
  AudioResolution,
  Bootstrap,
  ImportOutcome,
  PetWindowMode,
  Release,
  Settings,
} from './types';

/**
 * Argument names follow Tauri's camelCase invocation convention. Commands with
 * more than one argument take a single `request` object so the JS and Rust
 * shapes are easy to keep in lockstep.
 */
export const tauriBridge: AppBridge = {
  bootstrap() {
    return invoke<Bootstrap>('bootstrap');
  },

  importBv(bvid: string) {
    return invoke<ImportOutcome>('import_bv', { request: { bvid } });
  },

  importBvInto(releaseId: string, bvid: string) {
    return invoke<ImportOutcome>('import_bv_into', { request: { releaseId, bvid } });
  },

  createRelease(title: string, artist: string) {
    return invoke<Release>('create_release', { request: { title, artist } });
  },

  updateRelease(releaseId: string, patch: { title?: string; artist?: string }) {
    return invoke<Release>('update_release', {
      request: { releaseId, title: patch.title ?? null, artist: patch.artist ?? null },
    });
  },

  deleteRelease(releaseId: string) {
    return invoke<void>('delete_release', { request: { releaseId } });
  },

  removeTrack(releaseId: string, trackId: string) {
    return invoke<Release>('remove_track', { request: { releaseId, trackId } });
  },

  reorderTracks(releaseId: string, trackIds: string[]) {
    return invoke<Release>('reorder_tracks', { request: { releaseId, trackIds } });
  },

  resolveAudio(input: { bvid: string; cid: number; quality: AudioQuality }) {
    return invoke<AudioResolution>('resolve_audio', { request: input });
  },

  saveSettings(settings: Settings) {
    return invoke<Settings>('save_settings', { request: { settings } });
  },

  async setAlwaysOnTop(enabled: boolean) {
    await invoke<boolean>('set_always_on_top', { request: { enabled } });
  },

  setClickThrough(enabled: boolean) {
    return invoke<boolean>('set_click_through', { request: { enabled } });
  },

  getClickThrough() {
    return invoke<boolean>('get_click_through');
  },

  async showWindow() {
    await invoke<void>('show_window');
  },

  async hideWindow() {
    await invoke<void>('hide_window');
  },

  async quitApp() {
    await invoke<void>('quit_app');
  },

  async startDrag() {
    await invoke<void>('start_drag');
  },

  async setPetWindowMode(mode: PetWindowMode) {
    await invoke<void>('set_pet_window_mode', { request: { mode } });
  },

  isCursorInsideWindow(mode: PetWindowMode) {
    return invoke<boolean>('is_cursor_inside_window', { request: { mode } });
  },
};
