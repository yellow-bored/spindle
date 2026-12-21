<script setup lang="ts">
import { computed } from 'vue';
import type { FormFamily, Release } from '../core/types';
import type { SkinDescriptor } from '../skins/types';
import AppIcon from './AppIcon.vue';

const props = defineProps<{
  releases: Release[];
  family: FormFamily;
  skin: SkinDescriptor;
  loadedReleaseId?: string | null;
  draggingReleaseId?: string | null;
  busy?: boolean;
}>();

const emit = defineEmits<{
  (event: 'import'): void;
  (event: 'item-open', release: Release): void;
  (event: 'item-pointerdown', release: Release, pointerEvent: PointerEvent): void;
}>();

const header = computed(() => {
  switch (props.family) {
    case 'cd':
      return { title: 'CD SHELF', subtitle: '光盘架', emptyTitle: '架子上还空着', emptyCopy: '输入一个 B 站 BV 号，把第一张 CD 压出来。', emptyAction: '压第一张 CD' };
    case 'vinyl':
      return { title: 'RECORD CRATE', subtitle: '唱片箱', emptyTitle: '箱子还是空的', emptyCopy: '输入一个 B 站 BV 号，把第一张黑胶压出来。', emptyAction: '压第一张唱片' };
    default:
      return { title: 'CASSETTE RACK', subtitle: '磁带架', emptyTitle: '架子上还空着', emptyCopy: '输入一个 B 站 BV 号，把第一盘磁带压出来。', emptyAction: '压第一盘磁带' };
  }
});

const countLabel = computed(() => `${String(props.releases.length).padStart(2, '0')} TITLES`);

function onPointerDown(event: PointerEvent, release: Release): void {
  if (event.button !== 0) return;
  const button = event.currentTarget as HTMLElement | null;
  try {
    button?.setPointerCapture(event.pointerId);
  } catch {
    // Some webviews do not support pointer capture; the window listeners still work.
  }
  emit('item-pointerdown', release, event);
}

function openRelease(event: MouseEvent, release: Release): void {
  if (event.defaultPrevented) return;
  emit('item-open', release);
}
</script>

<template>
  <aside class="rack" :class="[`is-${family}`]" aria-label="唱片架">
    <div class="rack-header">
      <div class="rack-heading">
        <span class="rack-eyebrow">SPINDLE ARCHIVE</span>
        <div class="rack-title-row">
          <h2>{{ header.title }}</h2>
          <span class="rack-subtitle">{{ header.subtitle }}</span>
        </div>
      </div>
      <div class="rack-meta">
        <span class="rack-count">{{ countLabel }}</span>
        <button type="button" class="rack-add" aria-label="导入新唱片" title="导入新唱片" :disabled="busy" @click="$emit('import')">
          <AppIcon name="plus" :size="17" :stroke-width="2" />
        </button>
      </div>
    </div>

    <div class="rack-body" :class="{ 'is-empty': releases.length === 0 }">
      <div v-if="releases.length === 0" class="rack-empty">
        <span class="empty-mark" aria-hidden="true">
          <span class="empty-reel"></span>
          <span class="empty-reel"></span>
        </span>
        <span class="empty-eyebrow">EMPTY RACK</span>
        <strong>{{ header.emptyTitle }}</strong>
        <p>{{ header.emptyCopy }}</p>
        <button type="button" class="empty-action" :disabled="busy" @click="$emit('import')">
          <AppIcon name="plus" :size="15" :stroke-width="2" />
          {{ header.emptyAction }}
        </button>
      </div>

      <template v-else>
        <div class="rack-grid" :class="`layout-${family}`">
          <button
            v-for="release in releases"
            :key="release.id"
            type="button"
            class="rack-slot"
            :class="{
              'is-loaded': release.id === loadedReleaseId,
              'is-dragging': release.id === draggingReleaseId,
            }"
            draggable="false"
            :title="`${release.title} · 点击编辑，拖到机器上播放`"
            :aria-label="`${release.title}，点击编辑，拖到机器上播放`"
            @pointerdown="onPointerDown($event, release)"
            @click="openRelease($event, release)"
          >
            <component
              :is="skin.rackItem"
              :release="release"
              :active="release.id === loadedReleaseId"
            />
            <span v-if="release.id === loadedReleaseId" class="loaded-pin">ON DECK</span>
            <span class="slot-count">{{ release.tracks.length }} {{ release.tracks.length === 1 ? 'TRACK' : 'TRACKS' }}</span>
          </button>

          <button type="button" class="add-slot" :disabled="busy" @click="$emit('import')">
            <span class="add-mark"><AppIcon name="plus" :size="18" :stroke-width="1.8" /></span>
            <span class="add-copy">
              <strong>再压一张</strong>
              <small>输入 BV 号，加入架子</small>
            </span>
          </button>
        </div>
      </template>
    </div>

    <div class="rack-foot" aria-hidden="true">
      <span>ANALOG MEDIA ONLY</span>
      <span class="rack-foot-dots"><i></i><i></i><i></i></span>
    </div>
  </aside>
</template>

<style scoped>
.rack {
  position: relative;
  width: 352px;
  height: 640px;
  flex: none;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border-radius: 22px;
  border: 1px solid rgba(242, 231, 213, 0.14);
  box-shadow:
    0 30px 60px rgba(0, 0, 0, 0.4),
    0 6px 14px rgba(0, 0, 0, 0.3),
    inset 0 1px 0 rgba(255, 255, 255, 0.08);
  background-color: #17110d;
}

.rack.is-cassette {
  background:
    linear-gradient(180deg, rgba(21, 14, 10, 0.62), rgba(12, 9, 7, 0.88)),
    url('/textures/wood.png') center / cover;
}

.rack.is-cd {
  background:
    linear-gradient(180deg, rgba(23, 26, 29, 0.72), rgba(10, 12, 14, 0.9)),
    url('/textures/brushed.png') center / cover;
}

.rack.is-vinyl {
  background:
    linear-gradient(180deg, rgba(20, 13, 9, 0.45), rgba(12, 9, 7, 0.82)),
    url('/textures/wood-light.png') center / cover;
}

.rack::after {
  content: '';
  position: absolute;
  inset: 0;
  pointer-events: none;
  background:
    linear-gradient(105deg, rgba(255, 255, 255, 0.08), transparent 20%, transparent 78%, rgba(0, 0, 0, 0.18)),
    radial-gradient(ellipse at 50% 0%, rgba(255, 219, 174, 0.12), transparent 42%);
  mix-blend-mode: soft-light;
}

.rack-header {
  position: relative;
  z-index: 2;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 17px 16px 14px 19px;
  border-bottom: 1px solid rgba(242, 231, 213, 0.11);
  background: linear-gradient(180deg, rgba(0, 0, 0, 0.26), rgba(0, 0, 0, 0.06));
  flex: none;
}

.rack-heading {
  display: flex;
  flex-direction: column;
  gap: 5px;
  min-width: 0;
  overflow: hidden;
}

.rack-eyebrow {
  font-family: var(--font-mono);
  font-size: 7.5px;
  letter-spacing: 0.18em;
  color: rgba(242, 231, 213, 0.48);
}

.rack-title-row {
  display: flex;
  align-items: baseline;
  gap: 8px;
  white-space: nowrap;
}

.rack-title-row h2 {
  margin: 0;
  font-family: var(--font-display);
  font-weight: 600;
  font-size: 19px;
  letter-spacing: -0.01em;
  line-height: 1;
  color: var(--cream-strong);
  white-space: nowrap;
}

.rack-subtitle {
  font-family: var(--font-sans);
  font-size: 10px;
  letter-spacing: 0.06em;
  color: rgba(242, 231, 213, 0.48);
  white-space: nowrap;
}

.rack-meta {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: none;
}

.rack-count {
  font-family: var(--font-mono);
  font-size: 7.5px;
  letter-spacing: 0.04em;
  color: rgba(242, 231, 213, 0.5);
  white-space: nowrap;
}

.rack-add {
  display: grid;
  place-items: center;
  width: 30px;
  height: 30px;
  padding: 0;
  color: var(--cream);
  background: rgba(14, 10, 8, 0.55);
  border: 1px solid rgba(242, 231, 213, 0.17);
  border-radius: 50%;
  cursor: pointer;
  transition: border-color 160ms ease, background 160ms ease, transform 160ms ease;
}

.rack-add:hover {
  border-color: rgba(230, 91, 51, 0.8);
  background: rgba(57, 34, 22, 0.74);
}

.rack-add:active {
  transform: scale(0.95);
}

.rack-add:disabled {
  opacity: 0.45;
  cursor: default;
}

.rack-body {
  position: relative;
  z-index: 2;
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
  padding: 15px 15px 12px;
  scrollbar-width: thin;
  scrollbar-color: rgba(242, 231, 213, 0.25) transparent;
}

.rack-body::-webkit-scrollbar {
  width: 6px;
}

.rack-body::-webkit-scrollbar-thumb {
  background: rgba(242, 231, 213, 0.22);
  border-radius: 6px;
}

.rack-body::-webkit-scrollbar-track {
  background: transparent;
}

.rack-grid {
  display: grid;
  align-items: start;
  gap: 15px 13px;
}

.rack-grid.layout-cassette,
.rack-grid.layout-cd {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.rack-grid.layout-vinyl {
  grid-template-columns: minmax(0, 1fr);
  gap: 19px;
}

.rack-slot {
  position: relative;
  display: block;
  width: 100%;
  padding: 0;
  border: 0;
  border-radius: 10px;
  background: transparent;
  color: inherit;
  text-align: left;
  cursor: grab;
  touch-action: none;
  transition: transform 180ms cubic-bezier(0.2, 0.8, 0.2, 1), opacity 180ms ease, filter 180ms ease;
}

.rack-slot:hover {
  transform: translateY(-3px);
  filter: brightness(1.08);
  z-index: 2;
}

.rack-slot:active {
  cursor: grabbing;
}

.rack-slot.is-loaded {
  filter: drop-shadow(0 0 12px rgba(230, 91, 51, 0.24));
}

.rack-slot.is-dragging {
  opacity: 0.28;
  transform: scale(0.96);
  filter: saturate(0.5);
}

.rack-slot :deep(*) {
  pointer-events: none;
}

.loaded-pin {
  position: absolute;
  top: 5px;
  right: 5px;
  z-index: 3;
  padding: 3px 5px 2px;
  border-radius: 3px;
  color: #1b110b;
  background: var(--orange);
  font-family: var(--font-mono);
  font-size: 6px;
  font-weight: 600;
  letter-spacing: 0.1em;
  line-height: 1;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.3);
  pointer-events: none;
}

.slot-count {
  position: absolute;
  left: 6px;
  bottom: -1px;
  font-family: var(--font-mono);
  font-size: 6.5px;
  letter-spacing: 0.08em;
  color: rgba(242, 231, 213, 0.56);
  pointer-events: none;
}

.rack-grid.layout-vinyl .slot-count {
  left: 8px;
  bottom: -10px;
  font-size: 7px;
}

.add-slot {
  grid-column: 1 / -1;
  display: flex;
  align-items: center;
  gap: 11px;
  width: 100%;
  padding: 11px 12px;
  color: rgba(242, 231, 213, 0.74);
  background: rgba(10, 8, 6, 0.28);
  border: 1px dashed rgba(242, 231, 213, 0.22);
  border-radius: 11px;
  text-align: left;
  cursor: pointer;
  transition: border-color 160ms ease, background 160ms ease, color 160ms ease;
}

.add-slot:hover {
  border-color: rgba(230, 91, 51, 0.7);
  background: rgba(82, 41, 23, 0.34);
  color: var(--cream);
}

.add-slot:disabled {
  opacity: 0.5;
  cursor: default;
}

.add-mark {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  flex: none;
  border: 1px solid rgba(242, 231, 213, 0.2);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.14);
}

.add-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.add-copy strong {
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.02em;
}

.add-copy small {
  font-family: var(--font-mono);
  font-size: 8px;
  color: rgba(242, 231, 213, 0.4);
  letter-spacing: 0.02em;
}

.rack-body.is-empty {
  display: flex;
}

.rack-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  align-self: stretch;
  width: 100%;
  padding: 20px 22px;
  text-align: center;
  border: 1px dashed rgba(242, 231, 213, 0.17);
  border-radius: 15px;
  background: linear-gradient(180deg, rgba(0, 0, 0, 0.05), rgba(0, 0, 0, 0.2));
}

.empty-mark {
  display: flex;
  align-items: center;
  gap: 5px;
  margin-bottom: 18px;
}

.empty-reel {
  width: 20px;
  height: 20px;
  border-radius: 50%;
  border: 1px solid rgba(242, 231, 213, 0.35);
  background:
    radial-gradient(circle, transparent 0 24%, rgba(242, 231, 213, 0.35) 25% 27%, transparent 28%),
    repeating-conic-gradient(rgba(242, 231, 213, 0.25) 0 12deg, transparent 12deg 60deg);
}

.empty-eyebrow {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.2em;
  color: rgba(242, 231, 213, 0.45);
}

.rack-empty strong {
  margin-top: 10px;
  font-family: var(--font-display);
  font-size: 24px;
  font-weight: 500;
  letter-spacing: -0.01em;
  color: var(--cream-strong);
}

.rack-empty p {
  margin: 10px 0 18px;
  max-width: 220px;
  color: rgba(242, 231, 213, 0.56);
  font-size: 11.5px;
  line-height: 1.7;
}

.empty-action {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 9px 14px;
  color: #1c120c;
  background: linear-gradient(180deg, #f3a77f, var(--orange));
  border: 1px solid rgba(255, 212, 183, 0.6);
  border-radius: 9px;
  font-size: 11.5px;
  font-weight: 700;
  cursor: pointer;
  box-shadow: 0 8px 16px rgba(0, 0, 0, 0.22), inset 0 1px 0 rgba(255, 255, 255, 0.3);
}

.empty-action:hover {
  filter: brightness(1.08);
}

.rack-foot {
  position: relative;
  z-index: 2;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 9px 18px 11px;
  border-top: 1px solid rgba(242, 231, 213, 0.08);
  font-family: var(--font-mono);
  font-size: 6.5px;
  letter-spacing: 0.16em;
  color: rgba(242, 231, 213, 0.33);
  background: rgba(0, 0, 0, 0.15);
  flex: none;
}

.rack-foot-dots {
  display: flex;
  gap: 4px;
}

.rack-foot-dots i {
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: rgba(242, 231, 213, 0.24);
}

.rack-foot-dots i:first-child {
  background: var(--orange);
}
</style>
