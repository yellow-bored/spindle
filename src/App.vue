<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import ImportSheet from './components/ImportSheet.vue';
import ReleaseSheet from './components/ReleaseSheet.vue';
import Rack from './components/Rack.vue';
import SettingsSheet from './components/SettingsSheet.vue';
import SkinDeckHost from './components/SkinDeckHost.vue';
import TopBar from './components/TopBar.vue';
import TrackSheet from './components/TrackSheet.vue';
import AppIcon from './components/AppIcon.vue';
import { errorMessage, isTauriRuntime, type AppBridge } from './core/bridge';
import { mockBridge } from './core/mockBridge';
import { buildDeckModel, PlayerEngine } from './core/player';
import { clamp } from './core/palette';
import { sfx, type SfxName } from './core/sfx';
import { tauriBridge } from './core/tauriBridge';
import type { AudioQuality, FormFamily, ImportOutcome, Release, Settings } from './core/types';
import { DEFAULT_SETTINGS } from './core/types';
import { cycleSkin, findSkin, skinsForFamily } from './skins';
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

const bridge: AppBridge = isTauriRuntime() ? tauriBridge : mockBridge;

const settings = reactive<Settings>({
  ...DEFAULT_SETTINGS,
  skinByFamily: { ...DEFAULT_SETTINGS.skinByFamily },
});
const releases = ref<Release[]>([]);
const booting = ref(true);
const bootError = ref('');
const version = ref('0.1.0');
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
const toasts = ref<ToastMessage[]>([]);
const drag = ref<DragState | null>(null);
let suppressClickUntil = 0;
let toastSequence = 0;
const toastTimers = new Map<number, number>();

const player = new PlayerEngine(bridge, {
  getQuality: () => settings.quality,
  volume: settings.volume,
});
const engineState = player.state;
const model = computed(() => buildDeckModel(engineState));
const loadedRelease = computed(() => engineState.release);
const activeFamily = computed(() => settings.activeFamily);
const activeSkin = computed(() => findSkin(settings.activeFamily, settings.skinByFamily[settings.activeFamily]));
const familySkins = computed(() => skinsForFamily(settings.activeFamily));
const currentFamily = computed(() => FAMILIES.find((item) => item.id === settings.activeFamily) ?? FAMILIES[0]);
const releasePanel = computed(
  () => releases.value.find((release) => release.id === releasePanelId.value) ?? null,
);
const releaseIsLoaded = computed(
  () => Boolean(releasePanel.value && engineState.release?.id === releasePanel.value.id),
);
const showPlayerError = computed(
  () => engineState.status === 'error' && Boolean(engineState.release),
);
const playerHasNoTracks = computed(() => (engineState.release?.tracks.length ?? 0) === 0);
const ghostWidth = computed(() => {
  switch (settings.activeFamily) {
    case 'cd':
      return 170;
    case 'vinyl':
      return 250;
    default:
      return 190;
  }
});
const dragActive = computed(() => Boolean(drag.value?.active));
const dropActive = computed(() => Boolean(drag.value?.active && drag.value.overDeck));

let settingsSaveTimer: number | null = null;
let settingsSaveSeq = 0;
let motorActive = false;

function cloneSettings(source: Settings): Settings {
  return {
    ...source,
    skinByFamily: { ...source.skinByFamily },
  };
}

function normalizeSettings(raw: Partial<Settings> | null | undefined): Settings {
  const base = DEFAULT_SETTINGS;
  const input = raw ?? {};
  const familyIds: FormFamily[] = ['cassette', 'cd', 'vinyl'];
  const active: FormFamily =
    input.activeFamily && familyIds.includes(input.activeFamily)
      ? input.activeFamily
      : base.activeFamily;
  const skinByFamily: Record<FormFamily, string> = {
    ...base.skinByFamily,
    ...(input.skinByFamily ?? {}),
  };
  for (const family of familyIds) {
    skinByFamily[family] = findSkin(family, skinByFamily[family]).id;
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
    autoPlayOnDrop: input.autoPlayOnDrop ?? base.autoPlayOnDrop,
    uiSounds: input.uiSounds ?? base.uiSounds,
  };
}

function applySettings(next: Settings): void {
  const normalized = normalizeSettings(next);
  settings.activeFamily = normalized.activeFamily;
  settings.skinByFamily = normalisedSkinMap(normalized);
  settings.volume = normalized.volume;
  settings.quality = normalized.quality;
  settings.alwaysOnTop = normalized.alwaysOnTop;
  settings.autoPlayOnDrop = normalized.autoPlayOnDrop;
  settings.uiSounds = normalized.uiSounds;
}

function normalisedSkinMap(next: Settings): Record<FormFamily, string> {
  return { ...next.skinByFamily };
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
  if (patch.autoPlayOnDrop !== undefined) settings.autoPlayOnDrop = patch.autoPlayOnDrop;
  if (patch.uiSounds !== undefined) settings.uiSounds = patch.uiSounds;
  scheduleSettingsSave();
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

function closePanel(): void {
  activePanel.value = null;
  flushSettingsSave();
}

function openImport(): void {
  importError.value = '';
  importBvid.value = '';
  importMode.value = 'new';
  activePanel.value = 'import';
}

function openSettings(): void {
  activePanel.value = 'settings';
}

function openRelease(release: Release): void {
  releasePanelId.value = release.id;
  releaseError.value = '';
  releaseAddError.value = '';
  activePanel.value = 'release';
}

function openTracks(): void {
  if (!engineState.release) return;
  activePanel.value = 'tracks';
}

function handleBootstrapSettings(raw: Settings): void {
  applySettings(normalizeSettings(raw));
}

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
    const showResult = bridge.showWindow();
    void showResult.catch(() => undefined);
  } catch (error) {
    bootError.value = errorMessage(error);
    booting.value = false;
    void bridge.showWindow().catch(() => undefined);
  }
}

async function retryBootstrap(): Promise<void> {
  await bootstrap();
}

function setFamily(family: FormFamily): void {
  if (family === settings.activeFamily) return;
  applySettingsPatch({ activeFamily: family });
}

function cycleModel(): void {
  if (familySkins.value.length <= 1) return;
  const next = cycleSkin(settings.activeFamily, settings.skinByFamily[settings.activeFamily]);
  applySettingsPatch({
    skinByFamily: {
      ...settings.skinByFamily,
      [settings.activeFamily]: next.id,
    },
  });
}

async function importRelease(): Promise<void> {
  if (importBusy.value) return;
  importBusy.value = true;
  importError.value = '';
  try {
    let outcome: ImportOutcome;
    if (importMode.value === 'add') {
      const target = engineState.release;
      if (!target) {
        throw new Error('当前播放器里没有唱片，不能追加曲目。');
      }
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
        showToast(`《${outcome.release.title}》已上架。把它拖到机器上播放。`, 'success');
      }
    }
    importBvid.value = '';
    activePanel.value = null;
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
      await ejectDeck(true);
    }
    await bridge.deleteRelease(target.id);
    releases.value = releases.value.filter((release) => release.id !== target.id);
    activePanel.value = null;
    releasePanelId.value = null;
    showToast(`《${target.title}》已从唱片架上取下。`, 'info');
  } catch (error) {
    releaseError.value = errorMessage(error);
  } finally {
    releaseBusy.value = false;
  }
}

async function loadReleaseFromPanel(): Promise<void> {
  const release = releasePanel.value;
  if (!release) return;
  activePanel.value = null;
  releasePanelId.value = null;
  await loadReleaseIntoDeck(release, true);
}

async function ejectFromPanel(): Promise<void> {
  activePanel.value = null;
  await ejectDeck(true);
}

function playDropSound(): void {
  const sounds: Record<FormFamily, SfxName> = {
    cassette: 'insert',
    cd: 'servo',
    vinyl: 'needle',
  };
  if (settings.uiSounds) sfx.play(sounds[settings.activeFamily]);
}

function playEjectSound(): void {
  if (!settings.uiSounds) return;
  const sounds: Record<FormFamily, SfxName> = {
    cassette: 'eject',
    cd: 'clunk',
    vinyl: 'clunk',
  };
  sfx.play(sounds[settings.activeFamily]);
}

async function loadReleaseIntoDeck(release: Release, autoPlay: boolean): Promise<void> {
  activePanel.value = null;
  playDropSound();
  await player.loadRelease(release, { autoPlay });
}

async function ejectDeck(withSound = true): Promise<void> {
  if (!engineState.release) return;
  if (withSound) playEjectSound();
  await player.eject();
}

function togglePlayback(): void {
  void player.togglePlay();
}

function pausePlayback(): void {
  player.pause();
}

function scanStart(direction: -1 | 1): void {
  player.scanStart(direction);
}

function scanEnd(): void {
  player.scanEnd();
}

function nextTrack(): void {
  void player.next();
}

function previousTrack(): void {
  void player.previous();
}

function jumpToTrack(index: number): void {
  void player.jumpToTrack(index);
  activePanel.value = null;
}

async function retryPlayer(): Promise<void> {
  if (!engineState.release) return;
  await player.togglePlay();
}

function lockClickThrough(): void {
  closePanel();
  void (async () => {
    await nextTick();
    try {
      const locked = await bridge.setClickThrough(true);
      if (locked) {
        showToast('鼠标穿透已锁定。按 Ctrl+Alt+L，或从托盘菜单恢复交互。', 'info');
      }
    } catch (error) {
      showToast(`锁定鼠标穿透失败：${errorMessage(error)}`, 'error');
    }
  })();
}

async function hideWindow(): Promise<void> {
  activePanel.value = null;
  flushSettingsSave();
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
  activePanel.value = null;
  flushSettingsSave();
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

function dragWindow(): void {
  void bridge.startDrag().catch(() => undefined);
}

function openReleaseFromSkin(): void {
  if (engineState.release) openRelease(engineState.release);
}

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
      void loadReleaseIntoDeck(release, settings.autoPlayOnDrop);
    }
  }
}

function onWindowPointerCancel(event: PointerEvent): void {
  const session = drag.value;
  if (!session || session.pointerId !== event.pointerId) return;
  if (session.active) suppressClickUntil = performance.now() + 500;
  drag.value = null;
}

function onWindowBlur(): void {
  if (drag.value?.active) suppressClickUntil = performance.now() + 500;
  drag.value = null;
}

function onGlobalPointerDown(event: PointerEvent): void {
  if (!settings.uiSounds || event.button !== 0) return;
  const target = event.target as Element | null;
  const button = target?.closest('button');
  if (!button) return;
  if ((button as HTMLButtonElement).disabled) return;
  sfx.play('click');
}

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
  () => settings.activeFamily,
  () => syncMotor(),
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
  () => settings.alwaysOnTop,
  (enabled) => {
    void bridge.setAlwaysOnTop(enabled).catch((error) => {
      showToast(`设置置顶失败：${errorMessage(error)}`, 'error');
    });
  },
);

watch(
  () => engineState.release,
  (release) => {
    if (!release && activePanel.value === 'tracks') activePanel.value = null;
  },
);

let stopPlayerEvents: (() => void) | null = null;

onMounted(() => {
  window.addEventListener('pointermove', onWindowPointerMove, { passive: false });
  window.addEventListener('pointerup', onWindowPointerUp);
  window.addEventListener('pointercancel', onWindowPointerCancel);
  window.addEventListener('blur', onWindowBlur);
  window.addEventListener('pointerdown', onGlobalPointerDown, true);
  stopPlayerEvents = player.onEvent((event) => {
    if (event === 'needs-gesture') {
      showToast('没有自动开始播放。按一下机器上的 PLAY / 播放键。', 'warn');
    } else if (event === 'ended') {
      if (settings.uiSounds) sfx.play('end');
    }
  });
  void bootstrap();
});

onBeforeUnmount(() => {
  window.removeEventListener('pointermove', onWindowPointerMove);
  window.removeEventListener('pointerup', onWindowPointerUp);
  window.removeEventListener('pointercancel', onWindowPointerCancel);
  window.removeEventListener('blur', onWindowBlur);
  window.removeEventListener('pointerdown', onGlobalPointerDown, true);
  stopPlayerEvents?.();
  stopPlayerEvents = null;
  for (const timer of toastTimers.values()) window.clearTimeout(timer);
  toastTimers.clear();
  if (settingsSaveTimer !== null) window.clearTimeout(settingsSaveTimer);
  sfx.stopMotor();
});
</script>

<template>
  <div class="spindle-app" :class="`form-${settings.activeFamily}`">
    <template v-if="booting">
      <div class="boot-screen">
        <div class="boot-mark" aria-hidden="true">
          <span class="boot-record"></span>
          <span class="boot-spindle"></span>
        </div>
        <span class="boot-brand">SPINDLE</span>
        <span class="boot-caption">STARTING THE MOTOR</span>
      </div>
    </template>

    <template v-else-if="bootError">
      <div class="boot-error-screen">
        <div class="boot-error-card" role="alert">
          <span class="boot-error-eyebrow">SPINDLE · SERVICE NOTE</span>
          <h1>机器没能启动</h1>
          <p>{{ bootError }}</p>
          <div class="boot-error-actions">
            <button type="button" class="primary-button" @click="retryBootstrap">
              <AppIcon name="refresh" :size="15" />
              再试一次
            </button>
            <button type="button" class="ghost-button" @click="quitApp">退出</button>
          </div>
        </div>
      </div>
    </template>

    <template v-else>
      <div class="app-frame">
        <TopBar
          :active-family="activeFamily"
          :skins="familySkins"
          :active-skin="activeSkin"
          :busy="importBusy"
          @select-family="setFamily"
          @cycle-skin="cycleModel"
          @import="openImport"
          @settings="openSettings"
          @drag-window="dragWindow"
        />

        <main class="workspace">
          <Rack
            :releases="releases"
            :family="settings.activeFamily"
            :skin="activeSkin"
            :loaded-release-id="engineState.release?.id ?? null"
            :dragging-release-id="dragActive ? drag?.release.id ?? null : null"
            :busy="importBusy"
            @import="openImport"
            @item-open="onRackItemOpen"
            @item-pointerdown="onRackItemPointerDown"
          />

          <section class="stage" :aria-label="`${currentFamily.label} 播放区`">
            <SkinDeckHost
              :key="activeSkin.id"
              :skin="activeSkin"
              :model="model"
              :drag-armed="dragActive"
              :drop-active="dropActive"
              @toggle="togglePlayback"
              @pause="pausePlayback"
              @eject="ejectDeck"
              @next="nextTrack"
              @previous="previousTrack"
              @scan-start="scanStart"
              @scan-end="scanEnd"
              @open-tracks="openTracks"
            />

            <Transition name="slip">
              <div v-if="showPlayerError" class="player-error-slip" role="alert">
                <span class="slip-mark" aria-hidden="true">
                  <AppIcon name="alert" :size="18" />
                </span>
                <div class="slip-copy">
                  <strong>机器卡住了</strong>
                  <p>{{ engineState.error || '音频暂时无法读取。' }}</p>
                </div>
                <div class="slip-actions">
                  <button
                    v-if="!playerHasNoTracks"
                    type="button"
                    class="ghost-button slip-button"
                    @click="retryPlayer"
                  >
                    <AppIcon name="refresh" :size="14" />
                    重试
                  </button>
                  <button type="button" class="ghost-button slip-button" @click="ejectDeck()">
                    <AppIcon name="eject" :size="14" />
                    弹出
                  </button>
                </div>
              </div>
            </Transition>
          </section>
        </main>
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
        @load="loadReleaseFromPanel"
        @eject="ejectFromPanel"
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
          <div class="drag-ghost-item" :style="{ width: `${ghostWidth}px` }">
            <component
              :is="activeSkin.rackItem"
              :release="drag.release"
              :active="true"
              ghost
            />
          </div>
        </div>

        <div class="toast-stack" aria-live="polite" aria-atomic="false">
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
  width: 1200px;
  height: 720px;
  overflow: hidden;
  color: var(--cream);
  background: transparent;
}

.app-frame {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 10px 20px 16px;
}

.workspace {
  position: relative;
  flex: 1;
  min-height: 0;
  display: flex;
  align-items: stretch;
  gap: 20px;
}

.stage {
  position: relative;
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  justify-content: center;
}

.player-error-slip {
  position: absolute;
  z-index: 12;
  right: 4px;
  bottom: 38px;
  display: flex;
  align-items: flex-start;
  gap: 11px;
  width: 372px;
  padding: 13px 14px 13px 12px;
  color: #332317;
  border: 1px solid rgba(72, 46, 25, 0.32);
  border-radius: 4px;
  background:
    linear-gradient(115deg, rgba(255, 255, 255, 0.3), transparent 38%),
    url('/textures/paper.png') center / cover,
    #e8d9c0;
  box-shadow: 0 18px 36px rgba(0, 0, 0, 0.45), 0 4px 10px rgba(0, 0, 0, 0.28);
  transform: rotate(-0.6deg);
}

.player-error-slip::before {
  content: '';
  position: absolute;
  top: -9px;
  left: 50%;
  width: 78px;
  height: 18px;
  transform: translateX(-50%) rotate(1.4deg);
  background: rgba(223, 203, 166, 0.8);
  box-shadow: 0 1px 2px rgba(74, 46, 20, 0.2);
  opacity: 0.9;
}

.slip-mark {
  display: grid;
  place-items: center;
  width: 30px;
  height: 30px;
  flex: none;
  margin-top: 2px;
  border-radius: 50%;
  background: #a84422;
  color: #fff0dd;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.25);
}

.slip-copy {
  display: flex;
  flex-direction: column;
  gap: 4px;
  flex: 1;
  min-width: 0;
}

.slip-copy strong {
  font-family: var(--font-display);
  font-size: 19px;
  font-weight: 600;
  line-height: 1;
}

.slip-copy p {
  margin: 0;
  color: rgba(51, 34, 21, 0.65);
  font-size: 10.5px;
  line-height: 1.55;
}

.slip-actions {
  display: flex;
  flex-direction: column;
  gap: 6px;
  flex: none;
}

.slip-button {
  min-height: 28px;
  padding: 0 9px;
  font-size: 9.5px;
}

.slip-enter-active,
.slip-leave-active {
  transition: opacity 180ms ease, transform 180ms ease;
}

.slip-enter-from,
.slip-leave-to {
  opacity: 0;
  transform: translateY(8px) rotate(-0.6deg);
}

.boot-screen,
.boot-error-screen {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  background: radial-gradient(ellipse at 50% 45%, rgba(24, 18, 13, 0.5), transparent 62%);
}

.boot-mark {
  position: relative;
  width: 118px;
  height: 118px;
  animation: boot-turn 3.6s linear infinite;
}

.boot-record {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background:
    repeating-radial-gradient(circle at 50% 50%, transparent 0 6px, rgba(242, 231, 213, 0.12) 6px 7px),
    radial-gradient(circle at 50% 50%, #e65b33 0 13%, #d2bf9c 14% 16%, #1c1612 17% 100%);
  border: 1px solid rgba(242, 231, 213, 0.22);
  box-shadow: 0 22px 44px rgba(0, 0, 0, 0.45), inset 0 1px 0 rgba(255, 255, 255, 0.15);
}

.boot-spindle {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: #17110d;
  transform: translate(-50%, -50%);
  box-shadow: inset 0 0 0 3px #d5c3a1;
}

.boot-brand {
  margin-top: 26px;
  font-family: var(--font-display);
  font-size: 34px;
  font-weight: 600;
  letter-spacing: 0.17em;
  color: var(--cream-strong);
}

.boot-caption {
  margin-top: 9px;
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.26em;
  color: rgba(242, 231, 213, 0.44);
}

.boot-error-card {
  width: 480px;
  padding: 28px 30px 26px;
  color: #332317;
  border: 1px solid rgba(65, 42, 23, 0.34);
  border-radius: 4px;
  background:
    linear-gradient(115deg, rgba(255, 255, 255, 0.3), transparent 36%),
    url('/textures/paper.png') center / cover,
    #e7d8bf;
  box-shadow: 0 28px 60px rgba(0, 0, 0, 0.5);
}

.boot-error-eyebrow {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.18em;
  color: rgba(83, 50, 26, 0.55);
}

.boot-error-card h1 {
  margin: 14px 0 10px;
  font-family: var(--font-display);
  font-size: 35px;
  font-weight: 600;
  line-height: 1;
}

.boot-error-card p {
  margin: 0;
  white-space: pre-wrap;
  color: rgba(51, 34, 21, 0.65);
  font-size: 12px;
  line-height: 1.65;
}

.boot-error-actions {
  display: flex;
  gap: 10px;
  margin-top: 22px;
}

.drag-ghost {
  position: fixed;
  z-index: 400;
  top: 0;
  left: 0;
  pointer-events: none;
  will-change: transform;
}

.drag-ghost-item {
  transform: translate(-50%, -58%) rotate(-3.4deg);
  filter: drop-shadow(0 24px 18px rgba(0, 0, 0, 0.42));
}

.toast-stack {
  position: fixed;
  z-index: 300;
  left: 24px;
  right: auto;
  bottom: 22px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 8px;
  pointer-events: none;
}

.toast {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  max-width: 390px;
  padding: 11px 14px 10px 12px;
  color: var(--cream);
  background: rgba(20, 15, 11, 0.94);
  border: 1px solid rgba(242, 231, 213, 0.16);
  border-radius: 4px;
  box-shadow: 0 12px 26px rgba(0, 0, 0, 0.4), inset 0 1px 0 rgba(255, 255, 255, 0.08);
  font-size: 11.5px;
  line-height: 1.5;
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
}

.toast-dot {
  width: 6px;
  height: 6px;
  flex: none;
  margin-top: 5px;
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
  transform: translateX(-12px);
}

@keyframes boot-turn {
  to {
    transform: rotate(360deg);
  }
}
</style>
