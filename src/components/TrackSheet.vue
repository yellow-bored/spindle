<script setup lang="ts">
import { computed } from 'vue';
import type { EngineStatus, Release } from '../core/types';
import { formatTime } from '../core/palette';
import AppIcon from './AppIcon.vue';
import CoverArt from './CoverArt.vue';
import Sheet from './Sheet.vue';

const props = defineProps<{
  open: boolean;
  release: Release | null;
  currentTrackIndex: number;
  status: EngineStatus;
}>();

const emit = defineEmits<{
  (event: 'close'): void;
  (event: 'jump', index: number): void;
}>();

const totalMs = computed(() =>
  (props.release?.tracks ?? []).reduce((sum, track) => sum + Math.max(0, track.durationSec) * 1000, 0),
);
const currentLabel = computed(() => {
  switch (props.status) {
    case 'playing':
      return 'PLAYING';
    case 'paused':
      return 'PAUSED';
    case 'scanning':
      return 'SEARCHING';
    case 'ended':
      return 'ENDED';
    case 'loading':
      return 'LOADING';
    case 'error':
      return 'CHECK';
    default:
      return '';
  }
});

function jump(index: number): void {
  if (props.status === 'loading') return;
  emit('jump', index);
}
</script>

<template>
  <Sheet
    :open="open && Boolean(release)"
    eyebrow="LINER NOTES"
    title="曲目卡"
    subtitle="这张唱片的内页。点击任意一行，唱针会直接落到那一首。"
    size="md"
    @close="$emit('close')"
  >
    <div v-if="release" class="trackcard">
      <header class="trackcard-head">
        <div class="trackcard-cover">
          <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
        </div>
        <div class="trackcard-title">
          <span class="trackcard-eyebrow">SPINDLE · RELEASE INSERT</span>
          <strong>{{ release.title }}</strong>
          <span class="trackcard-artist">{{ release.artist }}</span>
          <div class="trackcard-meta">
            <span>{{ release.tracks.length }} TRACKS</span>
            <i></i>
            <span>{{ formatTime(totalMs) }}</span>
            <span v-if="currentLabel" class="trackcard-state">{{ currentLabel }}</span>
          </div>
        </div>
      </header>

      <div v-if="release.tracks.length === 0" class="trackcard-empty">
        <AppIcon name="note" :size="24" />
        <span>这张唱片还没有曲目。</span>
      </div>

      <ol v-else class="trackcard-list">
        <li v-for="(track, index) in release.tracks" :key="track.id">
          <button
            type="button"
            class="trackcard-row"
            :class="{ 'is-current': index === currentTrackIndex }"
            :disabled="status === 'loading'"
            :title="`播放 ${track.title}`"
            @click="jump(index)"
          >
            <span class="trackcard-index">{{ String(index + 1).padStart(2, '0') }}</span>
            <span class="trackcard-copy">
              <strong>{{ track.title }}</strong>
              <small>{{ track.bvid }}</small>
            </span>
            <span v-if="index === currentTrackIndex" class="trackcard-now" aria-hidden="true">
              <i></i><i></i><i></i>
            </span>
            <span class="trackcard-duration">{{ formatTime(track.durationSec * 1000) }}</span>
          </button>
        </li>
      </ol>

      <p class="trackcard-note">
        <AppIcon name="note" :size="14" />
        这是一张完整播放的唱片：曲目按顺序进行，最后一首结束就停下，不会自动接着放下一张。
      </p>
    </div>

    <template #footer>
      <button type="button" class="ink-row close-button ghost-button" @click="$emit('close')">收好内页</button>
    </template>
  </Sheet>
</template>

<style scoped>
.trackcard {
  display: flex;
  flex-direction: column;
  gap: 17px;
  padding-top: 17px;
}

.trackcard-head {
  display: flex;
  align-items: center;
  gap: 15px;
}

.trackcard-cover {
  width: 88px;
  height: 88px;
  flex: none;
  overflow: hidden;
  border-radius: 4px;
  box-shadow: 0 7px 14px rgba(53, 33, 17, 0.28), 0 0 0 1px rgba(43, 28, 17, 0.24);
}

.trackcard-title {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.trackcard-eyebrow {
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.15em;
  color: rgba(86, 50, 27, 0.56);
}

.trackcard-title > strong {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-family: var(--font-display);
  font-size: 28px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: -0.02em;
}

.trackcard-artist {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  color: rgba(51, 35, 22, 0.64);
  font-family: var(--font-mono);
  font-size: 8.5px;
  letter-spacing: 0.03em;
}

.trackcard-meta {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 7px;
  margin-top: 3px;
  color: rgba(51, 35, 22, 0.46);
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.04em;
}

.trackcard-meta i {
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: rgba(51, 35, 22, 0.35);
}

.trackcard-meta .trackcard-state {
  margin-left: 2px;
  padding: 2px 5px;
  border-radius: 2px;
  background: #a84624;
  color: #fff3e3;
  letter-spacing: 0.1em;
}

.trackcard-list {
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 0;
  list-style: none;
  border-top: 1px solid rgba(58, 42, 29, 0.16);
}

.trackcard-row {
  display: flex;
  align-items: center;
  gap: 11px;
  width: 100%;
  min-height: 49px;
  padding: 7px 6px 7px 2px;
  border: 0;
  border-bottom: 1px dashed rgba(58, 42, 29, 0.18);
  background: transparent;
  color: #342317;
  text-align: left;
  cursor: pointer;
  transition: background 130ms ease, padding-left 130ms ease;
}

.trackcard-row:hover:not(:disabled) {
  padding-left: 7px;
  background: rgba(255, 252, 244, 0.52);
}

.trackcard-row.is-current {
  background: rgba(226, 91, 51, 0.08);
  box-shadow: inset 3px 0 0 #ba4a24;
}

.trackcard-row:disabled {
  opacity: 0.5;
  cursor: default;
}

.trackcard-index {
  width: 22px;
  flex: none;
  font-family: var(--font-mono);
  font-size: 8px;
  color: rgba(58, 38, 22, 0.42);
}

.trackcard-row.is-current .trackcard-index {
  color: #a84624;
}

.trackcard-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
}

.trackcard-copy strong {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-size: 11.5px;
  font-weight: 600;
}

.trackcard-copy small {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  color: rgba(50, 35, 22, 0.4);
  font-family: var(--font-mono);
  font-size: 7px;
}

.trackcard-now {
  display: flex;
  align-items: flex-end;
  gap: 2px;
  height: 14px;
  flex: none;
}

.trackcard-now i {
  display: block;
  width: 2px;
  border-radius: 2px;
  background: #b24825;
  animation: meter 700ms ease-in-out infinite alternate;
}

.trackcard-now i:nth-child(1) {
  height: 6px;
}

.trackcard-now i:nth-child(2) {
  height: 12px;
  animation-delay: -300ms;
}

.trackcard-now i:nth-child(3) {
  height: 8px;
  animation-delay: -500ms;
}

.trackcard-duration {
  flex: none;
  color: rgba(50, 35, 22, 0.48);
  font-family: var(--font-mono);
  font-size: 8px;
}

.trackcard-note {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  margin: 0;
  color: rgba(50, 35, 22, 0.5);
  font-size: 10.5px;
  line-height: 1.6;
}

.trackcard-note .app-icon {
  margin-top: 2px;
  flex: none;
}

.trackcard-empty {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  min-height: 120px;
  color: rgba(50, 35, 22, 0.56);
  border: 1px dashed rgba(58, 42, 29, 0.25);
  border-radius: 5px;
}

.close-button {
  min-height: 36px;
  padding: 0 14px;
  font-size: 10.5px;
}

@keyframes meter {
  from {
    transform: scaleY(0.55);
  }
  to {
    transform: scaleY(1);
  }
}
</style>
