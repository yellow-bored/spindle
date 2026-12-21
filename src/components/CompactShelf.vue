<script setup lang="ts">
import { computed } from 'vue';
import type { Release } from '../core/types';
import type { SkinDescriptor } from '../skins/types';
import { FAMILIES } from '../skins/types';
import AppIcon from './AppIcon.vue';

const props = defineProps<{
  releases: Release[];
  skin: SkinDescriptor;
  loadedReleaseId?: string | null;
  draggingReleaseId?: string | null;
  busy?: boolean;
  error?: boolean;
  canEject?: boolean;
}>();

const emit = defineEmits<{
  (event: 'import'): void;
  (event: 'item-open', release: Release): void;
  (event: 'item-pointerdown', release: Release, pointerEvent: PointerEvent): void;
  (event: 'mode-cycle'): void;
  (event: 'tracks'): void;
  (event: 'settings'): void;
  (event: 'retry'): void;
  (event: 'eject'): void;
  (event: 'drag-window'): void;
}>();

const modeLabel = computed(
  () => FAMILIES.find((family) => family.id === props.skin.family)?.shortLabel ?? 'TAPE',
);

function onPointerDown(event: PointerEvent, release: Release): void {
  if (event.button !== 0) return;
  const element = event.currentTarget as HTMLElement | null;
  try {
    element?.setPointerCapture(event.pointerId);
  } catch {
    // Some WebViews do not support pointer capture; the shell listens on window.
  }
  emit('item-pointerdown', release, event);
}

function onItemClick(release: Release): void {
  emit('item-open', release);
}
</script>

<template>
  <aside class="compact-shelf" :class="`is-${skin.family}`" aria-label="唱片架">
    <div class="shelf-top">
      <span class="shelf-grip" title="拖动窗口" aria-hidden="true" @pointerdown.stop.prevent="emit('drag-window')">
        <i></i><i></i><i></i>
      </span>
      <button
        type="button"
        class="shelf-mode"
        :title="`切换播放形式 · 当前 ${modeLabel}`"
        :aria-label="`切换播放形式，当前 ${modeLabel}`"
        @click="emit('mode-cycle')"
      >
        {{ modeLabel }}
      </button>
      <span class="shelf-spacer"></span>
      <button
        v-if="error"
        type="button"
        class="shelf-tool"
        aria-label="重试读取音频"
        title="重试读取音频"
        @click="emit('retry')"
      >
        <AppIcon name="refresh" :size="14" />
      </button>
      <button
        v-if="canEject"
        type="button"
        class="shelf-tool"
        aria-label="取下唱片"
        title="取下唱片"
        @click="emit('eject')"
      >
        <AppIcon name="eject" :size="14" />
      </button>
      <button
        type="button"
        class="shelf-tool"
        aria-label="曲目"
        title="曲目"
        :disabled="!loadedReleaseId"
        @click="emit('tracks')"
      >
        <AppIcon name="tracks" :size="14" />
      </button>
      <button
        type="button"
        class="shelf-tool"
        aria-label="调校"
        title="调校"
        @click="emit('settings')"
      >
        <AppIcon name="tune" :size="14" />
      </button>
      <button
        type="button"
        class="shelf-tool shelf-add"
        aria-label="导入新唱片"
        title="导入新唱片"
        :disabled="busy"
        @click="emit('import')"
      >
        <AppIcon name="plus" :size="15" :stroke-width="2" />
      </button>
    </div>

    <div class="shelf-body">
      <div v-if="releases.length === 0" class="shelf-empty">
        <AppIcon name="note" :size="22" />
        <span>架上还没有唱片</span>
        <button type="button" :disabled="busy" @click="emit('import')">导入一个 BV</button>
      </div>

      <div v-else class="shelf-grid">
        <button
          v-for="release in releases"
          :key="release.id"
          type="button"
          class="shelf-item"
          :class="{
            'is-loaded': release.id === loadedReleaseId,
            'is-dragging': release.id === draggingReleaseId,
          }"
          :title="`${release.title} · ${release.artist}`"
          :aria-label="`${release.title}，${release.artist}。点击打开制作台，拖动放入机器。`"
          @pointerdown="onPointerDown($event, release)"
          @click="onItemClick(release)"
        >
          <component
            :is="skin.rackItem"
            :release="release"
            :active="release.id === loadedReleaseId"
          />
        </button>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.compact-shelf {
  display: flex;
  flex-direction: column;
  width: 100%;
  height: 100%;
  min-height: 0;
  overflow: hidden;
  color: var(--cream);
  background:
    linear-gradient(160deg, rgba(255, 255, 255, 0.05), transparent 42%),
    linear-gradient(180deg, rgba(29, 23, 18, 0.96), rgba(13, 11, 9, 0.97));
  border: 1px solid rgba(236, 211, 154, 0.22);
  border-radius: 7px;
  box-shadow: 0 14px 28px rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.06);
  animation: shelf-reveal 160ms ease-out;
  backdrop-filter: blur(8px);
}

.shelf-top {
  display: flex;
  align-items: center;
  gap: 3px;
  flex: none;
  height: 34px;
  padding: 0 6px;
  border-bottom: 1px solid rgba(236, 211, 154, 0.13);
  background: rgba(9, 8, 7, 0.35);
}

.shelf-grip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 3px;
  width: 22px;
  height: 28px;
  flex: none;
  cursor: grab;
  opacity: 0.68;
}

.shelf-grip:active {
  cursor: grabbing;
}

.shelf-grip i {
  width: 2px;
  height: 11px;
  border-radius: 2px;
  background: var(--cream-dim);
}

.shelf-mode {
  height: 22px;
  padding: 0 7px;
  border: 1px solid rgba(236, 211, 154, 0.22);
  border-radius: 3px;
  background: rgba(255, 255, 255, 0.04);
  color: var(--brass-bright);
  font-family: var(--font-mono);
  font-size: 8px;
  font-weight: 500;
  letter-spacing: 0.1em;
  cursor: pointer;
}

.shelf-mode:hover {
  border-color: rgba(236, 211, 154, 0.5);
  background: rgba(255, 255, 255, 0.08);
}

.shelf-spacer {
  flex: 1;
}

.shelf-tool {
  display: grid;
  place-items: center;
  width: 24px;
  height: 24px;
  flex: none;
  padding: 0;
  border: 0;
  border-radius: 4px;
  background: transparent;
  color: var(--cream-dim);
  cursor: pointer;
  opacity: 0.8;
  transition: opacity 120ms ease, background 120ms ease, color 120ms ease;
}

.shelf-tool:hover:not(:disabled) {
  background: rgba(255, 255, 255, 0.09);
  color: var(--cream-strong);
  opacity: 1;
}

.shelf-tool:disabled {
  cursor: default;
  opacity: 0.25;
}

.shelf-add {
  color: var(--brass-bright);
}

.shelf-body {
  flex: 1;
  min-height: 0;
  overflow-x: hidden;
  overflow-y: auto;
  padding: 8px;
  scrollbar-width: thin;
  scrollbar-color: rgba(236, 211, 154, 0.25) transparent;
}

.shelf-body::-webkit-scrollbar {
  width: 5px;
}

.shelf-body::-webkit-scrollbar-thumb {
  background: rgba(236, 211, 154, 0.25);
  border-radius: 4px;
}

.shelf-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
  align-content: start;
}

.shelf-item {
  display: block;
  width: 100%;
  padding: 0;
  border: 0;
  border-radius: 4px;
  background: transparent;
  color: inherit;
  text-align: left;
  cursor: grab;
  transition: transform 140ms ease, opacity 140ms ease, filter 140ms ease;
  touch-action: none;
}

.shelf-item:hover {
  transform: translateY(-1px);
  filter: brightness(1.05);
}

.shelf-item:active {
  cursor: grabbing;
}

.shelf-item:focus-visible {
  outline: 2px solid var(--orange-glow);
  outline-offset: 2px;
}

.shelf-item.is-loaded {
  box-shadow: 0 0 0 1px rgba(236, 211, 154, 0.55);
}

.shelf-item.is-dragging {
  opacity: 0.35;
}

.shelf-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  height: 100%;
  min-height: 150px;
  color: rgba(242, 231, 213, 0.5);
  text-align: center;
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
}

.shelf-empty svg {
  opacity: 0.45;
}

.shelf-empty button {
  margin-top: 3px;
  padding: 5px 10px;
  border: 1px solid rgba(236, 211, 154, 0.24);
  border-radius: 3px;
  background: rgba(255, 255, 255, 0.03);
  color: var(--brass-bright);
  font-size: 9px;
  cursor: pointer;
}

.shelf-empty button:hover {
  border-color: rgba(236, 211, 154, 0.5);
  background: rgba(255, 255, 255, 0.07);
}

@keyframes shelf-reveal {
  from {
    opacity: 0;
    transform: translateX(6px);
  }
  to {
    opacity: 1;
    transform: translateX(0);
  }
}
</style>
