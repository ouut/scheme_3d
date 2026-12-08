;; examples/3d_lighting_and_pipeline/main.scm
;; Built-in Blinn-Phong 3D Lighting & Custom PipelineParams (Depth Test / Cull / Additive Blend)
;; Run with: cargo run -- examples/3d_lighting_and_pipeline

(require-builtin macroquad)
(require "scheme3d/prelude")

(define GLOW_VERT
  "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
}")

(define GLOW_FRAG
  "#version 100
precision lowp float;
varying lowp vec4 color;
uniform float u_pulse;
void main() {
    gl_FragColor = vec4(color.rgb * u_pulse, color.a);
}")

(define (init)
  (state-set! 'time 0.0)
  (state-set! 'lit (make-lit-material))
  (state-set! 'glow (load-material-ex GLOW_VERT
                                      GLOW_FRAG
                                      '(("u_pulse" float1))
                                      '()
                                      'less-or-equal
                                      #f
                                      'none
                                      'additive))
  (state-set! 'torus (make-torus-mesh 1.5 0.5 32 20 ORANGE)))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw)
  (clear-background (rgba8 10 12 20 255))
  (let* ([t (state-get 'time 0.0)]
         [cam-pos (vec3 0.0 4.5 9.5)]
         [cam (make-camera-3d cam-pos (vec3 0.0 0.8 0.0) (vec3 0.0 1.0 0.0) (deg->rad 45.0))]
         [light-dir (vec3 (* 1.2 (cos t)) 1.1 (* 1.2 (sin t)))]
         [lit (state-get 'lit #f)]
         [glow (state-get 'glow #f)]
         [torus (state-get 'torus #f)])

    (with-camera-3d
     cam
     (lambda ()
       (draw-grid 16 1.0 GRAY DARKGRAY)

       ;; Lit torus with orbiting directional light
       (when (and (material? lit) (mesh? torus))
         (lit-material-set-light! lit light-dir (vec3 1.0 0.95 0.88) (vec3 0.16 0.20 0.28) cam-pos 64.0)
         (with-material
          lit
          (lambda ()
            (with-transform-3d
             (lambda ()
               (translate-3d 0.0 1.4 0.0)
               (rotate-y (* t 0.6))
               (rotate-x 0.45)
               (draw-mesh torus))))))

       ;; Additive-blended glowing energy spheres representing the orbiting light source
       (when (material? glow)
         (material-set-uniform-f32! glow "u_pulse" (+ 0.75 (* 0.25 (sin (* t 6.0)))))
         (with-material
          glow
          (lambda ()
            (let ([lp (vec3* (vec3-normalize light-dir) 4.2)])
              (draw-sphere lp 0.35 (rgba 1.0 0.85 0.35 0.9))
              (draw-sphere lp 0.65 (rgba 1.0 0.65 0.20 0.35))))))))

    (draw-text "3D-3. Blinn-Phong 3D Lighting & Custom PipelineParams (Additive Glow)"
               24 36 22 WHITE)
    (draw-text "Orbiting directional light illuminates the torus; additive-blend material renders the sun halo"
               24 68 17 LIGHTGRAY)
    (draw-fps)))
