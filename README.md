# 麻将连连看 · 叠层版（Tauri 2 Windows 桌面应用）

一款用 **Rust + Tauri 2 + 原生 HTML/CSS/JavaScript** 实现的单人麻将连连看桌面游戏。前端为单个 `index.html`，零外部框架、零 CDN、零音频/图片文件，可独立在浏览器运行，也可打包为 Windows 桌面软件直接分发。

## 功能特性

- **叠层堆叠玩法**：上层牌相对下层错开半格压住 4 张牌；被压住的牌灰显且不可点击，需先消除上方牌（经典叠层麻将视觉）。
- **严格连连看规则**：两张图案相同且未被压住的牌，路径仅经过空格与棋盘外围虚拟通道，最多 2 次转弯（方向状态 BFS 实现）；连线可越过比两端最高层更低的牌，不能穿过同层或更高层的牌。
- **5 个关卡 · 3 种难度**：
  | 关卡 | 牌数 | 层数 |
  |---|---|---|
  | 一 · 叠翠 | 72 | 2 |
  | 二 · 莲台（默认） | 96 | 3 |
  | 三 · 金塔 | 128 | 3 |
  | 四 · 龟甲 | 168 | 4 |
  | 五 · 玲珑 | 224 | 4 |

  简单 / 普通 / 困难分别控制牌型数（12 / 20 / 30）、提示次数（6 / 5 / 4）、限时系数（1.25 / 1.0 / 0.85，困难默认开启倒计时）。
- **主页选关**：启动进入主页，选关卡、难度与限时后开局；游戏中随时点「返回主页」重新选关（带进度丢失确认），暂停与结算弹窗同样提供返回主页入口。
- **辅助与反馈**：提示（扣分并限制次数）、洗牌（扣分；死局自动洗牌并保证有解、牌型数恒为偶数）、连击计分、暂停不计时、Web Audio 实时合成音效、折线连线动画、胜负结算弹窗。
- **34 种内联 SVG 牌面**：筒 1–9、条 1–9、万 1–9、东南西北、中发白，纯矢量绘制，杜绝 Unicode 麻将字符在不同系统下的豆腐块/乱码。
- **响应式**：牌尺寸按视口与行列数自动计算，桌面与手机浏览器均可直接玩。

## 技术栈

| 层 | 技术 |
|---|---|
| 桌面壳 | Rust + Tauri 2（无 Tauri 插件依赖，纯静态承载） |
| 前端 | 原生 HTML + CSS + JavaScript 单文件（`frontend/index.html`） |
| 寻路 | 半格坐标 `(gr, gc, layer)` + 方向状态 BFS，最小转弯剪枝，≤2 次转弯 |
| 音效 | Web Audio API 实时合成，无音频文件 |
| 打包 | Tauri CLI 2，NSIS / WiX MSI |

## 目录结构

```
.
├── frontend/
│   └── index.html              # 完整游戏（含 SVG 牌面、寻路、状态机、样式）
├── src-tauri/
│   ├── Cargo.toml / Cargo.lock # Rust 依赖与锁定版本
│   ├── build.rs
│   ├── tauri.conf.json         # 窗口尺寸、打包身份、NSIS/MSI 配置
│   ├── capabilities/default.json
│   ├── icons/                  # 应用图标 PNG + ICO
│   └── src/main.rs, lib.rs     # Tauri 入口
├── package.json                # @tauri-apps/cli ^2
├── package-lock.json
└── .gitignore
```

`Cargo.lock` 特意纳入版本控制：其中锁定了 `cargo-platform 0.3.3`，用于兼容 `rustc 1.96`（0.3.5 要求 rustc ≥1.97）。不要随意删除或升级该锁文件。

## 环境要求

- **Windows 10 / 11 x64**，且已安装 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)（Win10/11 一般自带；缺失时安装包会引导安装）
- **Node.js 18+**（用于 Tauri CLI）
- **Rust 工具链**（stable，建议通过 [rustup](https://rustup.rs/) 安装；首次构建会自动编译 Tauri 依赖，需要几分钟）
- 如需 UTF-8 与 crates.io 加速，可按需配置 `~/.cargo/config.toml` 镜像源

## 开发与打包命令

在项目根目录执行：

```bash
# 1. 安装 Tauri CLI（首次或依赖变更时）
npm install

# 2. 开发预览（热重载桌面窗口）
npx tauri dev

# 3. 构建并打包 Windows 安装包（NSIS + MSI）
npx tauri build
```

构建产物位于 `src-tauri/target/release/`：

| 路径 | 说明 |
|---|---|
| `majiang-appx.exe` | 免安装绿色版，前端资源已内嵌，双击即玩 |
| `bundle/nsis/MajiangLianliankan_<版本>_x64-setup.exe` | NSIS 安装包，中文安装界面，自动创建桌面/开始菜单快捷方式，可卸载 |
| `bundle/msi/MajiangLianliankan_<版本>_x64_en-US.msi` | MSI 安装包，适合企业批量分发 |

升版本时同步修改 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 三处的 `version`，再执行 `npx tauri build`。

### 纯网页运行

不需要任何构建或依赖，直接用浏览器打开 `frontend/index.html` 即可（桌面端适配的右键/拖拽屏蔽代码在 Tauri 环境中生效，不影响浏览器玩法）。

## 可调参数

游戏参数集中在 `frontend/index.html` 顶部的 `CONFIG`：

- `levels`：5 个关卡的层数、行列、削角与基础限时
- `difficulties`：牌型数、提示次数、限时系数、是否默认限时
- `defaultLevel`：默认关卡（当前 `L2`）
- `comboWindowMs` / `baseScore` / `comboStep`：连击有效窗口、每对基础分、每级连击加分
- `hintCost` / `shuffleCost` / `hintDurationMs`：提示扣分、洗牌扣分、提示高亮时长
- `lineDurationMs` / `popDelayMs` / `clearDelayMs`：连线动画与消除节奏

## 操作说明

- 点击两张相同且未被压住的牌，若存在 ≤2 次转弯的通路即可消除；点击同一张牌取消选中。
- 快捷键：`H` 提示、`S` 洗牌、`P` 暂停/继续、`Esc` 取消选中或关闭返回确认框。
- 工具栏：重新开始、洗牌、提示、暂停、返回主页、音效开关。

## 备注

- 应用未做代码签名，首次运行可能触发 Windows SmartScreen，选择「更多信息 → 仍要运行」即可。
- 正常使用 `dist/`、`node_modules/`、`src-tauri/target/`、`src-tauri/gen/` 均为构建产物，已通过 `.gitignore` 排除，不会提交到仓库。
