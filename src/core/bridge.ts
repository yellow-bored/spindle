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
 * The only door between the UI and the host application.
 *
 * `tauriBridge` talks to Rust; `mockBridge` lets the visual layer run in a
 * normal browser for previews and screenshot tests. Every feature module
 * depends on this interface rather than on Tauri directly.
 */
export interface AppBridge {
  bootstrap(): Promise<Bootstrap>;
  importBv(bvid: string): Promise<ImportOutcome>;
  importBvInto(releaseId: string, bvid: string): Promise<ImportOutcome>;
  createRelease(title: string, artist: string): Promise<Release>;
  updateRelease(releaseId: string, patch: { title?: string; artist?: string }): Promise<Release>;
  deleteRelease(releaseId: string): Promise<void>;
  removeTrack(releaseId: string, trackId: string): Promise<Release>;
  reorderTracks(releaseId: string, trackIds: string[]): Promise<Release>;
  resolveAudio(input: { bvid: string; cid: number; quality: AudioQuality }): Promise<AudioResolution>;
  saveSettings(settings: Settings): Promise<Settings>;
  setAlwaysOnTop(enabled: boolean): Promise<void>;
  setClickThrough(enabled: boolean): Promise<boolean>;
  getClickThrough(): Promise<boolean>;
  showWindow(): Promise<void>;
  hideWindow(): Promise<void>;
  quitApp(): Promise<void>;
  startDrag(): Promise<void>;
  /** Resize/re-anchor the transparent pet window for the current interaction. */
  setPetWindowMode(mode: PetWindowMode): Promise<void>;
  /** True when the system cursor is inside the visible region for this mode. */
  isCursorInsideWindow(mode: PetWindowMode): Promise<boolean>;
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function errorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;
  if (typeof error === 'string') return error;
  if (error && typeof error === 'object' && 'message' in error) {
    return String((error as { message: unknown }).message);
  }
  return '发生了未知错误';
}
