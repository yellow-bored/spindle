<script setup lang="ts">
import { onBeforeUnmount, watch } from 'vue';
import AppIcon from './AppIcon.vue';

const props = withDefaults(
  defineProps<{
    open: boolean;
    eyebrow?: string;
    title: string;
    subtitle?: string;
    size?: 'sm' | 'md' | 'lg';
    tone?: 'paper' | 'dark';
  }>(),
  { eyebrow: 'SPINDLE SERVICE CARD', subtitle: '', size: 'md', tone: 'paper' },
);

const emit = defineEmits<{ (event: 'close'): void }>();

function onKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') {
    event.preventDefault();
    emit('close');
  }
}

onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown));

watch(
  () => props.open,
  (open) => {
    if (open) window.addEventListener('keydown', onKeydown);
    else window.removeEventListener('keydown', onKeydown);
  },
);

function closeFromScrim(event: PointerEvent): void {
  if (event.target === event.currentTarget) emit('close');
}
</script>

<template>
  <Teleport to="body">
    <Transition name="sheet">
      <div v-if="open" class="sheet-scrim" @pointerdown="closeFromScrim">
        <section
          class="sheet-card"
          :class="[`size-${size}`, `tone-${tone}`]"
          role="dialog"
          aria-modal="true"
          :aria-label="title"
        >
          <div class="sheet-paper-edge" aria-hidden="true"></div>
          <header class="sheet-head">
            <div class="sheet-heading">
              <span class="sheet-eyebrow">{{ eyebrow }}</span>
              <h2>{{ title }}</h2>
              <p v-if="subtitle">{{ subtitle }}</p>
            </div>
            <button type="button" class="sheet-close" aria-label="关闭" title="关闭" @click="emit('close')">
              <AppIcon name="close" :size="18" />
            </button>
          </header>
          <div class="sheet-body">
            <slot />
          </div>
          <footer v-if="$slots.footer" class="sheet-foot">
            <slot name="footer" />
          </footer>
        </section>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.sheet-scrim {
  position: fixed;
  inset: 0;
  z-index: 100;
  display: flex;
  justify-content: flex-end;
  align-items: stretch;
  padding: 26px 28px;
  background:
    linear-gradient(90deg, rgba(5, 4, 3, 0.26), rgba(5, 4, 3, 0.54)),
    rgba(5, 4, 3, 0.18);
  backdrop-filter: blur(3px);
  -webkit-backdrop-filter: blur(3px);
  overflow-y: auto;
}

.sheet-card {
  position: relative;
  display: flex;
  flex-direction: column;
  align-self: center;
  width: 540px;
  max-height: calc(100vh - 52px);
  overflow: hidden;
  border-radius: 5px 5px 5px 5px;
  color: #2b1f15;
  background:
    linear-gradient(115deg, rgba(255, 255, 255, 0.34), transparent 30%, transparent 78%, rgba(79, 52, 27, 0.07)),
    url('/textures/paper.png') center / cover,
    #e7dac2;
  border: 1px solid rgba(45, 29, 17, 0.32);
  box-shadow:
    0 38px 80px rgba(0, 0, 0, 0.52),
    0 8px 18px rgba(0, 0, 0, 0.32),
    inset 0 0 0 1px rgba(255, 250, 238, 0.3);
}

.sheet-card.size-sm {
  width: 430px;
}

.sheet-card.size-lg {
  width: 610px;
}

.sheet-card::before {
  content: '';
  position: absolute;
  z-index: 0;
  inset: 0;
  pointer-events: none;
  background:
    linear-gradient(90deg, rgba(60, 40, 22, 0.08), transparent 4%, transparent 96%, rgba(60, 40, 22, 0.08)),
    url('/textures/grain.png') center / 420px auto;
  opacity: 0.45;
  mix-blend-mode: multiply;
}

.sheet-paper-edge {
  position: absolute;
  z-index: 0;
  top: 0;
  bottom: 0;
  left: 0;
  width: 6px;
  background: linear-gradient(180deg, #bb5733 0 16%, #d2aa7b 16% 100%);
  opacity: 0.8;
}

.sheet-head {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 20px;
  padding: 26px 28px 18px 34px;
  border-bottom: 1px solid rgba(58, 42, 29, 0.18);
}

.sheet-heading {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.sheet-eyebrow {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.19em;
  color: rgba(84, 52, 28, 0.62);
}

.sheet-heading h2 {
  margin: 0;
  font-family: var(--font-display);
  font-size: 32px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: -0.025em;
  color: #2b1f15;
  font-variation-settings: 'SOFT' 40, 'WONK' 1, 'opsz' 48;
}

.sheet-heading p {
  margin: 2px 0 0;
  max-width: 440px;
  color: rgba(48, 33, 21, 0.64);
  font-size: 11.5px;
  line-height: 1.65;
}

.sheet-close {
  display: grid;
  place-items: center;
  width: 30px;
  height: 30px;
  flex: none;
  padding: 0;
  border: 1px solid rgba(58, 42, 29, 0.32);
  border-radius: 50%;
  background: rgba(255, 253, 247, 0.38);
  color: #3c2b1e;
  cursor: pointer;
  transition: background 140ms ease, transform 140ms ease;
}

.sheet-close:hover {
  background: rgba(255, 253, 247, 0.92);
  transform: rotate(3deg);
}

.sheet-body {
  position: relative;
  z-index: 1;
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 8px 28px 24px 34px;
  scrollbar-width: thin;
  scrollbar-color: rgba(77, 52, 30, 0.26) transparent;
}

.sheet-body::-webkit-scrollbar {
  width: 6px;
}

.sheet-body::-webkit-scrollbar-thumb {
  border-radius: 6px;
  background: rgba(77, 52, 30, 0.24);
}

.sheet-foot {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
  padding: 14px 28px 16px 34px;
  border-top: 1px solid rgba(58, 42, 29, 0.18);
  background: rgba(93, 63, 34, 0.04);
}

.sheet-enter-active,
.sheet-leave-active {
  transition: opacity 200ms ease;
}

.sheet-enter-active .sheet-card,
.sheet-leave-active .sheet-card {
  transition: transform 220ms cubic-bezier(0.2, 0.8, 0.2, 1), opacity 200ms ease;
}

.sheet-enter-from,
.sheet-leave-to {
  opacity: 0;
}

.sheet-enter-from .sheet-card,
.sheet-leave-to .sheet-card {
  opacity: 0;
  transform: translateY(16px) scale(0.985);
}

.tone-dark {
  color: var(--cream);
  background:
    linear-gradient(115deg, rgba(255, 220, 180, 0.08), transparent 30%, transparent 78%, rgba(0, 0, 0, 0.14)),
    #1a130e;
  border-color: rgba(242, 231, 213, 0.16);
}

.tone-dark::before {
  opacity: 0.2;
}

.tone-dark .sheet-paper-edge {
  background: linear-gradient(180deg, #a83f1f 0 16%, #5a4531 16% 100%);
}
</style>
