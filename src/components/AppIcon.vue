<script setup lang="ts">
withDefaults(
  defineProps<{
    name: string;
    size?: number | string;
    strokeWidth?: number;
  }>(),
  { size: 20, strokeWidth: 1.7 },
);
</script>

<template>
  <svg
    class="app-icon"
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    :stroke-width="strokeWidth"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <template v-if="name === 'plus'">
      <path d="M12 5v14M5 12h14" />
    </template>
    <template v-else-if="name === 'tune'">
      <path d="M4 7h9M17 7h3M4 17h3M11 17h9" />
      <circle cx="15" cy="7" r="2" />
      <circle cx="9" cy="17" r="2" />
    </template>
    <template v-else-if="name === 'close'">
      <path d="M6 6l12 12M18 6L6 18" />
    </template>
    <template v-else-if="name === 'play'">
      <path d="M8 5.5l10 6.5-10 6.5z" fill="currentColor" stroke="none" />
    </template>
    <template v-else-if="name === 'pause'">
      <path d="M8 5v14M16 5v14" stroke-width="2.6" />
    </template>
    <template v-else-if="name === 'eject'">
      <path d="M5 17h14M12 5l6 9H6z" />
    </template>
    <template v-else-if="name === 'tracks'">
      <path d="M5 7h14M5 12h10M5 17h7" />
    </template>
    <template v-else-if="name === 'rewind'">
      <path d="M11 7l-6 5 6 5zM19 7l-6 5 6 5z" fill="currentColor" stroke="none" />
    </template>
    <template v-else-if="name === 'fast-forward'">
      <path d="M5 7l6 5-6 5zM13 7l6 5-6 5z" fill="currentColor" stroke="none" />
    </template>
    <template v-else-if="name === 'arrow-left'">
      <path d="M19 12H5M11 6l-6 6 6 6" />
    </template>
    <template v-else-if="name === 'arrow-right'">
      <path d="M5 12h14M13 6l6 6-6 6" />
    </template>
    <template v-else-if="name === 'lock'">
      <rect x="5" y="10" width="14" height="10" rx="2" />
      <path d="M8 10V7a4 4 0 018 0v3" />
    </template>
    <template v-else-if="name === 'pin'">
      <path d="M12 17v4M8 3h8l-1 6 3 3H6l3-3z" />
    </template>
    <template v-else-if="name === 'trash'">
      <path d="M4 7h16M9 7V4h6v3M7 7l1 13h8l1-13M10 11v5M14 11v5" />
    </template>
    <template v-else-if="name === 'edit'">
      <path d="M4 20l4.5-1 10-10a2.1 2.1 0 00-3-3l-10 10zM14 7l3 3" />
    </template>
    <template v-else-if="name === 'check'">
      <path d="M5 12.5l4.2 4.2L19 7" />
    </template>
    <template v-else-if="name === 'chevron-down'">
      <path d="M6 9l6 6 6-6" />
    </template>
    <template v-else-if="name === 'chevron-up'">
      <path d="M6 15l6-6 6 6" />
    </template>
    <template v-else-if="name === 'refresh'">
      <path d="M20 11a8 8 0 10-2.3 5.7M20 5v6h-6" />
    </template>
    <template v-else-if="name === 'alert'">
      <path d="M12 4l9 16H3zM12 10v4M12 17v.2" />
    </template>
    <template v-else-if="name === 'hide'">
      <path d="M4 16l4-4 4 4 8-8M4 9h6" />
    </template>
    <template v-else-if="name === 'quit'">
      <path d="M10 5H5v14h5M14 8l4 4-4 4M18 12H9" />
    </template>
    <template v-else-if="name === 'volume'">
      <path d="M4 10v4h4l4 4V6L8 10zM16 9a4 4 0 010 6M18.5 6.5a8 8 0 010 11" />
    </template>
    <template v-else-if="name === 'note'">
      <path d="M9 18V6l10-2v12M9 18a3 3 0 11-3-3M19 16a3 3 0 11-3-3" />
    </template>
    <template v-else-if="name === 'library'">
      <path d="M5 5h4v14H5zM11 5h4v14h-4zM17 6l3 1-3 12-3-1z" />
    </template>
  </svg>
</template>

<style scoped>
.app-icon {
  display: block;
  flex: none;
}
</style>
