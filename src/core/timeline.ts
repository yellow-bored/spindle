import type { Track } from './types';

export interface ProgramLocation {
  index: number;
  offsetMs: number;
}

export function trackDurationMs(track: Track | undefined | null): number {
  if (!track) return 0;
  return Math.max(0, Math.round(track.durationSec * 1000));
}

export function programDurationMs(tracks: Track[]): number {
  return tracks.reduce((total, track) => total + trackDurationMs(track), 0);
}

export function programPrefixMs(tracks: Track[], index: number): number {
  let total = 0;
  for (let i = 0; i < Math.min(index, tracks.length); i += 1) {
    total += trackDurationMs(tracks[i]);
  }
  return total;
}

/** Map a flattened program position onto a track and an in-track offset. */
export function locateProgramPosition(tracks: Track[], positionMs: number): ProgramLocation {
  if (tracks.length === 0) return { index: 0, offsetMs: 0 };
  const total = programDurationMs(tracks);
  let remaining = Math.max(0, Math.min(positionMs, total));
  for (let index = 0; index < tracks.length; index += 1) {
    const duration = trackDurationMs(tracks[index]);
    const isLast = index === tracks.length - 1;
    if (remaining < duration || isLast) {
      return { index, offsetMs: Math.min(remaining, duration) };
    }
    remaining -= duration;
  }
  return { index: tracks.length - 1, offsetMs: trackDurationMs(tracks[tracks.length - 1]) };
}
