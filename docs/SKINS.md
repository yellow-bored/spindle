# 扩展一台新机器 / 新皮肤

Spindle 的“皮肤”不是换一套配色，而是提供两件实体组件：

- `Deck.vue`：桌面上的播放器整机，读取 `DeckModel`，发出操作意图。
- `RackItem.vue`：这个播放器对应的架上一级物件（磁带、CD 盒、唱片纸套）。

皮肤不用知道 B 站、网络、本地存储和音频元素。它看到的就是“一张唱片在机器里的状态”。

## 目录约定

```text
src/skins/
  types.ts                     契约与播放形式元信息
  index.ts                     唯一注册表
  <family>/<skin>/
    Deck.vue                   播放器
    RackItem.vue               架上的物件
    （可选）局部资产/子组件
```

当前五个注册项：

| id | family | 名称 | 文件 |
| --- | --- | --- | --- |
| `k7-field` | cassette | Field Note | `cassette/field/` |
| `k7-pocket` | cassette | Pocket One | `cassette/pocket/` |
| `k7-studio` | cassette | Studio 77 | `cassette/studio/` |
| `cd-discman` | cd | Discman One | `cd/discman/` |
| `lp-turntable` | vinyl | Turntable 33 | `vinyl/turntable/` |

## 契约

```ts
interface SkinDeckProps {
  model: DeckModel;
  interactive?: boolean;
}

interface SkinRackItemProps {
  release: Release;
  active?: boolean;
  ghost?: boolean;
}

interface SkinDescriptor {
  id: string;
  family: FormFamily;
  name: string;
  subtitle: string;
  description: string;
  swatch: string;
  deck: Component;
  rackItem: Component;
  capabilities: { scan: boolean; nextPrevious: boolean; needleDrop: boolean };
}
```

*（示意：实际 TypeScript 类型见 `src/skins/types.ts`，组件内用 `defineProps<...>()` / `defineEmits<DeckEmits>()` 实现。）*

`DeckEmits` 当前为：

```ts
interface DeckEmits {
  (event: 'toggle'): void;
  (event: 'pause'): void;
  (event: 'eject'): void;
  (event: 'next'): void;
  (event: 'previous'): void;
  (event: 'scan-start', direction: -1 | 1): void;
  (event: 'scan-end'): void;
  (event: 'open-tracks'): void;
}
```

组件不需要发出所有事件。例如黑胶只发 `toggle / eject / open-tracks`；磁带机不显示 prev/next。不要自定义新的直接调 bridge 的方法——壳层只转发这些意图。

## 必须遵守的规则

1. **只读 `model`**：不修改 `model.release`、不持有 `release` 的引用做状态。派生数据都用 `computed`。
2. **不联网、不读本地存储、不创建全局路由**。所有取流经 `AppBridge`，由壳层调度。
3. **根节点尺寸**：宿主提供 780×560 CSS px 的展示区，皮肤根节点使用 `width: 100%; height: 100%; display: grid; place-items: center;`，内部机器自己控制比例。透明背景，只给物件和它的投影。
4. **真实按钮**：所有可点部件使用 `<button type="button">`，带 `aria-label` 或可见文本、`disabled` 与 `aria-pressed`（适用时）。`disabled` 状态要随 `model.status` 变化。
5. **按住扫描**：`scan-start` 由 `pointerdown` 发出，`window` 级 `pointerup / pointercancel` 和组件卸载都要补发 `scan-end`；否则换肤时引擎会停在扫描状态。参考 Field/Pocket/Studio/CD 的实现。
6. **旋转动画**：用 rAF 累加角度，不要在暂停时把角度对齐 `model.trackPositionMs`（会跳变）；播放时转动、暂停时停、扫描时加速、卸载时取消帧。用 CSS animation 也可以，但必须能随状态暂停。
7. **签名和品牌**：不能使用真实品牌名、Logo 或受保护的工业设计复刻；可以借鉴时代、品类、材质语汇。当前机器都以原创名字命名。
8. **RackItem 纯展示**：不要绑定点击/拖拽事件，不渲染按钮。壳层 `Rack.vue` 把整块作为拖拽源，拖拽时用同一组件作为幽灵。
9. **RackItem 尺寸**：根节点 `width: 100%`，用 `aspect-ratio` 定比例。磁带约 1.6:1，CD 1:1，黑胶约 1:1 且唱片可以从纸套后露出。要能在 150–280 px 宽和更大的拖拽幽灵下保持比例。
10. **空状态**：`model.release === null` 不应崩溃；应显示一个好看的“等待唱片”的机器状态。错误卡片由壳层叠加，但机器的状态灯/读数应能显示错误。

## 添加步骤

1. 在 `src/skins/<family>/<new-id>/` 下放 `Deck.vue` 和 `RackItem.vue`。
2. 从 `src/components/CoverArt.vue` 引用封面（它会自动处理 B 站封面加载失败时的程序化 fallback）。
3. 使用 `src/styles/tokens.css` 的字体与颜色变量，例如 `var(--font-display)`、`var(--orange)`。需要纹理时引用 `public/textures/` 下的生成文件。
4. 在 `src/skins/index.ts`：
   - import 两个组件；
   - 在 `SKINS` 数组追加 `SkinDescriptor`。
5. 在 `src-tauri/src/library.rs` 的 `Settings::default().skin_by_family` 和 `Settings::sanitized` 的家族列表里确认新形式的默认值（若只是新增同家族皮肤，不需要动后端；调整默认皮肤时同步 `DEFAULT_SETTINGS` 与 `src/skins/index.ts`）。
6. 如果加入了新的 `FormFamily`（不是 cassette/cd/vinyl），还要同步：
   - `src/core/types.ts` 的 `FormFamily`
   - `src/skins/types.ts` 的 `FAMILIES`
   - `src-tauri/src/library.rs` 的默认设置与校验列表
   - App 里的形式相关文案/图标（当前顶栏直接使用 `FAMILIES` 的 `shortLabel`）。
7. `pnpm typecheck && pnpm test && pnpm build`；在浏览器 mock 中看视觉与交互；再在真实 Tauri 中测试取流与换肤不中断播放。

## 设计语言参考

- 材质：奶白/石墨/胡桃木/拉丝铝/半透明烟塑料；封面是颜色主来源。
- 动效：机械感、柔和、有重量；避免彩虹霓虹和夸张卡通弹跳。
- 细节：螺丝、铭牌、刻度、折边、橡胶脚垫、玻璃反光、细微划痕。所有可动件都应有物理反馈。
- 触感：拖拽、按键、扫描、装载、弹出应该各有自己的声音；`App.vue` 与 `sfx.ts` 负责公共按键声与装载/弹出音，皮肤不需自己管理音效。
- 文案：硬件丝印为英文或中性标识；功能提示可中文。品牌字标和项目代号是 `SPINDLE`。

## 当前实现备注

- `Field Note` 的 `FieldCassette.vue` 同时被自己的 `RackItem.vue` 与 `Studio 77` 的 `RackItem.vue` 复用（Studio 通过 `theme="studio"` 切换黑金材质与标签字样）。如果未来要做完全独立的磁带外壳，建议把通用磁带体提取到 `cassette/shared/`，再让各皮肤各自扩展。
- Pocket One 的架子物件根类名是 `pocket-rack-item`，不要改回 `rack`：子组件根节点会继承父组件 scoped 属性，`.rack` 会与 `Rack.vue` 的同名样式冲突。
- CD 机的 REW/FF 也是按住扫描；黑胶没有扫描能力，其 `SPEED/PITCH` 控件的当前边界见 README。

## 测试建议

- 类型：`pnpm typecheck` 必须为 0。
- 浏览器预览：`pnpm dev`，皮肤内不依赖 Tauri 就能交互，可打开服务卡片并用 mock 音轨听自动续播。
- 真实应用：`pnpm tauri dev`，至少验证拖入、播放/暂停、扫描、切歌、换肤后播放不中断、卸载时扫描释放。真实 B 站音频从 `/audio/<token>` 走本地代理。
