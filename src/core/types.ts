export type FormFamily = 'cassette' | 'cd' | 'vinyl';

/** Transparent pet window sizes; the host window resizes only while needed. */
export type PetWindowMode = 'pet' | 'shelf' | 'workspace';

export type AudioQuality = 'highest' | '192k' | '132k' | '64k';

export type ReleaseKind = 'single' | 'album' | 'concert' | 'custom';

export interface Track {
  id: string;
  title: string;
  bvid: string;
  cid: number;
  page?: number | null;
  durationSec: number;
}

export interface Release {
  id: string;
  title: string;
  artist: string;
  kind: ReleaseKind | string;
  coverUrl: string;
  coverRemote?: string | null;
  bvid?: string | null;
  tracks: Track[];
  createdAt: number;
  updatedAt: number;
}

export interface LibraryView {
  releases: Release[];
}

export interface Settings {
  activeFamily: FormFamily;
  skinByFamily: Record<FormFamily, string>;
  volume: number;
  quality: AudioQuality;
  alwaysOnTop: boolean;
  autoPlayOnDrop: boolean;
  uiSounds: boolean;
}

export interface Bootstrap {
  library: LibraryView;
  settings: Settings;
  proxyBaseUrl: string;
  version: string;
  clickThrough: boolean;
}

export interface ImportOutcome {
  release: Release;
  duplicate: boolean;
  addedTracks: number;
}

export interface AudioResolution {
  url: string;
  audioId: number;
  quality: string;
}

export type EngineStatus =
  | 'idle'
  | 'loading'
  | 'paused'
  | 'playing'
  | 'scanning'
  | 'ended'
  | 'error';

export type ScanDirection = -1 | 0 | 1;

export interface DeckModel {
  release: Release | null;
  track: Track | null;
  trackIndex: number;
  trackCount: number;
  status: EngineStatus;
  /** Position inside the current track. */
  trackPositionMs: number;
  trackDurationMs: number;
  /** Position in the flattened release program. */
  programPositionMs: number;
  programDurationMs: number;
  scanDirection: ScanDirection;
  error: string | null;
  volume: number;
  buffering: boolean;
  qualityLabel: string;
}

export type PlayerEvent =
  | 'loaded'
  | 'track-change'
  | 'play'
  | 'pause'
  | 'scan-start'
  | 'scan-end'
  | 'ended'
  | 'eject'
  | 'error'
  | 'needs-gesture';

export const DEFAULT_SETTINGS: Settings = {
  activeFamily: 'cassette',
  skinByFamily: {
    cassette: 'classic-cassette',
    cd: 'classic-cd',
    vinyl: 'classic-turntable',
  },
  volume: 0.8,
  quality: 'highest',
  alwaysOnTop: true,
  autoPlayOnDrop: false,
  uiSounds: true,
};
