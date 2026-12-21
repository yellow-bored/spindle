<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue';
import type { FormFamily, Settings } from '../core/types';
import { findSkin, skinsForFamily } from '../skins';
import { FAMILIES } from '../skins/types';
import type { SkinDescriptor } from '../skins/types';
import AppIcon from './AppIcon.vue';
import Sheet from './Sheet.vue';

const props = defineProps<{
  open: boolean;
  settings: Settings;
  version: string;
}>();

const emit = defineEmits<{
  (event: 'close'): void;
  (event: 'patch', patch: Partial<Settings>): void;
  (event: 'lock-click-through'): void;
  (event: 'hide-window'): void;
  (event: 'quit-app'): void;
}>();

const confirmQuit = ref(false);
let confirmTimer: number | null = null;

const activeFamily = computed(() => props.settings.activeFamily);
const familyInfo = computed(
  () => FAMILIES.find((family) => family.id === activeFamily.value) ?? FAMILIES[0],
);
const availableSkins = computed(() => skinsForFamily(activeFamily.value));
const activeSkin = computed(() =>
  findSkin(activeFamily.value, props.settings.skinByFamily[activeFamily.value]),
);
const volumePercent = computed(() => Math.round(props.settings.volume * 100));

const qualityOptions: Array<{ id: Settings['quality']; label: string; note: string }> = [
  { id: 'highest', label: 'AUTO', note: '最高可用 AAC' },
  { id: '192k', label: '192K', note: 'AAC 高码率' },
  { id: '132k', label: '132K', note: '标准' },
  { id: '64k', label: '64K', note: '省流' },
];

function patch(partial: Partial<Settings>): void {
  emit('patch', partial);
}

function setFamily(family: FormFamily): void {
  if (family === activeFamily.value) return;
  patch({ activeFamily: family });
}

function chooseSkin(skin: SkinDescriptor): void {
  patch({
    skinByFamily: {
      ...props.settings.skinByFamily,
      [activeFamily.value]: skin.id,
    },
  });
}

function setQuality(quality: Settings['quality']): void {
  patch({ quality });
}

function onVolumeInput(event: Event): void {
  const value = Number((event.target as HTMLInputElement).value);
  if (!Number.isFinite(value)) return;
  patch({ volume: Math.max(0, Math.min(1, value)) });
}

function resetConfirm(): void {
  confirmQuit.value = false;
  if (confirmTimer !== null) {
    window.clearTimeout(confirmTimer);
    confirmTimer = null;
  }
}

function requestQuit(): void {
  if (confirmQuit.value) {
    resetConfirm();
    emit('quit-app');
    return;
  }
  confirmQuit.value = true;
  confirmTimer = window.setTimeout(() => {
    confirmQuit.value = false;
    confirmTimer = null;
  }, 3500);
}

onBeforeUnmount(resetConfirm);
</script>

<template>
  <Sheet
    :open="open"
    eyebrow="SPINDLE TUNING"
    title="调校"
    subtitle="换一台机器、换一种听法。切换播放形式会停下并取下当前唱片；所有选择只保存在这台电脑上。"
    size="lg"
    @close="$emit('close')"
  >
    <div class="settings-body">
      <section class="ink-section">
        <div class="ink-section-head">
          <h3 class="ink-section-title">01 / 播放形式与机型</h3>
          <span class="section-stamp">{{ familyInfo.shortLabel }}</span>
        </div>

        <div class="family-grid" role="group" aria-label="播放形式">
          <button
            v-for="family in FAMILIES"
            :key="family.id"
            type="button"
            class="family-card"
            :class="{ 'is-active': activeFamily === family.id }"
            :aria-pressed="activeFamily === family.id"
            @click="setFamily(family.id)"
          >
            <span class="family-label">{{ family.shortLabel }}</span>
            <strong>{{ family.label }}</strong>
            <small>{{ family.tagline }}</small>
          </button>
        </div>

        <div class="skin-grid" role="group" :aria-label="`${familyInfo.label} 机型`">
          <button
            v-for="skin in availableSkins"
            :key="skin.id"
            type="button"
            class="skin-card"
            :class="{ 'is-active': skin.id === activeSkin.id }"
            :aria-pressed="skin.id === activeSkin.id"
            @click="chooseSkin(skin)"
          >
            <span class="skin-swatch" :style="{ '--swatch': skin.swatch }" aria-hidden="true"></span>
            <span class="skin-copy">
              <strong>{{ skin.name }}</strong>
              <small>{{ skin.subtitle }}</small>
              <p>{{ skin.description }}</p>
            </span>
            <span v-if="skin.id === activeSkin.id" class="skin-check" aria-hidden="true">
              <AppIcon name="check" :size="14" :stroke-width="2.2" />
            </span>
          </button>
        </div>
      </section>

      <section class="ink-section">
        <div class="ink-section-head">
          <h3 class="ink-section-title">02 / 声音</h3>
          <span class="section-stamp">{{ activeSkin.capabilities.scan ? 'SCAN' : 'NO SCAN' }}</span>
        </div>

        <div class="volume-block">
          <div class="ink-section-head">
            <span class="field-mini-label">VOLUME</span>
            <span class="volume-value">{{ volumePercent }}%</span>
          </div>
          <div class="volume-row">
            <AppIcon name="volume" :size="17" />
            <input
              class="ink-range"
              type="range"
              min="0"
              max="1"
              step="0.01"
              :value="settings.volume"
              :style="{ '--range-pct': `${volumePercent}%` }"
              aria-label="音量"
              @input="onVolumeInput"
            />
          </div>
        </div>

        <div class="quality-block">
          <span class="field-mini-label">AUDIO QUALITY</span>
          <div class="quality-options">
            <button
              v-for="option in qualityOptions"
              :key="option.id"
              type="button"
              class="quality-button"
              :class="{ 'is-active': settings.quality === option.id }"
              :aria-pressed="settings.quality === option.id"
              :title="option.note"
              @click="setQuality(option.id)"
            >
              <strong>{{ option.label }}</strong>
              <small>{{ option.note }}</small>
            </button>
          </div>
          <p class="paper-note">音质在下一次取流时生效；播放器不会绕过账号、会员或地区权限。</p>
        </div>

        <div class="toggle-row">
          <div class="toggle-copy">
            <strong>机械音效</strong>
            <small>按键声、磁带电机声、落针声。关掉后只留下音乐。</small>
          </div>
          <button
            type="button"
            class="switch"
            :class="{ 'is-on': settings.uiSounds }"
            role="switch"
            :aria-checked="settings.uiSounds"
            aria-label="机械音效"
            @click="patch({ uiSounds: !settings.uiSounds })"
          ></button>
        </div>
      </section>

      <section class="ink-section">
        <div class="ink-section-head">
          <h3 class="ink-section-title">03 / 桌面</h3>
          <span class="section-stamp">WINDOW</span>
        </div>

        <p class="paper-note">
          按住机身并拖动即可移动窗口；唱片架展开时，也可以拖顶栏左侧的握把。
        </p>

        <div class="toggle-row">
          <div class="toggle-copy">
            <strong>钉在最前面</strong>
            <small>让这台机器留在其他窗口上方。</small>
          </div>
          <button
            type="button"
            class="switch"
            :class="{ 'is-on': settings.alwaysOnTop }"
            role="switch"
            :aria-checked="settings.alwaysOnTop"
            aria-label="钉在最前面"
            @click="patch({ alwaysOnTop: !settings.alwaysOnTop })"
          ></button>
        </div>

        <div class="window-actions">
          <button type="button" class="ghost-button" @click="$emit('hide-window')">
            <AppIcon name="hide" :size="15" />
            收进托盘
          </button>
          <button type="button" class="ghost-button" @click="$emit('lock-click-through')">
            <AppIcon name="lock" :size="15" />
            锁定鼠标穿透
          </button>
        </div>
        <p class="paper-note">
          锁定后鼠标会直接穿过窗口，方便把 Spindle 当桌面摆件。恢复交互：按 <span class="inline-kbd">Ctrl + Alt + L</span>，
          或在系统托盘的 Spindle 菜单里选择“切换鼠标穿透”。
        </p>
      </section>

      <section class="ink-section history-section">
        <div class="ink-section-head">
          <h3 class="ink-section-title">04 / 参考机型</h3>
          <span class="section-stamp">ARCHIVE</span>
        </div>

        <article class="prototype-card">
          <header class="prototype-head">
            <strong>Sony Walkman TPS-L2</strong>
            <span>1979</span>
          </header>
          <p>
            1979 年，Sony 在日本推出 TPS-L2，Walkman 系列由此开始。机身 88 × 133.5 × 29 mm、约 330 g，
            只比一盘磁带稍大。磁带竖放在正面；按面板上的箭头掀起整块蓝色前面板，就能装带。
            右侧银色面布置机械键，REW/FF 可锁存，STOP/EJECT 负责停止与弹出；顶面是双耳机孔、
            橙色 HOTLINE 键和自动关机开关。本项目的磁带机参考它的肖像比例、窄竖窗、整面翻盖、侧置按键与蓝银配色。
          </p>
        </article>

        <article class="prototype-card">
          <header class="prototype-head">
            <strong>Sony D-50（后称 Discman 系列）</strong>
            <span>1984</span>
          </header>
          <p>
            1984 年登场的 D-50 被日本国立科学博物馆列为世界首款便携 CD 播放器。
            机身 126 × 130 × 39 mm、约 590 g，使用铝与工程塑料；顶面近乎方形，
            右前角的三角 OPEN 键解锁后铰链大圆盖，掀起后才能放入光盘。前面是单色 LCD
            与 PLAY/PAUSE、STOP、|&lt;&lt;、&gt;&gt;| 四键。本项目的 CD 机参考它的近方形比例、后铰链大圆盖、
            夹臂、深色机身与前置显示/按键布局。
          </p>
        </article>

        <p class="paper-note">
          本项目与 Sony 没有关联；设备本体不印厂商 Logo，仅在机身保留 TPS-L2 / D-50 型号小字。
          原型资料与出处见 <span class="inline-kbd">docs/MODEL_HISTORY.md</span>。
        </p>
      </section>

      <section class="ink-section about-section">
        <div class="ink-section-head">
          <h3 class="ink-section-title">05 / 关于</h3>
          <span class="section-stamp">V{{ version }}</span>
        </div>
        <div class="about-copy">
          <div>
            <strong>Spindle</strong>
            <span>桌面唱片机 · 把 B 站视频压成实体发行物。</span>
          </div>
          <p>
            曲库、封面和设置只保存在本机。音源来自 B 站公开视频；Spindle 是非官方个人项目，与哔哩哔哩无关联，
            也不提供下载或重新分发。所有内容的权利归原作者所有。
          </p>
        </div>
        <div class="about-actions">
          <span class="paper-hint-row"><span class="paper-kbd">ESC</span> 关闭调校</span>
          <button
            type="button"
            class="quit-button"
            :class="{ 'is-confirming': confirmQuit }"
            @click="requestQuit"
          >
            <AppIcon name="quit" :size="15" />
            {{ confirmQuit ? '再点一次，退出 Spindle' : '退出 Spindle' }}
          </button>
        </div>
      </section>
    </div>

    <template #footer>
      <div class="settings-foot">
        <span class="paper-note">设置会立即生效并自动保存。</span>
        <button type="button" class="primary-button" @click="$emit('close')">完成</button>
      </div>
    </template>
  </Sheet>
</template>

<style scoped>
.settings-body {
  padding-top: 4px;
}

.section-stamp {
  padding: 3px 6px;
  border: 1px solid rgba(111, 56, 28, 0.32);
  border-radius: 3px;
  color: rgba(111, 56, 28, 0.6);
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.1em;
}

.prototype-card {
  margin-bottom: 9px;
  padding: 11px 12px 10px;
  border-left: 3px solid rgba(158, 64, 31, 0.55);
  background: rgba(255, 253, 247, 0.3);
}

.prototype-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 5px;
}

.prototype-head strong {
  color: #2f2117;
  font-family: var(--font-display);
  font-size: 17px;
  font-weight: 600;
  line-height: 1.15;
}

.prototype-head span {
  flex: none;
  color: rgba(111, 56, 28, 0.64);
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
}

.prototype-card p {
  margin: 0;
  color: rgba(51, 34, 21, 0.7);
  font-size: 10.5px;
  line-height: 1.68;
}

.family-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 9px;
}

.family-card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
  min-height: 88px;
  padding: 11px 11px 10px;
  text-align: left;
  color: #342317;
  background: rgba(255, 253, 247, 0.35);
  border: 1px solid rgba(58, 42, 29, 0.25);
  border-radius: 5px;
  cursor: pointer;
  transition: border-color 150ms ease, background 150ms ease, transform 150ms ease;
}

.family-card:hover {
  border-color: rgba(157, 62, 34, 0.6);
  background: rgba(255, 253, 247, 0.7);
}

.family-card.is-active {
  border-color: #9e401f;
  background: #2c2118;
  color: var(--cream);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.15), 0 4px 10px rgba(60, 35, 17, 0.18);
}

.family-label {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.14em;
  color: #9e401f;
}

.family-card.is-active .family-label {
  color: var(--orange-glow);
}

.family-card strong {
  font-family: var(--font-display);
  font-size: 19px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: -0.01em;
}

.family-card small {
  font-size: 9.5px;
  line-height: 1.45;
  opacity: 0.6;
}

.skin-grid {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.skin-card {
  position: relative;
  display: flex;
  align-items: flex-start;
  gap: 12px;
  width: 100%;
  padding: 12px 14px 12px 12px;
  text-align: left;
  color: #342317;
  background: rgba(255, 253, 247, 0.32);
  border: 1px solid rgba(58, 42, 29, 0.22);
  border-radius: 5px;
  cursor: pointer;
  transition: border-color 150ms ease, background 150ms ease;
}

.skin-card:hover {
  border-color: rgba(157, 62, 34, 0.55);
  background: rgba(255, 253, 247, 0.65);
}

.skin-card.is-active {
  border-color: #9e401f;
  background: rgba(255, 252, 244, 0.86);
  box-shadow: inset 0 0 0 1px rgba(158, 64, 31, 0.15);
}

.skin-swatch {
  position: relative;
  width: 38px;
  height: 38px;
  flex: none;
  margin-top: 2px;
  overflow: hidden;
  border-radius: 50%;
  background:
    repeating-radial-gradient(circle at 50% 50%, transparent 0 3px, rgba(0, 0, 0, 0.22) 3px 4px),
    radial-gradient(circle at 50% 50%, #e65b33 0 18%, var(--swatch) 19% 100%);
  border: 1px solid rgba(30, 20, 12, 0.32);
  box-shadow: 0 3px 6px rgba(50, 30, 15, 0.25), inset 0 1px 0 rgba(255, 255, 255, 0.35);
}

.skin-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
  padding-right: 18px;
}

.skin-copy strong {
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: -0.01em;
}

.skin-copy small {
  font-family: var(--font-mono);
  font-size: 7.5px;
  letter-spacing: 0.06em;
  color: rgba(58, 38, 23, 0.58);
}

.skin-copy p {
  margin: 3px 0 0;
  color: rgba(48, 32, 20, 0.58);
  font-size: 10.5px;
  line-height: 1.55;
}

.skin-check {
  position: absolute;
  top: 12px;
  right: 12px;
  display: grid;
  place-items: center;
  width: 21px;
  height: 21px;
  border-radius: 50%;
  background: #a74722;
  color: #fff3e3;
  box-shadow: 0 2px 5px rgba(80, 34, 14, 0.3);
}

.volume-block,
.quality-block {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.field-mini-label {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.16em;
  color: rgba(50, 35, 22, 0.62);
}

.volume-value {
  font-family: var(--font-mono);
  font-size: 10px;
  color: rgba(50, 35, 22, 0.64);
}

.volume-row {
  display: flex;
  align-items: center;
  gap: 10px;
  color: rgba(61, 39, 23, 0.62);
}

.quality-options {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 7px;
}

.quality-button {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 3px;
  min-height: 56px;
  padding: 7px 4px;
  color: #3a291b;
  background: rgba(255, 253, 247, 0.34);
  border: 1px solid rgba(58, 42, 29, 0.24);
  border-radius: 5px;
  cursor: pointer;
  transition: border-color 150ms ease, background 150ms ease, color 150ms ease;
}

.quality-button:hover {
  border-color: rgba(157, 62, 34, 0.55);
}

.quality-button.is-active {
  background: #2a2017;
  border-color: #2a2017;
  color: var(--cream);
}

.quality-button strong {
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.04em;
}

.quality-button small {
  font-size: 8px;
  opacity: 0.5;
}

.window-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 9px;
}

.inline-kbd {
  display: inline-block;
  padding: 1px 4px;
  border: 1px solid rgba(58, 42, 29, 0.28);
  border-bottom-width: 2px;
  border-radius: 3px;
  font-family: var(--font-mono);
  font-size: 8px;
  background: rgba(255, 253, 247, 0.5);
}

.about-copy {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.about-copy > div {
  display: flex;
  align-items: baseline;
  gap: 10px;
}

.about-copy strong {
  font-family: var(--font-display);
  font-size: 24px;
  font-weight: 600;
  letter-spacing: 0.03em;
}

.about-copy > div span {
  color: rgba(50, 35, 22, 0.6);
  font-size: 10.5px;
}

.about-copy p {
  margin: 0;
  color: rgba(50, 35, 22, 0.54);
  font-size: 10.5px;
  line-height: 1.65;
}

.about-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding-top: 2px;
}

.quit-button {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 9px;
  color: rgba(114, 45, 28, 0.74);
  background: transparent;
  border: 1px solid rgba(150, 54, 32, 0.26);
  border-radius: 4px;
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.03em;
  cursor: pointer;
}

.quit-button:hover,
.quit-button.is-confirming {
  background: rgba(170, 56, 32, 0.1);
  border-color: rgba(150, 54, 32, 0.6);
  color: #7c2c1a;
}

.settings-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  width: 100%;
}

.paper-note {
  margin: 0;
  color: rgba(50, 35, 22, 0.54);
  font-size: 10.5px;
  line-height: 1.65;
}

.settings-foot .paper-note {
  font-size: 10px;
}
</style>
