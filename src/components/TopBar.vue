<script setup lang="ts">
import type { FormFamily } from '../core/types';
import type { SkinDescriptor } from '../skins/types';
import { FAMILIES } from '../skins/types';
import AppIcon from './AppIcon.vue';

const props = defineProps<{
  activeFamily: FormFamily;
  skins: SkinDescriptor[];
  activeSkin: SkinDescriptor;
  busy?: boolean;
}>();

const emit = defineEmits<{
  (event: 'select-family', family: FormFamily): void;
  (event: 'cycle-skin'): void;
  (event: 'import'): void;
  (event: 'settings'): void;
  (event: 'drag-window'): void;
}>();

function startDrag(event: PointerEvent): void {
  if (event.button !== 0) return;
  const target = event.target as HTMLElement | null;
  if (target?.closest('button, input, select, textarea, a')) return;
  emit('drag-window');
}

function nextModel(): void {
  if (props.skins.length > 1) emit('cycle-skin');
}
</script>

<template>
  <header class="topbar">
    <div class="brand" title="按住拖动窗口" @pointerdown="startDrag">
      <span class="brand-mark" aria-hidden="true">
        <svg viewBox="0 0 44 44">
          <circle cx="22" cy="22" r="20" fill="#17120f" stroke="#c8b595" stroke-width="1.5" />
          <circle cx="22" cy="22" r="15.5" fill="none" stroke="rgba(242,231,213,.28)" stroke-width="1" />
          <circle cx="22" cy="22" r="10" fill="#e65b33" />
          <circle cx="22" cy="22" r="3.4" fill="#17120f" />
          <circle cx="22" cy="22" r="1.3" fill="#f2e7d5" />
        </svg>
      </span>
      <span class="brand-copy">
        <strong>SPINDLE</strong>
        <small>DESKTOP PHONOGRAPH</small>
      </span>
    </div>

    <div class="drag-strip" aria-hidden="true" @pointerdown="startDrag">
      <span></span>
    </div>

    <div class="format-switch" role="group" aria-label="选择播放形式">
      <span class="format-caption">FORMAT</span>
      <div class="format-options">
        <button
          v-for="family in FAMILIES"
          :key="family.id"
          type="button"
          class="format-button"
          :class="{ 'is-active': activeFamily === family.id }"
          :aria-pressed="activeFamily === family.id"
          :title="family.tagline"
          @click="$emit('select-family', family.id)"
        >
          <span class="format-led" aria-hidden="true"></span>
          {{ family.shortLabel }}
        </button>
      </div>
    </div>

    <div class="topbar-spacer" @pointerdown="startDrag"></div>

    <button
      v-if="skins.length > 1"
      type="button"
      class="model-chip"
      :title="`点击更换机型：${activeSkin.name}`"
      @click="nextModel"
    >
      <span class="model-copy">
        <small>MODEL</small>
        <strong>{{ activeSkin.name }}</strong>
      </span>
      <span class="model-pips" aria-hidden="true">
        <i
          v-for="(skin, index) in skins"
          :key="skin.id"
          :class="{ 'is-active': index === props.skins.findIndex((item) => item.id === activeSkin.id) }"
        ></i>
      </span>
    </button>
    <div v-else class="model-chip is-static" :title="activeSkin.name">
      <span class="model-copy">
        <small>MODEL</small>
        <strong>{{ activeSkin.name }}</strong>
      </span>
    </div>

    <button type="button" class="import-button" :disabled="busy" @click="$emit('import')">
      <AppIcon name="plus" :size="16" :stroke-width="2" />
      <span>导入 BV</span>
    </button>
    <button type="button" class="tune-button" aria-label="调校" title="调校" @click="$emit('settings')">
      <AppIcon name="tune" :size="20" />
    </button>
  </header>
</template>

<style scoped>
.topbar {
  position: relative;
  z-index: 30;
  height: 44px;
  display: flex;
  align-items: center;
  gap: 10px;
  flex: none;
}

.brand {
  display: flex;
  align-items: center;
  gap: 10px;
  cursor: grab;
  height: 44px;
  flex: none;
  padding: 0 22px 0 4px;
  border-radius: 15px;
  background: linear-gradient(90deg, rgba(13, 10, 8, 0.76), rgba(13, 10, 8, 0.38) 58%, transparent);
}

.brand:active {
  cursor: grabbing;
}

.brand-mark {
  width: 34px;
  height: 34px;
  filter: drop-shadow(0 4px 8px rgba(0, 0, 0, 0.35));
}

.brand-mark svg {
  width: 100%;
  height: 100%;
  display: block;
}

.brand-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  line-height: 1;
}

.brand-copy strong {
  font-family: var(--font-display);
  font-size: 20px;
  letter-spacing: 0.045em;
  color: var(--cream-strong);
  font-variation-settings: 'SOFT' 40, 'WONK' 1, 'opsz' 32;
}

.brand-copy small {
  font-family: var(--font-mono);
  font-size: 8.5px;
  letter-spacing: 0.19em;
  color: rgba(242, 231, 213, 0.58);
}

.drag-strip {
  width: 28px;
  height: 44px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: grab;
  opacity: 0.38;
  filter: drop-shadow(0 1px 2px rgba(0, 0, 0, 0.7));
  transition: opacity 150ms ease;
}

.drag-strip:hover {
  opacity: 0.7;
}

.drag-strip span {
  width: 14px;
  height: 18px;
  background-image: radial-gradient(circle, var(--cream) 1px, transparent 1.4px);
  background-size: 5px 5px;
}

.topbar-spacer {
  flex: 1;
  min-width: 12px;
  height: 44px;
  cursor: grab;
}

.format-switch {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 38px;
  padding: 0 12px 0 14px;
  background:
    linear-gradient(180deg, rgba(80, 64, 50, 0.92), rgba(24, 19, 15, 0.94)),
    rgba(25, 20, 16, 0.94);
  border: 1px solid rgba(242, 231, 213, 0.12);
  border-radius: 12px;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.10), 0 8px 16px rgba(0, 0, 0, 0.22);
  flex: none;
}

.format-caption {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.17em;
  color: rgba(242, 231, 213, 0.46);
}

.format-options {
  display: flex;
  align-items: center;
  gap: 3px;
}

.format-button {
  position: relative;
  display: flex;
  align-items: center;
  gap: 6px;
  border: 0;
  background: transparent;
  color: rgba(242, 231, 213, 0.6);
  font-family: var(--font-mono);
  font-size: 10px;
  letter-spacing: 0.1em;
  padding: 7px 9px;
  border-radius: 7px;
  cursor: pointer;
  transition: color 180ms ease, background 180ms ease, box-shadow 180ms ease;
}

.format-button:hover {
  color: var(--cream);
}

.format-button.is-active {
  color: var(--ink);
  background: linear-gradient(180deg, #f3e4cb, #ccb692);
  box-shadow: 0 1px 0 rgba(255, 255, 255, 0.55) inset, 0 2px 5px rgba(0, 0, 0, 0.35);
}

.format-led {
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: rgba(242, 231, 213, 0.3);
}

.format-button.is-active .format-led {
  background: var(--orange-deep);
  box-shadow: none;
}

.model-chip {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 38px;
  padding: 0 12px 0 14px;
  background: #19130f;
  border: 1px solid rgba(242, 231, 213, 0.12);
  border-radius: 12px;
  color: var(--cream);
  cursor: pointer;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.08), 0 8px 16px rgba(0, 0, 0, 0.22);
  flex: none;
  transition: border-color 180ms ease, transform 180ms ease;
}

.model-chip:hover:not(.is-static) {
  border-color: rgba(230, 91, 51, 0.65);
}

.model-chip:active:not(.is-static) {
  transform: translateY(1px);
}

.model-chip.is-static {
  cursor: default;
}

.model-copy {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 1px;
  line-height: 1;
}

.model-copy small {
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.17em;
  color: rgba(242, 231, 213, 0.44);
}

.model-copy strong {
  font-size: 11.5px;
  font-weight: 600;
  letter-spacing: 0.015em;
  color: var(--cream);
}

.model-pips {
  display: flex;
  gap: 4px;
}

.model-pips i {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: rgba(242, 231, 213, 0.2);
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.4);
}

.model-pips i.is-active {
  background: var(--orange);
  box-shadow: 0 0 7px rgba(230, 91, 51, 0.7);
}

.import-button {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  height: 36px;
  padding: 0 14px;
  color: #1c120c;
  background: linear-gradient(180deg, #f5a67f, var(--orange));
  border: 1px solid #f1b089;
  border-radius: 10px;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.02em;
  cursor: pointer;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.35), 0 8px 16px rgba(0, 0, 0, 0.28);
  transition: filter 160ms ease, transform 160ms ease;
  flex: none;
}

.import-button:hover {
  filter: brightness(1.08);
}

.import-button:active {
  transform: translateY(1px);
}

.import-button:disabled {
  opacity: 0.55;
  cursor: default;
}

.tune-button {
  display: grid;
  place-items: center;
  width: 36px;
  height: 36px;
  color: var(--cream);
  background: rgba(23, 18, 14, 0.86);
  border: 1px solid rgba(242, 231, 213, 0.16);
  border-radius: 50%;
  cursor: pointer;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.09), 0 6px 13px rgba(0, 0, 0, 0.25);
  transition: border-color 160ms ease, background 160ms ease, transform 160ms ease;
  flex: none;
}

.tune-button:hover {
  border-color: rgba(230, 91, 51, 0.7);
  background: rgba(41, 29, 21, 0.9);
}

.tune-button:active {
  transform: translateY(1px);
}
</style>
