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
  - **键鼠输入、跨端文本输入条与日志**：122 个键盘按键符号、鼠标拖拽/滚轮/光标锁定、跨端底部文本输入条（`text-input-open!` / `on-text-input` / `poll-text-events`，网页原生支持中文 IME）与跨端 `(console-log val)`。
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

## 示例项目全览（15 个 `2d_*` + 12 个 `3d_*`，共 27 个零依赖示例）

运行任意示例（桌面原生版或浏览器热更版）：
```bash
cargo run --release -- examples/<示例目录名>
# 或使用浏览器热更新服务器（支持中文 IME 文本输入条）：
./scheme_3d_serve examples/<示例目录名>
```

### 2D 示例集（15 个）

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
| `examples/2d_input_text_and_window` | 输入、文本、窗口与跨端输入条监视器 | 实时打字（`get-char-pressed`）、按 `T` 唤起 `text-input-open!` + `on-text-input`、`draw-text-ex`、`draw-multiline-text(-ex)`、`measure-text(-ex)`、`console-log`、`state-try-get/remove!` |
| `examples/2d_arcade_breakout` | 多文件 2D 街机打砖块游戏 | `require`/`provide` 多文件组织、圆角砖块、碰撞反弹、缓动震屏、跨热重载保分 |
| `examples/2d_text_chat_and_commands` | 2D 聊天室与斜杠命令控制台 | `text-input-open!`、`on-text-input` 回调模式、`/spawn` / `/color` / `/clear` / `/help` 实时指令、`console-log`、跨热重载保留聊天记录 |
| `examples/2d_text_input_polling_form` | 多字段 2D 资料表单编辑器 | `poll-text-events` 轮询模式（无 `on-text-input`）、`text-input-active?`、`text-input-value`、点击卡片带初始值编辑、实时预览与 `Esc` 撤销 |
| `examples/2d_live_notepad_canvas` | 2D 交互式便签画板 | 点击画布任意位置触发 `text-input-open!` 贴便签（网页支持中文 IME）、`measure-text` 自适应宽度、跨热重载保留全部便签 |

### 3D 示例集（12 个）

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
| `examples/3d_command_sandbox` | 3D 文本命令交互沙盒 | `text-input-open!` + `on-text-input` + `console-log`、通过输入 `cube`/`sphere`/`cone`/`torus`/`cam top`/`spin fast`/`clear` 实时操控 3D 场景 |

---

## 文档导航

- 📘 **[完整 API 参考手册 (`docs/API_REFERENCE.md`)](docs/API_REFERENCE.md)**：涵盖所有生命周期函数、模块系统、`PersistStore`、向量数学、颜色、2D/3D 绘图、变换栈、纹理/离屏、Mesh/OBJ、光照材质、碰撞与拾取、输入、窗口与 WASM 打包 API。
- 🏗️ **[多 Agent 协作架构设计文档 (`docs/MULTI_AGENT_PLAN.md`)](docs/MULTI_AGENT_PLAN.md)**：项目模块边界、类型契约、分阶段并行实现与 `v0.3.0` 完整进度。

---

## 浏览器 WebSocket 热更新服务器 (`scheme_3d_serve`)

除了桌面原生版 `scheme_3d`，自 `v0.4.0` 起还提供单文件 WebAssembly 热更新开发服务器 **`scheme_3d_serve`**：
它把前端页面、JS 运行时和 `scheme_3d_web.wasm` 全部内嵌在一个二进制中；启动时指向本地任意 Scheme 项目目录，在浏览器打开页面即可实时运行并**通过 WebSocket 无刷新热更新代码与资源**（无需重新编译 WASM）。

### 1. 直接运行（GitHub Releases）

从 [GitHub Releases](../../releases) 下载对应平台压缩包后，解压即可得到桌面版 `scheme_3d` 与浏览器热更版 `scheme_3d_serve`：

```bash
# 启动 Web 热更新服务器（默认监听 http://127.0.0.1:8080）
./scheme_3d_serve examples/3d_basic

# 指定端口、监听地址与自定义入口脚本
./scheme_3d_serve examples/2d_engine --host 0.0.0.0 --port 3000 --entry main.scm
```

### 2. 从源码构建单文件 `scheme_3d_serve`

```bash
# 一键两阶段构建（先编 scheme_3d_web.wasm，若本机有 wasm-opt 自动压缩，再内嵌编译 scheme_3d_serve）
./scripts/build_serve.sh

# 如需快速调试构建（debug profile）
SCHEME3D_SERVE_PROFILE=debug ./scripts/build_serve.sh

# 运行构建好的单文件二进制
./target/release/scheme_3d_serve examples/2d_engine --port 8080
```

### 3. 命令行参数 (`scheme_3d_serve`)

```text
Usage: scheme_3d_serve [OPTIONS] [SCRIPT_DIR]

Arguments:
  [SCRIPT_DIR]          Directory containing Scheme scripts and project assets [default: .]

Options:
      --entry <ENTRY>   Entry Scheme file relative to script_dir [default: main.scm]
      --host <HOST>     Bind host address [default: 127.0.0.1]
  -p, --port <PORT>     Bind TCP port [default: 8080]
  -h, --help            Print help
  -V, --version         Print version
```

### 4. 热更新机制与支持的文件类型

- **监听范围（递归，80ms 防抖）**：
  - **Scheme 脚本**：`.scm`
  - **静态资源**：图片（`.png` / `.jpg` / `.jpeg` / `.bmp` / `.gif` / `.webp`）、字体（`.ttf` / `.otf`）、音频（`.wav` / `.ogg` / `.mp3`）、Shader（`.glsl` / `.vert` / `.frag`）、3D 模型（`.obj` / `.mtl`）、数据文件（`.json` / `.txt` / `.csv`）
- **工作原理**：
  1. 浏览器打开页面后，前端通过 `GET /api/manifest` 获取项目清单，并发 `fetch` 拉取全部 `.scm` 和资源文件写入 WASM 内存（`virtual_modules` 与动态内存资产表），确保 Scheme 侧的同步 API（如 `(load-texture ...)`、`(load-obj ...)`）零延迟生效。
  2. 本地修改任意 `.scm` 或资源文件后，服务端通过 `WS /ws` 推送增量变更清单：
     - **脚本变更**：拉取新文本 → 双缓冲构建新 Steel VM → 调用 `(on-reload)` → 保留 `PersistStore` 状态原子切换（若出错则保持旧 VM 运行并在页面顶部显示错误提示）。
     - **资源变更**：拉取新字节覆盖 WASM 内存资产 → 自动失效对应路径的旧 GPU 纹理/字体缓存 → 触发热重载，画面中的贴图/模型/Shader 实时刷新。
  3. 浏览器右上角 HUD 显示实时连接/重载状态，点击 **Hard Reset** 可清空 `PersistStore` 与 GPU 资源缓存并重新执行 `(init)`。

### 5. HTTP / WebSocket 接口一览

| 路径 | 说明 |
| :--- | :--- |
| `GET /` / `/index.html` | 内嵌的 WebAssembly 画布页面与热更新 HUD |
| `GET /app.wasm` | 内嵌的 `application/wasm` 客户端二进制 |
| `GET /mq_js_bundle.js`、`/wbindgen_shim.js`、`/hot_reload.js` | Macroquad / Steel 兼容垫片与 WebSocket 同步桥接脚本 |
| `GET /api/manifest` | 返回当前项目的 JSON 清单 `{ entry_file, scm_files, asset_files }` |
| `GET /files/*path` | 安全读取项目目录内文件（内置路径穿越校验） |
| `GET /ws` | WebSocket 热更新推送通道（JSON 增量事件 / lag 时自动降级 `full_sync`） |

### 6. 作为库被上游项目复用（例如 `scheme_engine`）

`scheme_3d` 将浏览器热更新能力完全库化，上游项目无需复制任何前端 HTML/JS 或 Server 代码：

1. **在浏览器 WASM 入口复用热更新主循环**（`default-features = false`，零额外依赖）：
   ```rust
   use scheme_3d::{build_macroquad_module, run_web_hot_reload_loop, HostExtension, PRELUDE_SCM};

   // 传入自定义 HostExtension（如 scheme_net），即可复用整套浏览器 WS 热更新与资源同步
   macroquad::Window::from_config(
       conf,
       run_web_hot_reload_loop(PRELUDE_SCM, build_macroquad_module, my_extensions),
   );
   ```
2. **在服务端复用 HTTP + WebSocket Dev Server**（开启 `features = ["serve"]`）：
   ```rust
   use std::borrow::Cow;
   use std::path::PathBuf;
   use scheme_3d::serve::{run_dev_server, DevServerConfig};

   const MY_CUSTOM_WASM: &[u8] = include_bytes!("path/to/my_engine_web.wasm");

   let cfg = DevServerConfig::new(PathBuf::from("./game"), Cow::Borrowed(MY_CUSTOM_WASM))
       .with_entry_file("client.scm")
       .with_host("127.0.0.1")
       .with_port(8080);

   run_dev_server(cfg).await?;
   ```

---

## WASM 静态网页打包（无服务端）

如果你希望将某个固定项目打包为纯静态网页（直接部署到 GitHub Pages / itch.io / Vercel，无需运行 `scheme_3d_serve`）：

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

# 运行纯库模式测试（不带 cli / serve）
cargo test --no-default-features --lib

# 运行 Web 热更新 Server 模块测试
cargo test --features serve --lib

# 运行 Clippy 静态检查（默认与 serve 特性）
cargo clippy --all-targets -- -D warnings
cargo clippy --features serve --all-targets -- -D warnings

# 检查 WASM 客户端编译
cargo check --no-default-features --target wasm32-unknown-unknown --bin scheme_3d_web
```
