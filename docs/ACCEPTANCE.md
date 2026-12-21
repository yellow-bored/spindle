# v0.3.0 验收记录

日期：2026-12-22（Asia/Shanghai）。机型：Windows x64，2560×1600 物理屏，Windows 显示缩放 150%。

## 交付物

- `releases/Spindle-0.3.0-win-x64/Spindle.exe`
  - 大小：21,568,512 bytes
  - SHA-256：`B0009C2D436DEA996D55FDDC7676376B1A70009EC72F9EBF6691C47ED5182CA8`
- 便携目录含 README、第三方说明、docs（含本验收记录、参考机型档案、截图）与字体许可。
- 版本号：`0.3.0`（`package.json` / `Cargo.toml` / `tauri.conf.json` 一致）。

## 自动化检查

| 命令 | 结果 |
| --- | --- |
| `pnpm typecheck` | exit 0，无类型错误 |
| `pnpm test` | 2 passed（`src/core/timeline.test.ts`） |
| `cargo test` | 8 passed，1 ignored（需真实 B 站接口的 live probe，按惯例不跑）；编译 warning 无阻断 |
| `pnpm tauri build --no-bundle` | 成功，产出 `src-tauri/target/release/spindle.exe` |

## 窗口与“不刷新”

- 发布版真实窗口：外层 1140×990 物理像素（760×660 CSS，DPI 144）；页面 `innerWidth/innerHeight = 760/660`。
- 区域：`pet` 400×240、`shelf` 660×270、`workspace` 760×660；开发版上 `WindowFromPoint` 验证：`pet` 区域内的点命中 Spindle，区域外（但位于外壳窗口矩形内）的点命中其它窗口，说明透明区不挡鼠标。
- 真实光标测试（发布版）：
  - 唱片架从“显示”到“隐藏”再“显示”，外层窗口 rect 始终为 `1145,140 / 1140×990`，**没有改变大小**。
  - 页面 marker、Deck DOM marker 在架构收起/展开前后保持同一对象；导航类型仍为原页面，没有 reload。
  - 悬停收起后再次进入机器区域，唱片架重新展开（连续光标轮询修复了 Windows region 边界漏掉 pointerenter 的情况）。
- 播放中收起/展开唱片架（发布版 CD）：
  - 音频元素 `paused:false`，`currentTime` 依次为 17.58s → 20.88s → 24.07s（未停止、未重置）。
  - Deck DOM marker 未变化；外壳窗口尺寸未变化。

## 唱片架与形式

- 唱片架可见时位于机器右侧（机器 0..400 舞台，唱片架 `left:344px`，整体区域 660×270）。机器主体不移动。
- 顶栏只有 `TAPE` / `CD` 两种模式循环；设置里形式卡片也仅 `Cassette`、`CD` 两张，数量=2。
- 黑胶入口已从 `FAMILIES` 与 UI 移除；`classic-turntable` 文件与注册项保留，旧 `activeFamily: vinyl` 启动时会回退到 cassette。
- 唱片架按钮只在展开时出现；常态无顶栏、无固定工具条。悬停/点击机身、开舱门/碟盖仍能展开唱片架。

## 设置页与参考机型

- 中文字体/布局下，调校面板（第 04 节“参考机型”）滚动可见：
  - TPS-L2（1979）与 D-50（1984）两张档案卡；
  - 文本列出双耳机插孔、HOTLINE、约 590g、铝/工程塑料、大圆掀盖等历史要点，并注明与 Sony 无关联、设备无 Logo。
- 异常阴影修复验证：
  - `.sheet-card` 计算样式 `box-shadow: none`；
  - `.sheet-scrim` 计算背景为纯色 `rgb(21, 18, 15)`，`background-image: none`；
  - 真实窗口截图（OS CopyFromScreen）确认卡片外缘无暗晕/大投影。
- 版本戳为 `V0.3.0`。
- 历史来源与完整说明：`docs/MODEL_HISTORY.md`。

## 经典硬件

- Classic Cassette：约 230×224，TPS-L2 参考；蓝银分色、顶面双耳机孔与 `PHONES / AUTO SHUT-OFF`、橙色 HOTLINE、侧置 REW/PLAY/FF/STOP/EJECT、左铰链茶色舱门。设备本体无 Sony/Walkman/SPINDLE 字标。
- Classic CD：约 252×230，D-50 参考；深色方形机身、172px 圆形大掀盖、弹簧夹臂、单色 LCD、OPEN 三角键与四键。设备本体无 Sony/Discman/SPINDLE 字标。
- 开盖/开门截图与几何检查：
  - CD 掀盖后 `lid` 投影仍在外壳可见区内，无遮挡/裁切；显示 `INSERT DISC` 与夹臂。
  - 磁带带舱打开时门体向左展开，仍在 400×240 舞台内。
- `deckKey` 只依赖 skin id；载入/取出 Release 不再重新挂载 Deck，避免打开已装带机器时跳过铰链动画。

## 真实音频播放（发布版）

| 形式 | Release | 结果 |
| --- | --- | --- |
| 磁带（Abbey Road） | 开舱 → 拖入 → 合舱 → PLAY | 状态“正在播放”，音频 `paused:false`，duration 2849.7s，currentTime 0.45s → 2.1s；来源为本地回环代理 `127.0.0.1:<port>/audio/...` |
| CD（Revolver） | 切到 CD → 开盖 → 拖入 → 合盖 → PLAY/PAUSE | 状态 PLAY，音频 `paused:false`，duration 2086s，currentTime 0.47s → 1.98s；来源为本地代理 |

- 两次播放期间浏览器控制台 error 列表为空。
- 播放 20 秒以上后再收起/展开唱片架，音频继续推进（见上）。
- 录音/人耳逐帧听感未在本轮自动化中复核；音频是否出声以 `HTMLAudioElement.paused/currentTime`、页面状态和代理请求为准。
- 用户原有 2 个 Release 未改动；QA 未向用户曲库导入测试数据。测试过程只读取既有 Release。

## 参考与素材

- 截图全部重新生成：`cassette.jpg`、`cassette-open.jpg`、`shelf.jpg`、`cd.jpg`、`settings-history.jpg`；旧 `vinyl.jpg` 已删除。
- 参考照片由用户提供，放在工作区外 `D:\Music\reference\sony-classic\`，不随包分发。
- 设置页历史模型来源见 `docs/MODEL_HISTORY.md`。

## 尚未覆盖 / 已知取舍

1. 托盘右键菜单、窗口拖动握把的实体自动化未做；拖拽/点击用 Playwright 注入，悬停用 DPI-aware 真实光标。
2. 鼠标穿透（`Ctrl+Alt+L`）本轮未做发布版回归；代码路径保留，且区域轮询已加“穿透状态不弹出唱片架”的保护。
3. 跨 DPI 显示器移动、显示器拔插后没有重算窗口区域。
4. NSIS 安装器未生成，当前交付便携 exe；仅验证 Windows x64。
5. 黑胶实现保留源码但不进入 UI；如恢复需同步加回形式入口与窗口/唱片架布局检查。
6. 服务卡片仍为 v0.1 纸质风格，未在本轮改成经典硬件语言。
7. 换形式会停止并取下当前唱片；这是保留的仪式取舍。
