<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import type { Release, Track } from '../core/types';
import { formatTime } from '../core/palette';
import AppIcon from './AppIcon.vue';
import CoverArt from './CoverArt.vue';
import Sheet from './Sheet.vue';

const props = defineProps<{
  open: boolean;
  release: Release | null;
  loaded: boolean;
  busy: boolean;
  error: string;
  addBusy: boolean;
  addError: string;
}>();

const emit = defineEmits<{
  (event: 'close'): void;
  (event: 'save', title: string, artist: string): void;
  (event: 'add-bv', bvid: string): void;
  (event: 'clear-add-error'): void;
  (event: 'remove-track', trackId: string): void;
  (event: 'move-track', trackId: string, direction: 'up' | 'down'): void;
  (event: 'load'): void;
  (event: 'eject'): void;
  (event: 'delete'): void;
}>();

const titleDraft = ref('');
const artistDraft = ref('');
const bvidInput = ref('');
const localError = ref('');
const localAddError = ref('');
const confirmDelete = ref(false);
let confirmTimer: number | null = null;
let wasAdding = false;

const trackCount = computed(() => props.release?.tracks.length ?? 0);
const totalMs = computed(() =>
  (props.release?.tracks ?? []).reduce((sum, track) => sum + Math.max(0, track.durationSec) * 1000, 0),
);
const metadataChanged = computed(() => {
  if (!props.release) return false;
  return (
    titleDraft.value.trim() !== props.release.title ||
    artistDraft.value.trim() !== props.release.artist
  );
});
const canSave = computed(
  () => Boolean(props.release) && metadataChanged.value && titleDraft.value.trim().length > 0 && !props.busy,
);
const canLoad = computed(() => Boolean(props.release) && trackCount.value > 0 && !props.busy);
const errorText = computed(() => localError.value || props.error);
const addErrorText = computed(() => localAddError.value || props.addError);

function initialize(): void {
  if (!props.release) return;
  titleDraft.value = props.release.title;
  artistDraft.value = props.release.artist;
  bvidInput.value = '';
  localError.value = '';
  localAddError.value = '';
  resetConfirm();
}

function resetConfirm(): void {
  confirmDelete.value = false;
  if (confirmTimer !== null) {
    window.clearTimeout(confirmTimer);
    confirmTimer = null;
  }
}

watch(
  () => [props.open, props.release?.id] as const,
  ([open], previous) => {
    const changedRelease = !previous || previous[1] !== props.release?.id;
    if (open && changedRelease) initialize();
    if (!open) resetConfirm();
  },
  { immediate: true },
);

watch(
  () => props.addBusy,
  (now) => {
    if (wasAdding && !now && !props.addError) {
      bvidInput.value = '';
    }
    wasAdding = now;
  },
);

watch(
  () => props.addError,
  (value) => {
    if (!value) localAddError.value = '';
  },
);

function clearAddError(): void {
  localAddError.value = '';
  emit('clear-add-error');
}

function onBvidInput(value: string): void {
  bvidInput.value = value;
  if (value) clearAddError();
}

function save(): void {
  if (!props.release || props.busy) return;
  if (!titleDraft.value.trim()) {
    localError.value = '唱片标题不能为空。';
    return;
  }
  localError.value = '';
  emit('save', titleDraft.value.trim(), artistDraft.value.trim());
}

function submitTrack(): void {
  if (props.addBusy) return;
  const value = bvidInput.value.trim();
  if (!value) {
    localAddError.value = '输入一个 BV 号或视频链接，才能追加曲目。';
    return;
  }
  localAddError.value = '';
  clearAddError();
  emit('add-bv', value);
}

function removeTrack(track: Track): void {
  if (props.busy) return;
  emit('remove-track', track.id);
}

function moveTrack(track: Track, direction: 'up' | 'down'): void {
  if (props.busy) return;
  emit('move-track', track.id, direction);
}

function requestDelete(): void {
  if (props.busy || !props.release) return;
  if (confirmDelete.value) {
    resetConfirm();
    emit('delete');
    return;
  }
  confirmDelete.value = true;
  confirmTimer = window.setTimeout(() => {
    confirmDelete.value = false;
    confirmTimer = null;
  }, 3500);
}

function loadOrEject(): void {
  if (props.busy) return;
  if (props.loaded) emit('eject');
  else if (canLoad.value) emit('load');
}

onBeforeUnmount(resetConfirm);
</script>

<template>
  <Sheet
    :open="open && Boolean(release)"
    eyebrow="RELEASE WORKBENCH"
    title="唱片制作台"
    subtitle="改名字、调整曲目顺序、往这张唱片里继续压歌。正在播放的唱片被修改时，Spindle 会尽量保持当前播放位置。"
    size="lg"
    @close="$emit('close')"
  >
    <div v-if="release" class="release-body">
      <section class="release-meta">
        <div class="release-cover">
          <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
        </div>
        <div class="release-fields">
          <div class="release-kicker-row">
            <span class="release-kind">{{ release.kind === 'custom' ? 'HOMEMADE' : release.kind === 'single' ? 'SINGLE' : 'RELEASE' }}</span>
            <span v-if="loaded" class="loaded-flag">ON DECK</span>
            <span class="release-id">{{ trackCount }} TRACKS · {{ formatTime(totalMs) }}</span>
          </div>
          <label class="ink-label" for="release-title">
            TITLE
            <input id="release-title" v-model="titleDraft" class="ink-input" type="text" maxlength="160" :disabled="busy" />
          </label>
          <label class="ink-label" for="release-artist">
            ARTIST / UP
            <input id="release-artist" v-model="artistDraft" class="ink-input" type="text" maxlength="120" :disabled="busy" />
          </label>
          <div class="meta-actions">
            <button type="button" class="ghost-button save-button" :disabled="!canSave" @click="save">
              <AppIcon name="check" :size="15" :stroke-width="2" />
              保存标题与作者
            </button>
            <span v-if="!metadataChanged" class="saved-note">已同步</span>
          </div>
          <div v-if="errorText" class="paper-error" role="alert">
            <AppIcon name="alert" :size="15" />
            <span>{{ errorText }}</span>
          </div>
        </div>
      </section>

      <section class="ink-section track-section">
        <div class="ink-section-head">
          <h3 class="ink-section-title">TRACK LIST</h3>
          <span class="section-caption">按顺序播放 · 放完停止</span>
        </div>

        <div v-if="release.tracks.length === 0" class="empty-tracks">
          <span class="empty-tracks-mark" aria-hidden="true">
            <AppIcon name="note" :size="26" />
          </span>
          <strong>这张唱片还没有刻上曲目</strong>
          <p>在下面追加一条 B 站 BV 号。它会成为这张唱片的第 01 首。</p>
        </div>

        <ol v-else class="track-list">
          <li v-for="(track, index) in release.tracks" :key="track.id" class="track-row">
            <span class="track-number">{{ String(index + 1).padStart(2, '0') }}</span>
            <span class="track-copy">
              <strong>{{ track.title }}</strong>
              <small>{{ track.bvid }} · {{ track.durationSec ? formatTime(track.durationSec * 1000) : '未知时长' }}</small>
            </span>
            <span class="track-actions">
              <button
                type="button"
                class="icon-action"
                :disabled="busy || index === 0"
                :aria-label="`上移 ${track.title}`"
                title="上移"
                @click="moveTrack(track, 'up')"
              >
                <AppIcon name="chevron-up" :size="15" />
              </button>
              <button
                type="button"
                class="icon-action"
                :disabled="busy || index === release.tracks.length - 1"
                :aria-label="`下移 ${track.title}`"
                title="下移"
                @click="moveTrack(track, 'down')"
              >
                <AppIcon name="chevron-down" :size="15" />
              </button>
              <button
                type="button"
                class="icon-action is-danger"
                :disabled="busy"
                :aria-label="`移除 ${track.title}`"
                title="移除曲目"
                @click="removeTrack(track)"
              >
                <AppIcon name="trash" :size="14" />
              </button>
            </span>
          </li>
        </ol>

        <div class="append-block">
          <label class="ink-label" for="append-bv">
            APPEND A TRACK
            <div class="append-row">
              <input
                id="append-bv"
                :value="bvidInput"
                class="ink-input mono"
                type="text"
                placeholder="BV1GJ411x7h7 或视频链接"
                spellcheck="false"
                autocomplete="off"
                :disabled="addBusy"
                @input="onBvidInput(($event.target as HTMLInputElement).value)"
                @keydown.enter.prevent="submitTrack"
              />
              <button type="button" class="primary-button append-button" :disabled="addBusy" @click="submitTrack">
                <span v-if="addBusy" class="mini-spinner" aria-hidden="true"></span>
                <AppIcon v-else name="plus" :size="15" :stroke-width="2" />
                {{ addBusy ? '解析中…' : '追加曲目' }}
              </button>
            </div>
          </label>
          <div v-if="addErrorText" class="paper-error" role="alert">
            <AppIcon name="alert" :size="15" />
            <span>{{ addErrorText }}</span>
          </div>
        </div>
      </section>

      <section class="ink-section release-danger">
        <div class="ink-section-head">
          <h3 class="ink-section-title">再想一想</h3>
          <span class="section-caption">不可撤销</span>
        </div>
        <p class="paper-note">
          删除唱片会同时把它从唱片架上移除。若它正在机器上播放，会先被弹出。
        </p>
        <div>
          <button
            type="button"
            class="danger-button"
            :class="{ 'is-confirming': confirmDelete }"
            :disabled="busy"
            @click="requestDelete"
          >
            <AppIcon name="trash" :size="15" />
            {{ confirmDelete ? '再点一次，删除这张唱片' : '删除这张唱片' }}
          </button>
        </div>
      </section>
    </div>

    <template #footer>
      <div class="release-foot">
        <span class="paper-hint-row"><AppIcon name="note" :size="14" /> {{ trackCount }} 首曲目</span>
        <div class="release-foot-actions">
          <button type="button" class="ghost-button" :disabled="busy" @click="$emit('close')">完成</button>
          <button
            type="button"
            class="primary-button"
            :disabled="!loaded && !canLoad"
            @click="loadOrEject"
          >
            <AppIcon :name="loaded ? 'eject' : 'play'" :size="15" />
            {{ loaded ? '从机器上弹出' : '装到机器上' }}
          </button>
        </div>
      </div>
    </template>
  </Sheet>
</template>

<style scoped>
.release-body {
  padding-top: 16px;
}

.release-meta {
  display: flex;
  align-items: flex-start;
  gap: 16px;
  padding-bottom: 18px;
}

.release-cover {
  width: 104px;
  height: 104px;
  flex: none;
  overflow: hidden;
  border-radius: 4px;
  box-shadow: 0 7px 14px rgba(53, 33, 17, 0.28), 0 0 0 1px rgba(43, 28, 17, 0.25);
}

.release-fields {
  display: flex;
  flex-direction: column;
  gap: 10px;
  flex: 1;
  min-width: 0;
}

.release-kicker-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  min-height: 18px;
}

.release-kind,
.loaded-flag {
  padding: 3px 6px;
  border-radius: 3px;
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.12em;
}

.release-kind {
  color: rgba(93, 49, 25, 0.7);
  border: 1px solid rgba(93, 49, 25, 0.32);
}

.loaded-flag {
  color: #fff0df;
  background: #b84a24;
}

.release-id {
  margin-left: auto;
  font-family: var(--font-mono);
  font-size: 7.5px;
  letter-spacing: 0.04em;
  color: rgba(50, 35, 22, 0.43);
}

.release-fields .ink-input {
  height: 37px;
  font-size: 12px;
}

.meta-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 2px;
}

.save-button {
  min-height: 34px;
  padding: 0 12px;
  font-size: 10.5px;
}

.saved-note {
  font-family: var(--font-mono);
  font-size: 8px;
  color: rgba(50, 35, 22, 0.42);
}

.track-section {
  padding-top: 18px;
}

.section-caption {
  color: rgba(50, 35, 22, 0.42);
  font-family: var(--font-mono);
  font-size: 7.5px;
  letter-spacing: 0.04em;
}

.track-list {
  display: flex;
  flex-direction: column;
  gap: 0;
  margin: 0;
  padding: 0;
  list-style: none;
  border-top: 1px solid rgba(58, 42, 29, 0.13);
}

.track-row {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 47px;
  padding: 6px 2px;
  border-bottom: 1px dashed rgba(58, 42, 29, 0.17);
}

.track-number {
  width: 22px;
  flex: none;
  font-family: var(--font-mono);
  font-size: 9px;
  color: rgba(61, 39, 22, 0.42);
}

.track-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
}

.track-copy strong {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  color: #2f2116;
  font-family: var(--font-sans);
  font-size: 11.5px;
  font-weight: 600;
}

.track-copy small {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-family: var(--font-mono);
  font-size: 7.5px;
  color: rgba(50, 35, 22, 0.45);
}

.track-actions {
  display: flex;
  align-items: center;
  gap: 3px;
  flex: none;
}

.icon-action {
  display: grid;
  place-items: center;
  width: 25px;
  height: 25px;
  padding: 0;
  color: rgba(52, 36, 23, 0.62);
  background: transparent;
  border: 1px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

.icon-action:hover:not(:disabled) {
  border-color: rgba(58, 42, 29, 0.25);
  background: rgba(255, 253, 247, 0.6);
  color: #2b1e14;
}

.icon-action.is-danger:hover:not(:disabled) {
  border-color: rgba(158, 55, 31, 0.35);
  color: #8c2f1c;
}

.icon-action:disabled {
  opacity: 0.25;
  cursor: default;
}

.empty-tracks {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 7px;
  padding: 24px 18px;
  text-align: center;
  border: 1px dashed rgba(58, 42, 29, 0.25);
  border-radius: 5px;
  background: rgba(255, 252, 246, 0.22);
}

.empty-tracks-mark {
  display: grid;
  place-items: center;
  width: 44px;
  height: 44px;
  margin-bottom: 2px;
  border: 1px solid rgba(58, 42, 29, 0.22);
  border-radius: 50%;
  color: rgba(58, 42, 29, 0.45);
}

.empty-tracks strong {
  color: #332317;
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 500;
}

.empty-tracks p {
  margin: 0;
  max-width: 320px;
  color: rgba(50, 35, 22, 0.55);
  font-size: 10.5px;
  line-height: 1.6;
}

.append-block {
  margin-top: 16px;
}

.append-row {
  display: flex;
  gap: 8px;
  align-items: center;
}

.append-row .ink-input {
  height: 38px;
  font-size: 11px;
}

.append-button {
  flex: none;
  min-height: 38px;
  padding: 0 13px;
  font-size: 10.5px;
}

.append-block .paper-error {
  margin-top: 8px;
}

.mini-spinner {
  width: 13px;
  height: 13px;
  border: 2px solid rgba(35, 17, 9, 0.25);
  border-top-color: #2a1208;
  border-radius: 50%;
  animation: release-spin 800ms linear infinite;
}

.release-danger {
  padding-bottom: 6px;
}

.danger-button.is-confirming {
  background: rgba(171, 54, 31, 0.12);
  border-color: rgba(146, 44, 24, 0.75);
}

.release-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
}

.release-foot-actions {
  display: flex;
  gap: 8px;
}

@keyframes release-spin {
  to {
    transform: rotate(360deg);
  }
}

@media (max-width: 700px) {
  .release-meta {
    flex-direction: column;
  }

  .release-cover {
    width: 92px;
    height: 92px;
  }
}
</style>
