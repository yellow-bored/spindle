<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import AppIcon from './components/AppIcon.vue';
import CompactShelf from './components/CompactShelf.vue';
import ImportSheet from './components/ImportSheet.vue';
import ReleaseSheet from './components/ReleaseSheet.vue';
import SettingsSheet from './components/SettingsSheet.vue';
import TrackSheet from './components/TrackSheet.vue';
import { errorMessage, isTauriRuntime, type AppBridge } from './core/bridge';
import { mockBridge } from './core/mockBridge';
import { buildDeckModel, PlayerEngine } from './core/player';
import { clamp } from './core/palette';
import { sfx, type SfxName } from './core/sfx';
import { tauriBridge } from './core/tauriBridge';
import type {
  AudioQuality,
  FormFamily,
  ImportOutcome,
  PetWindowMode,
  Release,
  Settings,
} from './core/types';
import { DEFAULT_SETTINGS } from './core/types';
import { findSkin, skinsForFamily } from './skins';
import { FAMILIES } from './skins/types';

type PanelKind = 'import' | 'settings' | 'release' | 'tracks' | null;
type ToastTone = 'info' | 'success' | 'warn' | 'error';
type ImportMode = 'new' | 'add';

interface ToastMessage {
  id: number;
  message: string;
  tone: ToastTone;
}

interface DragState {
  release: Release;
  pointerId: number;
  startX: number;
  startY: number;
  clientX: number;
  clientY: number;
  active: boolean;
  overDeck: boolean;
}

interface WindowDragSession {
  pointerId: number;
  startX: number;
  startY: number;
}

const bridge: AppBridge = isTauriRuntime() ? tauriBridge : mockBridge;

const settings = reactive<Settings>({
  ...DEFAULT_SETTINGS,
  skinByFamily: { ...DEFAULT_SETTINGS.skinByFamily },
});
const releases = ref<Release[]>([]);
const booting = ref(true);
const bootError = ref('');
const version = ref('0.4.2');
const activePanel = ref<PanelKind>(null);
const releasePanelId = ref<string | null>(null);

const importBvid = ref('');
const importMode = ref<ImportMode>('new');
const importBusy = ref(false);
const importError = ref('');
const releaseBusy = ref(false);
const releaseError = ref('');
const releaseAddBusy = ref(false);
const releaseAddError = ref('');

const shelfVisible = ref(false);
const doorOpen = ref(false);
const toasts = ref<ToastMessage[]>([]);
const drag = ref<DragState | null>(null);
let suppressClickUntil = 0;
let suppressShelfClickUntil = 0;
let windowDrag: WindowDragSession | null = null;
let windowDragClickGuard = false;
let hoverReentryRequired = false;
let toastSequence = 0;
const toastTimers = new Map<number, number>();
let shelfOpenTimer: number | null = null;
let shelfCloseTimer: number | null = null;
let shelfCursorTimer: number | null = null;

const player = new PlayerEngine(bridge, {
  getQuality: () => settings.quality,
  volume: settings.volume,
});
const engineState = player.state;
const model = computed(() => buildDeckModel(engineState));
const loadedRelease = computed(() => engineState.release);
const loadedReleaseId = computed(() => engineState.release?.id ?? null);
const activeFamily = computed(() => settings.activeFamily);
const activeSkin = computed(() =>
  findSkin(settings.activeFamily, settings.skinByFamily[settings.activeFamily]),
);
const currentFamily = computed(
  () => FAMILIES.find((family) => family.id === settings.activeFamily) ?? FAMILIES[0],
);
const releasePanel = computed(
  () => releases.value.find((release) => release.id === releasePanelId.value) ?? null,
);
const releaseIsLoaded = computed(
  () => Boolean(releasePanel.value && engineState.release?.id === releasePanel.value.id),
);
const needsDoor = computed(() => activeFamily.value !== 'vinyl');
const shelfHasError = computed(() => engineState.status === 'error');
const canEjectVinyl = computed(
  () => activeFamily.value === 'vinyl' && Boolean(engineState.release),
);
const dragActive = computed(() => Boolean(drag.value?.active));
const canDropIntoDeck = computed(() => activeFamily.value === 'vinyl' || doorOpen.value);
const dropActive = computed(
  () => Boolean(drag.value?.active && drag.value.overDeck && canDropIntoDeck.value),
);
const layoutMode = computed<PetWindowMode>(() =>
  activePanel.value ? 'workspace' : shelfVisible.value ? 'shelf' : 'pet',
);
// Key only by hardware identity. Keying on the loaded release remounted the
// deck at the exact moment its door opened, skipping the hinge animation and
// making the whole machine pop. Skin-local state follows model changes itself.
const deckKey = computed(() => activeSkin.value.id);

let settingsSaveTimer: number | null = null;
let settingsSaveSeq = 0;
let motorActive = false;
let requestedWindowMode: PetWindowMode | null = null;
let windowModeQueue: Promise<void> = Promise.resolve();
let stopPlayerEvents: (() => void) | null = null;

function cloneSettings(source: Settings): Settings {
  return { ...source, skinByFamily: { ...source.skinByFamily } };
}

function normalizeSettings(raw: Partial<Settings> | null | undefined): Settings {
  const base = DEFAULT_SETTINGS;
  const input = raw ?? {};
  const familyIds: FormFamily[] = ['cassette', 'cd', 'vinyl'];
  const visibleFamilies: FormFamily[] = ['cassette', 'cd'];
  const storedSkins: Partial<Record<FormFamily, string>> = input.skinByFamily ?? {};
  const requestedActive =
    input.activeFamily && visibleFamilies.includes(input.activeFamily)
      ? input.activeFamily
      : base.activeFamily;
  const legacyActive =
    Boolean(storedSkins[requestedActive]) &&
    !skinsForFamily(requestedActive).some((skin) => skin.id === storedSkins[requestedActive]);
  // v0.1.0 used invented skins. If the saved active model is gone, start on the
  // classic tape player so the pet opens in its new default environment.
  const active: FormFamily = legacyActive ? 'cassette' : requestedActive;
  const skinByFamily: Record<FormFamily, string> = { ...base.skinByFamily };
  for (const family of familyIds) {
    skinByFamily[family] = findSkin(family, storedSkins[family]).id;
  }
  const rawQuality = input.quality;
  const quality: AudioQuality =
    rawQuality === '192k' || rawQuality === '132k' || rawQuality === '64k' || rawQuality === 'highest'
      ? rawQuality
      : base.quality;
  return {
    activeFamily: active,
    skinByFamily,
    volume: clamp(Number(input.volume ?? base.volume), 0, 1),
    quality,
    alwaysOnTop: input.alwaysOnTop ?? base.alwaysOnTop,
    // Playback is always started by a physical gesture in the new pet flow.
    autoPlayOnDrop: false,
    uiSounds: input.uiSounds ?? base.uiSounds,
  };
}

function applySettings(next: Settings): void {
  const normalized = normalizeSettings(next);
  settings.activeFamily = normalized.activeFamily;
  settings.skinByFamily = { ...normalized.skinByFamily };
  settings.volume = normalized.volume;
  settings.quality = normalized.quality;
  settings.alwaysOnTop = normalized.alwaysOnTop;
  settings.autoPlayOnDrop = normalized.autoPlayOnDrop;
  settings.uiSounds = normalized.uiSounds;
}

function handleBootstrapSettings(raw: Settings): void {
  const normalized = normalizeSettings(raw);
  const changed = JSON.stringify(normalized) !== JSON.stringify(raw);
  applySettings(normalized);
  if (changed) {
    void bridge.saveSettings(cloneSettings(settings)).catch(() => undefined);
  }
}

function scheduleSettingsSave(): void {
  if (settingsSaveTimer !== null) window.clearTimeout(settingsSaveTimer);
  const seq = ++settingsSaveSeq;
  settingsSaveTimer = window.setTimeout(async () => {
    settingsSaveTimer = null;
    try {
      await bridge.saveSettings(cloneSettings(settings));
    } catch (error) {
      if (seq === settingsSaveSeq) {
        showToast(`设置保存失败：${errorMessage(error)}`, 'error');
      }
    }
  }, 180);
}

function flushSettingsSave(): void {
  if (settingsSaveTimer !== null) {
    window.clearTimeout(settingsSaveTimer);
    settingsSaveTimer = null;
    void bridge.saveSettings(cloneSettings(settings)).catch((error) => {
      showToast(`设置保存失败：${errorMessage(error)}`, 'error');
    });
  }
}

function applySettingsPatch(patch: Partial<Settings>): void {
  if (patch.skinByFamily) {
    settings.skinByFamily = { ...settings.skinByFamily, ...patch.skinByFamily };
  }
  if (patch.activeFamily !== undefined) settings.activeFamily = patch.activeFamily;
  if (patch.volume !== undefined) settings.volume = clamp(patch.volume, 0, 1);
  if (patch.quality !== undefined) settings.quality = patch.quality;
  if (patch.alwaysOnTop !== undefined) settings.alwaysOnTop = patch.alwaysOnTop;
  if (patch.uiSounds !== undefined) settings.uiSounds = patch.uiSounds;
  settings.autoPlayOnDrop = false;
  scheduleSettingsSave();
}

function requestWindowMode(mode: PetWindowMode): void {
  if (requestedWindowMode === mode) return;
  requestedWindowMode = mode;
  windowModeQueue = windowModeQueue
    .then(() => bridge.setPetWindowMode(mode))
    .catch((error) => {
      if (requestedWindowMode === mode) requestedWindowMode = null;
      if (!booting.value) showToast(`窗口尺寸切换失败：${errorMessage(error)}`, 'error');
    });
}

async function settleWindowMode(mode: PetWindowMode): Promise<void> {
  requestWindowMode(mode);
  await windowModeQueue;
}

function showToast(message: string, tone: ToastTone = 'info'): void {
  const id = ++toastSequence;
  toasts.value.push({ id, message, tone });
  if (toasts.value.length > 3) {
    const removed = toasts.value.shift();
    if (removed) clearToastTimer(removed.id);
  }
  const timer = window.setTimeout(() => {
    clearToastTimer(id);
    toasts.value = toasts.value.filter((toast) => toast.id !== id);
  }, tone === 'error' ? 6000 : 4300);
  toastTimers.set(id, timer);
}

function clearToastTimer(id: number): void {
  const timer = toastTimers.get(id);
  if (timer !== undefined) {
    window.clearTimeout(timer);
    toastTimers.delete(id);
  }
}

/* ------------------------------------------------------------------ */
/* Shelf visibility: hidden until hover / click, gone when pointer leaves
/* ------------------------------------------------------------------ */

function clearShelfTimers(): void {
  if (shelfOpenTimer !== null) {
    window.clearTimeout(shelfOpenTimer);
    shelfOpenTimer = null;
  }
  if (shelfCloseTimer !== null) {
    window.clearTimeout(shelfCloseTimer);
    shelfCloseTimer = null;
  }
}

function stopShelfCursorPoll(): void {
  if (shelfCursorTimer !== null) {
    window.clearInterval(shelfCursorTimer);
    shelfCursorTimer = null;
  }
}

function startShelfCursorPoll(): void {
  if (shelfCursorTimer !== null) return;
  // The visible window is shaped with a Win32 region. WebView2 does not always
  // deliver pointerenter/pointerleave when the OS cursor crosses those region
  // edges, so drive both hover-in and hover-out from the real cursor position.
  shelfCursorTimer = window.setInterval(async () => {
    if (booting.value || activePanel.value || drag.value?.active) return;
    try {
      if (shelfVisible.value) {
        const inside = await bridge.isCursorInsideWindow('shelf');
        if (inside) {
          clearShelfCloseTimer();
        } else {
          scheduleShelfClose();
        }
      } else {
        const inside = await bridge.isCursorInsideWindow('pet');
        if (inside) {
          clearShelfCloseTimer();
          if (!hoverReentryRequired) armShelfOpen();
        } else {
          hoverReentryRequired = false;
          clearShelfOpenTimer();
        }
      }
    } catch {
      // pointerenter/leave remain the primary path; polling is a safety net.
    }
  }, 220);
}

function openShelf(): void {
  if (activePanel.value) return;
  clearShelfTimers();
  shelfVisible.value = true;
}

function closeShelf(): void {
  clearShelfTimers();
  if (!activePanel.value) shelfVisible.value = false;
}

function clearShelfOpenTimer(): void {
  if (shelfOpenTimer !== null) {
    window.clearTimeout(shelfOpenTimer);
    shelfOpenTimer = null;
  }
}

function clearShelfCloseTimer(): void {
  if (shelfCloseTimer !== null) {
    window.clearTimeout(shelfCloseTimer);
    shelfCloseTimer = null;
  }
}

function armShelfOpen(): void {
  if (activePanel.value || shelfVisible.value || shelfOpenTimer !== null) return;
  shelfOpenTimer = window.setTimeout(() => {
    shelfOpenTimer = null;
    if (!activePanel.value && !shelfVisible.value && !drag.value?.active) {
      shelfVisible.value = true;
    }
  }, 480);
}

function scheduleShelfClose(): void {
  if (shelfCloseTimer !== null) return;
  shelfCloseTimer = window.setTimeout(() => {
    shelfCloseTimer = null;
    if (!activePanel.value && !drag.value?.active) shelfVisible.value = false;
  }, 300);
}

function onPetEnter(): void {
  clearShelfCloseTimer();
  if (!hoverReentryRequired) armShelfOpen();
}

function onPetLeave(): void {
  hoverReentryRequired = false;
  clearShelfOpenTimer();
  if (!shelfVisible.value || activePanel.value) return;
  if (drag.value?.active) return;
  scheduleShelfClose();
}

function onDeckClick(event: MouseEvent): void {
  if (activePanel.value) return;
  const now = performance.now();
  if (now < suppressClickUntil || now < suppressShelfClickUntil) return;
  const target = event.target as Element | null;
  if (!target) return;
  if (
    target.closest(
      'button, [role="button"], [role="slider"], [role="switch"], input, [data-no-shelf-open]',
    )
  ) {
    return;
  }
  openShelf();
}

/* ------------------------------------------------------------------ */
/* Window presentation
/* ------------------------------------------------------------------ */

function dragWindow(): void {
  void bridge.startDrag().catch(() => undefined);
}

/* Dragging the machine itself. The whole 400×240 stage is a drag surface:
   press-and-move moves the window, while a plain click still reaches the
   hardware buttons / opens the shelf. This works on the casing, the lid and
   even on keys (a moved pointer cancels the key's click). */
function removeWindowDragListeners(): void {
  window.removeEventListener('pointermove', onWindowDragMove);
  window.removeEventListener('pointerup', onWindowDragEnd);
  window.removeEventListener('pointercancel', onWindowDragEnd);
  window.removeEventListener('blur', onWindowDragEnd);
}

function onDeckPointerDown(event: PointerEvent): void {
  if (
    event.button !== 0 ||
    activePanel.value ||
    drag.value?.active ||
    windowDrag
  ) {
    return;
  }
  windowDrag = {
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
  };
  window.addEventListener('pointermove', onWindowDragMove, { passive: false });
  window.addEventListener('pointerup', onWindowDragEnd);
  window.addEventListener('pointercancel', onWindowDragEnd);
  window.addEventListener('blur', onWindowDragEnd);
}

function onWindowDragMove(event: PointerEvent): void {
  const session = windowDrag;
  if (!session || event.pointerId !== session.pointerId) return;
  if (Math.hypot(event.clientX - session.startX, event.clientY - session.startY) < 6) {
    return;
  }
  windowDrag = null;
  removeWindowDragListeners();
  windowDragClickGuard = true;
  suppressClickUntil = performance.now() + 600;
  // If the shelf was closed, do not let the end of a repositioning drag
  // immediately pop the shelf open just because the cursor is still on the
  // machine. Wait for a fresh enter after the cursor leaves once.
  if (!shelfVisible.value) hoverReentryRequired = true;
  event.preventDefault();
  void bridge.startDrag().catch(() => {
    windowDragClickGuard = false;
  });
}

function onWindowDragEnd(event: Event): void {
  const session = windowDrag;
  if (!session) return;
  if (event instanceof PointerEvent && event.pointerId !== session.pointerId) return;
  windowDrag = null;
  removeWindowDragListeners();
}

function onWindowClickGuard(event: MouseEvent): void {
  if (!windowDragClickGuard) return;
  windowDragClickGuard = false;
  event.preventDefault();
  event.stopImmediatePropagation();
}

/* ------------------------------------------------------------------ */
/* Bootstrap / panels
/* ------------------------------------------------------------------ */

async function bootstrap(): Promise<void> {
  booting.value = true;
  bootError.value = '';
  try {
    const data = await bridge.bootstrap();
    version.value = data.version;
    releases.value = data.library.releases;
    handleBootstrapSettings(data.settings);
    player.setVolume(settings.volume);
    sfx.setEnabled(settings.uiSounds);
    await nextTick();
    booting.value = false;
    await nextTick();
    void bridge.showWindow().catch(() => undefined);
  } catch (error) {
    bootError.value = errorMessage(error);
    booting.value = false;
    void bridge.showWindow().catch(() => undefined);
  }
}

async function retryBootstrap(): Promise<void> {
  await bootstrap();
}

function clearShelfForPanel(): void {
  clearShelfTimers();
  shelfVisible.value = false;
}

function openPanel(kind: Exclude<PanelKind, null>): void {
  clearShelfForPanel();
  activePanel.value = kind;
}

function closePanel(): void {
  activePanel.value = null;
  clearShelfForPanel();
  flushSettingsSave();
}

function openImport(): void {
  importError.value = '';
  importBvid.value = '';
  importMode.value = 'new';
  openPanel('import');
}

function openSettings(): void {
  openPanel('settings');
}

function openRelease(release: Release): void {
  releasePanelId.value = release.id;
  releaseError.value = '';
  releaseAddError.value = '';
  openPanel('release');
}

function openTracks(): void {
  if (!engineState.release) return;
  openPanel('tracks');
}

/* ------------------------------------------------------------------ */
/* Rack operations
/* ------------------------------------------------------------------ */

function upsertRelease(release: Release): void {
  const index = releases.value.findIndex((item) => item.id === release.id);
  if (index >= 0) releases.value[index] = release;
  else releases.value.push(release);
}

async function upsertAndSync(release: Release): Promise<void> {
  upsertRelease(release);
  if (engineState.release?.id === release.id) {
    await player.syncRelease(release);
  }
}

function setFamily(family: FormFamily): void {
  if (family === settings.activeFamily) return;
  applySettingsPatch({ activeFamily: family });
}

function cycleFamily(): void {
  const index = FAMILIES.findIndex((family) => family.id === settings.activeFamily);
  const next = FAMILIES[(index + 1) % FAMILIES.length] ?? FAMILIES[0];
  setFamily(next.id);
}

async function importRelease(): Promise<void> {
  if (importBusy.value) return;
  importBusy.value = true;
  importError.value = '';
  try {
    let outcome: ImportOutcome;
    if (importMode.value === 'add') {
      const target = engineState.release;
      if (!target) throw new Error('当前播放器里没有唱片，不能追加曲目。');
      outcome = await bridge.importBvInto(target.id, importBvid.value);
      if (outcome.addedTracks === 0) {
        importError.value = '这个视频的曲目已经都在这张唱片里了。';
        await upsertAndSync(outcome.release);
        return;
      }
      await upsertAndSync(outcome.release);
      showToast(`已追加 ${outcome.addedTracks} 首曲目到《${outcome.release.title}》。`, 'success');
    } else {
      outcome = await bridge.importBv(importBvid.value);
      upsertRelease(outcome.release);
      if (outcome.duplicate) {
        showToast(`《${outcome.release.title}》已经在这张唱片架上了。`, 'info');
      } else {
        showToast(`《${outcome.release.title}》已上架。打开舱门，把它拖进机器。`, 'success');
      }
    }
    importBvid.value = '';
    closePanel();
  } catch (error) {
    importError.value = errorMessage(error);
  } finally {
    importBusy.value = false;
  }
}

function clearImportError(): void {
  importError.value = '';
}

async function createBlankRelease(): Promise<void> {
  if (importBusy.value) return;
  importBusy.value = true;
  importError.value = '';
  try {
    const blank = await bridge.createRelease('新的自制唱片', '未知作者');
    upsertRelease(blank);
    releasePanelId.value = blank.id;
    releaseError.value = '';
    releaseAddError.value = '';
    activePanel.value = 'release';
    showToast('空白唱片已放上制作台。先给它起个名字，再追加曲目。', 'success');
  } catch (error) {
    importError.value = errorMessage(error);
  } finally {
    importBusy.value = false;
  }
}

async function saveRelease(title: string, artist: string): Promise<void> {
  if (!releasePanel.value || releaseBusy.value) return;
  releaseBusy.value = true;
  releaseError.value = '';
  try {
    const updated = await bridge.updateRelease(releasePanel.value.id, { title, artist });
    await upsertAndSync(updated);
    showToast('唱片信息已保存。', 'success');
  } catch (error) {
    releaseError.value = errorMessage(error);
  } finally {
    releaseBusy.value = false;
  }
}

async function addBvToRelease(bvid: string): Promise<void> {
  if (!releasePanel.value || releaseAddBusy.value) return;
  releaseAddBusy.value = true;
  releaseAddError.value = '';
  try {
    const target = releasePanel.value;
    const outcome = await bridge.importBvInto(target.id, bvid);
    if (outcome.addedTracks === 0) {
      releaseAddError.value = '这个视频的曲目已经都在这张唱片里了。';
      await upsertAndSync(outcome.release);
      return;
    }
    await upsertAndSync(outcome.release);
    showToast(`已追加 ${outcome.addedTracks} 首曲目。`, 'success');
  } catch (error) {
    releaseAddError.value = errorMessage(error);
  } finally {
    releaseAddBusy.value = false;
  }
}

function clearReleaseAddError(): void {
  releaseAddError.value = '';
}

async function removeReleaseTrack(trackId: string): Promise<void> {
  if (!releasePanel.value || releaseBusy.value) return;
  releaseBusy.value = true;
  releaseError.value = '';
  try {
    const updated = await bridge.removeTrack(releasePanel.value.id, trackId);
    await upsertAndSync(updated);
  } catch (error) {
    releaseError.value = errorMessage(error);
  } finally {
    releaseBusy.value = false;
  }
}

async function moveReleaseTrack(trackId: string, direction: 'up' | 'down'): Promise<void> {
  if (!releasePanel.value || releaseBusy.value) return;
  const tracks = [...releasePanel.value.tracks];
  const index = tracks.findIndex((track) => track.id === trackId);
  const targetIndex = direction === 'up' ? index - 1 : index + 1;
  if (index < 0 || targetIndex < 0 || targetIndex >= tracks.length) return;
  const [moved] = tracks.splice(index, 1);
  tracks.splice(targetIndex, 0, moved);
  releaseBusy.value = true;
  releaseError.value = '';
  try {
    const updated = await bridge.reorderTracks(
      releasePanel.value.id,
      tracks.map((track) => track.id),
    );
    await upsertAndSync(updated);
  } catch (error) {
    releaseError.value = errorMessage(error);
  } finally {
    releaseBusy.value = false;
  }
}

async function deleteRelease(): Promise<void> {
  if (!releasePanel.value || releaseBusy.value) return;
  const target = releasePanel.value;
  releaseBusy.value = true;
  releaseError.value = '';
  try {
    if (engineState.release?.id === target.id) {
      await ejectCurrentMedia(true);
    }
    await bridge.deleteRelease(target.id);
    releases.value = releases.value.filter((release) => release.id !== target.id);
    releasePanelId.value = null;
    closePanel();
    showToast(`《${target.title}》已从唱片架上取下。`, 'info');
  } catch (error) {
    releaseError.value = errorMessage(error);
  } finally {
    releaseBusy.value = false;
  }
}

/* ------------------------------------------------------------------ */
/* Playback and physical loading ritual
/* ------------------------------------------------------------------ */

function playSound(name: SfxName): void {
  if (settings.uiSounds) sfx.play(name);
}

function playDropSound(): void {
  const sounds: Record<FormFamily, SfxName> = {
    cassette: 'insert',
    cd: 'servo',
    vinyl: 'clunk',
  };
  playSound(sounds[settings.activeFamily]);
}

async function ejectCurrentMedia(withSound = true): Promise<void> {
  if (!engineState.release) return;
  if (withSound) playSound(activeFamily.value === 'cassette' ? 'eject' : 'clunk');
  await player.eject();
}

function onToggleDoor(): void {
  if (!needsDoor.value) return;
  if (doorOpen.value) {
    doorOpen.value = false;
    playSound('clunk');
    return;
  }
  // Opening the compartment lifts the media out. Playback must be started
  // again through the PLAY key after the next tape/CD has been inserted.
  player.pause();
  if (engineState.release) void player.eject();
  doorOpen.value = true;
  openShelf();
  playSound(activeFamily.value === 'cassette' ? 'eject' : 'clunk');
}

async function insertReleaseIntoDeck(release: Release): Promise<void> {
  if (needsDoor.value && !doorOpen.value) {
    openShelf();
    showToast(
      activeFamily.value === 'cassette'
        ? '先打开带舱，再把磁带放进去。'
        : '先掀开上盖，再把光盘放进去。',
      'info',
    );
    return;
  }
  playDropSound();
  await player.loadRelease(release, { autoPlay: false });
}

function togglePlayback(): void {
  if (!engineState.release) return;
  if (needsDoor.value && doorOpen.value) return;
  void player.togglePlay();
}

function pausePlayback(): void {
  player.pause();
}

function scanStart(direction: -1 | 1): void {
  if (needsDoor.value && doorOpen.value) return;
  player.scanStart(direction);
}

function scanEnd(): void {
  player.scanEnd();
}

function nextTrack(): void {
  if (needsDoor.value && doorOpen.value) return;
  void player.next();
}

function previousTrack(): void {
  if (needsDoor.value && doorOpen.value) return;
  void player.previous();
}

function jumpToTrack(index: number): void {
  void player.jumpToTrack(index);
  closePanel();
}

async function retryPlayer(): Promise<void> {
  if (!engineState.release) return;
  if (needsDoor.value && doorOpen.value) return;
  await player.togglePlay();
}

function onNeedleLift(): void {
  suppressShelfClickUntil = performance.now() + 500;
  player.pause();
}

function onNeedleDrop(progress: number): void {
  suppressShelfClickUntil = performance.now() + 500;
  if (!engineState.release) return;
  if (engineState.status === 'loading') {
    showToast('唱片还在读取，稍等一下再落针。', 'info');
    return;
  }
  playSound('needle');
  void player.cueToProgram(progress, true);
}

/* ------------------------------------------------------------------ */
/* Rack drag and drop
/* ------------------------------------------------------------------ */

function onRackItemPointerDown(release: Release, event: PointerEvent): void {
  if (event.button !== 0 || drag.value) return;
  drag.value = {
    release,
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
    clientX: event.clientX,
    clientY: event.clientY,
    active: false,
    overDeck: false,
  };
}

function onRackItemOpen(release: Release): void {
  if (performance.now() < suppressClickUntil) return;
  openRelease(release);
}

function isOverDeck(x: number, y: number): boolean {
  const element = document.elementFromPoint(x, y);
  return Boolean(element?.closest('[data-drop-zone="deck"]'));
}

function scheduleShelfCloseAfterDrag(clientX: number, clientY: number): void {
  const inside = Boolean(
    document.elementFromPoint(clientX, clientY)?.closest('.pet-shell'),
  );
  if (inside) return;
  if (shelfVisible.value && !activePanel.value) scheduleShelfClose();
}

function onWindowPointerMove(event: PointerEvent): void {
  const session = drag.value;
  if (!session || session.pointerId !== event.pointerId) return;
  session.clientX = event.clientX;
  session.clientY = event.clientY;
  if (!session.active) {
    const distance = Math.hypot(event.clientX - session.startX, event.clientY - session.startY);
    if (distance < 7) return;
    session.active = true;
    suppressClickUntil = performance.now() + 500;
  }
  session.overDeck = isOverDeck(event.clientX, event.clientY);
  event.preventDefault();
}

function onWindowPointerUp(event: PointerEvent): void {
  const session = drag.value;
  if (!session || session.pointerId !== event.pointerId) return;
  const wasActive = session.active;
  const over = isOverDeck(event.clientX, event.clientY);
  const release = session.release;
  drag.value = null;
  if (wasActive) {
    suppressClickUntil = performance.now() + 500;
    if (over) {
      void insertReleaseIntoDeck(release);
    }
    scheduleShelfCloseAfterDrag(event.clientX, event.clientY);
  }
}

function onWindowPointerCancel(event: PointerEvent): void {
  const session = drag.value;
  if (!session || session.pointerId !== event.pointerId) return;
  if (session.active) suppressClickUntil = performance.now() + 500;
  drag.value = null;
  if (shelfVisible.value && !activePanel.value) scheduleShelfClose();
}

function onWindowBlur(): void {
  if (drag.value?.active) suppressClickUntil = performance.now() + 500;
  drag.value = null;
}

function onGlobalPointerDown(event: PointerEvent): void {
  // A click generated by the end of a native window drag is consumed once;
  // the next real pointerdown clears any stale guard.
  windowDragClickGuard = false;
  if (!settings.uiSounds || event.button !== 0) return;
  const target = event.target as Element | null;
  const button = target?.closest('button');
  if (!button) return;
  if ((button as HTMLButtonElement).disabled) return;
  sfx.play('click');
}

/* ------------------------------------------------------------------ */
/* Window actions
/* ------------------------------------------------------------------ */

async function collapseForNativeAction(): Promise<void> {
  activePanel.value = null;
  clearShelfForPanel();
  flushSettingsSave();
  await settleWindowMode('pet');
}

async function lockClickThrough(): Promise<void> {
  await collapseForNativeAction();
  await nextTick();
  try {
    const locked = await bridge.setClickThrough(true);
    if (locked) {
      showToast('鼠标穿透已锁定。按 Ctrl+Alt+L，或从托盘菜单恢复交互。', 'info');
    }
  } catch (error) {
    showToast(`锁定鼠标穿透失败：${errorMessage(error)}`, 'error');
  }
}

async function hideWindow(): Promise<void> {
  await collapseForNativeAction();
  if (!isTauriRuntime()) {
    showToast('当前是浏览器预览，无法收进托盘。', 'info');
    return;
  }
  try {
    await bridge.hideWindow();
  } catch (error) {
    showToast(`收进托盘失败：${errorMessage(error)}`, 'error');
  }
}

async function quitApp(): Promise<void> {
  await collapseForNativeAction();
  if (!isTauriRuntime()) {
    showToast('当前是浏览器预览，无法退出应用。', 'info');
    return;
  }
  try {
    await bridge.quitApp();
  } catch (error) {
    showToast(`退出失败：${errorMessage(error)}`, 'error');
  }
}

/* ------------------------------------------------------------------ */
/* Watchers
/* ------------------------------------------------------------------ */

function syncMotor(): void {
  const shouldRun =
    engineState.status === 'scanning' &&
    settings.activeFamily === 'cassette' &&
    settings.uiSounds;
  if (shouldRun && !motorActive) {
    sfx.startMotor();
    motorActive = true;
  } else if (!shouldRun && motorActive) {
    sfx.stopMotor();
    motorActive = false;
  }
}

watch(layoutMode, (mode) => requestWindowMode(mode), { immediate: true });



watch(
  () => settings.volume,
  (volume) => player.setVolume(volume),
);

watch(
  () => settings.uiSounds,
  (enabled) => {
    sfx.setEnabled(enabled);
    syncMotor();
  },
);

watch(
  () => settings.alwaysOnTop,
  (enabled) => {
    void bridge.setAlwaysOnTop(enabled).catch((error) => {
      showToast(`设置置顶失败：${errorMessage(error)}`, 'error');
    });
  },
);

watch(
  () => settings.activeFamily,
  (family, previous) => {
    if (!previous || family === previous) return;
    doorOpen.value = false;
    if (engineState.release) {
      player.pause();
      void player.eject();
    }
    syncMotor();
  },
);

watch(
  () => engineState.status,
  () => syncMotor(),
);

watch(
  () => engineState.scanDirection,
  () => syncMotor(),
);

watch(
  () => engineState.release,
  (release) => {
    if (!release && activePanel.value === 'tracks') closePanel();
  },
);

onMounted(() => {
  window.addEventListener('pointermove', onWindowPointerMove, { passive: false });
  window.addEventListener('pointerup', onWindowPointerUp);
  window.addEventListener('pointercancel', onWindowPointerCancel);
  window.addEventListener('blur', onWindowBlur);
  window.addEventListener('pointerdown', onGlobalPointerDown, true);
  window.addEventListener('click', onWindowClickGuard, true);
  stopPlayerEvents = player.onEvent((event) => {
    if (event === 'needs-gesture') {
      showToast('没有自动开始播放。按一下机器上的 PLAY / 播放键。', 'warn');
    } else if (event === 'ended') {
      if (settings.uiSounds) sfx.play('end');
    } else if (event === 'error') {
      showToast(engineState.error || '音频暂时无法读取。', 'error');
    }
  });
  startShelfCursorPoll();
  void bootstrap();
});

onBeforeUnmount(() => {
  window.removeEventListener('pointermove', onWindowPointerMove);
  window.removeEventListener('pointerup', onWindowPointerUp);
  window.removeEventListener('pointercancel', onWindowPointerCancel);
  window.removeEventListener('blur', onWindowBlur);
  window.removeEventListener('pointerdown', onGlobalPointerDown, true);
  window.removeEventListener('click', onWindowClickGuard, true);
  removeWindowDragListeners();
  stopPlayerEvents?.();
  stopPlayerEvents = null;
  clearShelfTimers();
  stopShelfCursorPoll();
  for (const timer of toastTimers.values()) window.clearTimeout(timer);
  toastTimers.clear();
  if (settingsSaveTimer !== null) window.clearTimeout(settingsSaveTimer);
  sfx.stopMotor();
});
</script>

<template>
  <div
    class="spindle-app"
    :class="[`layout-${layoutMode}`, `form-${settings.activeFamily}`]"
  >
    <template v-if="booting">
      <div class="pet-boot">
        <div class="pet-boot-mark" aria-hidden="true">
          <span></span>
        </div>
        <span class="pet-boot-brand">SPINDLE</span>
      </div>
    </template>

    <template v-else-if="bootError">
      <div class="pet-boot-error">
        <div class="pet-error-card" role="alert">
          <span class="pet-error-eyebrow">SPINDLE</span>
          <h1>机器没能启动</h1>
          <p>{{ bootError }}</p>
          <div class="pet-error-actions">
            <button type="button" class="primary-button" @click="retryBootstrap">
              <AppIcon name="refresh" :size="14" />
              再试一次
            </button>
            <button type="button" class="ghost-button" @click="quitApp">退出</button>
          </div>
        </div>
      </div>
    </template>

    <template v-else>
      <div
        v-if="!activePanel"
        class="pet-shell"
        @pointerenter="onPetEnter"
        @pointerleave="onPetLeave"
      >
        <div v-if="shelfVisible" class="shelf-wrap">
          <CompactShelf
            :releases="releases"
            :skin="activeSkin"
            :loaded-release-id="loadedReleaseId"
            :dragging-release-id="dragActive ? drag?.release.id ?? null : null"
            :busy="importBusy"
            :error="shelfHasError"
            :can-eject="canEjectVinyl"
            @import="openImport"
            @item-open="onRackItemOpen"
            @item-pointerdown="onRackItemPointerDown"
            @mode-cycle="cycleFamily"
            @tracks="openTracks"
            @settings="openSettings"
            @retry="retryPlayer"
            @eject="ejectCurrentMedia()"
            @drag-window="dragWindow"
          />
        </div>

        <section
          class="deck-stage"
          :class="{ 'is-drop-armed': dropActive }"
          :aria-label="`${currentFamily.label} 播放机`"
          data-drop-zone="deck"
          @pointerdown="onDeckPointerDown"
          @click="onDeckClick"
        >
          <component
            :is="activeSkin.deck"
            :key="deckKey"
            :model="model"
            :door-open="doorOpen"
            interactive
            @toggle="togglePlayback"
            @pause="pausePlayback"
            @toggle-door="onToggleDoor"
            @eject="ejectCurrentMedia()"
            @next="nextTrack"
            @previous="previousTrack"
            @scan-start="scanStart"
            @scan-end="scanEnd"
            @open-tracks="openTracks"
            @needle-drop="onNeedleDrop"
            @needle-lift="onNeedleLift"
          />
        </section>
      </div>

      <ImportSheet
        :open="activePanel === 'import'"
        v-model:bvid="importBvid"
        v-model:mode="importMode"
        :target-release="loadedRelease"
        :busy="importBusy"
        :error="importError"
        @close="closePanel"
        @clear-error="clearImportError"
        @submit="importRelease"
        @create-empty="createBlankRelease"
      />

      <SettingsSheet
        :open="activePanel === 'settings'"
        :settings="settings"
        :version="version"
        @close="closePanel"
        @patch="applySettingsPatch"
        @lock-click-through="lockClickThrough"
        @hide-window="hideWindow"
        @quit-app="quitApp"
      />

      <ReleaseSheet
        :open="activePanel === 'release' && Boolean(releasePanel)"
        :release="releasePanel"
        :loaded="releaseIsLoaded"
        :busy="releaseBusy"
        :error="releaseError"
        :add-busy="releaseAddBusy"
        :add-error="releaseAddError"
        @close="closePanel"
        @save="saveRelease"
        @add-bv="addBvToRelease"
        @clear-add-error="clearReleaseAddError"
        @remove-track="removeReleaseTrack"
        @move-track="moveReleaseTrack"
        @delete="deleteRelease"
      />

      <TrackSheet
        :open="activePanel === 'tracks'"
        :release="loadedRelease"
        :current-track-index="engineState.trackIndex"
        :status="engineState.status"
        @close="closePanel"
        @jump="jumpToTrack"
      />

      <Teleport to="body">
        <div
          v-if="drag && drag.active"
          class="drag-ghost"
          :style="{ transform: `translate3d(${drag.clientX}px, ${drag.clientY}px, 0)` }"
        >
          <div class="drag-ghost-item" :style="{ width: '104px' }">
            <component
              :is="activeSkin.rackItem"
              :release="drag.release"
              :active="true"
              ghost
            />
          </div>
        </div>

        <div class="toast-stack" :class="`stack-${layoutMode}`" aria-live="polite" aria-atomic="false">
          <TransitionGroup name="toast">
            <div
              v-for="toast in toasts"
              :key="toast.id"
              class="toast"
              :class="`tone-${toast.tone}`"
            >
              <span class="toast-dot" aria-hidden="true"></span>
              <span>{{ toast.message }}</span>
            </div>
          </TransitionGroup>
        </div>
      </Teleport>
    </template>
  </div>
</template>

<style scoped>
.spindle-app {
  position: relative;
  width: 100vw;
  height: 100vh;
  overflow: hidden;
  color: var(--cream);
  background: transparent;
}

.pet-shell {
  position: absolute;
  inset: 0;
}

/* The outer window is a fixed 760×660; only the region set by Rust is
   visible/interactive. The deck never moves when the shelf opens. */
.shelf-wrap {
  position: absolute;
  left: 344px;
  top: 10px;
  z-index: 2;
  width: 280px;
  height: 240px;
}

.deck-stage {
  position: absolute;
  left: 0;
  top: 0;
  z-index: 1;
  width: 400px;
  height: 240px;
  cursor: grab;
}

.deck-stage:active {
  cursor: grabbing;
}

/* Per-family target boxes: the old 400×240 drop frame was the same size as
   the stage and no longer matches the compact hardware. */
.spindle-app.form-cassette {
  --drop-top: 4px;
  --drop-right: 82px;
  --drop-bottom: 2px;
  --drop-left: 136px;
}

.spindle-app.form-cd {
  --drop-top: 4px;
  --drop-right: 94px;
  --drop-bottom: 2px;
  --drop-left: 94px;
}

.deck-stage.is-drop-armed::after {
  content: '';
  position: absolute;
  top: var(--drop-top, 8px);
  right: var(--drop-right, 8px);
  bottom: var(--drop-bottom, 8px);
  left: var(--drop-left, 8px);
  pointer-events: none;
  border: 1px solid rgba(236, 211, 154, 0.5);
  border-radius: 12px;
  box-shadow: 0 0 18px rgba(236, 211, 154, 0.12);
}

.pet-boot,
.pet-boot-error {
  position: absolute;
  left: 88px;
  top: 0;
  width: 236px;
  height: 240px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
}

.pet-boot-mark {
  width: 58px;
  height: 58px;
  border-radius: 50%;
  background:
    repeating-radial-gradient(circle at 50% 50%, transparent 0 3px, rgba(242, 231, 213, 0.13) 3px 4px),
    radial-gradient(circle at 50% 50%, var(--orange) 0 15%, var(--cream-dim) 16% 19%, #18120e 20% 100%);
  border: 1px solid rgba(242, 231, 213, 0.24);
  box-shadow: 0 10px 24px rgba(0, 0, 0, 0.45), inset 0 1px 0 rgba(255, 255, 255, 0.16);
  animation: pet-boot-turn 3.2s linear infinite;
}

.pet-boot-brand {
  margin-top: 14px;
  color: var(--cream-strong);
  font-family: var(--font-display);
  font-size: 19px;
  font-weight: 600;
  letter-spacing: 0.16em;
  text-shadow: 0 2px 10px rgba(0, 0, 0, 0.5);
}

.pet-error-card {
  width: 100%;
  max-width: 330px;
  box-sizing: border-box;
  padding: 18px 20px 16px;
  color: #332317;
  border: 1px solid rgba(65, 42, 23, 0.34);
  border-radius: 5px;
  background:
    linear-gradient(115deg, rgba(255, 255, 255, 0.3), transparent 36%),
    url('/textures/paper.png') center / cover,
    #e7d8bf;
  box-shadow: 0 20px 42px rgba(0, 0, 0, 0.5);
}

.pet-error-eyebrow {
  display: block;
  margin-bottom: 6px;
  color: rgba(111, 56, 28, 0.64);
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.16em;
}

.pet-error-card h1 {
  margin: 0 0 8px;
  color: #2b1d13;
  font-family: var(--font-display);
  font-size: 22px;
  font-weight: 600;
  line-height: 1.1;
}

.pet-error-card p {
  margin: 0;
  max-height: 68px;
  overflow: auto;
  color: rgba(51, 34, 21, 0.72);
  font-size: 10.5px;
  line-height: 1.5;
}

.pet-error-actions {
  display: flex;
  gap: 8px;
  margin-top: 12px;
}

.pet-error-actions .primary-button,
.pet-error-actions .ghost-button {
  min-height: 30px;
  padding: 0 11px;
  font-size: 10px;
}

.drag-ghost {
  position: fixed;
  z-index: 800;
  top: 0;
  left: 0;
  pointer-events: none;
  will-change: transform;
}

.drag-ghost-item {
  transform: translate(-50%, -58%) rotate(-3deg);
  filter: drop-shadow(0 12px 10px rgba(0, 0, 0, 0.42));
}

.toast-stack {
  position: fixed;
  z-index: 1200;
  left: 10px;
  bottom: 10px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 6px;
  max-width: calc(100vw - 20px);
  pointer-events: none;
}

/* Pet/shelf regions start at x=88 and end at x=324/648, so keep toasts inside
   the visible region instead of the old left:10px gutter. Workspace stays at
   the base left:10px. */
.toast-stack.stack-pet {
  left: 96px;
  max-width: 220px;
  bottom: calc(100vh - 230px);
}

.toast-stack.stack-shelf {
  left: 96px;
  max-width: 540px;
  bottom: calc(100vh - 260px);
}

.toast {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  max-width: min(370px, calc(100vw - 20px));
  padding: 7px 10px 7px 9px;
  color: var(--cream);
  background: rgba(20, 15, 11, 0.94);
  border: 1px solid rgba(242, 231, 213, 0.16);
  border-radius: 4px;
  box-shadow: 0 10px 22px rgba(0, 0, 0, 0.4), inset 0 1px 0 rgba(255, 255, 255, 0.08);
  font-size: 10.5px;
  line-height: 1.45;
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
}

.toast-stack.stack-pet .toast,
.toast-stack.stack-shelf .toast {
  max-width: 100%;
}

.toast-dot {
  width: 5px;
  height: 5px;
  flex: none;
  margin-top: 4px;
  border-radius: 50%;
  background: var(--brass);
}

.toast.tone-success .toast-dot {
  background: var(--success);
}

.toast.tone-warn .toast-dot {
  background: var(--brass-bright);
}

.toast.tone-error .toast-dot {
  background: var(--danger);
}

.toast-enter-active,
.toast-leave-active {
  transition: opacity 180ms ease, transform 180ms ease;
}

.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateX(-10px);
}

@keyframes pet-boot-turn {
  to {
    transform: rotate(360deg);
  }
}
</style>
