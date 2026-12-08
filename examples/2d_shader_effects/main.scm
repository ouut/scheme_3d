;; examples/2d_shader_effects/main.scm
;; Custom GLSL 2D Material / Shader Uniforms & Post-Style Wave Effect
;; Run with: cargo run -- examples/2d_shader_effects

(require-builtin macroquad)
(require "scheme3d/prelude")

(define VERTEX_SHADER
  "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}")

(define FRAGMENT_SHADER
  "#version 100
precision lowp float;
varying vec2 uv;
varying vec4 color;
uniform float u_time;
uniform vec2 u_mouse;
uniform vec3 u_accent;
uniform vec4 u_tint;
uniform sampler2D Texture;
uniform sampler2D u_pattern;
void main() {
    vec2 p = uv - 0.5;
    float d = length(uv - u_mouse);
    float wave = 0.5 + 0.5 * sin(d * 28.0 - u_time * 5.0);
    vec4 pat = texture2D(u_pattern, uv * 4.0 + vec2(u_time * 0.1, 0.0));
    vec3 col = mix(u_accent, u_tint.rgb, wave) * (0.65 + 0.35 * pat.rgb);
    float glow = exp(-d * 6.0);
    col += vec3(0.45, 0.75, 1.0) * glow;
    gl_FragColor = vec4(col, u_tint.a) * color;
}")

(define (make-pattern-tex)
  (let ([tex (texture-from-rgba
              2 2
              '(255 255 255 255   180 200 255 255
                180 200 255 255   255 255 255 255))])
    (texture-set-filter! tex 'linear)
    tex))

(define (init)
  (let ([mat (load-material VERTEX_SHADER
                            FRAGMENT_SHADER
                            '(("u_time" float1)
                              ("u_mouse" vec2)
                              ("u_accent" vec3)
                              ("u_tint" vec4))
                            '("u_pattern"))]
        [pat (make-pattern-tex)])
    (state-set! 'mat mat)
    (state-set! 'pat pat)
    (state-set! 'time 0.0)))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw)
  (clear-background (rgba8 12 14 22 255))
  (let* ([t (state-get 'time 0.0)]
         [mat (state-get 'mat #f)]
         [pat (state-get 'pat #f)]
         [m (mouse-position)]
         [u (clamp (/ (- (vec2-x m) 140.0) 1000.0) 0.0 1.0)]
         [v (clamp (/ (- (vec2-y m) 110.0) 540.0) 0.0 1.0)])

    (when (and (material? mat) (texture? pat))
      (material-set-uniform-f32! mat "u_time" t)
      (material-set-uniform-vec2! mat "u_mouse" (vec2 u v))
      (material-set-uniform-vec3! mat "u_accent" (vec3 0.15 0.35 0.85))
      (material-set-uniform-vec4! mat "u_tint" (rgba 0.95 0.35 0.65 1.0))
      (material-set-texture! mat "u_pattern" pat)

      (with-material
       mat
       (lambda ()
         (draw-rectangle 140 110 1000 540 WHITE))))

    (draw-rectangle-lines 140 110 1000 540 2.0 SKYBLUE)
    (draw-text "7. Custom GLSL 2D Shader Material (f32 / vec2 / vec3 / vec4 / texture uniforms)"
               24 36 22 WHITE)
    (draw-text "Move mouse over the shader canvas to drive the interactive wave & glow uniforms"
               24 68 17 LIGHTGRAY)
    (draw-fps)))
