# v0.4.2 验收记录

日期：2026-12-22（Asia/Shanghai）。机型：Windows x64，2560×1600 物理屏，Windows 显示缩放 150%。交付时窗口位置复位为 `1145,140`；用户曲库仍为 2 个 Release，测试没有向曲库导入数据。

**v0.4.2 是在 v0.4.1 上的单点修复**：收紧窗口的可见/可交互区域，去掉左右两侧没有 UI 的空白。机器/唱片架对象尺寸与 400×240 设计舞台未变。

**v0.4.1** 是 v0.4.0 上的单点修复：清除透明窗口在聚焦/拖动时左上角出现的 WebView2 幽灵标题栏。下文“v0.4.0 基线”保留历史验收；0.4.2 前的内容中旧的 400×240 / 660×270 region 描述均为 v0.4.0/0.4.1 当时状态。

## 交付物

- `releases/Spindle-0.4.2-win-x64/Spindle.exe`
  - 大小：21,575,680 bytes
  - SHA-256：`AF3F48F2ABE557E886A94F0B4257A14C608F1274AFA3D1B9CA4AD16899610A48`
- `releases/Spindle-0.4.2-win-x64.zip`（便携目录 + 文档的根目录包装 zip）。
- 便携目录含 README、第三方说明、docs（本验收记录、参考机型档案、截图）与字体许可。
- 版本号：`0.4.2`（`package.json` / `Cargo.toml` / `tauri.conf.json` / 页面 `V0.4.2` 一致）。
- 历史交付继续保留：`v0.4.0`、`v0.4.1` 的 exe、zip 与 GitHub Release 不删除。

## 自动化检查

| 命令 | 结果 |
| --- | --- |
| `pnpm typecheck` | exit 0，无类型错误 |
| `pnpm test` | 2 passed（`src/core/timeline.test.ts`） |
| `cargo test` | 8 passed，1 ignored（需要真实 B 站接口的 live probe）；无阻断 warning |
| `pnpm tauri build --no-bundle` | 成功，产出 `src-tauri/target/release/spindle.exe` |

以上命令均在 **v0.4.2** 上重新跑过并通过（typecheck / test / cargo test / build）。

## v0.4.2 增量修复：左右交互范围收紧

### 用户反馈与改动

用户反馈：“交互范围左右侧大出了一些，但是没有UI。需要修改”。原来 `pet` 使用整块 `400×240` region，`shelf` 使用 `660×270`；机器实际只占 x≈95..316，唱片架面板只占 x=344..624，因此左右多了大片可悬停/可点击的空白。

- **Rust**：`pet_window_mode_rect` 改为返回 `(left, top, width, height)`；`apply_window_region` 按该矩形创建 region；`is_cursor_inside_window` 用同一 left/top 偏移检查真实光标。
  - `pet`：`x=88..324`（236×240）
  - `shelf`：`x=88..648`（560×270）
  - `workspace`：`x=0..760`（760×660）
- **边界依据**：左 88 覆盖 CD 机身 x=95、打开的磁带盖 x≈105 与阴影；右 324 覆盖磁带侧键/落点框 x≈318；唱片架右 648 覆盖面板 x=344..624 及阴影。**机器/唱片架对象、400×240 设计舞台、外层 760×660 均未改。**
- **配套 UI 位置**：`.pet-boot` / `.pet-boot-error` 移到 left:88、宽 236，错误卡片宽度改为自适应；pet/shelf toast 移到 left:96、max-width 220/540，避免被新 region 裁掉。workspace 及服务页不变。
- **保留的左侧空间**：磁带盖打开时盖体在 x≈105..146，因此 pet/shelf 左边界必须 ≤105；磁带闭合时左侧约 58px 空白是为开盖预留，不做动态裁剪，避免开/合盖过程中被 region 切掉。

### 实测（v0.4.2，WebView2 159.0.4402.72）

- `GetWindowRgn`（150% DPI；pet 在窗口 `1145,140` 时测，shelf 在窗口被用户移到 `1455,423` 时测，均为相对窗口左上角的坐标）：pet region `132,0,486,360` 物理 px（= 236×240 CSS，x 偏移 88）；shelf `132,0,972,405`（= 560×270 CSS）。窗口外层仍 `1140×990` 物理（760×660 CSS），页面 inner 仍 760×660。
- 真实光标探测（窗口在 1145,140 时）：
  - 旧右侧空白（屏幕 1715,320，CSS x≈380）→ `insidePet=false`，shelf 不弹出；移出后已展开的 shelf 收起。
  - 旧左侧空白（屏幕 1205,320，CSS x≈40）→ `insidePet=false`。
  - 机器中心（屏幕 1445,320）→ `insidePet=true`，shelf 展开。
  - 新左边界内空白（屏幕 1295,440，CSS x≈100）→ `insidePet=true`（属于 88..324 的可见区域）；随后移出到 1720,320，shelf 收起。
- 交互裁剪不切 UI：打开的磁带盖（x≈105 起）完整可见；shelf 面板与右侧阴影完整；打开/loading 等操作不因 region 报错。
- Toast：shelf 模式下触发“先打开带舱，再把磁带放进去。”，toast box `[96, 229, 179, 31]` CSS，位于 shelf region `x=88..648 / y=0..270` 内；无 console error。pet 模式 toast 用同一 left:96、max-width 220 规则（未单独触发长文案），boot/error 布局按同一 88..236 居中区调整，未做真实失败注入。
- 构建回归：`pnpm typecheck` exit 0；`pnpm test` 2 passed；`cargo test` 8 passed / 1 ignored；`pnpm tauri build --no-bundle` 成功；exe 21,575,680 bytes / SHA-256 `AF3F48F2ABE557E886A94F0B4257A14C608F1274AFA3D1B9CA4AD16899610A48`。
- 文档截图已按新 region 重新生成：pet 两张裁切 236×240（x=88），shelf / drag-hint / cassette-open 裁切 560×270（x=88），settings 仍 760×660；设置页版本戳 `V0.4.2`。

### 取舍 / 未做

- 左边界是“包含打开磁带盖”的最小通用值；磁带闭合时仍保留约 58px 透明区。没有按“盖子开/合”或 family 动态改 region，以避免开合动画被裁切与额外状态同步。
- shelf 右边界包含面板 24px 阴影，因此比面板视觉右缘多 24px；若把阴影也算作可忽略 UI，可继续收紧。
- 动态 per-family/door region、跨 DPI 重算未做。

## v0.4.1 增量修复：左上角的 WebView2 幽灵标题栏

### 现象

- 桌宠被点击、拖动或处于聚焦状态时，可见区域左上角出现一条白色标题条（约 28 CSS px 高），内容为页面标题 `Spindle` + favicon；窗口失焦后消失，所以看起来像“旧 UI 残留”。
- 它不是 HTML/CSS 元素，浏览器预览与页面截图里都没有；只在真实透明窗口中由 WebView2 画出。实测运行环境为 WebView2 Runtime `159.0.4402.72`。
- 对照：把窗口 region 临时裁到 y≥40 CSS 即消失，说明它在窗口内部、位于 WebView 内容层下方；因此不能靠 CSS 覆盖，透明区域仍须透出桌面。

### 原因与上游

- WebView2 透明窗口/透明页面在聚焦时会在内容下方绘制页面标题栏（ghost titlebar）；Tauri 的 `decorations:false` + `transparent:true` 窗口也会触发。上游报告：[Tauri #14764](https://github.com/tauri-apps/tauri/issues/14764)、[WebView2Feedback #5500](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5500)；WebView2 145/146 曾修复相关版本问题，但本机 159.0.4402.72 仍复现，因此采用窗口风格规避。
- 不属于桌面宠物 UI 的一部分，也不是 Tauri 窗口的普通标题栏（移除 `WS_CAPTION`、改用 `WS_POPUP`、关闭 DWM 非客户区渲染都不能消除它）。

### 修复

- `src-tauri/tauri.conf.json` 主窗口增加 `"noRedirectionBitmap": true`。Tauri 在创建窗口时设置 `WS_EX_NOREDIRECTIONBITMAP`，不创建会露出幽灵标题栏的重定向表面；这也是 Tauri 对透明窗口推荐避免白闪/异常背景的选项。
- **没有改动**窗口 760×660 外层、机器/唱片架的 CSS 尺寸或页面布局；0.4.1 当时 region 仍是桌宠 400×240 / 唱片架 660×270 / 工作区 760×660（0.4.2 才收紧为 236×240 / 560×270 / 760×660）。
- 运行时核对：exstyle `0x00240118`，其中 `WS_EX_NOREDIRECTIONBITMAP (0x00200000) = true`。

### v0.4.1 实测

- 全新启动即聚焦（`GetForegroundWindow` 等于应用窗口）：左上角无白色标题条。
- DPI-aware 物理鼠标拖动机身后：窗口 `1145,140 → 1262,215`（+117,+75），尺寸仍 `1140×990` 物理像素（760×660 CSS）；无标题条、无控制台错误。
- 聚焦下打开设置页并重新查看：无标题条；`sheet-card` 仍为 `760×660` 满版纸页、`scrim rgb(231,218,194)`、`box-shadow:none`；版本戳 `V0.4.1`；形式卡片仍为 Cassette / CD。
- 回归播放（真实曲库、本地代理）：磁带 Abbey Road 2849.7s，单次 FF → “正在搜索”暂停，第二次 FF → 恢复播放 currentTime 8.05s，STOP/EJECT 第一次暂停/第二次开盖取带；CD Revolver 2086s，OPEN → 放入 → 合盖 → 播放 currentTime 0.35s→1.36s；两者 errors 均为 `[]`。
- 尺寸验收：页面 `innerWidth/innerHeight` 仍为 `760×660`；0.4.1 当时可见桌宠仍是 `400×240`，窗口外层仍 `760×660` CSS（0.4.2 将 region 收紧为 236×240，对象尺寸不变）。修复没有增加任何 UI 高度、padding、标题栏或新控件。

## v0.4.0 基线：修复与实测

### 1. 拖动机身

- 发布版用 DPI-aware 物理鼠标从磁带机前面板按钮位置按下并拖动：窗口 rect 从 `1145,140` 变为 `1296,189`（+151,+49）；`playing`/lid 状态未改变，盖子保持关闭，也没有误弹唱片架（`hoverReentryRequired` 生效）。
- 拖动阈值 6px；小于阈值仍是点击。拖动后的 click 由 capture guard 吞掉。
- 唱片架握把也调用同一个 `start_drag` 命令，握把加大到 22×28；唱架顶栏握把的独立物理自动化未做，但命令路径一致。
- 设置 03 节增加“按住机身并拖动即可移动窗口”的说明。

### 2. 磁带机（Classic Cassette / TPS-L2）

- 新版 footprint：170×224，x=146..316，y=8..232；整面蓝色前面板在左长边翻开（`rotateY(-104deg)`）；40×130 窄竖窗；磁带 100×158 竖放；打开时盖体 x≈105..146，不遮侧键；四键 REW / PLAY / FF / STOP·EJECT。
- 发布版流程（真实 Abbey Road 曲库数据）：
  - 点击前面板打开 → 从唱片架拖入 → 合盖 → PLAY：`paused:false`，duration 2849.7s，currentTime 0.36s 起，本地代理 `127.0.0.1:57538/audio/...`。
  - **点一下 FF**（未长按）：状态变为“正在搜索”，FF `aria-pressed=true`，音频暂停；**再点一下 FF**：扫描结束并恢复播放，currentTime 8.06s，播放调用次数 2。
  - **STOP/EJECT 第 1 次**：播放停止，状态“已暂停”，盖子仍关闭（player 无 `is-open`）。
  - **STOP/EJECT 第 2 次**：盖子打开，磁带被取下，状态回到空闲（`DROP A CASSETTE`）。
  - 控制台 errors：`[]`。
- 点按锁存逻辑在浏览器 harness 与发布版都验证；按住/仅 mousedown 不会启动扫描（agent 的独立 harness 验证；无 pointer-hold 代码）。
- 带尾自动停由 `tickScan` 到达边界时调用 `finishScan` 实现；长音频到带尾的自动化未等到尾（2849s），代码路径与边界判断已审阅。

### 3. CD 机（Classic CD / D-50）

- 新版 footprint：210×234，x=95..305，y=4..238；顶面 210×194 近方形；178px 圆盖后铰链 `rotateX(-84deg)`；顶面透明扇形窗、`D-50`、`CD COMPACT PLAYER`、`COMPACT DISC DIGITAL AUDIO`、红色 BASS、夹臂、前置 LCD 四键。
- 开盖用途：
  - 关闭时只有三角 OPEN 能开；盖按钮 disabled、`pointer-events:none`，真实鼠标点击盖无事件；OPEN 触发 `toggle-door`。
  - 打开后 OPEN disabled；盖按钮启用，按盖触发 `toggle-door` 合上。开盖 84° 投影 x=101..279、y=10..24.9，不遮碟仓。
  - 打开时灯下内衬/白标淡入，印刷顶面淡出；开盖后的 `INSERT DISC` 提示 y≈146.8..152.3，未被盖带遮挡。
- 发布版流程（Revolver）：
  - 从 TAPE 切到 CD → 按 OPEN → 拖入 CD 盒 → 按盖合上 → PLAY：`paused:false`，duration 2086s，currentTime 0.36s→1.38s，本地代理；console errors `[]`。
- 独立 harness 还验证了播放/暂停/停止/上一首/下一首禁用矩阵、开盖/合盖事件、rAF 清理与盖内衬过渡。

### 4. 设置页黑边

- 发布版检查：`sheet-card` 为 `760×660`（x=0,y=0）；`sheet-scrim` 计算背景为纸色 `rgb(231, 218, 194)`；`box-shadow:none`。
- OS 实际截图确认：从窗口左上到右下均为纸页，旧版右侧/上下黑边与右对齐 610px 卡片残留不再存在。
- 基线时版本戳 `V0.4.0`（0.4.1 已升为 `V0.4.1` 并重新截图）；形式卡片仍只有 Cassette / CD 两张；参考机型仍两张；03 节显示拖动提示。
- 其他服务页（导入 / 制作台 / 曲目）同样继承满版纸页；本轮未逐一做布局视觉回归，只检查了设置页。

### 5. 拖拽提示

- 浏览器测量：拖拽预览 104px（旧 130px）；磁带落点框 x=136..318 / y=4..238（180×232，旧 400×240）；CD 落点框 x=94..306 / y=4..238；开盖提示按新舱体居中。
- 截图：`docs/screenshots/drag-hint.jpg`。松手才放入，拖到关闭机器会提示先开盖。

### 6. 参考机型与素材

- 设置第 04 节现在是 TPS-L2（88×133.5×29mm/330g/1979）与 D-50（126×130×39mm/590g/1984）的尺寸、开盖、按键与设计来源；完整出处见 `docs/MODEL_HISTORY.md`。
- 两个硬件保留 `TPS-L2` / `D-50` 型号小字；无 Sony / Walkman / Discman / SPINDLE 字标；演示封面与 fallback 去掉了 “Spindle Session / SPINDLE EDITION”，改为 HIGH FIDELITY / Night Shift / The Blue Tapes / Harbour Radio。
- 截图全部重新生成：`cassette.jpg`、`cassette-open.jpg`、`shelf.jpg`、`cd.jpg`、`drag-hint.jpg`、`settings.jpg`、`settings-history.jpg`；旧 `vinyl.jpg` 已删除。v0.4.1、v0.4.2 均再次用 mock 重新生成全部 7 张（现设置页版本戳为 `V0.4.2`；v0.4.2 起按新交互 region 裁切，无 console error）。

### 7. GitHub

- 仓库：<https://github.com/yellow-bored/spindle>，当前为 private；默认分支 `main`。
- 已推送完整历史与标签：`v0.1.0`、`v0.2.0`、`v0.3.0`、`v0.4.0`、`v0.4.1`、`v0.4.2`；`v0.4.0`、`v0.4.1` 与 `v0.4.2` 均带便携 zip Release 资产。
- 未把 `releases/`、`.qa/` 等构建与测试产物提交（`.gitignore` 忽略）。

## 已知边界 / 本轮未回归

1. 参考机的 TONE、左右声道音量滑杆、HOLD、独立 PAUSE 键未复刻；PLAY 继续作为播放/暂停，REW/FF 为锁存扫描。CD 的“OPEN 先弹起、再手动抬盖 150mm”简化为按 OPEN 掀开；84° 是 240px 舞台内能看到内衬且完全露出碟仓的折中。
2. 托盘右键菜单、托盘点击、握把的物理自动化未单独做；机身拖动已做物理自动化。
3. 长音频扫描到带尾的自动化未跑完 2849 秒；`tickScan` 边界自动停只在短演示音轨/代码审阅层面确认。
4. `Ctrl+Alt+L` 鼠标穿透未做本轮发布版的实体回归；代码路径保留，且区域轮询会跳过穿透状态。
5. 跨 DPI 显示器移动、显示器拔插后未重算窗口区域。
6. 服务页的满版视觉只做了设置页；导入/制作台/曲目的窄内容在 760px 宽下未逐项人工确认。
7. 未生成 NSIS 安装器；仅交付 Windows x64 便携 exe。
8. 黑胶转盘与唱针代码保留，但 UI 不显示；如恢复需重新评估窗口区域与拖拽提示。
9. 交付时窗口已恢复到 `1145,140`；本记录中的 `1296,189`（0.4.0）、`1262,215`（0.4.1 拖拽测试）与用户测试时的 `1455,423`（0.4.2 region 截图）都只是测试/交互中的瞬时位置。
10. 幽灵标题栏是 WebView2 透明窗口的上游行为；`noRedirectionBitmap` 当前在本机 159.0.4402.72 上验证有效。若以后 WebView2/Tauri 更新后复现，需要重新评估该选项或固定运行时；不能用 CSS 遮挡而不破坏透明桌宠。
11. 交互 region 是静态的：磁带闭合时左侧仍有约 58px 开盖预留，未随门状态/family 动态收缩；shelf 右边界包含约 24px 阴影。boot/error 与 pet-toast 仅按 CSS/布局核对，未做真实错误注入或长文案截断压力测试。动态 region 需要同步开合盖动画，当前未做。
