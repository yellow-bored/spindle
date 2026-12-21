# 第一版验收记录

- 验收日期：2026-12-21
- 平台：Windows 11 x64，屏幕 2560×1600 @150%，WebView2
- 工具：Node 24.21.0、pnpm 11.28.5、Rust 1.100.1、Tauri 2.13.1
- 本机既有曲库：两条通过 Spindle 导入的真实 Release（BV1YC4y1u7wN / BV1WN4y1h7kN）；验收结束后仍为这两条，未被测试数据污染。

## 构建产物

```text
D:\Music\spindle\releases\Spindle-0.1.0-win-x64\Spindle.exe
大小   21,521,920 bytes
SHA256 B34C971D39948A36DF775976E327A8642567C696D4F4700933BDC01548765D50
```

构建命令：

```bash
pnpm tauri build --no-bundle
```

`releases/` 里另有本 README 与文档副本；释放版运行时没有开启任何调试端口。自动化验收时通过 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223` 临时连接 WebView2，交付的 exe 本身不包含远程调试参数。

## 自动化检查结果

| 检查 | 结果 |
| --- | --- |
| `pnpm typecheck` | 通过（0 错误） |
| `pnpm test` | 通过（1 个文件，2 个测试） |
| `cargo test` | 通过（8 个测试，1 个联网 live_probe 被 ignored） |
| `cargo test live_probe -- --ignored --nocapture` | 通过；真实解析 `BV1GJ411x7h7` 元数据与 AAC 音频流，约 0.8s |
| `pnpm build` | 通过；前端产物输出到 `dist/` |
| `pnpm tauri build --no-bundle` | 通过；输出 `src-tauri/target/release/spindle.exe` |

## 真实 B 站链路

- 后端 live probe：成功解析 `BV1GJ411x7h7`，封面 URL 为 HTTPS，`resolve_audio` 得到可用流。
- Tauri 开发版与最终 release 版都用本机已有 Release 实际播放。
- 播放时前端从本地代理拿到 `/audio/<token>` 的 `206 Partial Content`，`content-type: audio/mp4`，`content-range: bytes 0-83503584/83503585`（Abbey Road 单视频）。
- 封面经 `/covers/<hash>.jpg` 本地缓存返回 `200 / image/jpeg`。
- 全程 WebView 控制台 0 错误、0 warning。

## UI 与交互验收

### 浏览器预览（Vite + Edge，mockBridge）

- 拖拽磁带进播放器，自动装载并播放；状态 `PLAY`。
- 按住 FF：状态切换为 `FF/扫描`，松开后回到播放；时间轴前进。
- 曲目卡点击第 2 首，随后 22 秒曲目结束自动切到第 3 首（`01 → 02 → 03`）。
- 3 款磁带机、CD、黑胶全部成功渲染；顶栏切换形式/机型不中断引擎播放。
- 新建空白自制唱片 → 起名 → 追加 2 首 BV → 上移曲目 → 装载播放，整条制作台链路通过。
- 调校面板可滚动到窗口、关于与退出区；音量/音质/开关/机型列表均能渲染。
- 所有测试控制台 0 错误。

### 真实 Tauri 应用（开发版）

- 将已有 Abbey Road 唱片拖入黑胶唱盘，实际音频开始播放，UI 显示 `PLAYING`；本地代理返回 206 音频。
- 切换到磁带 → Studio 77；把已有唱片拖入卡座，播放成功；按住 FF 显示 `SCAN >>`，松开后恢复。
- 测试后切回用户原来的 VINYL 形式；曲库仍为 2 条、原磁带皮肤为 Studio 77。
- 制作台可从唱片架项目打开；未保存修改。
- 弹窗服务卡片可正常打开/关闭，视觉与浏览器预览一致。

### 最终 release 可执行文件

- 启动、显示窗口、读取现有 2 条曲库成功，无启动错误。
- 拖入 Abbey Road 到黑胶唱盘，状态 `PLAYING`，本地音频代理 206 / audio/mp4。
- 通过真实导入面板追加 `BV1YC4y1u7wN`：识别为重复条目，弹出提示，架子仍为 2 条。
- 通过真实导入面板导入新视频 `BV1GJ411x7h7`：架子变为 3 条、封面成功下载缓存、显示真实标题；
  随后在制作台删除该测试唱片，架子恢复为 2 条；最终 `library.json` 仍是原两条。
- 窗口隐藏/显示命令成功（托盘菜单使用相同的显示辅助函数）。
- 鼠标穿透命令成功；注入全局快捷键 `Ctrl+Alt+L` 后状态从 `locked=true` 恢复为 `false`。
- 最终曲库与设置核对：2 条 Release、activeFamily = `vinyl`、cassette 皮肤 = `k7-studio`，与验收前一致。

## 未自动化验证 / 测试边界

- 托盘图标的实体右键菜单点击未自动化（显示/隐藏的底层命令已通过调用验证）。
- 顶栏按住拖动的原生窗口拖动未自动化；底层使用 Tauri `start_dragging`。
- 鼠标穿透只验证了命令与全局快捷键状态切换，没有用物理鼠标做逐像素穿透测试。
- 真实 B 站登录/搜索、会员/地区限制、跨设备同步不在第一版范围内。
- 装饰性硬件控件（CD `HOLD/BASS BOOST`、Studio 77 输出/平衡旋钮、黑胶速度/微调对音频的影响）未纳入音频逻辑，具体见 README。
- 一首长视频内自动按章节切曲不在第一版范围内；多 P 视频和多个 BV 组成的 Release 已支持。

## 手动验收建议

1. 启动 `Spindle.exe`，确认透明无边框窗口、桌面上的唱片架与机器、顶栏拖动机型。
2. 点“导入 BV”，输入一个公开视频的 BV 或完整链接；确认架子出现新唱片、封面下载。
   重复输入同一 BV，确认提示“已经在这张唱片架上”，条目数量不变。
3. 把唱片拖到机器上；确认自动播放、进度/读数在动、可暂停/继续、可弹出。
4. 磁带机按住 REW/FF，松开后能从新位置继续；CD 的 PREV/NEXT、REW/FF 与 TRACKS 可用；黑胶的 START/STOP 与 TRACK LIST 可用。
5. 在“调校”中切换 cassette（Field Note / Pocket One / Studio 77）、CD、vinyl，确认播放不中断、架子物件同步换形。
6. 打开制作台，尝试改名、追加 BV、上移/下移、移除、删除；新建空白自制唱片再按此流程排一张歌单。
7. 调校 → 锁定鼠标穿透，用 `Ctrl+Alt+L` 或托盘菜单恢复；关闭窗口确认只收进托盘；从托盘退出。

## 测试数据保护

验收前已在本机备份原始数据，位于 `D:\Music\backups\`。验收中新增的测试 Release 已删除，两份原始 Release 与设置保持原值。Spindle 运行时不修改仓库内的用户数据文件。

## 已知工程备注

- 本机开发网络存在本地主机映射/证书吊销检查问题，构建时通过环境变量绕过；项目文件本身不包含这些本机设置。
- 素材重新生成依赖 Python Pillow/numpy；正常构建不需要运行素材脚本，产物已提交。
- 浏览器预览的演示封面/音轨只用于 QA，不进入真实曲库。
