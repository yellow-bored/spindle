# 扩展一台新机器

v0.4 的皮肤系统仍然是「注册表 + 纯视图组件」。当前每个形式只有一台经典机型；加皮肤不需要改 `PetApp.vue`、引擎或 Rust。

## 当前注册表

| ID | family | 名称 | 文件 | v0.4 UI |
| --- | --- | --- | --- | --- |
| `classic-cassette` | cassette | Classic Cassette（TPS-L2 参考） | `src/skins/classic/cassette/` | 显示 |
| `classic-cd` | cd | Classic CD（D-50 参考） | `src/skins/classic/cd/` | 显示 |
| `classic-turntable` | vinyl | Classic Turntable | `src/skins/classic/vinyl/` | 不显示，保留源码 |

上一版的自创机型（`k7-field` / `k7-pocket` / `k7-studio` / `cd-discman` / `lp-turntable`）已退役；旧 ID 会在启动迁移时映射到当前机型。v0.3 起按用户反馈撤下黑胶入口，但保留 `VinylDeck` / `VinylRackItem` 与注册项，未来可接回。

## 目录约定

- 每个机型一个目录：`src/skins/classic/<family>/`。
- 需要两个 Vue 组件：`<Name>Deck.vue`（机器本体）与 `<Name>RackItem.vue`（唱片架物件）。
- 在 `src/skins/index.ts` 里追加一条 `SkinDescriptor`。
- 机器本体按 400×240 的舞台设计。v0.4 两台机器都靠右放置，给向左翻盖和 344px 起的唱片架留空间：磁带机 170×224 位于 x=146..316/y=8..232，CD 210×234 位于 x=95..305/y=4..238。新机器宽度变化时需同步调整 `PetApp.vue` 的 `.shelf-wrap`、落下高亮变量和 Rust 的 `shelf` 区域宽度。
- 唱片架从 `left:344px` 开始、`z-index:2` 覆盖舞台右侧留白；机身实体应结束在 x≤316 左右，避免被压住。
- 物件按唱片架 2 列网格的宽度设计（约 128px）。
- 组件是纯视图：不 import `player.ts`、`bridge.ts`、Tauri 或网络模块，也不修改 `model`。
- 不要印厂商 Logo、`SONY`、`WALKMAN`、`DISCMAN` 或 `SPINDLE`；参考机型的 `TPS-L2` / `D-50` 型号小字可以保留在面板上，历史说明放在设置“参考机型”和 docs 中。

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
  - 门／盖的点击和 OPEN 等物理键都只 emit `toggle-door`，绝不要 emit `toggle`。
  - 播放中开门由 `PetApp` 先暂停并 `eject` 当前唱片；皮肤只需随状态变化停转。
  - 门／盖的铰链动画应能由 `doorOpen` 的切换独立触发；`PetApp` 只按 skin id 重挂载 Deck，不会因载入 Release 而重挂载。皮肤应监听 `model.release` 变化来清理本地视觉状态（例：新带入舱后滚轮复位）。
  - 打开方式要区分：磁带整块前面板可翻，STOP/EJECT 也能开；CD 关闭时只有 OPEN 键能开，关闭时盖本身 disabled、不接收点击；打开后按盖（或按盖的点击）合上，OPEN 打开后 disabled。
- **磁带扫描（v0.4）**：REW/FF 是**点按锁存**，不是按住。第一次点击 emit `scan-start(dir)`；同方向再点 emit `scan-end`；反方向 emit `scan-start(other)`。不要添加 pointerup/keydown 长按监听；视觉用 `model.status === 'scanning' && model.scanDirection === dir` 表示锁存。STOP/EJECT 与 PLAY 由引擎结束扫描。
- **STOP/EJECT**：播放或扫描时 emit `pause`；已停/暂停/结束/空时 emit `toggle-door`；盖子打开时 emit `toggle-door` 合上。PLAY 保持 `toggle`（播放/暂停）。
- **CD**：`previous` / `next` / `toggle` / `pause`，按当前能力启用；OPEN 只负责打开，合盖由盖按钮负责。
- **黑胶**：自己管理拖动视觉，但不要把引擎状态写死；`pointerdown` 发 `needle-lift`，在有效沟槽处松手发 `needle-drop(progress)`，否则让唱臂回位。旋转/唱臂可从 `model.status` 与 `programPositionMs / programDurationMs` 推导。
- **辅助功能**：硬件键用真实 `<button type="button">`，有 `aria-label`/disabled/aria-pressed；arm 抓取区域也是真实 button。
- **资源与清理**：只读 `model`；rAF、window 监听、pointer capture 全部在卸载时清理。用 scoped CSS 与现有 tokens，避免全局样式。
- **外观**：按参考图控制比例和结构；不要造虚构品牌名/型号装饰，也不要在机器上塞进与参考无关的旋钮、VU 表。参考图只有型号/厂牌字样的位置用 `TPS-L2` / `D-50` 小字即可。

## 添加步骤

1. 建 `src/skins/classic/<family>/<Name>Deck.vue`、`<Name>RackItem.vue`。
2. 在 `src/skins/index.ts` 的 `SKINS` 数组中追加 `SkinDescriptor`，填上 `capabilities`。
3. 如需让它成为该形式的默认机型，改 `src/core/types.ts` 的 `DEFAULT_SETTINGS.skinByFamily`，并在 `normalizeSettings` 的迁移逻辑中考虑旧 ID。
4. 跑 `pnpm typecheck`、`pnpm test`、`pnpm build`，再用浏览器预览和 Tauri 测实际窗口尺寸 / 悬停收起 / 物理流。

## 当前实现备注

- 磁带：整块蓝色前面板（146×200）在左长边铰链上 `rotateY(-104deg)` 翻开；窄竖窗是盖上的开孔，没有独立玻璃门；磁带 100×158 竖放；打开后盖下是深色内衬与白标，盖在 stage 的 x≈105..146。机身 170×224，x=146..316。
- CD：210×234，x=95..305；后铰链 178px 圆盖 `rotateX(-84deg)`，开盖时深色内衬/白标淡入、印刷顶面淡出；下左透明扇形窗、`D-50`、红色 BASS、夹臂与前置四键保留。关闭时盖按钮 disabled，OPEN 只负责打开并在打开后 disabled。
- 机器在 400×240 设计舞台内绘制；v0.4.2 起窗口 region 只暴露机器与实际 UI（pet x=88..324），设计舞台左右空白不再可点击。交互范围内的空白区点击打开唱片架，拖动空白/机身/按钮（移动≥6px）移动窗口（`PetApp` 层处理，不在皮肤里）。
- 磁带顶面有双耳机孔、`PHONES`、`AUTO SHUT-OFF` 与橙色 HOTLINE 键；银色侧条四键从上到下为 REW / PLAY / FF / STOP·EJECT。CD 圆盖可点合上，OPEN 三角键与四颗前置键在正面；顺序为 PLAY/PAUSE、STOP、PREV、NEXT。
- 黑胶的 `progress` 通过唱臂角度→唱针半径映射，外圈 0、内圈 1；具体几何见 `VinylDeck.vue` 顶部注释。当前 UI 不加载该皮肤。
- 唱片架在机器右侧（`left:344px`）；`PetApp` 的悬停同时依赖 pointer 事件与真实光标轮询，见 `docs/ARCHITECTURE.md`。
- 服务页（导入 / 调校 / 制作台 / 曲目）改为满版纸页，和皮肤系统分离；`Sheet.vue` 负责纸页边缘、页眉页脚和滚动。
- `mockBridge` 用演示封面与音轨，并模拟当前模式的可见区域供浏览器预览；真实 Tauri 走 `tauriBridge`，两者不共享数据。
