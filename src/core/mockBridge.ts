import type { AppBridge } from './bridge';
import type {
  AudioQuality,
  AudioResolution,
  Bootstrap,
  ImportOutcome,
  PetWindowMode,
  Release,
  Settings,
  Track,
} from './types';
import { DEFAULT_SETTINGS } from './types';

/**
 * A browser-only preview bridge. It keeps the visual layer alive in Vite and
 * screenshot tooling without pretending to be the real Bilibili backend. The
 * Tauri app always uses tauriBridge; nothing here touches the network.
 */

const STORAGE_KEY = 'spindle.mock.v1';
const mockRegions: Record<PetWindowMode, { width: number; height: number }> = {
  pet: { width: 400, height: 240 },
  shelf: { width: 660, height: 270 },
  workspace: { width: 760, height: 660 },
};
const mockCursor = { x: 0, y: 0, inside: false };
if (typeof window !== 'undefined') {
  const track = (event: PointerEvent): void => {
    mockCursor.x = event.clientX;
    mockCursor.y = event.clientY;
    mockCursor.inside = true;
  };
  window.addEventListener('pointermove', track, { passive: true });
  window.addEventListener('pointerdown', track, { passive: true });
  window.addEventListener('pointerleave', () => {
    mockCursor.inside = false;
  });
}
const demoTracks: Record<string, string> = {
  tr_mock_a1: '/demo/mock-side-a-1.wav',
  tr_mock_a2: '/demo/mock-side-a-2.wav',
  tr_mock_b1: '/demo/mock-side-b-1.wav',
  tr_mock_c1: '/demo/mock-side-a-2.wav',
  tr_mock_d1: '/demo/mock-side-b-1.wav',
  tr_preview_1: '/demo/mock-side-a-1.wav',
  tr_preview_2: '/demo/mock-side-a-2.wav',
  tr_preview_3: '/demo/mock-side-b-1.wav',
};

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function demoLibrary(): Release[] {
  const now = Date.now();
  const base = { coverRemote: null, bvid: 'BVDEMO000001', createdAt: now, updatedAt: now };
  return [
    {
      ...base,
      id: 'rel_mock_night_drive',
      title: 'Night Drive',
      artist: 'Spindle Sessions',
      kind: 'album',
      coverUrl: '/demo/cover-tape.png',
      tracks: [
        { id: 'tr_mock_a1', title: 'Night Drive', bvid: 'BVDEMO000001', cid: 1, page: 1, durationSec: 26 },
        { id: 'tr_mock_a2', title: 'Rearview', bvid: 'BVDEMO000001', cid: 2, page: 2, durationSec: 22 },
        { id: 'tr_mock_b1', title: 'Last Exit', bvid: 'BVDEMO000001', cid: 3, page: 3, durationSec: 24 },
      ],
    },
    {
      ...base,
      id: 'rel_mock_small_hours',
      title: 'Small Hours',
      artist: 'The Blue Tapes',
      kind: 'album',
      coverUrl: '/demo/cover-cd.png',
      tracks: [
        { id: 'tr_mock_c1', title: 'Small Hours', bvid: 'BVDEMO000002', cid: 1, page: 1, durationSec: 22 },
        { id: 'tr_mock_c2', title: 'Streetlight', bvid: 'BVDEMO000002', cid: 2, page: 2, durationSec: 26 },
      ],
    },
    {
      ...base,
      id: 'rel_mock_low_tide',
      title: 'Low Tide',
      artist: 'Harbour Radio',
      kind: 'single',
      coverUrl: '/demo/cover-vinyl.png',
      tracks: [
        { id: 'tr_mock_d1', title: 'Low Tide', bvid: 'BVDEMO000003', cid: 1, page: 1, durationSec: 24 },
      ],
    },
  ];
}

interface MockStore {
  releases: Release[];
  settings: Settings;
}

function defaultStore(): MockStore {
  return {
    releases: demoLibrary(),
    settings: {
      ...DEFAULT_SETTINGS,
      skinByFamily: { ...DEFAULT_SETTINGS.skinByFamily },
    },
  };
}

function loadStore(): MockStore {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return defaultStore();
    const parsed = JSON.parse(raw) as Partial<MockStore>;
    if (!parsed.releases || !parsed.settings) return defaultStore();
    return {
      releases: parsed.releases,
      settings: {
        ...defaultStore().settings,
        ...parsed.settings,
        skinByFamily: {
          ...defaultStore().settings.skinByFamily,
          ...(parsed.settings.skinByFamily ?? {}),
        },
      },
    };
  } catch {
    return defaultStore();
  }
}

let store: MockStore = defaultStore();
let clickThrough = false;

function persist(): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(store));
  } catch {
    // Preview only: ignore quota/private mode failures.
  }
}

function nextId(prefix: string): string {
  if (typeof crypto !== 'undefined' && 'randomUUID' in crypto) {
    return `${prefix}_${crypto.randomUUID().replaceAll('-', '')}`;
  }
  return `${prefix}_${Math.random().toString(36).slice(2)}${Date.now().toString(36)}`;
}

function previewTracks(bvid: string, count = 1): Track[] {
  return Array.from({ length: Math.max(1, count) }, (_, index) => ({
    id: `tr_preview_${index + 1}_${bvid.slice(-4)}`,
    title: index === 0 ? `预览音轨 · ${bvid}` : `预览音轨 ${index + 1}`,
    bvid,
    cid: index + 1,
    page: index + 1,
    durationSec: [26, 22, 24][index % 3],
  }));
}

function requireRelease(id: string): Release {
  const release = store.releases.find((item) => item.id === id);
  if (!release) throw new Error('找不到要修改的唱片。');
  return release;
}

export const mockBridge: AppBridge = {
  async bootstrap(): Promise<Bootstrap> {
    store = loadStore();
    return {
      library: { releases: clone(store.releases) },
      settings: clone(store.settings),
      proxyBaseUrl: window.location.origin,
      version: '0.3.0',
      clickThrough,
    };
  },

  async importBv(bvid: string): Promise<ImportOutcome> {
    const value = bvid.trim();
    if (!value) throw new Error('请输入 BV 号或 B 站视频链接。');
    const now = Date.now();
    const release: Release = {
      id: nextId('rel'),
      title: `预览唱片 · ${value}`,
      artist: '浏览器预览',
      kind: 'single',
      coverUrl: '/demo/cover-tape.png',
      coverRemote: null,
      bvid: value,
      tracks: previewTracks(value, 1),
      createdAt: now,
      updatedAt: now,
    };
    store.releases.unshift(release);
    persist();
    return { release: clone(release), duplicate: false, addedTracks: release.tracks.length };
  },

  async importBvInto(releaseId: string, bvid: string): Promise<ImportOutcome> {
    const release = requireRelease(releaseId);
    const tracks = previewTracks(bvid.trim() || 'BVDEMO000010', 1).map((track) => ({
      ...track,
      id: nextId('tr'),
    }));
    release.tracks.push(...tracks);
    release.updatedAt = Date.now();
    if (release.kind !== 'custom') release.kind = 'album';
    persist();
    return { release: clone(release), duplicate: false, addedTracks: tracks.length };
  },

  async createRelease(title: string, artist: string): Promise<Release> {
    const now = Date.now();
    const release: Release = {
      id: nextId('rel'),
      title: title.trim() || '未命名唱片',
      artist: artist.trim() || '未知作者',
      kind: 'custom',
      coverUrl: '',
      coverRemote: null,
      bvid: null,
      tracks: [],
      createdAt: now,
      updatedAt: now,
    };
    store.releases.unshift(release);
    persist();
    return clone(release);
  },

  async updateRelease(releaseId: string, patch: { title?: string; artist?: string }): Promise<Release> {
    const release = requireRelease(releaseId);
    if (patch.title !== undefined) {
      if (!patch.title.trim()) throw new Error('唱片标题不能为空。');
      release.title = patch.title.trim();
    }
    if (patch.artist !== undefined) {
      release.artist = patch.artist.trim() || '未知作者';
    }
    release.updatedAt = Date.now();
    persist();
    return clone(release);
  },

  async deleteRelease(releaseId: string): Promise<void> {
    store.releases = store.releases.filter((release) => release.id !== releaseId);
    persist();
  },

  async removeTrack(releaseId: string, trackId: string): Promise<Release> {
    const release = requireRelease(releaseId);
    release.tracks = release.tracks.filter((track) => track.id !== trackId);
    release.updatedAt = Date.now();
    persist();
    return clone(release);
  },

  async reorderTracks(releaseId: string, trackIds: string[]): Promise<Release> {
    const release = requireRelease(releaseId);
    if (trackIds.length !== release.tracks.length) throw new Error('排序列表与曲目数量不一致。');
    const next = trackIds.map((id) => {
      const track = release.tracks.find((item) => item.id === id);
      if (!track) throw new Error('排序列表包含不存在的曲目。');
      return track;
    });
    release.tracks = next;
    release.updatedAt = Date.now();
    persist();
    return clone(release);
  },

  async resolveAudio(input: { bvid: string; cid: number; quality: AudioQuality }): Promise<AudioResolution> {
    const track = store.releases
      .flatMap((release) => release.tracks)
      .find((item) => item.bvid === input.bvid && item.cid === input.cid);
    let url = track ? demoTracks[track.id] : undefined;
    if (!url) {
      const choices = ['/demo/mock-side-a-1.wav', '/demo/mock-side-a-2.wav', '/demo/mock-side-b-1.wav'];
      url = choices[Math.abs(input.cid - 1) % choices.length];
    }
    return { url, audioId: 30280, quality: 'PREVIEW' };
  },

  async saveSettings(settings: Settings): Promise<Settings> {
    store.settings = clone(settings);
    persist();
    return clone(store.settings);
  },

  async setAlwaysOnTop(): Promise<void> {
    // Browser preview has no desktop window.
  },

  async setClickThrough(enabled: boolean): Promise<boolean> {
    clickThrough = enabled;
    return clickThrough;
  },

  async getClickThrough(): Promise<boolean> {
    return clickThrough;
  },

  async showWindow(): Promise<void> {},
  async hideWindow(): Promise<void> {},
  async quitApp(): Promise<void> {},
  async startDrag(): Promise<void> {},

  async setPetWindowMode(mode: PetWindowMode): Promise<void> {
    // Preview tooling sets the browser viewport itself; remember the mode for tests.
    document.documentElement.dataset.spindleWindowMode = mode;
  },

  async isCursorInsideWindow(mode: PetWindowMode): Promise<boolean> {
    const region = mockRegions[mode];
    return (
      mockCursor.inside &&
      mockCursor.x >= 0 &&
      mockCursor.x <= region.width &&
      mockCursor.y >= 0 &&
      mockCursor.y <= region.height
    );
  },
};
