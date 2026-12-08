# scheme_3d

**`scheme_3d`** 将 Rust 的 [Steel Scheme](https://github.com/mattwparas/steel) 虚拟机绑定到 [Macroquad](https://github.com/not-fl3/macroquad) 2D / 3D 渲染引擎，让你可以使用纯 Scheme 脚本实时编写、热重载交互式 2D 与 3D 图形程序、游戏原型与可编程可视化场景。

---

## 核心特性

- **宿主驱动异步主循环（方案 A）**：Rust 宿主管理窗口、OpenGL 上下文与 `next_frame().await` 帧循环，Scheme 脚本通过 `main.scm` 中的 `(init)`、`(on-reload)`、`(update dt)` 与 `(draw)` 回调驱动逻辑与渲染。
- **完整的 2D 引擎核心与 3D 基础绑定**：
  - **数学、碰撞与随机**：`MqVec2`、`MqVec3`、`MqRect`、AABB/圆/多边形/线段/2D 射线碰撞检测、可复现随机数与常用缓动曲线。
  - **颜色与调色板**：`rgba`、`rgb`、`rgba8`、`rgb8`、`color-from-hex`、`color-with-alpha` 以及 25 种 Macroquad 标准颜色常量。
  - **完整 2D 矢量绘图与变换栈**：线段、旋转矩形、六边形、圆、三角形、正多边形、任意凹/凸多边形（耳切法三角剖分）、折线、圆角矩形、扇形、圆环、二次/三次贝塞尔曲线，以及 2D 矩阵变换栈（`with-transform`）和裁剪矩形（`with-scissor`）。
  - **2D 纹理、精灵图集与离屏画布**：按路径缓存的 `Texture2D`（支持程序化 RGBA 创建、像素风 `nearest` 采样、图集裁切/翻转/旋转）与离屏 `RenderTarget`。
  - **自定义 TTF 字体与 GLSL 材质**：支持加载 `.ttf`/`.otf` 字体（支持中文）、自定义 GLSL Shader / Material（`with-material`）及可选 `--features audio` 音频播放。
  - **3D 几何体与 2D/3D 相机**：立方体、球体、圆柱/圆台、平面、3D 线段、地面参考网格，以及异常安全的 `with-camera-3d` / `with-camera-2d`。
  - **键鼠输入与文本 HUD**：122 个键盘按键符号与鼠标拖拽/滚轮/位置查询。
- **多文件模块化 (`require` / `provide`)**：自动递归扫描脚本目录下的所有 `.scm` 文件，支持任意拆分子模块。
- **双缓冲热重载 + 跨重载状态持久化 (`PersistStore`)**：
  - 修改保存任意 `.scm` 文件后约 `80ms` 自动热重载；
  - 若脚本存在语法或运行时错误，**仅打印一次日志并在窗口顶部显示红色错误横幅**，保留上一个健康的 VM 实例继续运行，绝不刷屏或闪退；
  - 使用 `(state-get ...)` / `(state-set! ...)` 可在热重载之间无损保留相机角度、实体位置等状态。

---

## 快速开始

### 1. 系统依赖

编译 Macroquad 桌面端需要系统图形与窗口头文件：

- **Ubuntu / Debian Linux**:
  ```bash
  sudo apt-get update
  sudo apt-get install -y pkg-config libx11-dev libxi-dev libgl1-mesa-dev
  ```
- **macOS (Apple Silicon / Intel)**: 无需额外依赖（使用系统内置 Cocoa / Metal / OpenGL 框架）。
- **Windows (MSVC)**: 无需额外依赖。

### 2. 编译与运行示例

```bash
# 克隆仓库并构建
cargo build --release

# 运行默认 3D 交互场景示例 (examples/3d_basic)
cargo run --release -- examples/3d_basic

# 运行 2D 引擎综合演示 (examples/2d_engine)
cargo run --release -- examples/2d_engine

# 运行最简 2D 动画与热重载示例 (examples/2d_hello)
cargo run --release -- examples/2d_hello
```

你也可以直接从 [GitHub Releases](../../releases) 下载预编译好的 **Linux (`x86_64`)**、**Windows (`x86_64`)** 或 **macOS Apple Silicon (`aarch64` M 芯片)** 二进制压缩包，解压后直接执行：

```bash
./scheme_3d examples/3d_basic
```

---

## 命令行参数

```text
Usage: scheme_3d [OPTIONS] [SCRIPT_DIR]

Arguments:
  [SCRIPT_DIR]  Path to the directory containing `main.scm` [default: .]

Options:
  -t, --title <TITLE>    Window title [default: "scheme_3d"]
  -W, --width <WIDTH>    Initial window width in pixels [default: 1280]
  -H, --height <HEIGHT>  Initial window height in pixels [default: 720]
      --msaa <MSAA>      MSAA sample count (1, 2, 4, 8) [default: 4]
      --no-watch         Disable automatic `.scm` file watching and hot-reload
      --fullscreen       Start in fullscreen mode
      --high-dpi         Enable high-DPI display support
  -h, --help             Print help
  -V, --version          Print version
```

---

## 示例项目全览（12 个 `2d_*` + 11 个 `3d_*`，共 23 个零依赖示例）

运行任意示例：
```bash
cargo run --release -- examples/<示例目录名>
```

### 2D 示例集（12 个）

| 示例目录 | 主题 | 覆盖的核心 API |
| :--- | :--- | :--- |
| `examples/2d_hello` | 2D 入门与热重载 | 基础 2D 几何、鼠标跟随、点击脉冲、FPS 与热重载 |
| `examples/2d_engine` | 2D 引擎核心综合演示 | 程序化 RGBA 精灵、旋转矩形/六边形、凹多边形、圆角矩形、贝塞尔、2D 变换栈、碰撞与射线检测 |
| `examples/2d_shapes_gallery` | 2D 矢量图元与调色板画廊 | 全部 24 个 2D 绘图函数、25 种内置颜色、`rgb`/`rgba`/`rgb8`/`rgba8`/`color-from-hex`/`color-with-alpha`/`color-r/g/b/a` |
| `examples/2d_transforms_and_scissor` | 太阳系层级变换与裁剪视口 | `with-transform`、`push/pop/reset-transform`、`translate/rotate/scale-2d`、`transform-point-2d`、`with-scissor`、全套 `vec2` 数学 |
| `examples/2d_camera_world` | 2D 开放世界相机 | `make-camera-2d`、`camera-2d-set-*!`、`world->screen` / `screen->world`、`with-camera-2d`、鼠标拖拽与滚轮缩放 |
| `examples/2d_sprites_and_tilemap` | 精灵表与 Tilemap 瓦片地图 | `texture-from-rgba`、`texture-set-filter!`、`set-default-texture-filter!`、`draw-texture`、`draw-texture-ex`、`sprite-sheet-rect` |
| `examples/2d_render_target_minimap` | 离屏画布与实时小地图 | `make-render-target`、`render-target-texture/size`、`camera-2d-set-render-target!`、双通道离屏渲染 |
| `examples/2d_collision_sandbox` | 2D 碰撞检测交互沙盒 | `rect` 访问器、`point-in-rect/circle/polygon?`、`rect-overlaps?`、`rect-intersection`、`circle-overlaps?`、`circle-rect-overlaps?`、`segment-intersects?`、`ray-rect-hit` |
| `examples/2d_shader_effects` | 自定义 GLSL 2D 材质滤镜 | `load-material`、`material-set-uniform-f32/vec2/vec3/vec4!`、`material-set-texture!`、`with-material` |
| `examples/2d_particles_and_easing` | 粒子发射器与缓动曲线实验室 | `rand-seed!`、`rand-f32/range/int/bool/choose`、`smoothstep`、`ease-in-quad`、`ease-out-quad`、`ease-in-out-cubic`、`lerp`、`clamp` |
| `examples/2d_input_text_and_window` | 输入、文本、窗口与音频监视器 | 实时打字（`get-char-pressed`）、`get-last-key-pressed`、`draw-text-ex`、`draw-multiline-text(-ex)`、`measure-text(-ex)`、`screen-dpi-scale`、`audio-enabled?`、`state-try-get/remove!` |
| `examples/2d_arcade_breakout` | 多文件 2D 街机打砖块游戏 | `require`/`provide` 多文件组织、圆角砖块、碰撞反弹、缓动震屏、跨热重载保分 |

### 3D 示例集（11 个）

| 示例目录 | 主题 | 覆盖的核心 API |
| :--- | :--- | :--- |
| `examples/3d_basic` | 多文件 3D 轨道相机与热重载 | `main.scm` + `camera.scm` + `scene.scm` 多模块拆分、轨道相机、跨热重载保视角（修改 `scene.scm` 实时生效） |
| `examples/3d_primitives_gallery` | 完整 3D 基础几何体画廊 | `draw-cube(-wires)`、`draw-sphere(-wires/-ex)`、`draw-cylinder(-wires/-ex)`、`draw-cone(-wires)`、`draw-plane`、`draw-grid`、`draw-line-3d` |
| `examples/3d_transforms_and_textures` | 3D 层级机械臂与贴图图元 | `with-transform-3d`、`translate/scale-3d`、`rotate-x/y/z/axis-angle`、`transform-point-3d`、`draw-*-textured`、`draw-grid-ex`、`draw-affine-parallelogram/parallelepiped` |
| `examples/3d_custom_mesh_and_obj` | 自定义网格、圆环、地形与 OBJ | `make-mesh`、`parse-obj-string`、`load-obj`、`make-torus-mesh`、`make-heightmap-mesh`、`draw-mesh`、`mesh-vertex/index-count` |
| `examples/3d_lighting_and_pipeline` | Blinn-Phong 光照与自定义管线 | `make-lit-material`、`lit-material-set-light!`、`load-material-ex`（深度测试/背面剔除/加法混合） |
| `examples/3d_picking_and_collision` | 鼠标 3D 射线拾取与 3D 碰撞 | `camera-3d-screen->ray`、`camera-3d-world->screen`、`ray-sphere-hit`、`ray-aabb-3d-hit`、`ray-plane-hit`、`sphere-aabb-3d-overlaps?`、`sphere-3d-overlaps?` |
| `examples/3d_render_target_pip` | 双 3D 相机离屏监控画中画 | `camera-3d-set-render-target!`、`make-render-target`、`render-target-texture` |
| `examples/3d_camera_projections` | 透视 / 正交 3D 相机实验室 | `camera-3d-default`、全套 `camera-3d-*` 读写器、实时切换 `'perspective` / `'orthographic` 与动态 FOV |
| `examples/3d_solar_system` | 3D 太阳系轨道与 Vec3 数学 | 全套 `vec3` 向量运算（`+`/`-`/`*`/`dot`/`cross`/`lerp`/`length`/`length-squared`/`normalize`/`distance`）、多层 3D 变换与 3D->2D 浮动标签 |
| `examples/3d_fps_camera_arena` | 多文件 3D 第一人称竞技场 | `main.scm` + `arena.scm`、`WASD` + 鼠标锁定（`set-cursor-grab`）、3D AABB 柱体碰撞阻挡与射线靶标射击 |
| `examples/3d_procedural_city` | 程序化 3D 霓虹城市 | `rand-seed!` / `rand-range` / `rand-int` 生成贴图高楼、按 `Space` 切换随机种子重建城市 |

---

## 文档导航

- 📘 **[完整 API 参考手册 (`docs/API_REFERENCE.md`)](docs/API_REFERENCE.md)**：涵盖所有生命周期函数、模块系统、`PersistStore`、向量数学、颜色、2D/3D 绘图、变换栈、纹理/离屏、Mesh/OBJ、光照材质、碰撞与拾取、输入、窗口与 WASM 打包 API。
- 🏗️ **[多 Agent 协作架构设计文档 (`docs/MULTI_AGENT_PLAN.md`)](docs/MULTI_AGENT_PLAN.md)**：项目模块边界、类型契约、分阶段并行实现与 `v0.3.0` 完整进度。

---

## WASM 浏览器打包与预览

`scheme_3d` 支持将任意 Scheme 项目目录（包含多文件 `.scm`、图片、字体与 `.obj` 模型）打包为纯静态 WebAssembly 网页，直接部署到 GitHub Pages / itch.io / Vercel：

```bash
# 一键打包默认 2D 引擎示例 (examples/2d_engine -> dist/wasm)
./scripts/build_wasm.sh

# 或指定任意项目目录与输出目录（例如 3D 示例）
./scripts/build_wasm.sh examples/3d_basic dist/wasm_3d

# 启动本地静态服务器在浏览器预览
python3 -m http.server 8080 --directory dist/wasm
```

---

## 开发与测试

```bash
# 运行全部单元测试与无头 VM 集成测试
cargo test

# 运行 Clippy 静态检查
cargo clippy --all-targets -- -D warnings
```
