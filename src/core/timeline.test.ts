import { describe, expect, it } from 'vitest';
import { locateProgramPosition, programDurationMs, programPrefixMs } from './timeline';
import type { Track } from './types';

const tracks: Track[] = [
  {
    id: 'a',
    title: 'A',
    bvid: 'BV0000000001',
    cid: 1,
    durationSec: 10,
  },
  {
    id: 'b',
    title: 'B',
    bvid: 'BV0000000001',
    cid: 2,
    durationSec: 20,
  },
];

describe('program timeline', () => {
  it('sums track durations', () => {
    expect(programDurationMs(tracks)).toBe(30_000);
    expect(programPrefixMs(tracks, 1)).toBe(10_000);
    expect(programPrefixMs(tracks, 99)).toBe(30_000);
  });

  it('locates positions across track boundaries', () => {
    expect(locateProgramPosition(tracks, 0)).toEqual({ index: 0, offsetMs: 0 });
    expect(locateProgramPosition(tracks, 9_999)).toEqual({ index: 0, offsetMs: 9_999 });
    expect(locateProgramPosition(tracks, 10_000)).toEqual({ index: 1, offsetMs: 0 });
    expect(locateProgramPosition(tracks, 25_000)).toEqual({ index: 1, offsetMs: 15_000 });
    expect(locateProgramPosition(tracks, 99_000)).toEqual({ index: 1, offsetMs: 20_000 });
    expect(locateProgramPosition(tracks, -5)).toEqual({ index: 0, offsetMs: 0 });
  });
});
