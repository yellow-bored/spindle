# 扩展一台新机器

v0.3 的皮肤系统仍然是「注册表 + 纯视图组件」。当前每个形式只有一台经典机型；加皮肤不需要改 `PetApp.vue`、引擎或 Rust。

## 当前注册表

| ID | family | 名称 | 文件 | v0.3 UI |
| --- | --- | --- | --- | --- |
| `classic-cassette` | cassette | Classic Cassette（TPS-L2 参考） | `src/skins/classic/cassette/` | 显示 |
| `classic-cd` | cd | Classic CD（D-50 参考） | `src/skins/classic/cd/` | 显示 |
| `classic-turntable` | vinyl | Classic Turntable | `src/skins/classic/vinyl/` | 不显示，保留源码 |

上一版的自创机型（`k7-field` / `k7-pocket` / `k7-studio` / `cd-discman` / `lp-turntable`）已退役；旧 ID 会在启动迁移时映射到当前机型。v0.3 按用户反馈撤下黑胶入口，但保留 `VinylDeck` / `VinylRackItem` 与注册项，未来可接回。

## 目录约定

- 每个机型一个目录：`src/skins/classic/<family>/`。
- 需要两个 Vue 组件：`<Name>Deck.vue`（机器本体）与 `<Name>RackItem.vue`（唱片架物件）。
- 在 `src/skins/index.ts` 里追加一条 `SkinDescriptor`。
- 机器本体按 400×240 的舞台设计；当前两台经典机器分别居中为 230×224 与 252×230，右侧留白给唱片架。机身实体最好结束在 x ≤ 330，因为唱片架从 `left:344px` 开始、`z-index:2` 覆盖右侧留白；若新机器更宽，需同步调整 `PetApp.vue` 的 `.shelf-wrap` 与 Rust 里的 `shelf` 区域宽度。
- 物件按唱片架 2 列网格的宽度设计（约 128px）。
- 组件是纯视图：不 import `player.ts`、`bridge.ts`、Tauri 或网络模块，也不修改 `model`。
- 不要真的把厂商 Logo、`SONY`、`WALKMAN`、`D-50` 或 `SPINDLE` 印到硬件上；参考机型名与历史只放在设置的“参考机型”和 docs 中。

## 契约

```ts
export interface SkinDeckProps {
  model: DeckModel;
  /** 磁带/CD 的舱门或碟盖；黑胶皮肤可忽略。 */
  doorOpen?: boolean;
  interactive?: boolean;
}

export interface DeckEmits {
  (event: 'toggle'): void;
  (event: 'pause'): void;
  (event: 'toggle-door'): void;
  (event: 'eject'): void;
  (event: 'next'): void;
  (event: 'previous'): void;
  (event: 'scan-start', direction: -1 | 1): void;
  (event: 'scan-end'): void;
  (event: 'open-tracks'): void;
  (event: 'needle-drop', progress: number): void; // vinyl, 0..1
  (event: 'needle-lift'): void;                  // vinyl
}

export interface SkinCapabilities {
  scan: boolean;
  nextPrevious: boolean;
  needleDrop: boolean;
  door?: boolean;
  tonearm?: boolean;
}
```

实际类型在 `src/skins/types.ts`。`Deck` 组件：

```vue
<script setup lang="ts">
import type { DeckEmits, SkinDeckProps } from '../../types';
const props = defineProps<SkinDeckProps>();
const emit = defineEmits<DeckEmits>();
</script>
```

`RackItem` 使用 `SkinRackItemProps { release, active?, ghost? }`；它只是物件，不负责点击或拖拽，点击与指针监听由 `CompactShelf` / `PetApp` 负责。

## 操作规则

- **磁带 / CD 皮肤**：根据 `doorOpen` 渲染开门/开盖状态；门开着时禁用 PLAY/扫描，且不能自己播放。放入由 `PetApp` 在 `loadRelease` 时使用 `autoPlay: false`；只有用户按 PLAY 才播放。
  - 门／盖的点击和 EJECT/OPEN 物理键都只 emit `toggle-door`，绝不要 emit `toggle`。
  - 播放中开门由 `PetApp` 先暂停并 `eject` 当前唱片；皮肤只需随状态变化停转。
  - 门／盖的铰链动画应能由 `doorOpen` 的切换独立触发；`PetApp` 只按 skin id 重挂载 Deck，不会因载入 Release 而重挂载。皮肤应监听 `model.release` 变化来清理本地视觉状态（例：新带入舱后滚轮复位）。
- **磁带扫描**：REW/FF 按住时 `scan-start(dir)`，松开（window pointerup/pointercancel/blur）发 `scan-end`；清理所有监听并处理组件卸载。
- **CD**：`previous` / `next` / `toggle` / `pause`，按当前能力启用。
- **黑胶**：自己管理拖动视觉，但不要把引擎状态写死；`pointerdown` 发 `needle-lift`，在有效沟槽处松手发 `needle-drop(progress)`，否则让唱臂回位。旋转/唱臂可从 `model.status` 与 `programPositionMs / programDurationMs` 推导。
- **辅助功能**：硬件键用真实 `<button type="button">`，有 `aria-label`/disabled/aria-pressed；arm 抓取区域也是真实 button。
- **资源与清理**：只读 `model`；rAF、window 监听、pointer capture 全部在卸载时清理。用 scoped CSS 与现有 tokens，避免全局样式。
- **外观**：不要再造虚构品牌名/型号装饰；也先别在机器上塞进 LCD 以外的旋钮、双 VU 表等无关元素。经典复刻优先，装饰克制。

## 添加步骤

1. 建 `src/skins/classic/<family>/<Name>Deck.vue`、`<Name>RackItem.vue`。
2. 在 `src/skins/index.ts` 的 `SKINS` 数组中追加 `SkinDescriptor`，填上 `capabilities`。
3. 如需让它成为该形式的默认机型，改 `src/core/types.ts` 的 `DEFAULT_SETTINGS.skinByFamily`，并在 `normalizeSettings` 的迁移逻辑中考虑旧 ID。
4. 跑 `pnpm typecheck`、`pnpm test`、`pnpm build`，再用浏览器预览和 Tauri 测实际窗口尺寸 / 悬停收起 / 物理流。

## 当前实现备注

- 磁带的门是左铰链 3D 翻转茶色玻璃（`rotateY(-98deg)`）；CD 的盖是顶部铰链翻盖（`rotateX(-77deg)`），带一个随盖升起的弹簧夹臂。两者都把整个 400×240 桌面留白排除在 pointer 拦截之外，只有物理键与门/盖接收点击。
- 磁带顶面有双耳机孔、`PHONES`、`AUTO SHUT-OFF` 与橙色 HOTLINE 键；侧边银色键组从上到下为 REW / PLAY / FF / STOP / EJECT。CD 顶部圆盖可点，OPEN 三角键与四颗前置键在正面；顺序为 PLAY/PAUSE、STOP、PREV、NEXT。
- 黑胶的 `progress` 通过唱臂角度→唱针半径映射，外圈 0、内圈 1；具体几何见 `VinylDeck.vue` 顶部注释。当前 UI 不加载该皮肤。
- 唱片架在机器右侧（`left:344px`）；`PetApp` 的悬停同时依赖 pointer 事件与真实光标轮询，见 `docs/ARCHITECTURE.md`。
- 服务卡片（导入 / 调校 / 制作台 / 曲目）仍沿用 v0.1，和皮肤系统分离。
- `mockBridge` 用演示封面与音轨，并模拟当前模式的可见区域供浏览器预览；真实 Tauri 走 `tauriBridge`，两者不共享数据。
