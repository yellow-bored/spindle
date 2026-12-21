# v0.4.0 验收记录

日期：2026-12-22（Asia/Shanghai）。机型：Windows x64，2560×1600 物理屏，Windows 显示缩放 150%。窗口初始位置恢复为 `1145,140`；用户曲库仍为 2 个 Release，测试没有向曲库导入数据。

## 交付物

- `releases/Spindle-0.4.0-win-x64/Spindle.exe`
  - 大小：21,568,512 bytes
  - SHA-256：`E0DEBED1EAE4D9C23F145C5B51E5E7AEF81DA28A9F308067E80D559850F0E73E`
- 便携目录含 README、第三方说明、docs（本验收记录、参考机型档案、截图）与字体许可。
- 版本号：`0.4.0`（`package.json` / `Cargo.toml` / `tauri.conf.json` / 页面 `V0.4.0` 一致）。

## 自动化检查

| 命令 | 结果 |
| --- | --- |
| `pnpm typecheck` | exit 0，无类型错误 |
| `pnpm test` | 2 passed（`src/core/timeline.test.ts`） |
| `cargo test` | 8 passed，1 ignored（需要真实 B 站接口的 live probe）；无阻断 warning |
| `pnpm tauri build --no-bundle` | 成功，产出 `src-tauri/target/release/spindle.exe` |

## 本轮修复与实测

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
- 版本戳 `V0.4.0`；形式卡片仍只有 Cassette / CD 两张；参考机型仍两张；03 节显示拖动提示。
- 其他服务页（导入 / 制作台 / 曲目）同样继承满版纸页；本轮未逐一做布局视觉回归，只检查了设置页。

### 5. 拖拽提示

- 浏览器测量：拖拽预览 104px（旧 130px）；磁带落点框 x=136..318 / y=4..238（180×232，旧 400×240）；CD 落点框 x=94..306 / y=4..238；开盖提示按新舱体居中。
- 截图：`docs/screenshots/drag-hint.jpg`。松手才放入，拖到关闭机器会提示先开盖。

### 6. 参考机型与素材

- 设置第 04 节现在是 TPS-L2（88×133.5×29mm/330g/1979）与 D-50（126×130×39mm/590g/1984）的尺寸、开盖、按键与设计来源；完整出处见 `docs/MODEL_HISTORY.md`。
- 两个硬件保留 `TPS-L2` / `D-50` 型号小字；无 Sony / Walkman / Discman / SPINDLE 字标；演示封面与 fallback 去掉了 “Spindle Session / SPINDLE EDITION”，改为 HIGH FIDELITY / Night Shift / The Blue Tapes / Harbour Radio。
- 截图全部重新生成：`cassette.jpg`、`cassette-open.jpg`、`shelf.jpg`、`cd.jpg`、`drag-hint.jpg`、`settings.jpg`、`settings-history.jpg`；旧 `vinyl.jpg` 已删除。

### 7. GitHub

- 仓库：<https://github.com/yellow-bored/spindle>，当前为 private；默认分支 `main`。
- 已推送完整历史与标签：`v0.1.0`、`v0.2.0`、`v0.3.0`、`v0.4.0`；`v0.4.0` 带便携 zip Release 资产。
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
9. 物理拖动测试后窗口已被恢复到 `1145,140`；本记录中的 1296,189 只是测试中的瞬时位置。
