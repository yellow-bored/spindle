<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { coverPalette } from '../core/palette';

const props = withDefaults(
  defineProps<{
    src?: string | null;
    title: string;
    artist?: string;
    subtitle?: string;
    contain?: boolean;
  }>(),
  { src: '', artist: '', subtitle: '', contain: false },
);

const failed = ref(false);
watch(
  () => props.src,
  () => {
    failed.value = false;
  },
);

const palette = computed(() => coverPalette(props.title, props.artist));
const showImage = computed(() => Boolean(props.src) && !failed.value);
const fallbackStyle = computed(() => ({
  '--cover-bg': palette.value.background,
  '--cover-accent': palette.value.accent,
  '--cover-ink': palette.value.ink,
  '--cover-glow': palette.value.glow,
}));
</script>

<template>
  <div class="cover-art" :class="{ 'is-contain': contain }">
    <img
      v-if="showImage"
      class="cover-image"
      :src="src ?? ''"
      :alt="`${title} 封面`"
      draggable="false"
      @error="failed = true"
    />
    <div v-else class="cover-fallback" :style="fallbackStyle" aria-hidden="true">
      <div class="fallback-disc" />
      <div class="fallback-rule" />
      <div class="fallback-copy">
        <span class="fallback-kicker">SPINDLE EDITION</span>
        <span class="fallback-title">{{ title }}</span>
        <span class="fallback-artist">{{ artist || 'Unknown artist' }}</span>
      </div>
      <span class="fallback-subtitle">{{ subtitle || 'ANALOG SESSION' }}</span>
    </div>
    <div class="cover-sheen" aria-hidden="true" />
  </div>
</template>

<style scoped>
.cover-art {
  position: relative;
  width: 100%;
  height: 100%;
  overflow: hidden;
  background: #1b1511;
  isolation: isolate;
}

.cover-image {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.cover-art.is-contain .cover-image {
  object-fit: contain;
}

.cover-fallback {
  position: relative;
  width: 100%;
  height: 100%;
  overflow: hidden;
  color: var(--cover-ink);
  background:
    radial-gradient(circle at 74% 24%, rgba(255, 255, 255, 0.12), transparent 34%),
    linear-gradient(135deg, var(--cover-bg), color-mix(in srgb, var(--cover-bg) 72%, #0d0a08));
}

.fallback-disc {
  position: absolute;
  width: 60%;
  aspect-ratio: 1;
  right: -10%;
  top: 6%;
  border-radius: 50%;
  background:
    radial-gradient(circle at 50% 50%, var(--cover-bg) 0 16%, var(--cover-accent) 16% 37%, var(--cover-bg) 37% 39%, var(--cover-accent) 39% 100%);
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.14) inset, 0 12px 40px rgba(0, 0, 0, 0.26);
}

.fallback-rule {
  position: absolute;
  left: 0;
  right: 0;
  top: 63%;
  height: 4%;
  background: var(--cover-ink);
  opacity: 0.92;
}

.fallback-copy {
  position: absolute;
  left: 9%;
  right: 9%;
  bottom: 10%;
  display: flex;
  flex-direction: column;
  gap: 0.35em;
}

.fallback-kicker,
.fallback-subtitle {
  font-family: var(--font-mono);
  font-size: clamp(5px, 1.15cqw, 12px);
  letter-spacing: 0.14em;
  opacity: 0.82;
}

.fallback-title {
  font-family: var(--font-display);
  font-weight: 600;
  font-size: clamp(12px, 4.4cqw, 42px);
  line-height: 0.94;
  letter-spacing: -0.03em;
  text-wrap: balance;
}

.fallback-artist {
  font-family: var(--font-mono);
  font-size: clamp(6px, 1.55cqw, 15px);
  letter-spacing: 0.06em;
  text-transform: uppercase;
  opacity: 0.88;
}

.fallback-subtitle {
  position: absolute;
  top: 8%;
  left: 9%;
  opacity: 0.72;
}

.cover-sheen {
  position: absolute;
  inset: 0;
  pointer-events: none;
  background:
    linear-gradient(115deg, rgba(255, 255, 255, 0.12) 0%, transparent 24%, transparent 76%, rgba(0, 0, 0, 0.16) 100%),
    linear-gradient(to bottom, transparent 70%, rgba(0, 0, 0, 0.16));
  mix-blend-mode: soft-light;
}

/* Each consumer establishes an inline-size container so the fallback type scales. */
.cover-art {
  container-type: inline-size;
}
</style>
