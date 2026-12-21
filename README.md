# Spindle

> 一台住在桌面上的微型唱片机。把 B 站视频整理成 Release，再用经典磁带机或 CD 机，按真实的操作顺序听它。

**Codename: Spindle · 0.4.2**

![Classic Cassette](docs/screenshots/cassette.jpg)

## 这一版

> **0.4.2 交互范围收紧**：桌宠的可见/可交互窗口 region 从 400×240 收至 **x=88..324（236×240）**；唱片架从 660×270 收至 **x=88..648（560×270）**。机器 / 唱片架对象与 400×240 设计舞台不变，左右空白不再响应悬停、点击或拖动。左边界保留打开磁带盖所需空间（盖打开到 x≈105）；右侧覆盖落点框与阴影。外层窗口仍固定 760×660。
>
> **0.4.1 修复**：左上角的“残留”其实是 WebView2 幽灵标题栏（页面标题 `Spindle` + favicon，不是页面元素）。窗口创建时启用 `noRedirectionBitmap` 后不再绘制；0.4.1 当时保持 UI 尺寸不变，0.4.2 再收紧交互边界。详见 [验收记录](docs/ACCEPTANCE.md)。

- **终于能拖了**：按住机身（包括按键、前面板；移动超过阈值才算拖动）或唱片架顶栏的握把，都能移动窗口；普通点击仍然操作硬件 / 打开唱片架。设置页“03 / 桌面”也写了这一点。
- **磁带机按 TPS-L2 重做**：
  - 88 × 133.5 × 29 mm、330 g 的肖像比例；蓝色前面板 + 右侧银色控制面。
  - **整块蓝色前面板就是盖**，铰链在左侧长边，按箭头方向翻开；不再是旧版巨大的玻璃窗小门。
  - 磁带**竖放**在正面；盖上有 40×130 的窄竖窗、白色上箭头、`STEREO` 描边字与 `TPS-L2` 小字。
  - 顶面双耳机孔、橙色 HOTLINE 键；右侧 **REW / PLAY / FF / STOP·EJECT** 四键。
  - **快进快退不再是长按**：点一下锁存开始快退/快进，再点一下、或按 STOP/EJECT/PLAY 结束；到带尾自动停。按住不会触发扫描。
  - STOP/EJECT 在播放/扫描时先停，停下后再按一次打开舱门；前面板本身也可以直接掀开/合上。
- **CD 机按 D-50 重做**：
  - 126 × 130 × 39 mm、590 g 的近方形比例；顶面大圆盖改为深色实体，只留参考图那样的下左透明扇形窗。
  - 顶面有 `D-50`、`CD COMPACT PLAYER`、`COMPACT DISC DIGITAL AUDIO` 与红色 BASS 指示；圆形大盖、夹臂、前置 LCD 与四键。
  - **只有三角 OPEN 键能打开**；打开后按盖上合上；关着时点击盖不会打开。
- **设置页不再有黑边**：旧版是右对齐的 610px 卡片 + 深色遮罩，左右高度不齐像“旧尺寸残留”；现在服务面板改为**满版纸页**，窗口区域一打开就铺满，没有黑边或残留的居中/右对齐区域。
- **拖拽提示缩小**：拖拽预览从 130px 缩到 104px；落点高亮框只包住当前机器（磁带 x≈136–318、CD x≈94–306），不再用旧的 400×240 整舞台框；开盖时的 `DROP A CASSETTE` / `INSERT DISC` 提示也按新舱体尺寸重排。
- **参考机型档案**：设置第 04 节补上尺寸、重量、开盖方式与操作要点；资料与出处见 [docs/MODEL_HISTORY.md](docs/MODEL_HISTORY.md)。
- 只保留 **磁带** 与 **CD** 两种形式；黑胶入口仍未显示（代码保留）。
- 以前已做好的：常态只显示机器，唱片架悬停/点击才出现；打开唱片架不移动、不重载、不改变窗口尺寸；设置阴影消除。

| 唱片架（紧贴机器右侧） | 带舱打开、竖放的磁带 |
| --- | --- |
| ![Shelf](docs/screenshots/shelf.jpg) | ![Cassette open](docs/screenshots/cassette-open.jpg) |
| **Classic CD** | **调校中的参考机型档案** |
| ![Classic CD](docs/screenshots/cd.jpg) | ![Settings history](docs/screenshots/settings-history.jpg) |

## 操作方式

- **移动窗口**：按住机身的任何位置（含按键、面板；移动超过 6px 才算拖动）或唱片架顶栏的握把拖动。单击仍然操作硬件。设置“03 / 桌面”有提示。
- **显示唱片架**：鼠标在机器上停留约半秒，点击交互范围内的机器空白区，或打开舱门/碟盖。唱片架从机器**右侧**展开；鼠标离开可见区域后收起。
- **放带**：
  1. 点击蓝色前面板（或按 STOP/EJECT 打开）。
  2. 把唱片架里的磁带拖进竖放的带仓。
  3. 按前面板/盖上，或按 STOP/EJECT 合上。
  4. 按 PLAY。播放中可点 REW/FF 锁存快进/快退；STOP/EJECT 先停，再按一次打开。
- **放 CD**：
  1. 按右前角三角 **OPEN**，后铰链大圆盖弹起。
  2. 把 CD 盒拖进碟仓；`INSERT DISC` 提示位于舱内。
  3. 按大圆盖合上。
  4. 按 PLAY/PAUSE；四键为 PLAY/PAUSE、STOP、|<<、>>|。
- **换形式**：唱片架顶栏 `TAPE` / `CD` 循环。切换会取下当前唱片并停止播放。
- **其他入口**：唱片架顶栏还有曲目、调校、导入（`+`）；有错误时会出现重试；全部按钮只在唱片架展开时出现。
- **调校**：音量、音质、置顶、机械音效、鼠标穿透、收进托盘和退出；第 04 节“参考机型”记录 TPS-L2 与 D-50 的参数、使用方式和历史。
- **托盘与快捷键**：关闭窗口收进托盘；`Ctrl+Alt+L` 锁定/恢复鼠标穿透。穿透状态下悬停不会弹出唱片架。
- **拖拽提示**：拖动时预览缩小到 104px；落点高亮框贴着当前机器；空的带仓/碟仓有对应提示。松开才放入。

![拖拽提示：104px 预览与贴合机器的落点框](docs/screenshots/drag-hint.jpg)

满版设置页顶部见 [docs/screenshots/settings.jpg](docs/screenshots/settings.jpg)。

## 当前机型

| 形式 | 机型 | 尺寸 / 重量 | 界面 |
| --- | --- | --- | --- |
| cassette | Classic Cassette（TPS-L2 参考） | 88 × 133.5 × 29 mm / 约 330 g | 竖放磁带、整面左铰链翻盖、四键 |
| cd | Classic CD（D-50 参考） | 126 × 130 × 39 mm / 约 590 g | 近方形、后铰链圆盖、三角 OPEN、四键 |
| vinyl | Classic Turntable | — | 代码保留，本版 UI 不显示 |

设备面板上保留 `TPS-L2` / `D-50` 型号小字；不印 Sony / Walkman / Discman / SPINDLE 字标。旋转与开合只做应用内操作；Spindle 与 Sony 没有关联。详见 [docs/MODEL_HISTORY.md](docs/MODEL_HISTORY.md)。

## 已实现

- B 站 BV 号/完整链接导入；多 P 视频自动拆为多首。游客态 WBI 签名、真实取流、本地回环 Range 代理。
- Release → Track 两级模型；一个 Release 可以是单曲、专辑、演出或自建歌单。
- 唱片架“+”可新建空白自制唱片，再改名、追加 BV、上下移动、移除或删除曲目。
- 标题、曲目、封面与设置持久化；封面缓存到本地。
- 播放、暂停、上一首/下一首、磁带锁存快进/快退（到带尾自动停）、曲目跳转；CD 播放；黑胶落针定位代码仍保留。
- 悬停/点击唱片架、可拖动机身、固定窗口区域、托盘、置顶、`Ctrl+Alt+L` 穿透切换。
- 原创纹理/图标/合成音效和经典硬件 CSS/SVG，无外来图片素材；演示封面不含自创厂牌名。

## 已知边界与默认取舍

- 机器仍按 `400×240` 设计舞台绘制，外层窗口固定 `760×660`；**实际可见/可点击区域**由 Windows region 控制：桌宠 `236×240`（x=88..324）、唱片架 `560×270`（x=88..648）、工作区 `760×660`。0.4.2 起左右空白不再算进交互范围；左边界仍保留磁带盖打开所需的空间（x≈105），因此磁带闭合时左侧仍有一段透明留白。窗口外/边界外区域对鼠标透明。
- 新版磁带机机身位于舞台右侧（x≈146–316），给向左翻开的盖子留空间；唱片架紧跟其右（x=344）。
- 面板上的 TONE、左右声道音量滑杆、HOLD 开关与独立 PAUSE 键没有复刻；PLAY 继续作为播放/暂停，REW/FF 是锁存扫描。CD 的 OPEN 只负责打开，盖子按压合上。
- 黑胶入口未显示（遵照“只保留 CD/磁带”）；转盘与唱针代码保留，需要时可以接回。
- 换形式会停止播放并取下当前唱片；这是为了不绕过开舱仪式。
- 调校、曲目、制作台、导入已改为满版纸页；内部仍是纸质服务卡片语言，下一轮可继续向硬件语言靠拢。
- 不支持搜索、登录、离线缓存、歌词、跨设备同步。长视频内部按章节切歌未做；多 P 视频和多个 BV 组成的 Release 已支持。
- 仅验证 Windows 10/11 x64；尚未做 macOS/Linux 构建。当前提供便携版，未生成 NSIS 安装器。
- 拖拽/悬停用真实系统光标与指针事件；托盘右键菜单、窗口握把的实体自动化仍未覆盖。跨 DPI 显示器移动后没有重算窗口区域。
- 幽灵标题栏是 WebView2 透明窗口的上游问题（[Tauri #14764](https://github.com/tauri-apps/tauri/issues/14764)、[WebView2Feedback #5500](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5500)）；0.4.1 的 `noRedirectionBitmap` 已在本机 WebView2 `159.0.4402.72` 实测消除。若将来 WebView2 回归，需要重新检查此配置，不能靠 CSS 遮挡。

## 运行与构建

本机便携包：`releases/Spindle-0.4.2-win-x64/Spindle.exe`。

```bash
pnpm install
pnpm tauri dev        # 开发
pnpm typecheck
pnpm test             # 前端时间轴测试
cd src-tauri && cargo test
pnpm tauri build --no-bundle
```

需要 Node 24、pnpm 11、Rust stable 与 WebView2。素材重新生成：`python scripts/generate_assets.py`。

## 版本管理

GitHub：<https://github.com/yellow-bored/spindle>（当前为 private 仓库；含完整提交历史与 `v0.1.0`、`v0.2.0`、`v0.3.0`、`v0.4.0`、`v0.4.1`、`v0.4.2` 标签）。  
主分支：`main`。`v0.4.2`、`v0.4.1` 与 `v0.4.0` Release 均附带便携 zip；如果希望公开，可在仓库 Settings 中改为 public。

- [v0.4.2 Release（交互范围收紧）](https://github.com/yellow-bored/spindle/releases/tag/v0.4.2)
- [v0.4.1 Release（幽灵标题栏修复）](https://github.com/yellow-bored/spindle/releases/tag/v0.4.1)
- [v0.4.0 Release（TPS-L2 / D-50 改版）](https://github.com/yellow-bored/spindle/releases/tag/v0.4.0)
- [仓库代码](https://github.com/yellow-bored/spindle)

## 数据位置

- 曲库、设置、封面缓存：`%APPDATA%\com.spindle.desktop/`
- 启动时会把旧机型 ID 映射到当前机型；旧的 `vinyl` 活动形式会退回 cassette；`autoPlayOnDrop` 强制关闭。
- 验收前的备份在 `D:\Music\backups\`。

## 文档

- [验收记录](docs/ACCEPTANCE.md)
- [参考机型档案与出处](docs/MODEL_HISTORY.md)
- [改版取舍与交接](docs/PET_MODE_BRIEF.md)
- [架构](docs/ARCHITECTURE.md)
- [扩展皮肤](docs/SKINS.md)
- [原创素材](docs/ASSETS.md)
- [第三方说明](THIRD_PARTY_NOTICES.md)

## 致谢与声明

- 参考机型：Sony Walkman TPS-L2（1979）与 Sony D-50（1984）。造型参考不代表 Sony 的认可或参与，设备未使用其 Logo；面板保留型号小字用于说明原型。
- 取流思路参考 [Bili Music](https://github.com/Jmiao11/bili-music)（MIT）与 [bilibili-API-collect](https://github.com/SocialSisterYi/bilibili-API-collect)。
- Spindle 是非官方个人项目，与哔哩哔哩无关联；用户导入的视频、标题、封面归各自权利人所有。本项目不提供下载或再分发功能。
- 字体使用 SIL Open Font License，许可文本在 `public/licenses/`。
