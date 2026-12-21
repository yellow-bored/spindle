# 原创素材与生成流程

Spindle 的视觉素材由仓库内的 `scripts/generate_assets.py` 生成，使用固定随机种子，可重复构建。没有下载或使用图库图片；封面来自用户导入的 B 站公开视频，只在本地缓存。

## 重新生成

```bash
python scripts/generate_assets.py
```

依赖 Python 3、Pillow、numpy。输出目录：

- `public/textures/`：纹理
- `public/sfx/`：界面机械音效
- `public/demo/`：浏览器预览使用的演示封面与音轨
- `src-tauri/icons/`：应用图标、Tauri 图标与托盘图标
- `public/favicon.png`：浏览器预览图标

生成脚本读取 Windows 系统字体（Georgia、Consolas）只为绘制演示封面的文字；正式应用内的字体来自 npm 的 OFL 字体包，由 Vite 打进产物。

## 纹理

| 文件 | 用途 |
| --- | --- |
| `grain.png` | 颗粒叠层，用于塑料、金属与整机表面 |
| `paper.png` / `paper-tile.png` | 纸张底纹：服务卡片、磁带标签、说明页 |
| `brushed.png` | 水平拉丝金属，用于 CD 外壳、铭牌、转盘 |
| `wood.png` | 深胡桃木，用于唱片箱与服务卡片的暗部 |
| `wood-light.png` | 浅木色，用于唱片箱的明亮层 |
| `vinyl-grooves.png` | 透明黑胶沟槽叠层 |
| `cd-iridescence.png` | 透明环形 CD 虹彩叠层（由 numpy 矢量生成） |
| `contact-shadow.png` | 接触阴影辅助层 |

所有纹理由 numpy/Pillow 噪声、径向/角向函数、波形木纹等程序化生成，不包含第三方照片。

## 音效

全部由 numpy 合成的 44.1 kHz / 16-bit mono WAV，不含采样：

| 文件 | 触发点 |
| --- | --- |
| `click.wav` | 通用按键点击 |
| `clunk.wav` | 弹出一张 CD / 黑胶的机械声 |
| `insert.wav` | 磁带装入 |
| `eject.wav` | 磁带弹出 |
| `servo.wav` | CD 装载/开合 |
| `needle.wav` | 黑胶落针 |
| `end.wav` | 一张唱片播放结束的轻响 |
| `motor.wav` | 磁带锁存扫描时的电机循环声（2 秒） |

公共按钮声由 `src/PetApp.vue` 的全局 capture 监听触发；装载音由 `insertReleaseIntoDeck` 按当前形式触发，开舱/换形式/取盘由 `onToggleDoor` 与 `ejectCurrentMedia` 触发；扫描电机声由 `syncMotor` 随引擎扫描状态启动/停止。全部可在“调校 → 机械音效”关闭。

## 图标

`make_icon()` 绘制一枚“奶油色黑胶 + 橙色标签 + 主轴孔”的圆角方形图标，输出：

- `src-tauri/icons/icon.png`、`512x512.png`
- `32x32.png`、`128x128.png`、`128x128@2x.png`
- `icon.ico`（16/24/32/48/64/128/256）
- `tray.png`
- `public/favicon.png`

Spindle 的图标不使用 B 站商标、产品名或任何第三方 Logo。

## 字体

npm 依赖：

- `@fontsource-variable/fraunces` — 标题与唱片标题
- `@fontsource-variable/dm-sans` — 界面文字
- `@fontsource/ibm-plex-mono` — 编号、丝印、技术标签
- `@fontsource/caveat` — 手写备注备用（当前主要预留）

四套字体均为 SIL Open Font License；许可文本在 `public/licenses/`：

- `dm-sans-OFL.txt`
- `fraunces-OFL.txt`
- `ibm-plex-mono-OFL.txt`
- `caveat-OFL.txt`

## 演示素材

`public/demo/` 只给浏览器预览的 `mockBridge` 使用：

- 三张程序化封面（Night Drive / Small Hours / Low Tide；副题 Night Shift 01 / The Blue Tapes 02 / Harbour Radio 03，顶部为 HIGH FIDELITY 而非应用名）
- 三段程序化合成的短音轨（26s / 22s / 24s）

它们不会写入 Tauri 曲库。真实应用通过 B 站接口导入内容，并把封面缓存到 `%APPDATA%\com.spindle.desktop\covers`。

## 演示内容与真实数据隔离

- 浏览器预览：`isTauriRuntime() === false` → `mockBridge`，可完整操作，但只访问本地演示音频。
- 真实桌面：`__TAURI_INTERNALS__` 存在 → `tauriBridge` → Rust 命令。
- 因此 `pnpm dev` 里的演示数据不会出现在真实应用里；真实导入的 B 站数据也不会被浏览器预览读到。
