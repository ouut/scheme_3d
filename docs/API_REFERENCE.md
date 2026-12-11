# `scheme_3d` API 参考手册 (API Reference)

`scheme_3d` 将 Rust 的 [Steel Scheme](https://github.com/mattwparas/steel) 虚拟机绑定到 [Macroquad](https://github.com/not-fl3/macroquad) 2D / 3D 渲染引擎，提供桌面原生运行、单文件 WebAssembly WebSocket 热更新服务器（`scheme_3d_serve`）、跨端文本输入条与可组合 Rust 库扩展能力（`HostExtension`）。

本文档按功能模块划分为 **5 大部分**：**公共部分**、**输入接口**、**2D 接口**、**3D 接口** 与 **运行 / Web Server / 库集成**。

---

## 目录

### 第一部分：公共部分 (Common Core)
- [1.1 生命周期回调与入口约定](#11-生命周期回调与入口约定)
- [1.2 模块系统与内置 Prelude](#12-模块系统与内置-prelude)
- [1.3 跨热重载状态持久化 (`PersistStore`)](#13-跨热重载状态持久化-persiststore)
- [1.4 数学、向量与缓动曲线 (`MqVec2` / `MqVec3`)](#14-数学向量与缓动曲线-mqvec2--mqvec3)
- [1.5 颜色与内置 25 色调色板 (`MqColor`)](#15-颜色与内置-25-色调色板-mqcolor)
- [1.6 随机数 (`rand-*`)](#16-随机数-rand-)
- [1.7 窗口、帧率、时间、日志与音频](#17-窗口帧率时间日志与音频)
- [1.8 自定义 GLSL 材质与渲染管线 (`MqMaterial`)](#18-自定义-glsl-材质与渲染管线-mqmaterial)

### 第二部分：输入接口 (Input: Keyboard, Mouse & Text Input Bar)
- [2.1 键盘输入与 122 个按键符号](#21-键盘输入与-122-个按键符号)
- [2.2 鼠标输入、滚轮与光标控制](#22-鼠标输入滚轮与光标控制)
- [2.3 跨端文本输入条 (`text-input-*` / `on-text-input` / `poll-text-events`)](#23-跨端文本输入条-text-input--on-text-input--poll-text-events)

### 第三部分：2D 接口 (2D Graphics & Engine)
- [3.1 2D 基础与扩展矢量几何图形](#31-2d-基础与扩展矢量几何图形)
- [3.2 2D 变换栈与裁剪区域 (`with-transform` / `with-scissor`)](#32-2d-变换栈与裁剪区域-with-transform--with-scissor)
- [3.3 2D 相机与坐标转换 (`MqCamera2D`)](#33-2d-相机与坐标转换-mqcamera2d)
- [3.4 2D 纹理、精灵图集与离屏画布 (`MqTexture` / `MqRenderTarget`)](#34-2d-纹理精灵图集与离屏画布-mqtexture--mqrendertarget)
- [3.5 文本、自定义 TTF 字体与 HUD 渲染 (`MqFont`)](#35-文本自定义-ttf-字体与-hud-渲染-mqfont)
- [3.6 2D 矩形、碰撞检测与 2D 射线 (`MqRect`)](#36-2d-矩形碰撞检测与-2d-射线-mqrect)

### 第四部分：3D 接口 (3D Graphics & Engine)
- [4.1 3D 相机、投影与屏幕拾取射线 (`MqCamera3D`)](#41-3d-相机投影与屏幕拾取射线-mqcamera3d)
- [4.2 3D 基础几何体、贴图图元与仿射体](#42-3d-基础几何体贴图图元与仿射体)
- [4.3 3D 层级变换栈 (`with-transform-3d`)](#43-3d-层级变换栈-with-transform-3d)
- [4.4 自定义 3D 网格、程序化几何与 Wavefront OBJ (`MqMesh`)](#44-自定义-3d-网格程序化几何与-wavefront-obj-mqmesh)
- [4.5 3D Blinn-Phong 光照材质 (`make-lit-material`)](#45-3d-blinn-phong-光照材质-make-lit-material)
- [4.6 3D 碰撞检测与 3D 射线相交](#46-3d-碰撞检测与-3d-射线相交)

### 第五部分：运行、Web 热更新服务器与上游库集成
- [5.1 桌面端命令行 (`scheme_3d`)](#51-桌面端命令行-scheme_3d)
- [5.2 浏览器 WebSocket 热更新服务器 (`scheme_3d_serve` & `scheme_3d::serve`)](#52-浏览器-websocket-热更新服务器-scheme_3d_serve--scheme_3dserve)
- [5.3 纯静态 WASM 网页打包 (`scripts/build_wasm.sh`)](#53-纯静态-wasm-网页打包-scriptsbuild_wasmsh)
- [5.4 作为 Rust 库嵌入与扩展 (`HostExtension` / `ScriptHost`)](#54-作为-rust-库嵌入与扩展-hostextension--scripthost)

---

# 第一部分：公共部分 (Common Core)

## 1.1 生命周期回调与入口约定

`scheme_3d` 采用**宿主驱动主循环**：Rust 宿主负责管理 Macroquad 异步帧循环（`next_frame().await`）与文件监听，默认入口文件为脚本目录下的 **`main.scm`**（可通过 `RuntimeConfig::with_entry_file` 或 `scheme_3d_serve --entry` 自定义）。

在入口文件中可以定义以下**可选**顶层回调函数：

| 函数签名 | 调用时机 | 说明 |
| :--- | :--- | :--- |
| `(init)` | 首次加载入口脚本（或 Hard Reset）成功后调用**一次** | 初始化默认状态、加载资源、配置相机 |
| `(on-reload)` | 每次热重载重新编译成功后调用**一次** | 在保留 `PersistStore` 状态的前提下修正数据或打印日志 |
| `(on-text-input kind text)` | 每帧 `update` 之前，当文本输入条产生事件时逐条调用 | `kind` 为 `'change` / `'submit` / `'cancel`，`text` 为字符串；若未定义则保留事件给 `(poll-text-events)` |
| `(update dt)` | 每帧渲染前调用，`dt` 为上一帧耗时（秒，浮点数） | 处理输入、逻辑更新、物理模拟；宿主使用 `update_with_result` 时可识别返回 `#f` 或 `'stop` 主动退出 |
| `(draw)` | 每帧在 `(update dt)` 之后调用 | 执行 `clear-background`、2D/3D 绘制与 HUD 渲染 |
| `(on-shutdown)` | 宿主调用 `ScriptHost::shutdown()` 时调用**一次** | 退出前清理或发送断连通知 |

### 最小示例 (`main.scm`)

```scheme
(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (state-set! 'angle 0.0)
  (console-log "Hello scheme_3d!"))

(define (update dt)
  (state-set! 'angle (+ (state-get 'angle 0.0) dt)))

(define (draw)
  (clear-background BLACK)
  (draw-text "Hello scheme_3d!" 24 40 32 WHITE)
  (draw-fps))
```

### 双缓冲热重载与错误防刷屏

- **双缓冲原子切换**：保存任意 `.scm` 文件后约 `80ms` 自动在后台构建候选 Steel VM；若新代码存在语法或顶层异常，宿主**保留上一个健康的 VM 继续运行**，绝不闪退。
- **错误防刷屏**：同一错误签名仅向终端 / 浏览器 Console 打印一次，并在画面顶部展示红色错误横幅；保存修复后横幅自动消失。

---

## 1.2 模块系统与内置 Prelude

### 导入内置模块

```scheme
;; 导入全部 Rust 原生 Macroquad 绑定函数与常量
(require-builtin macroquad)

;; 导入内置纯 Scheme 辅助函数（with-camera-3d / with-transform / smoothstep / ease-* 等）
(require "scheme3d/prelude")
```

> **说明**：
> - 在**入口文件**（如 `main.scm`）中，宿主启动时会自动执行上述两行 bootstrap，因此可以省略。
> - 在**子模块文件**（被 `(require "scene.scm")` 引入的文件）中，由于 Steel 每个模块作用域独立，用到原生 API 或 prelude 函数时**必须显式写出**。

### 多文件模块化 (`require` / `provide`)

```scheme
;; camera.scm
(require-builtin macroquad)
(provide make-orbit-cam)

(define (make-orbit-cam dist)
  (make-camera-3d (vec3 0.0 dist dist) (vec3 0.0 0.0 0.0) (vec3 0.0 1.0 0.0) 45.0))
```

```scheme
;; main.scm
(require "camera.scm") ; 也可省略后缀写为 (require "camera")
```

---

## 1.3 跨热重载状态持久化 (`PersistStore`)

由于热重载会重建 Steel VM，普通 `(define x 0)` 会重置；`PersistStore` 独立存在于 Rust 宿主侧，在热重载之间无损保留数据。

- **键名 (`key`)**：符号（如 `'score`）或字符串（如 `"score"`）。
- **支持的值类型**：`bool`、`int`、`float`、`string`、`symbol`、`MqVec2`、`MqVec3`、`MqColor`、`MqRect`、`MqTexture`、`MqRenderTarget`、`MqFont`、`MqMaterial`、`MqMesh`、`MqCamera2D`、`MqCamera3D`，以及任意嵌套的 `list` / `vector` / `hash`。

| 函数 | 返回值与说明 |
| :--- | :--- |
| `(state-set! key val)` | 写入 `key -> val` 并返回 `val` |
| `(state-get key default)` | 读取 `key`；若不存在则返回 `default` |
| `(state-try-get key)` | 只读查询 `key`；不存在返回 `#f` |
| `(state-has? key)` | 判断 `key` 是否存在（`#t` / `#f`） |
| `(state-remove! key)` | 删除 `key`，此前存在返回 `#t`，否则 `#f` |
| `(state-clear!)` | 清空全部持久化键值对 |

---

## 1.4 数学、向量与缓动曲线 (`MqVec2` / `MqVec3`)

所有接受 `Vec2` / `Vec3` 的函数既支持原生 `MqVec2` / `MqVec3` 对象（推荐，零拆箱），也自动兼容 2/3 元素列表 `'(x y)` / `'(x y z)` 或向量 `#(x y)` / `#(x y z)`。

### 常量、标量与缓动

| 常量 / 函数 | 来源 | 说明 |
| :--- | :--- | :--- |
| `PI` / `TAU` | `macroquad` | 圆周率 `3.1415927` 与 `2 * PI` |
| `(clamp x min max)` | `macroquad` | 限制数值在 `[min, max]` 区间 |
| `(lerp a b t)` | `macroquad` | 线性插值 `a + (b - a) * t` |
| `(deg->rad deg)` / `(rad->deg rad)` | `macroquad` | 角度 ↔ 弧度换算 |
| `(smoothstep edge0 edge1 x)` | `scheme3d/prelude` | Hermite 平滑阶跃插值 |
| `(ease-in-quad t)` / `(ease-out-quad t)` / `(ease-in-out-cubic t)` | `scheme3d/prelude` | 常用缓动曲线（`t` 在 `0.0 ~ 1.0`） |

### 二维向量 (`MqVec2`)

| 函数 | 说明 |
| :--- | :--- |
| `(vec2 x y)` / `(vec2? v)` | 构造或判断 `MqVec2` |
| `(vec2-x v)` / `(vec2-y v)` | 读取 `x` / `y` 分量 |
| `(vec2+ a b)` / `(vec2- a b)` / `(vec2* v s)` | 加法、减法、数乘 |
| `(vec2-length v)` / `(vec2-length-squared v)` | 模长 / 模长平方 |
| `(vec2-normalize v)` | 安全归一化（零向量返回 `(vec2 0.0 0.0)`） |
| `(vec2-dot a b)` / `(vec2-lerp a b t)` / `(vec2-distance a b)` | 点积、线性插值、欧氏距离 |

### 三维向量 (`MqVec3`)

| 函数 | 说明 |
| :--- | :--- |
| `(vec3 x y z)` / `(vec3? v)` | 构造或判断 `MqVec3` |
| `(vec3-x v)` / `(vec3-y v)` / `(vec3-z v)` | 读取 `x` / `y` / `z` 分量 |
| `(vec3+ a b)` / `(vec3- a b)` / `(vec3* v s)` | 加法、减法、数乘 |
| `(vec3-length v)` / `(vec3-length-squared v)` | 模长 / 模长平方 |
| `(vec3-normalize v)` | 安全归一化（零向量返回 `(vec3 0.0 0.0 0.0)`） |
| `(vec3-dot a b)` / `(vec3-cross a b)` | 点积、叉积 |
| `(vec3-lerp a b t)` / `(vec3-distance a b)` | 线性插值、欧氏距离 |

---

## 1.5 颜色与内置 25 色调色板 (`MqColor`)

所有接受颜色的函数除原生 `MqColor` 外，也兼容 `'(r g b)` / `'(r g b a)`（`0.0 ~ 1.0`）。

| 函数 | 说明 |
| :--- | :--- |
| `(rgba r g b a)` / `(rgb r g b)` | 归一化浮点（`0.0 ~ 1.0`）构造颜色 |
| `(rgba8 r g b a)` / `(rgb8 r g b)` | 字节整数（`0 ~ 255`）构造颜色 |
| `(color-from-hex hex)` | 从 24 位十六进制整数（如 `#xFF8800`）构造颜色 |
| `(color-with-alpha color alpha)` | 替换透明度返回新颜色 |
| `(color? c)` | 判断是否为 `MqColor` |
| `(color-r c)` / `(color-g c)` / `(color-b c)` / `(color-a c)` | 读取各通道浮点分量 |

**内置 25 色常量**：`LIGHTGRAY`、`GRAY`、`DARKGRAY`、`YELLOW`、`GOLD`、`ORANGE`、`PINK`、`RED`、`MAROON`、`GREEN`、`LIME`、`DARKGREEN`、`SKYBLUE`、`BLUE`、`DARKBLUE`、`PURPLE`、`VIOLET`、`DARKPURPLE`、`BEIGE`、`BROWN`、`DARKBROWN`、`WHITE`、`BLACK`、`BLANK`、`MAGENTA`。

---

## 1.6 随机数 (`rand-*`)

| 函数 | 说明 |
| :--- | :--- |
| `(rand-seed! seed)` | 设置随机数种子（可复现生成） |
| `(rand-f32)` | 返回 `[0.0, 1.0)` 随机浮点数 |
| `(rand-range min max)` | 返回 `[min, max)` 随机浮点数 |
| `(rand-int min max)` | 返回 `[min, max]` 随机整数 |
| `(rand-bool prob)` | 以概率 `prob`（`0.0 ~ 1.0`）返回 `#t` |
| `(rand-choose seq)` | 从非空列表或向量中随机选择一个元素 |

---

## 1.7 窗口、帧率、时间、日志与音频

### 窗口、时间与跨端日志

| 函数 | 说明 |
| :--- | :--- |
| `(screen-width)` / `(screen-height)` | 当前渲染区域逻辑宽高（像素，浮点数） |
| `(screen-dpi-scale)` | 当前显示器 DPI 缩放倍率 |
| `(get-frame-time)` | 上一帧耗时 `dt`（秒） |
| `(get-fps)` | 当前瞬时帧率（整数） |
| `(get-time)` | 自启动以来的累计运行时间（秒） |
| `(request-new-screen-size width height)` | 请求调整窗口尺寸 |
| `(set-fullscreen fullscreen?)` | 切换全屏（`#t` / `#f`） |
| `(is-quit-requested?)` | 检查是否请求关闭窗口 |
| `(draw-fps)` | 在屏幕左上角绘制当前 FPS（**0 参数**） |
| `(console-log val)` | **跨端日志输出**：桌面端打印到 `stdout`，浏览器 WASM 直接输出到 DevTools `console.log` |

### 音频（需启用 `--features audio`）

| 函数 | 说明 |
| :--- | :--- |
| `(audio-enabled?)` | 检查当前二进制是否启用 `audio` feature |
| `(load-sound path)` / `(sound? x)` / `(unload-sound! snd)` | 同步加载/判断/卸载音频文件 |
| `(play-sound snd looped? volume)` | 播放音频（`volume` 为 `0.0 ~ 1.0`） |
| `(stop-sound snd)` / `(set-sound-volume! snd volume)` | 停止播放或动态调节音量 |

---

## 1.8 自定义 GLSL 材质与渲染管线 (`MqMaterial`)

适用于 2D 后处理滤镜与 3D 自定义着色器。

| 函数 / 辅助 | 说明 |
| :--- | :--- |
| `(load-material vertex-src fragment-src uniforms textures)` | 编译默认管线 GLSL 材质；`uniforms` 为 `'(("u_time" float1) ("u_res" vec2))` |
| `(load-material-ex vert frag uniforms textures depth-test depth-write cull-face blend)` | 完整管线参数材质：<br>• `depth-test`：`'always`/`'less`/`'less-or-equal`/`'greater`/`'equal`/`'never`<br>• `depth-write`：`#t`/`#f`<br>• `cull-face`：`'none`/`'back`/`'front`<br>• `blend`：`'alpha`/`'additive`/`'multiply`/`'none` |
| `(material? x)` / `(unload-material! mat)` | 判断或卸载材质 |
| `(material-set-uniform-f32! mat name val)` | 设置 `float` uniform |
| `(material-set-uniform-vec2! mat name v2)` | 设置 `vec2` uniform |
| `(material-set-uniform-vec3! mat name v3)` | 设置 `vec3` uniform |
| `(material-set-uniform-vec4! mat name v4-or-color)` | 设置 `vec4` uniform |
| `(material-set-texture! mat name tex)` | 绑定贴图 uniform |
| `(use-material mat)` / `(use-default-material)` | 启用自定义材质或恢复默认管线 |
| `(with-material mat thunk)` | 位于 `scheme3d/prelude`：异常安全地在材质作用域内绘制 |

---

# 第二部分：输入接口 (Input: Keyboard, Mouse & Text Input Bar)

键名与鼠标按键均支持 **Symbol** 或 **String**（大小写不敏感，连字符风格）。

## 2.1 键盘输入与 122 个按键符号

| 函数 | 说明 |
| :--- | :--- |
| `(is-key-down? key)` | 按键当前是否处于按住状态 |
| `(is-key-pressed? key)` | 按键是否在当前帧刚刚按下（单次触发） |
| `(is-key-released? key)` | 按键是否在当前帧刚刚松开 |
| `(is-any-key-down?)` | 是否有任意受支持按键被按住 |
| `(get-last-key-pressed)` | 返回当前帧最后按下的按键符号（如 `'space`），无则返回 `#f` |
| `(get-char-pressed)` | 返回当前帧输入的单个字符（`char?`），无则返回 `#f` |

**常用按键符号速查**：
- 字母：`'a` ~ `'z`
- 数字：`'0` ~ `'9`（或 `'key0` ~ `'key9` / `'key-0` ~ `'key-9`）
- 方向：`'right`、`'left`、`'down`、`'up`
- 控制：`'space`、`'enter`（`'return`）、`'escape`（`'esc`）、`'tab`、`'backspace`
- 修饰：`'left-shift`（`'lshift`）、`'right-shift`（`'rshift`）、`'left-control`（`'lctrl`）、`'right-control`（`'rctrl`）、`'left-alt`（`'lalt`）、`'right-alt`（`'ralt`）
- 功能与导航：`'f1` ~ `'f25`、`'insert`、`'delete`、`'home`、`'end`、`'page-up`、`'page-down`
- 小键盘：`'kp-0` ~ `'kp-9`、`'kp-decimal`、`'kp-divide`、`'kp-multiply`、`'kp-subtract`、`'kp-add`、`'kp-enter`、`'kp-equal`

---

## 2.2 鼠标输入、滚轮与光标控制

鼠标按键符号：`'left`（`'mouse-left`）、`'right`（`'mouse-right`）、`'middle`（`'mouse-middle`）。

| 函数 | 说明 |
| :--- | :--- |
| `(is-mouse-button-down? btn)` | 鼠标键当前是否按住 |
| `(is-mouse-button-pressed? btn)` | 鼠标键是否在当前帧刚刚按下 |
| `(is-mouse-button-released? btn)` | 鼠标键是否在当前帧刚刚松开 |
| `(mouse-position)` | 当前鼠标屏幕像素坐标 `MqVec2` |
| `(mouse-position-local)` | 归一化屏幕坐标 `MqVec2`（`[-1.0, 1.0]`） |
| `(mouse-delta-position)` | 相邻两帧鼠标位移差 `MqVec2` |
| `(mouse-wheel)` | 鼠标滚轮滚动量 `MqVec2`（垂直滚动取 `vec2-y`） |
| `(set-cursor-grab grab?)` | 锁定/解锁鼠标光标在窗口内（FPS 相机适用） |
| `(show-mouse show?)` | 显示 (`#t`) 或隐藏 (`#f`) 系统光标 |

---

## 2.3 跨端文本输入条 (`text-input-*` / `on-text-input` / `poll-text-events`)

为解决纯画布无法支持中文输入法（IME）、粘贴与手机软键盘的问题，`scheme_3d` 提供统一的**跨端文本输入条**接口：
- **网页端 (`scheme_3d_serve`)**：在页面底部弹出原生 HTML `<input>` 输入条，**完整支持中文/日文 IME、光标选区、复制粘贴、手机软键盘**，并自动阻止按键冒泡到游戏画布。
- **桌面端 (`scheme_3d`)**：宿主在窗口底部自动绘制同款内置输入条（支持英文打字、退格、回车提交、ESC 取消），同一份 Scheme 代码无需任何修改即可双端运行。

### 控制与查询函数

| 函数 | 说明 |
| :--- | :--- |
| `(text-input-open! placeholder initial)` | 打开底部输入条；`placeholder` 与 `initial` 支持字符串或 `#f` |
| `(text-input-close!)` | 主动关闭输入条并将焦点还给画布 |
| `(text-input-active?)` | 返回 `#t` / `#f`（推荐在游戏移动/快捷键逻辑外包裹 `(when (not (text-input-active?)) ...)`） |
| `(text-input-value)` | 读取当前输入条草稿文本（字符串） |
| `(poll-text-events)` | 轮询并清空本帧队列中的全部事件，返回 `'((kind text) ...)` |

### 事件类型（`kind` 符号）

| `kind` | 触发时机 | `text` 内容 |
| :--- | :--- | :--- |
| `'change` | 输入内容实时变化（浏览器端会在中文 IME 上屏后触发） | 当前完整文本 |
| `'submit` | 按回车或点击 `Send` 按钮提交（输入条自动关闭） | 提交的完整文本 |
| `'cancel` | 按 `Esc` 或点击 `×` 关闭（输入条自动关闭） | 关闭前的草稿文本 |

### 两种监听方式

1. **回调模式（推荐，最简洁）** — 定义 `(on-text-input kind text)`，宿主在每帧 `update` 前自动派发：
   ```scheme
   (define (on-text-input kind text)
     (cond
       [(equal? kind 'submit) (console-log (string-append "收到: " text))]
       [(equal? kind 'change) (state-set! 'draft text)]
       [(equal? kind 'cancel) (console-log "已取消")]))

   (define (update _dt)
     (when (and (not (text-input-active?)) (is-key-pressed? 't))
       (text-input-open! "输入中文聊天或命令..." "")))
   ```

2. **轮询模式（适合多字段表单与状态机）** — 不定义 `on-text-input`，在 `(update dt)` 里主动调用 `(poll-text-events)`：
   ```scheme
   (define (update _dt)
     (for-each
       (lambda (ev)
         (let ([kind (car ev)] [text (cadr ev)])
           (when (equal? kind 'submit)
             (state-set! 'player-name text))))
       (poll-text-events)))
   ```

> 参考示例：`examples/2d_text_chat_and_commands`、`examples/2d_text_input_polling_form`、`examples/2d_live_notepad_canvas`、`examples/3d_command_sandbox`。

---

# 第三部分：2D 接口 (2D Graphics & Engine)

## 3.1 2D 基础与扩展矢量几何图形

| 函数 | 参数与说明 |
| :--- | :--- |
| `(clear-background color)` | 清空当前帧背景与深度缓冲 |
| `(draw-line x1 y1 x2 y2 thickness color)` | 绘制线段 |
| `(draw-rectangle x y w h color)` | 绘制实心矩形 |
| `(draw-rectangle-ex x y w h offset rotation color)` | 支持锚点偏移 `offset` (`Vec2`) 与弧度旋转的实心矩形 |
| `(draw-rectangle-lines x y w h thickness color)` | 绘制矩形线框 |
| `(draw-rectangle-lines-ex x y w h thickness offset rotation color)` | 支持锚点偏移与旋转的矩形线框 |
| `(draw-hexagon x y size border vertical? border-color fill-color)` | 绘制带描边与填充的六边形 |
| `(draw-circle x y radius color)` / `(draw-circle-lines x y radius thickness color)` | 实心圆 / 圆形线框 |
| `(draw-triangle v1 v2 v3 color)` / `(draw-triangle-lines v1 v2 v3 thickness color)` | 实心三角形 / 线框 |
| `(draw-poly x y sides radius rotation color)` / `(draw-poly-lines x y sides radius rotation thickness color)` | 正多边形（角度制 `rotation`） |
| `(draw-ellipse x y w h rotation color)` / `(draw-ellipse-lines x y w h rotation thickness color)` | 实心椭圆 / 线框 |
| `(draw-arc x y sides radius rotation thickness arc color)` | 圆弧（角度制） |
| `(draw-polyline points thickness color)` | 开放折线（`points` 为 `Vec2` 列表/向量） |
| `(draw-polygon points color)` / `(draw-polygon-lines points thickness color)` | 任意简单多边形（内置耳切法，支持凹多边形） |
| `(draw-rounded-rectangle x y w h radius segments color)` | 实心圆角矩形 |
| `(draw-rounded-rectangle-lines x y w h radius thickness segments color)` | 圆角矩形线框 |
| `(draw-sector x y radius start-deg end-deg segments color)` | 实心扇形 / 饼图（角度制） |
| `(draw-ring x y inner-r outer-r start-deg end-deg segments color)` | 实心圆环 / 弧形进度条（角度制） |
| `(draw-bezier-quad p0 p1 p2 segments thickness color)` | 二次贝塞尔曲线 |
| `(draw-bezier-cubic p0 p1 p2 p3 segments thickness color)` | 三次贝塞尔曲线 |

---

## 3.2 2D 变换栈与裁剪区域 (`with-transform` / `with-scissor`)

| 函数 / 辅助 | 参数与说明 |
| :--- | :--- |
| `(push-transform)` / `(pop-transform)` / `(reset-transform)` | 压入、弹出或清空 2D 变换矩阵栈 |
| `(translate-2d x y)` / `(rotate-2d radians)` / `(scale-2d sx sy)` | 叠加 2D 平移、旋转（弧度）、缩放 |
| `(transform-point-2d pt)` | 用当前 2D 变换栈变换一个 `Vec2` 点 |
| `(set-scissor-rect x y w h)` / `(clear-scissor-rect)` | 设置或清除 GPU 屏幕像素裁剪矩形 |
| `(with-transform thunk)` | `scheme3d/prelude`：异常安全地压栈/恢复 2D 变换 |
| `(with-scissor x y w h thunk)` | `scheme3d/prelude`：异常安全地设置/恢复裁剪矩形 |

---

## 3.3 2D 相机与坐标转换 (`MqCamera2D`)

| 函数 / 辅助 | 参数与说明 |
| :--- | :--- |
| `(camera-2d-default)` / `(camera-2d? cam)` | 创建默认 2D 相机 / 类型判断 |
| `(make-camera-2d target [zoom] [rotation] [offset])` | 创建 2D 相机（`rotation` 为角度制） |
| `(camera-2d-target cam)` / `(camera-2d-zoom cam)` / `(camera-2d-rotation cam)` / `(camera-2d-offset cam)` | 读取 2D 相机属性 |
| `(camera-2d-set-target! cam target)` / `(camera-2d-set-zoom! cam zoom)` / `(camera-2d-set-rotation! cam rot)` / `(camera-2d-set-offset! cam offset)` | 原地修改 2D 相机属性并返回 `cam` |
| `(camera-2d-set-render-target! cam rt)` | 绑定离屏 `MqRenderTarget`（传 `#f` 恢复屏幕输出） |
| `(camera-2d-world->screen cam pt)` / `(camera-2d-screen->world cam pt)` | 2D 世界坐标 ↔ 屏幕像素坐标转换 |
| `(set-camera-2d cam)` / `(set-default-camera)` / `(push-camera-state)` / `(pop-camera-state)` | 底层相机切换与状态栈 |
| `(with-camera-2d cam thunk)` | `scheme3d/prelude`：异常安全地在 2D 相机作用域内绘制 |

---

## 3.4 2D 纹理、精灵图集与离屏画布 (`MqTexture` / `MqRenderTarget`)

| 函数 / 辅助 | 参数与说明 |
| :--- | :--- |
| `(load-texture path)` | 同步加载 PNG/JPEG 等图片（支持磁盘、内存热更与 WASM 嵌入，按路径缓存） |
| `(texture-from-rgba width height rgba-list)` | 从 `width * height * 4` 字节列表程序化创建纹理 |
| `(texture? x)` / `(unload-texture! tex)` | 类型判断 / 卸载纹理 |
| `(texture-width tex)` / `(texture-height tex)` / `(texture-size tex)` | 查询纹理像素尺寸 |
| `(texture-set-filter! tex mode)` / `(set-default-texture-filter! mode)` | 设置 `'nearest`（像素风）或 `'linear`（平滑）采样 |
| `(draw-texture tex x y color)` | 按原尺寸绘制纹理 |
| `(draw-texture-ex tex x y color dest-size source rotation flip-x flip-y pivot)` | 完整精灵/图集绘制（`dest-size` / `source` / `pivot` 可传 `#f`） |
| `(sprite-sheet-rect col row tile-w tile-h)` | `scheme3d/prelude`：计算精灵表裁切 `MqRect` |
| `(make-render-target width height)` / `(render-target? x)` | 创建/判断离屏渲染目标 `MqRenderTarget` |
| `(render-target-texture rt)` / `(render-target-size rt)` / `(unload-render-target! rt)` | 获取离屏画布纹理、尺寸或卸载 |

---

## 3.5 文本、自定义 TTF 字体与 HUD 渲染 (`MqFont`)

> 加载包含中文字形的 `.ttf` / `.otf` 字体后，即可使用 `draw-text-ex` / `draw-multiline-text-ex` 渲染中文。

| 函数 | 参数与说明 |
| :--- | :--- |
| `(load-ttf-font path)` / `(unload-font! font)` / `(font? x)` | 同步加载/卸载/判断 `MqFont` |
| `(draw-text text x y font-size color)` | 默认字体绘制单行文本 |
| `(draw-text-ex text x y font font-size font-scale rotation color)` | 自定义字体（`#f` 为默认字体）、缩放与旋转绘制 |
| `(draw-multiline-text text x y font-size line-factor color)` | 默认字体绘制多行文本（`line-factor` 可传 `#f`） |
| `(draw-multiline-text-ex text x y font font-size line-factor color)` | 自定义字体绘制多行文本 |
| `(measure-text text font-size)` / `(measure-text-ex text font font-size font-scale)` | 测量文本尺寸，返回 `'(width height offset-y)` |

---

## 3.6 2D 矩形、碰撞检测与 2D 射线 (`MqRect`)

| 函数 | 参数与说明 |
| :--- | :--- |
| `(rect x y w h)` / `(rect? r)` | 构造或判断 `MqRect`（兼容 4 元素列表 `'(x y w h)`） |
| `(rect-x r)` / `(rect-y r)` / `(rect-w r)` / `(rect-h r)` | 读取矩形字段 |
| `(rect-left r)` / `(rect-right r)` / `(rect-top r)` / `(rect-bottom r)` / `(rect-center r)` | 读取矩形边界与中心点 |
| `(point-in-rect? pt rect)` / `(point-in-circle? pt center radius)` / `(point-in-polygon? pt points)` | 点包含判定 |
| `(rect-overlaps? a b)` / `(rect-intersection a b)` | AABB 重叠判定 / 返回交集 `MqRect` 或 `#f` |
| `(circle-overlaps? c1 r1 c2 r2)` / `(circle-rect-overlaps? center radius rect)` | 圆-圆 / 圆-矩形重叠判定 |
| `(segment-intersects? a1 a2 b1 b2)` | 线段相交，返回交点 `MqVec2` 或 `#f` |
| `(ray-rect-hit origin dir rect)` | 2D 射线-AABB 碰撞，返回 `'(t hit-point normal)` 或 `#f` |

---

# 第四部分：3D 接口 (3D Graphics & Engine)

## 4.1 3D 相机、投影与屏幕拾取射线 (`MqCamera3D`)

| 函数 / 辅助 | 参数与说明 |
| :--- | :--- |
| `(camera-3d-default)` / `(camera-3d? cam)` | 创建默认 3D 相机 / 类型判断 |
| `(make-camera-3d position target up fovy)` | 创建 3D 透视相机（`fovy > PI` 时自动按角度转弧度） |
| `(camera-3d-position cam)` / `(camera-3d-target cam)` / `(camera-3d-up cam)` / `(camera-3d-fovy cam)` / `(camera-3d-projection cam)` / `(camera-3d-near cam)` / `(camera-3d-far cam)` | 读取 3D 相机属性 |
| `(camera-3d-set-position! cam pos)` / `(camera-3d-set-target! cam target)` / `(camera-3d-set-up! cam up)` / `(camera-3d-set-fovy! cam fovy)` / `(camera-3d-set-aspect! cam aspect)` / `(camera-3d-set-projection! cam proj)` / `(camera-3d-set-clip! cam near far)` | 原地修改 3D 相机属性并返回 `cam`（`proj` 为 `'perspective` 或 `'orthographic`） |
| `(camera-3d-set-render-target! cam rt)` | 绑定离屏 `MqRenderTarget`（传 `#f` 恢复屏幕输出） |
| `(camera-3d-world->screen cam world-pt)` | 3D 世界坐标投影到 2D 屏幕坐标 `MqVec2` |
| `(camera-3d-screen->ray cam screen-pt)` | 2D 屏幕坐标转为 3D 拾取射线 `'(origin dir)` |
| `(set-camera-3d cam)` / `(with-camera-3d cam thunk)` | 激活 3D 相机；推荐使用 `with-camera-3d` 异常安全恢复默认 2D HUD 相机 |

```scheme
(with-camera-3d cam
  (lambda ()
    (draw-grid 20 1.0 GRAY DARKGRAY)
    (draw-cube (vec3 0.0 1.0 0.0) (vec3 2.0 2.0 2.0) RED)))
;; 离开 with-camera-3d 后自动恢复 2D 屏幕坐标系
(draw-text "3D HUD Overlay" 20 30 24 WHITE)
```

---

## 4.2 3D 基础几何体、贴图图元与仿射体

| 函数 | 参数与说明 |
| :--- | :--- |
| `(draw-cube position size color)` / `(draw-cube-wires position size color)` | 实心 / 线框立方体 |
| `(draw-cube-textured pos size tex color)` | 带 `MqTexture`（或 `#f`）贴图的立方体 |
| `(draw-sphere center radius color)` / `(draw-sphere-wires center radius color)` | 实心 / 线框球体 |
| `(draw-sphere-ex center radius rings slices wireframe? color)` / `(draw-sphere-textured center radius tex color)` | 自定义细分 / 贴图球体 |
| `(draw-cylinder position r-top r-bot height [sides] color)` / `(draw-cylinder-wires ...)` / `(draw-cylinder-ex pos r-top r-bot height sides wireframe? color)` | 圆柱 / 圆台（实心 / 线框） |
| `(draw-cylinder-textured pos r-top r-bot height tex color)` | 带贴图的圆柱 / 圆台 |
| `(draw-cone pos radius height sides color)` / `(draw-cone-wires ...)` | 实心 / 线框圆锥体 |
| `(draw-plane center size color)` / `(draw-plane-textured center size tex color)` | XZ 平面（纯色 / 贴图） |
| `(draw-grid slices spacing axes-color other-color)` / `(draw-grid-ex slices spacing axes-color other-color center euler-rad)` | 3D 参考网格 |
| `(draw-line-3d start end color)` | 3D 空间线段 |
| `(draw-affine-parallelogram offset e1 e2 tex color)` / `(draw-affine-parallelepiped offset e1 e2 e3 tex color)` | 任意仿射平行四边形 / 平行六面体 |

---

## 4.3 3D 层级变换栈 (`with-transform-3d`)

| 函数 / 辅助 | 参数与说明 |
| :--- | :--- |
| `(push-transform-3d)` / `(pop-transform-3d)` / `(reset-transform-3d)` | 压入、弹出或清空 3D 模型矩阵栈 |
| `(translate-3d x y z)` / `(scale-3d sx sy sz)` | 叠加 3D 平移 / 缩放 |
| `(rotate-x rad)` / `(rotate-y rad)` / `(rotate-z rad)` | 绕 X / Y / Z 轴旋转（弧度） |
| `(rotate-axis-angle axis rad)` | 绕任意 `Vec3` 轴旋转（弧度） |
| `(transform-point-3d pt)` | 用当前 3D 变换栈变换一个 `Vec3` 点 |
| `(with-transform-3d thunk)` | `scheme3d/prelude`：异常安全地压栈/恢复 3D 变换 |

---

## 4.4 自定义 3D 网格、程序化几何与 Wavefront OBJ (`MqMesh`)

| 函数 | 参数与说明 |
| :--- | :--- |
| `(make-mesh vertices indices texture)` | 构造自定义网格：`vertices` 为 `(list (list pos uv normal color) ...)`，`indices` 为 `u16` 索引列表 |
| `(parse-obj-string obj-text texture color)` | 从字符串解析 Wavefront `.obj`（支持多边形自动三角化与缺省法线自动计算） |
| `(load-obj path texture color)` | 从文件加载 `.obj` 模型（兼容磁盘、Web 热更内存资产与 WASM 嵌入） |
| `(make-torus-mesh major-r minor-r major-segs minor-segs color)` | 生成带法线与 UV 的圆环体网格 |
| `(make-heightmap-mesh cols rows spacing heights color)` | 根据高度列表生成平滑法线 3D 地形网格 |
| `(draw-mesh mesh)` / `(mesh? x)` / `(unload-mesh! mesh)` | 渲染、判断或卸载 `MqMesh` |
| `(mesh-vertex-count mesh)` / `(mesh-index-count mesh)` | 查询顶点数与索引数 |

---

## 4.5 3D Blinn-Phong 光照材质 (`make-lit-material`)

| 函数 | 参数与说明 |
| :--- | :--- |
| `(make-lit-material)` | 创建内置 GLSL Blinn-Phong 3D 光照材质（默认开启深度测试与写入） |
| `(lit-material-set-light! mat light-dir light-color ambient-color camera-pos shininess)` | 设置平行光方向、光色、环境光、相机位置与高光锐度 |

---

## 4.6 3D 碰撞检测与 3D 射线相交

| 函数 | 参数与说明 |
| :--- | :--- |
| `(point-in-aabb-3d? pt min max)` / `(point-in-sphere-3d? pt center radius)` | 3D 点包含判定 |
| `(aabb-3d-overlaps? min1 max1 min2 max2)` / `(sphere-3d-overlaps? c1 r1 c2 r2)` / `(sphere-aabb-3d-overlaps? center radius min max)` | 3D 包围盒 / 球体重叠判定 |
| `(ray-sphere-hit origin dir center radius)` | 3D 射线-球体碰撞，返回 `'(t hit-point normal)` 或 `#f` |
| `(ray-aabb-3d-hit origin dir min max)` | 3D 射线-AABB 碰撞，返回 `'(t hit-point normal)` 或 `#f` |
| `(ray-plane-hit origin dir plane-pt plane-normal)` | 3D 射线-平面碰撞，返回 `'(t hit-point normal)` 或 `#f` |

---

# 第五部分：运行、Web 热更新服务器与上游库集成

## 5.1 桌面端命令行 (`scheme_3d`)

```bash
scheme_3d [OPTIONS] [SCRIPT_DIR]
```

| 参数 / 选项 | 默认值 | 说明 |
| :--- | :--- | :--- |
| `[SCRIPT_DIR]` | `.` | 包含 `main.scm` 的项目目录 |
| `--title <TITLE>` | `"scheme_3d"` | 窗口标题 |
| `--width <WIDTH>` / `--height <HEIGHT>` | `1280` / `720` | 初始窗口尺寸 |
| `--msaa <SAMPLES>` | `4` | MSAA 采样数（1 / 2 / 4 / 8） |
| `--no-watch` | `false` | 禁用自动热重载 |
| `--fullscreen` / `--high-dpi` | `false` | 全屏 / 高分屏缩放 |

---

## 5.2 浏览器 WebSocket 热更新服务器 (`scheme_3d_serve` & `scheme_3d::serve`)

`scheme_3d_serve` 将前端页面、JS 运行时与 `scheme_3d_web.wasm` 内嵌进单个二进制，启动后指向本地项目目录即可在浏览器实时运行并**通过 WebSocket 无刷新热更新 `.scm` 与静态资源**（图片、字体、音频、Shader、OBJ、JSON/TXT 等）：

```bash
# 两阶段构建单文件 scheme_3d_serve
./scripts/build_serve.sh

# 启动热更新服务器
./target/release/scheme_3d_serve examples/2d_text_chat_and_commands --host 127.0.0.1 --port 8080 --entry main.scm
```

| HTTP / WS 端点 | 说明 |
| :--- | :--- |
| `GET /` | 内嵌画布页面、顶部热更 HUD（含 `Hard Reset`）与底部原生 HTML 文本输入条 |
| `GET /app.wasm` | 内嵌的 `application/wasm` 客户端 |
| `GET /api/manifest` | 返回 `{ entry_file, scm_files, asset_files }` |
| `GET /files/*path` | 安全读取项目目录文件（带路径穿越防护） |
| `GET /ws` | WebSocket 推送增量热更事件 |

---

## 5.3 纯静态 WASM 网页打包 (`scripts/build_wasm.sh`)

将固定项目打包为纯静态网页（直接部署到 GitHub Pages / itch.io / Vercel，无需服务端）：

```bash
./scripts/build_wasm.sh [SCRIPT_DIR] [OUT_DIR]
# 环境变量：SCHEME3D_WASM_PROJECT、SCHEME3D_WASM_PROFILE (release/debug)
```

---

## 5.4 作为 Rust 库嵌入与扩展 (`HostExtension` / `ScriptHost`)

在 `Cargo.toml` 中引入纯库版本（不拉入 `clap` 和多余二进制）：

```toml
scheme_3d = { git = "https://github.com/ouut/scheme_3d", default-features = false }
# 若需要复用内嵌 HTTP + WebSocket Dev Server，再开启 serve feature：
# scheme_3d = { git = "https://github.com/ouut/scheme_3d", default-features = false, features = ["serve"] }
```

核心扩展与嵌入点：
- **`HostExtension` trait**：通过 `ScriptHost::load_with_extensions` / `load_from_sources_with_extensions` 挂载外部有状态模块（如 `scheme_net`）与自动注入的 `bootstrap_code()`，首次启动与每次双缓冲热重载均自动重挂。
- **`RuntimeConfig::with_entry_file("client.scm")`**：支持同一脚本目录区分客户端与服务端入口。
- **`ScriptHost::update_with_result(dt) -> Result<SteelVal, String>`** 与 **`ScriptHost::shutdown()`**：识别脚本返回 `#f` / `'stop` 主动退出并触发 `(on-shutdown)`。
- **`ScriptHost::load_from_sources` / `reload_from_sources` / `reset_from_sources`**：纯内存源加载与热更新。
- **`run_web_hot_reload_loop` & `scheme_3d::serve::run_dev_server(DevServerConfig)`**：下游引擎只需传入自己的 `HostExtension` 与自定义 `.wasm` 字节，即可零样板复用整套浏览器 WS 热更新、中文文本输入条与静态前端。
- **Re-export**：`scheme_3d::steel` 与 `scheme_3d::macroquad` 直接导出，避免下游版本错配。
