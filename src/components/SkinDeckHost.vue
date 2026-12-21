<script setup lang="ts">
import type { DeckModel } from '../core/types';
import type { SkinDescriptor } from '../skins/types';

const props = defineProps<{
  skin: SkinDescriptor;
  model: DeckModel;
  dragArmed?: boolean;
  dropActive?: boolean;
}>();

const emit = defineEmits<{
  (event: 'toggle'): void;
  (event: 'pause'): void;
  (event: 'eject'): void;
  (event: 'next'): void;
  (event: 'previous'): void;
  (event: 'scan-start', direction: -1 | 1): void;
  (event: 'scan-end'): void;
  (event: 'open-tracks'): void;
}>();
</script>

<template>
  <div class="deck-host" data-drop-zone="deck" :class="{ 'is-drag-armed': dragArmed, 'is-drop-active': dropActive }">
    <component
      :is="skin.deck"
      :model="model"
      :interactive="true"
      @toggle="emit('toggle')"
      @pause="emit('pause')"
      @eject="emit('eject')"
      @next="emit('next')"
      @previous="emit('previous')"
      @scan-start="(direction: -1 | 1) => emit('scan-start', direction)"
      @scan-end="emit('scan-end')"
      @open-tracks="emit('open-tracks')"
    />

    <Transition name="drop-hint">
      <div v-if="dragArmed" class="drop-overlay" :class="{ 'is-over': dropActive }" aria-hidden="true">
        <span class="drop-reticle"></span>
        <div class="drop-caption">
          <strong>{{ dropActive ? '松开，放上去' : '拖到机器上' }}</strong>
          <small>{{ dropActive ? 'DROP TO LOAD' : 'MOVE OVER THE DECK' }}</small>
        </div>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.deck-host {
  position: relative;
  width: 780px;
  height: 560px;
  display: grid;
  place-items: center;
  flex: none;
  animation: spindle-fade-up 360ms cubic-bezier(0.2, 0.8, 0.2, 1) both;
}

.deck-host > :not(.drop-overlay) {
  position: relative;
  z-index: 1;
}

.drop-overlay {
  position: absolute;
  z-index: 4;
  inset: 36px 16px 28px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: flex-end;
  padding-bottom: 34px;
  pointer-events: none;
  border: 1.5px dashed rgba(242, 231, 213, 0.26);
  border-radius: 36px;
  background:
    radial-gradient(ellipse at 50% 52%, rgba(230, 91, 51, 0.07), transparent 58%),
    rgba(7, 5, 4, 0.08);
  transition: border-color 180ms ease, background 180ms ease, box-shadow 180ms ease;
}

.drop-overlay.is-over {
  border-color: rgba(255, 174, 116, 0.86);
  background:
    radial-gradient(ellipse at 50% 52%, rgba(230, 91, 51, 0.16), transparent 64%),
    rgba(20, 10, 6, 0.18);
  box-shadow: inset 0 0 40px rgba(230, 91, 51, 0.1), 0 0 30px rgba(230, 91, 51, 0.08);
}

.drop-reticle {
  position: absolute;
  top: 48%;
  left: 50%;
  width: 410px;
  height: 300px;
  transform: translate(-50%, -50%);
  border: 1px solid rgba(242, 231, 213, 0.09);
  border-radius: 50%;
  opacity: 0.6;
  transition: border-color 180ms ease, transform 220ms ease;
}

.drop-reticle::before,
.drop-reticle::after {
  content: '';
  position: absolute;
  inset: 18%;
  border: 1px solid rgba(242, 231, 213, 0.08);
  border-radius: 50%;
}

.drop-reticle::after {
  inset: 38%;
}

.drop-overlay.is-over .drop-reticle {
  border-color: rgba(255, 174, 116, 0.32);
  transform: translate(-50%, -50%) scale(1.03);
}

.drop-caption {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  padding: 8px 17px 7px;
  color: rgba(242, 231, 213, 0.86);
  border: 1px solid rgba(242, 231, 213, 0.16);
  border-radius: 8px;
  background: rgba(15, 11, 8, 0.82);
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.36);
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
  text-shadow: 0 2px 5px rgba(0, 0, 0, 0.5);
  transition: color 180ms ease;
}

.drop-caption strong {
  font-family: var(--font-display);
  font-weight: 500;
  font-size: 22px;
  letter-spacing: 0.01em;
}

.drop-caption small {
  font-family: var(--font-mono);
  font-size: 7.5px;
  letter-spacing: 0.18em;
  opacity: 0.56;
}

.drop-overlay.is-over .drop-caption {
  color: var(--cream-strong);
}

.drop-hint-enter-active,
.drop-hint-leave-active {
  transition: opacity 180ms ease, transform 180ms ease;
}

.drop-hint-enter-from,
.drop-hint-leave-to {
  opacity: 0;
  transform: scale(0.985);
}
</style>
