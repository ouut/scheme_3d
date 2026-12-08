;; examples/3d_render_target_pip/main.scm
;; Dual 3D Cameras with Offscreen RenderTarget Picture-in-Picture Top-Down Monitor
;; Run with: cargo run -- examples/3d_render_target_pip

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (let* ([rt (make-render-target 360 220)]
         [pip-cam (make-camera-3d (vec3 0.0 13.0 0.1)
                                  (vec3 0.0 0.0 0.0)
                                  (vec3 0.0 0.0 -1.0)
                                  (deg->rad 50.0))])
    (camera-3d-set-render-target! pip-cam rt)
    (state-set! 'rt rt)
    (state-set! 'pip-cam pip-cam)
    (state-set! 'time 0.0)))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw-3d-world t)
  (draw-grid 16 1.0 SKYBLUE DARKGRAY)
  (with-transform-3d
   (lambda ()
     (rotate-y (* t 0.8))
     (draw-cube (vec3 0.0 1.0 0.0) (vec3 1.8 1.8 1.8) ORANGE)
     (draw-cube-wires (vec3 0.0 1.0 0.0) (vec3 1.85 1.85 1.85) YELLOW)))
  (draw-sphere (vec3 (* 3.5 (cos t)) 0.9 (* 3.5 (sin t))) 0.65 LIME)
  (draw-cone (vec3 (* -3.2 (cos (* t 0.6))) 0.0 (* 3.2 (sin (* t 0.6)))) 0.7 1.8 12 MAGENTA))

(define (draw)
  (let* ([t (state-get 'time 0.0)]
         [rt (state-get 'rt #f)]
         [pip-cam (state-get 'pip-cam #f)]
         [main-cam (make-camera-3d (vec3 (* 9.5 (cos (* t 0.35))) 5.5 (* 9.5 (sin (* t 0.35))))
                                   (vec3 0.0 0.8 0.0)
                                   (vec3 0.0 1.0 0.0)
                                   (deg->rad 48.0))])

    ;; Pass 1: Top-down 3D camera into offscreen RenderTarget
    (when (and (render-target? rt) (camera-3d? pip-cam))
      (with-camera-3d
       pip-cam
       (lambda ()
         (clear-background (rgba8 22 30 46 255))
         (draw-3d-world t))))

    ;; Pass 2: Main 3D orbit camera to screen
    (clear-background (rgba8 12 15 24 255))
    (with-camera-3d main-cam (lambda () (draw-3d-world t)))

    ;; Overlay top-down RenderTarget monitor in top-right corner
    (when (render-target? rt)
      (let ([tex (render-target-texture rt)])
        (draw-rounded-rectangle 880 28 380 264 12 6 (rgba8 16 20 30 230))
        (draw-rounded-rectangle-lines 880 28 380 264 12 2.0 6 SKYBLUE)
        (draw-text "Top-Down 3D Camera (RenderTarget)" 896 54 16 SKYBLUE)
        (draw-texture-ex tex 890 64 WHITE (vec2 360 220) #f 0.0 #f #t #f)))

    (draw-text "3D-5. Dual 3D Cameras & Offscreen RenderTarget PiP" 24 36 22 WHITE)
    (draw-text "Same 3D scene rendered from both an orbiting main camera and a top-down RenderTarget camera"
               24 68 17 LIGHTGRAY)
    (draw-fps)))
