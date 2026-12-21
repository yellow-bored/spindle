<script setup lang="ts">
import type { Release } from '../../../core/types';
import FieldCassette from '../field/FieldCassette.vue';

withDefaults(
  defineProps<{
    release: Release;
    active?: boolean;
    ghost?: boolean;
  }>(),
  { active: false, ghost: false },
);
</script>

<template>
  <div class="studio-rack-item" :class="{ 'is-active': active, 'is-ghost': ghost }">
    <FieldCassette :release="release" theme="studio" />
  </div>
</template>

<style scoped>
.studio-rack-item {
  position: relative;
  width: 100%;
  aspect-ratio: 1.58;
  filter: drop-shadow(0 8px 7px rgba(0, 0, 0, 0.34));
  transition: filter 180ms ease, transform 180ms ease;
}

.studio-rack-item::after {
  content: '';
  position: absolute;
  z-index: -1;
  left: 6%;
  right: 6%;
  bottom: -12%;
  height: 14%;
  border-radius: 50%;
  background: rgba(0, 0, 0, 0.42);
  filter: blur(6px);
}

.studio-rack-item.is-active {
  filter: drop-shadow(0 8px 8px rgba(0, 0, 0, 0.34)) drop-shadow(0 0 11px rgba(226, 166, 91, 0.26));
}

.studio-rack-item.is-ghost {
  transform: rotate(-3deg) scale(1.04);
  filter: drop-shadow(0 24px 20px rgba(0, 0, 0, 0.48));
}

</style>
