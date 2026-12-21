<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import type { Release } from '../core/types';
import AppIcon from './AppIcon.vue';
import Sheet from './Sheet.vue';

const props = defineProps<{
  open: boolean;
  bvid: string;
  mode: 'new' | 'add';
  targetRelease: Release | null;
  busy: boolean;
  error: string;
}>();

const emit = defineEmits<{
  (event: 'close'): void;
  (event: 'update:bvid', value: string): void;
  (event: 'update:mode', value: 'new' | 'add'): void;
  (event: 'submit'): void;
  (event: 'clear-error'): void;
  (event: 'create-empty'): void;
}>();

const inputRef = ref<HTMLInputElement | null>(null);
const localError = ref('');

const inputValue = computed({
  get: () => props.bvid,
  set: (value: string) => {
    localError.value = '';
    emit('clear-error');
    emit('update:bvid', value);
  },
});

const errorText = computed(() => localError.value || props.error);
const canAdd = computed(() => Boolean(props.targetRelease));

watch(
  () => props.open,
  async (open) => {
    if (!open) return;
    localError.value = '';
    emit('clear-error');
    await nextTick();
    inputRef.value?.focus();
    inputRef.value?.select();
  },
);

watch(canAdd, (available) => {
  if (!available && props.mode === 'add') emit('update:mode', 'new');
});

function chooseMode(mode: 'new' | 'add'): void {
  if (mode === 'add' && !canAdd.value) return;
  emit('update:mode', mode);
}

function setExample(): void {
  inputValue.value = 'BV1GJ411x7h7';
  void nextTick(() => inputRef.value?.focus());
}

function submit(): void {
  if (props.busy) return;
  if (!inputValue.value.trim()) {
    localError.value = '先输入一个 BV 号或视频链接。';
    inputRef.value?.focus();
    return;
  }
  if (props.mode === 'add' && !canAdd.value) {
    localError.value = '当前播放器里没有唱片，不能追加曲目。';
    return;
  }
  localError.value = '';
  emit('submit');
}
</script>

<template>
  <Sheet
    :open="open"
    eyebrow="SPINDLE INTAKE · BV"
    title="导入唱片"
    subtitle="输入一个 BV 号或 B 站视频链接。Spindle 会读取标题、封面与分 P，把它压成一张实体唱片。"
    size="md"
    @close="$emit('close')"
  >
    <div class="import-body">
      <div class="choice-grid" role="radiogroup" aria-label="导入方式">
        <button
          type="button"
          role="radio"
          class="choice-card"
          :class="{ 'is-active': mode === 'new' }"
          :aria-checked="mode === 'new'"
          @click="chooseMode('new')"
        >
          <span class="choice-radio" aria-hidden="true"><i></i></span>
          <span class="choice-copy">
            <strong>压成新唱片</strong>
            <small>从这条视频生成一张新的 Release，放到唱片架上。</small>
          </span>
        </button>
        <button
          type="button"
          role="radio"
          class="choice-card"
          :class="{ 'is-active': mode === 'add' }"
          :aria-checked="mode === 'add'"
          :disabled="!canAdd"
          @click="chooseMode('add')"
        >
          <span class="choice-radio" aria-hidden="true"><i></i></span>
          <span class="choice-copy">
            <strong>追加到当前唱片</strong>
            <small v-if="targetRelease" class="one-line">《{{ targetRelease.title }}》 · {{ targetRelease.tracks.length }} 首</small>
            <small v-else>先把一张唱片装进播放器，才能往它里面加歌。</small>
          </span>
        </button>
      </div>

      <div class="field-block">
        <div class="field-label-row">
          <label for="bv-input" class="field-label">BV ID / VIDEO URL</label>
          <button type="button" class="example-link" :disabled="busy" @click="setExample">试试 BV1GJ411x7h7</button>
        </div>
        <div class="input-wrap" :class="{ 'has-error': Boolean(errorText) }">
          <input
            id="bv-input"
            ref="inputRef"
            v-model="inputValue"
            class="ink-input mono bv-input"
            type="text"
            placeholder="BV1GJ411x7h7 或粘贴完整视频链接"
            spellcheck="false"
            autocomplete="off"
            autocapitalize="off"
            :disabled="busy"
            @keydown.enter.prevent="submit"
          />
          <span class="input-stamp" aria-hidden="true">BVID</span>
        </div>
        <p class="input-help">
          也支持完整链接中的 BV 号。多 P 视频会把每个分 P 铺成同一张唱片里的曲目。
        </p>
      </div>

      <Transition name="error-fade">
        <div v-if="errorText" class="paper-error" role="alert">
          <AppIcon name="alert" :size="15" />
          <span>{{ errorText }}</span>
        </div>
      </Transition>

      <div v-if="busy" class="pressing">
        <span class="pressing-spinner" aria-hidden="true"></span>
        <div class="pressing-copy">
          <strong>正在压制唱片</strong>
          <small>解析视频信息 · 下载封面 · 贴上标签</small>
        </div>
      </div>

      <div class="blank-release-row">
        <button type="button" class="blank-release-button" :disabled="busy" @click="$emit('create-empty')">
          <AppIcon name="edit" :size="14" />
          新建空白自制唱片
        </button>
        <span>想自己排一张歌单？先建一张空唱片，再往里追加曲目。</span>
      </div>

      <div class="first-version-note">
        <span class="paper-kbd">V1</span>
        <p>
          当前版本只按 BV 号读取公开视频，不提供搜索，也不需要登录。若视频需要登录、付费或受地区限制，导入时会直接告诉你原因。
        </p>
      </div>
    </div>

    <template #footer>
      <div class="import-foot">
        <span class="import-foot-note">FILES STAY ON THIS DESK</span>
        <div class="import-foot-actions">
          <button type="button" class="ghost-button" :disabled="busy" @click="$emit('close')">先不导入</button>
          <button type="button" class="primary-button" :disabled="busy" @click="submit">
          <span v-if="busy" class="button-spinner" aria-hidden="true"></span>
          <AppIcon v-else name="plus" :size="16" :stroke-width="2" />
          {{ busy ? '正在压制…' : mode === 'add' ? '加入当前唱片' : '压制这张唱片' }}
        </button>
        </div>
      </div>
    </template>
  </Sheet>
</template>

<style scoped>
.import-body {
  display: flex;
  flex-direction: column;
  gap: 18px;
  padding-top: 18px;
}

.choice-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
}

.choice-card {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  min-height: 94px;
  padding: 12px 12px 12px 11px;
  text-align: left;
  color: #332317;
  background: rgba(255, 253, 247, 0.38);
  border: 1px solid rgba(58, 42, 29, 0.26);
  border-radius: 5px;
  cursor: pointer;
  transition: border-color 150ms ease, background 150ms ease, box-shadow 150ms ease;
}

.choice-card:hover:not(:disabled) {
  border-color: rgba(166, 67, 35, 0.65);
  background: rgba(255, 253, 247, 0.7);
}

.choice-card.is-active {
  border-color: #9e401f;
  background: rgba(255, 251, 242, 0.86);
  box-shadow: inset 0 0 0 1px rgba(158, 64, 31, 0.18);
}

.choice-card:disabled {
  opacity: 0.45;
  cursor: default;
}

.choice-radio {
  position: relative;
  display: grid;
  place-items: center;
  width: 14px;
  height: 14px;
  flex: none;
  margin-top: 2px;
  border: 1px solid rgba(58, 42, 29, 0.45);
  border-radius: 50%;
  background: rgba(255, 253, 247, 0.55);
}

.choice-radio i {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: transparent;
  transition: background 150ms ease;
}

.choice-card.is-active .choice-radio {
  border-color: #9e401f;
}

.choice-card.is-active .choice-radio i {
  background: #9e401f;
}

.choice-copy {
  display: flex;
  flex-direction: column;
  gap: 5px;
  min-width: 0;
}

.choice-copy strong {
  font-size: 12px;
  font-weight: 700;
  line-height: 1.25;
}

.choice-copy small {
  font-size: 10px;
  line-height: 1.55;
  color: rgba(52, 36, 24, 0.57);
}

.choice-copy small.one-line {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.field-block {
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.field-label-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.field-label {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.16em;
  color: rgba(50, 35, 22, 0.68);
}

.example-link {
  padding: 0;
  border: 0;
  border-bottom: 1px dashed rgba(86, 49, 24, 0.34);
  background: transparent;
  color: rgba(93, 48, 22, 0.72);
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.01em;
  cursor: pointer;
}

.example-link:hover:not(:disabled) {
  color: #9e401f;
}

.example-link:disabled {
  opacity: 0.4;
  cursor: default;
}

.input-wrap {
  position: relative;
}

.bv-input {
  height: 48px;
  padding-right: 64px;
  font-size: 13px;
  letter-spacing: 0.015em;
}

.input-stamp {
  position: absolute;
  top: 50%;
  right: 11px;
  transform: translateY(-50%) rotate(-2deg);
  padding: 3px 5px;
  border: 1px solid rgba(110, 56, 29, 0.32);
  border-radius: 3px;
  color: rgba(110, 56, 29, 0.48);
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.13em;
  pointer-events: none;
}

.input-help {
  margin: 0;
  color: rgba(50, 35, 22, 0.5);
  font-size: 10px;
  line-height: 1.55;
}

.pressing {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 11px 12px;
  border: 1px solid rgba(178, 95, 45, 0.28);
  border-radius: 5px;
  background: rgba(222, 143, 86, 0.11);
}

.pressing-spinner {
  width: 20px;
  height: 20px;
  flex: none;
  border: 2px solid rgba(137, 63, 28, 0.25);
  border-top-color: #a94b22;
  border-radius: 50%;
  animation: import-spin 800ms linear infinite;
}

.pressing-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.pressing-copy strong {
  font-size: 11px;
  color: #482a17;
}

.pressing-copy small {
  color: rgba(59, 37, 22, 0.56);
  font-family: var(--font-mono);
  font-size: 8px;
}

.blank-release-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding-top: 1px;
}

.blank-release-button {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex: none;
  padding: 6px 9px;
  color: #4d2e1a;
  background: rgba(255, 253, 247, 0.36);
  border: 1px solid rgba(58, 42, 29, 0.26);
  border-radius: 4px;
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.02em;
  cursor: pointer;
  transition: border-color 150ms ease, background 150ms ease;
}

.blank-release-button:hover:not(:disabled) {
  border-color: rgba(157, 62, 34, 0.6);
  background: rgba(255, 253, 247, 0.75);
}

.blank-release-button:disabled {
  opacity: 0.45;
  cursor: default;
}

.blank-release-row span {
  color: rgba(50, 35, 22, 0.5);
  font-size: 9.5px;
  line-height: 1.5;
}

.first-version-note {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  padding-top: 2px;
}

.first-version-note p {
  margin: 0;
  color: rgba(50, 35, 22, 0.54);
  font-size: 10.5px;
  line-height: 1.65;
}

.import-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  width: 100%;
}

.import-foot-note {
  color: rgba(50, 35, 22, 0.36);
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.12em;
}

.import-foot-actions {
  display: flex;
  gap: 9px;
}

.button-spinner {
  width: 14px;
  height: 14px;
  border: 2px solid rgba(34, 17, 9, 0.25);
  border-top-color: #2a1208;
  border-radius: 50%;
  animation: import-spin 800ms linear infinite;
}

.error-fade-enter-active,
.error-fade-leave-active {
  transition: opacity 140ms ease, transform 140ms ease;
}

.error-fade-enter-from,
.error-fade-leave-to {
  opacity: 0;
  transform: translateY(-3px);
}

@keyframes import-spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
