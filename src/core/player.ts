import { reactive } from 'vue';
import type { AppBridge } from './bridge';
import { errorMessage } from './bridge';
import { locateProgramPosition, programDurationMs, programPrefixMs, trackDurationMs } from './timeline';
import type {
  AudioQuality,
  DeckModel,
  EngineStatus,
  PlayerEvent,
  Release,
  ScanDirection,
  Track,
} from './types';

export interface EngineState {
  release: Release | null;
  status: EngineStatus;
  trackIndex: number;
  trackPositionMs: number;
  trackDurationMs: number;
  programPositionMs: number;
  programDurationMs: number;
  scanDirection: ScanDirection;
  error: string | null;
  volume: number;
  buffering: boolean;
  qualityLabel: string;
}

interface ResolvedTrack {
  url: string;
  qualityLabel: string;
  at: number;
}

interface LoadOptions {
  forceResolve?: boolean;
  allowLoadRetry?: boolean;
  runtimeRetryUsed?: boolean;
}

interface LoadReleaseOptions {
  autoPlay?: boolean;
  startIndex?: number;
  startMs?: number;
}

const RESOLVE_CACHE_TTL_MS = 8 * 60 * 1000;
const SCAN_SPEED = 12;

/**
 * One release at a time. The engine knows nothing about skins, CSS, or Bilibili
 * request signing; it only owns transport state and two streams of work:
 * resolving an audio URL and playing the resulting HTMLAudioElement.
 */
export class PlayerEngine {
  readonly state = reactive<EngineState>({
    release: null,
    status: 'idle',
    trackIndex: 0,
    trackPositionMs: 0,
    trackDurationMs: 0,
    programPositionMs: 0,
    programDurationMs: 0,
    scanDirection: 0,
    error: null,
    volume: 0.8,
    buffering: false,
    qualityLabel: '',
  });

  private readonly audio: HTMLAudioElement;
  private readonly bridge: AppBridge;
  private readonly getQuality: () => AudioQuality;
  private readonly listeners = new Set<(event: PlayerEvent) => void>();
  private readonly resolveCache = new Map<string, ResolvedTrack>();
  private token = 0;
  private scanTimer: number | null = null;
  private scanBaseMs = 0;
  private scanLastTs = 0;
  private resumeAfterScan = false;
  private runtimeRetryUsed = false;

  constructor(
    bridge: AppBridge,
    options: { getQuality: () => AudioQuality; audio?: HTMLAudioElement; volume?: number },
  ) {
    this.bridge = bridge;
    this.getQuality = options.getQuality;
    this.audio = options.audio ?? new Audio();
    this.audio.preload = 'auto';
    this.setVolume(options.volume ?? 0.8);
    this.audio.addEventListener('timeupdate', () => this.syncFromAudio());
    this.audio.addEventListener('seeked', () => this.syncFromAudio());
    this.audio.addEventListener('waiting', () => {
      if (this.state.status === 'playing') this.state.buffering = true;
    });
    this.audio.addEventListener('playing', () => {
      this.state.buffering = false;
    });
    this.audio.addEventListener('canplay', () => {
      this.state.buffering = false;
    });
    this.audio.addEventListener('ended', () => this.handleTrackEnded());
    this.audio.addEventListener('error', () => this.handleMediaError());
  }

  onEvent(listener: (event: PlayerEvent) => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  private emit(event: PlayerEvent): void {
    for (const listener of this.listeners) listener(event);
  }

  private tracks(): Track[] {
    return this.state.release?.tracks ?? [];
  }

  private currentTrack(): Track | null {
    return this.tracks()[this.state.trackIndex] ?? null;
  }

  private programTotalMs(): number {
    return programDurationMs(this.tracks());
  }

  private currentPrefixMs(): number {
    return programPrefixMs(this.tracks(), this.state.trackIndex);
  }

  setVolume(volume: number): void {
    const safe = Math.max(0, Math.min(1, Number.isFinite(volume) ? volume : 0.8));
    this.state.volume = safe;
    this.audio.volume = safe;
  }

  async loadRelease(release: Release, options: LoadReleaseOptions = {}): Promise<void> {
    this.token += 1;
    this.cancelScan(false);
    this.audio.pause();
    const tracks = release.tracks;
    const startIndex = Math.max(0, Math.min(options.startIndex ?? 0, Math.max(tracks.length - 1, 0)));
    const startMs = Math.max(0, options.startMs ?? 0);
    const total = programDurationMs(tracks);
    this.state.release = release;
    this.state.trackIndex = startIndex;
    this.state.programDurationMs = total;
    this.state.programPositionMs = programPrefixMs(tracks, startIndex) + startMs;
    this.state.trackPositionMs = startMs;
    this.state.trackDurationMs = trackDurationMs(tracks[startIndex]);
    this.state.error = null;
    this.state.buffering = false;
    this.state.qualityLabel = '';
    this.state.status = tracks.length > 0 ? 'loading' : 'error';
    if (tracks.length === 0) {
      this.state.error = '这张唱片还没有曲目。';
      this.emit('error');
      return;
    }
    await this.loadTrackAt(startIndex, startMs, options.autoPlay ?? true);
  }

  async play(): Promise<void> {
    if (!this.state.release) return;
    if (this.state.status === 'loading' || this.state.status === 'idle') return;
    if (this.state.status === 'scanning') {
      this.resumeAfterScan = true;
      await this.finishScan();
      return;
    }
    if (this.state.status === 'error') {
      await this.loadTrackAt(this.state.trackIndex, this.state.trackPositionMs, true, {
        forceResolve: true,
      });
      return;
    }
    if (this.state.status === 'ended') {
      await this.loadTrackAt(0, 0, true);
      return;
    }
    if (this.state.status === 'playing') return;
    try {
      this.state.status = 'playing';
      await this.audio.play();
      this.emit('play');
    } catch {
      this.state.status = 'paused';
      this.emit('needs-gesture');
    }
  }

  pause(): void {
    if (this.state.status === 'playing') {
      this.audio.pause();
      this.state.status = 'paused';
      this.state.buffering = false;
      this.emit('pause');
      return;
    }
    if (this.state.status === 'scanning') {
      this.resumeAfterScan = false;
      void this.finishScan();
    }
  }

  async togglePlay(): Promise<void> {
    if (!this.state.release || this.state.status === 'loading') return;
    switch (this.state.status) {
      case 'playing':
        this.pause();
        break;
      case 'paused':
        await this.play();
        break;
      case 'scanning':
        this.resumeAfterScan = true;
        await this.finishScan();
        break;
      case 'ended':
        await this.loadTrackAt(0, 0, true);
        break;
      case 'error':
        await this.loadTrackAt(this.state.trackIndex, this.state.trackPositionMs, true, {
          forceResolve: true,
        });
        break;
      default:
        break;
    }
  }

  /**
   * Vinyl needle-drop: jump the program to a fraction (0..1) and either start
   * playing or stay paused. Used by the draggable tonearm.
   */
  async cueToProgram(progress: number, autoPlay = true): Promise<void> {
    if (!this.state.release || this.state.status === 'loading') return;
    const total = this.programTotalMs();
    if (total <= 0) return;
    const clamped = Math.max(0, Math.min(progress, 0.999));
    const location = locateProgramPosition(this.tracks(), clamped * total);
    if (this.state.status === 'scanning') this.cancelScan(false);
    this.audio.pause();
    if (this.state.status === 'playing' || this.state.status === 'scanning') {
      this.state.status = 'paused';
    }
    const canSeekCurrent =
      location.index === this.state.trackIndex &&
      this.audio.readyState > 0 &&
      this.state.status !== 'error';
    if (canSeekCurrent) {
      this.seekTrack(location.offsetMs);
      if (autoPlay) await this.play();
      return;
    }
    await this.loadTrackAt(location.index, location.offsetMs, autoPlay);
  }

  async next(): Promise<void> {
    if (!this.state.release || this.state.status === 'loading') return;
    const active =
      this.state.status === 'playing' ||
      (this.state.status === 'scanning' && this.resumeAfterScan);
    if (this.state.status === 'scanning') this.cancelScan(false);
    const nextIndex = this.state.trackIndex + 1;
    if (nextIndex >= this.tracks().length) {
      if (active) {
        this.audio.pause();
        this.markEnded();
      }
      return;
    }
    await this.loadTrackAt(nextIndex, 0, active);
  }

  async previous(): Promise<void> {
    if (!this.state.release || this.state.status === 'loading') return;
    const active =
      this.state.status === 'playing' ||
      (this.state.status === 'scanning' && this.resumeAfterScan);
    if (this.state.status === 'scanning') this.cancelScan(false);
    if (this.state.trackPositionMs > 3500) {
      this.seekTrack(0);
      if (active) await this.play();
      return;
    }
    const previousIndex = this.state.trackIndex - 1;
    if (previousIndex >= 0) {
      await this.loadTrackAt(previousIndex, 0, active);
    } else {
      this.seekTrack(0);
      if (active) await this.play();
    }
  }

  async jumpToTrack(index: number): Promise<void> {
    if (!this.state.release || this.state.status === 'loading') return;
    if (index < 0 || index >= this.tracks().length) return;
    const active =
      this.state.status === 'playing' ||
      (this.state.status === 'scanning' && this.resumeAfterScan);
    const wasSameTrack = index === this.state.trackIndex;
    if (this.state.status === 'scanning') this.cancelScan(false);
    if (wasSameTrack && this.audio.readyState > 0 && this.state.status !== 'error') {
      this.seekTrack(0);
      if (active && this.audio.paused) await this.play();
      return;
    }
    await this.loadTrackAt(index, 0, active);
  }

  seekTrack(positionMs: number): void {
    if (!this.state.release) return;
    if (this.state.status === 'loading' || this.state.status === 'scanning' || this.state.status === 'idle') {
      return;
    }
    const duration = Number.isFinite(this.audio.duration) && this.audio.duration > 0
      ? this.audio.duration * 1000
      : trackDurationMs(this.currentTrack());
    const safe = Math.max(0, Math.min(positionMs, duration));
    try {
      this.audio.currentTime = safe / 1000;
    } catch {
      return;
    }
    this.state.trackPositionMs = safe;
    this.state.programPositionMs = this.currentPrefixMs() + safe;
    if (this.state.status === 'ended' && safe < duration) {
      this.state.status = 'paused';
    }
  }

  /** Latch-to-scan transport (TPS-L2-style keys). Moves the program cursor
   * without requesting every intervening stream, so scanning across a multi-BV
   * release stays reliable. The deck stops a latched scan at either end. */
  scanStart(direction: ScanDirection): void {
    if (direction === 0 || !this.state.release) return;
    if (!['playing', 'paused', 'ended', 'scanning'].includes(this.state.status)) return;
    if (this.state.status === 'scanning') {
      if (this.state.scanDirection === direction) return;
      this.scanBaseMs = this.state.programPositionMs;
      this.state.scanDirection = direction;
      this.scanLastTs = performance.now();
      return;
    }
    this.resumeAfterScan = this.state.status === 'playing';
    this.audio.pause();
    this.state.status = 'scanning';
    this.state.buffering = false;
    this.state.error = null;
    this.state.scanDirection = direction;
    this.scanBaseMs = this.state.programPositionMs;
    this.scanLastTs = performance.now();
    this.emit('scan-start');
    this.scanTimer = window.setInterval(() => this.tickScan(), 30);
  }

  scanEnd(): void {
    if (this.state.status !== 'scanning') return;
    void this.finishScan();
  }

  private tickScan(): void {
    const now = performance.now();
    const delta = Math.min(now - this.scanLastTs, 250);
    this.scanLastTs = now;
    const total = this.programTotalMs();
    if (total <= 0) return;
    this.scanBaseMs = Math.max(
      0,
      Math.min(total, this.scanBaseMs + this.state.scanDirection * SCAN_SPEED * delta),
    );
    const location = locateProgramPosition(this.tracks(), this.scanBaseMs);
    this.state.programPositionMs = this.scanBaseMs;
    this.state.trackIndex = location.index;
    this.state.trackPositionMs = location.offsetMs;
    this.state.trackDurationMs = trackDurationMs(this.tracks()[location.index]);
    // A latched REW/FF keeps moving until STOP or the end of the program.
    // End-of-tape behaves like the Walkman's auto shut-off instead of leaving
    // the transport spinning at the boundary forever.
    if (this.scanBaseMs <= 0 || this.scanBaseMs >= total - 1) {
      void this.finishScan();
    }
  }

  private async finishScan(): Promise<void> {
    if (this.state.status !== 'scanning') return;
    this.clearScanTimer();
    const total = this.programTotalMs();
    const reachedEnd = this.state.programPositionMs >= total - 1;
    const resume = this.resumeAfterScan;
    const scanPosition = this.state.programPositionMs;
    this.state.scanDirection = 0;
    this.resumeAfterScan = false;
    this.emit('scan-end');
    if (reachedEnd) {
      this.markEnded();
      return;
    }
    const location = locateProgramPosition(this.tracks(), scanPosition);
    await this.loadTrackAt(location.index, location.offsetMs, resume);
  }

  async eject(): Promise<void> {
    this.token += 1;
    this.cancelScan(false);
    this.audio.pause();
    this.audio.removeAttribute('src');
    try {
      this.audio.load();
    } catch {
      // ignore browsers which dislike resetting an unloaded element
    }
    this.state.release = null;
    this.state.status = 'idle';
    this.state.trackIndex = 0;
    this.state.trackPositionMs = 0;
    this.state.trackDurationMs = 0;
    this.state.programPositionMs = 0;
    this.state.programDurationMs = 0;
    this.state.scanDirection = 0;
    this.state.error = null;
    this.state.buffering = false;
    this.state.qualityLabel = '';
    this.emit('eject');
  }

  async syncRelease(release: Release): Promise<void> {
    if (!this.state.release || this.state.release.id !== release.id) return;
    const active =
      this.state.status === 'playing' ||
      (this.state.status === 'scanning' && this.resumeAfterScan);
    const currentTrackId = this.currentTrack()?.id;
    const wasScanning = this.state.status === 'scanning';
    if (wasScanning) this.cancelScan(false);
    this.state.release = release;
    this.state.programDurationMs = programDurationMs(release.tracks);
    if (release.tracks.length === 0) {
      await this.eject();
      return;
    }
    const newIndex = release.tracks.findIndex((track) => track.id === currentTrackId);
    if (newIndex >= 0) {
      this.state.trackIndex = newIndex;
      this.state.programPositionMs =
        programPrefixMs(release.tracks, newIndex) + this.state.trackPositionMs;
      return;
    }
    const fallbackIndex = Math.min(this.state.trackIndex, release.tracks.length - 1);
    await this.loadTrackAt(Math.max(0, fallbackIndex), 0, active);
  }

  private async loadTrackAt(
    index: number,
    offsetMs: number,
    autoPlay: boolean,
    options: LoadOptions = {},
  ): Promise<void> {
    const tracks = this.tracks();
    const track = tracks[index];
    if (!track) return;
    this.token += 1;
    const token = this.token;
    this.clearScanTimer();
    this.state.status = 'loading';
    this.state.error = null;
    this.state.scanDirection = 0;
    this.state.buffering = true;
    this.state.trackIndex = index;
    this.state.trackPositionMs = Math.max(0, offsetMs);
    this.state.programPositionMs = programPrefixMs(tracks, index) + Math.max(0, offsetMs);
    this.state.trackDurationMs = trackDurationMs(track);

    try {
      const resolved = await this.resolveTrack(track, options.forceResolve === true);
      if (token !== this.token) return;
      this.audio.src = resolved.url;
      this.audio.load();
      await this.waitForLoaded(token);
      if (token !== this.token) return;
      this.state.qualityLabel = resolved.qualityLabel;
      const actualDurationMs = Number.isFinite(this.audio.duration) && this.audio.duration > 0
        ? this.audio.duration * 1000
        : trackDurationMs(track);
      this.state.trackDurationMs = actualDurationMs;
      const seekMs = Math.max(0, Math.min(offsetMs, Math.max(0, actualDurationMs - 80)));
      this.audio.currentTime = seekMs / 1000;
      this.state.trackPositionMs = seekMs;
      this.state.programPositionMs = programPrefixMs(tracks, index) + seekMs;
      this.state.buffering = false;
      this.runtimeRetryUsed = options.runtimeRetryUsed === true;
      this.emit('loaded');
      this.emit('track-change');
      if (autoPlay) {
        this.state.status = 'playing';
        try {
          await this.audio.play();
        } catch {
          if (token !== this.token) return;
          this.state.status = 'paused';
          this.emit('needs-gesture');
          return;
        }
        if (token !== this.token) return;
      } else {
        this.state.status = 'paused';
      }
      void this.prefetchNext();
    } catch (error) {
      if (token !== this.token) return;
      this.state.buffering = false;
      if (options.allowLoadRetry !== false) {
        await this.loadTrackAt(index, offsetMs, autoPlay, {
          forceResolve: true,
          allowLoadRetry: false,
          runtimeRetryUsed: true,
        });
        return;
      }
      this.state.status = 'error';
      this.state.error = errorMessage(error);
      this.state.scanDirection = 0;
      this.emit('error');
    }
  }

  private async resolveTrack(track: Track, forceResolve: boolean): Promise<ResolvedTrack> {
    const quality = this.getQuality();
    const key = `${track.id}:${quality}`;
    const cached = this.resolveCache.get(key);
    if (!forceResolve && cached && Date.now() - cached.at < RESOLVE_CACHE_TTL_MS) {
      return cached;
    }
    const resolution = await this.bridge.resolveAudio({
      bvid: track.bvid,
      cid: track.cid,
      quality,
    });
    const entry: ResolvedTrack = {
      url: resolution.url,
      qualityLabel: resolution.quality,
      at: Date.now(),
    };
    this.resolveCache.set(key, entry);
    return entry;
  }

  private waitForLoaded(token: number): Promise<void> {
    return new Promise<void>((resolve, reject) => {
      const audio = this.audio;
      let settled = false;
      const finish = (error?: Error) => {
        if (settled) return;
        settled = true;
        clearTimeout(timeout);
        audio.removeEventListener('loadedmetadata', onMetadata);
        audio.removeEventListener('error', onError);
        if (token !== this.token) {
          reject(new Error('播放已被新的操作取代。'));
          return;
        }
        if (error) reject(error);
        else resolve();
      };
      const onMetadata = () => finish();
      const onError = () => finish(new Error('这段音频暂时无法读取，可能是音源失效。'));
      const timeout = window.setTimeout(
        () => finish(new Error('音频加载超时，请检查网络后重试。')),
        20_000,
      );
      audio.addEventListener('loadedmetadata', onMetadata, { once: true });
      audio.addEventListener('error', onError, { once: true });
    });
  }

  private prefetchNext(): void {
    const tracks = this.tracks();
    const next = tracks[this.state.trackIndex + 1];
    if (!next) return;
    const quality = this.getQuality();
    const key = `${next.id}:${quality}`;
    const cached = this.resolveCache.get(key);
    if (cached && Date.now() - cached.at < RESOLVE_CACHE_TTL_MS) return;
    void this.resolveTrack(next, false).catch(() => undefined);
  }

  private syncFromAudio(): void {
    if (this.state.status !== 'playing' && this.state.status !== 'paused') return;
    const position = this.audio.currentTime * 1000;
    if (!Number.isFinite(position)) return;
    this.state.trackPositionMs = Math.max(0, position);
    if (Number.isFinite(this.audio.duration) && this.audio.duration > 0) {
      this.state.trackDurationMs = this.audio.duration * 1000;
    }
    this.state.programPositionMs =
      programPrefixMs(this.tracks(), this.state.trackIndex) + this.state.trackPositionMs;
  }

  private handleTrackEnded(): void {
    if (this.state.status !== 'playing') return;
    const tracks = this.tracks();
    const nextIndex = this.state.trackIndex + 1;
    if (nextIndex < tracks.length) {
      void this.loadTrackAt(nextIndex, 0, true);
    } else {
      this.markEnded();
    }
  }

  private markEnded(): void {
    this.audio.pause();
    const tracks = this.tracks();
    this.state.status = 'ended';
    this.state.scanDirection = 0;
    this.state.buffering = false;
    this.state.programPositionMs = this.state.programDurationMs;
    const lastIndex = Math.max(0, tracks.length - 1);
    this.state.trackIndex = lastIndex;
    this.state.trackDurationMs = trackDurationMs(tracks[lastIndex]);
    this.state.trackPositionMs = this.state.trackDurationMs;
    this.emit('ended');
  }

  private handleMediaError(): void {
    if (
      !this.state.release ||
      this.state.status === 'loading' ||
      this.state.status === 'idle' ||
      this.state.status === 'error' ||
      this.state.status === 'scanning'
    ) {
      return;
    }
    if (!this.runtimeRetryUsed) {
      const wasPlaying = this.state.status === 'playing';
      this.runtimeRetryUsed = true;
      void this.loadTrackAt(this.state.trackIndex, this.state.trackPositionMs, wasPlaying, {
        forceResolve: true,
        allowLoadRetry: false,
        runtimeRetryUsed: true,
      });
      return;
    }
    this.state.status = 'error';
    this.state.error = '音频流已失效，或网络暂时不可用。可以重试，或换一张唱片。';
    this.state.buffering = false;
    this.emit('error');
  }

  private cancelScan(keepDirection: boolean): void {
    this.clearScanTimer();
    this.resumeAfterScan = false;
    if (!keepDirection) this.state.scanDirection = 0;
  }

  private clearScanTimer(): void {
    if (this.scanTimer !== null) {
      window.clearInterval(this.scanTimer);
      this.scanTimer = null;
    }
  }
}

export function buildDeckModel(state: EngineState): DeckModel {
  const release = state.release;
  const track = release?.tracks[state.trackIndex] ?? null;
  return {
    release,
    track,
    trackIndex: state.trackIndex,
    trackCount: release?.tracks.length ?? 0,
    status: state.status,
    trackPositionMs: state.trackPositionMs,
    trackDurationMs: state.trackDurationMs,
    programPositionMs: state.programPositionMs,
    programDurationMs: state.programDurationMs,
    scanDirection: state.scanDirection,
    error: state.error,
    volume: state.volume,
    buffering: state.buffering,
    qualityLabel: state.qualityLabel,
  };
}
