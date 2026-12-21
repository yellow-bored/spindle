export interface CoverPalette {
  background: string;
  accent: string;
  ink: string;
  glow: string;
}

const PALETTES: CoverPalette[] = [
  { background: '#d9552e', accent: '#171310', ink: '#f3e6d1', glow: '#ffb082' },
  { background: '#254056', accent: '#e9d7b4', ink: '#f1e4cd', glow: '#8fb5cf' },
  { background: '#d9c8a7', accent: '#563b2a', ink: '#2e2119', glow: '#fff3dc' },
  { background: '#333a2f', accent: '#d4a84d', ink: '#f1e4c7', glow: '#edcd83' },
  { background: '#6a2f2f', accent: '#efc992', ink: '#f7e7cf', glow: '#ffb88e' },
  { background: '#2f6c68', accent: '#f0d8b0', ink: '#f5e8d1', glow: '#a9ded2' },
  { background: '#e8d7bc', accent: '#c44e2c', ink: '#292019', glow: '#ffc29f' },
  { background: '#23252b', accent: '#c5b9a2', ink: '#efe3cc', glow: '#e2d5bd' },
];

function hashString(input: string): number {
  let hash = 2166136261;
  for (let i = 0; i < input.length; i += 1) {
    hash ^= input.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }
  return hash >>> 0;
}

export function coverPalette(title: string, artist = ''): CoverPalette {
  return PALETTES[hashString(`${title}::${artist}`) % PALETTES.length];
}

export function releaseAccent(title: string, artist = ''): string {
  return coverPalette(title, artist).accent;
}

export function formatTime(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) return '0:00';
  const totalSeconds = Math.floor(ms / 1000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`;
  }
  return `${minutes}:${String(seconds).padStart(2, '0')}`;
}

export function shortDuration(seconds: number): string {
  return formatTime(Math.max(0, seconds) * 1000);
}

export function padNumber(value: number, length = 2): string {
  return String(Math.max(0, Math.floor(value))).padStart(length, '0');
}

export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}
