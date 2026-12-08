;; examples/2d_render_target_minimap/main.scm
;; Offscreen RenderTarget Canvas & Real-Time Picture-in-Picture Minimap
;; Run with: cargo run -- examples/2d_render_target_minimap

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (let* ([rt (make-render-target 320 200)]
         [rt-cam (make-camera-2d (vec2 0.0 0.0) (vec2 0.0025 0.004) 0.0 (vec2 0.0 0.0))])
    (camera-2d-set-render-target! rt-cam rt)
    (state-set! 'rt rt)
    (state-set! 'rt-cam rt-cam)
    (state-set! 'time 0.0)))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw-world-scene t)
  (draw-circle 0 0 42 GOLD)
  (draw-circle (* 130 (cos t)) (* 90 (sin t)) 22 SKYBLUE)
  (draw-rectangle-ex (* -120 (cos (* t 0.7))) (* 80 (sin (* t 1.3)))
                     44 44 (vec2 0.5 0.5) (* t 1.4) LIME)
  (draw-hexagon 0 (* -110 (sin (* t 0.5))) 26 2.5 #t MAGENTA (rgba8 160 40 160 200)))

(define (draw)
  (let* ([t (state-get 'time 0.0)]
         [rt (state-get 'rt #f)]
         [rt-cam (state-get 'rt-cam #f)])

    ;; Pass 1: Render world into offscreen RenderTarget
    (when (and (render-target? rt) (camera-2d? rt-cam))
      (with-camera-2d
       rt-cam
       (lambda ()
         (clear-background (rgba8 24 34 52 255))
         (draw-world-scene t))))

    ;; Pass 2: Main screen pass
    (clear-background (rgba8 12 16 24 255))
    (with-transform
     (lambda ()
       (translate-2d 480 390)
       (scale-2d 1.4 1.4)
       (draw-world-scene t)))

    ;; Display offscreen RenderTarget texture as a live minimap monitor
    (when (render-target? rt)
      (let ([tex (render-target-texture rt)]
            [sz (render-target-size rt)])
        (draw-rounded-rectangle 910 50 340 245 12 6 (rgba8 18 22 32 230))
        (draw-rounded-rectangle-lines 910 50 340 245 12 2.0 6 SKYBLUE)
        (draw-text (string-append "RenderTarget Minimap ("
                                  (number->string (round (vec2-x sz))) "x"
                                  (number->string (round (vec2-y sz))) ")")
                   924 76 16 SKYBLUE)
        ;; Flip Y vertically for OpenGL framebuffer texture orientation
        (draw-texture-ex tex 920 86 WHITE (vec2 320 200) #f 0.0 #f #t #f)))

    (draw-text "5. Offscreen RenderTarget & Live Minimap" 24 36 26 WHITE)
    (draw-text "Scene rendered both to main screen and to an offscreen RenderTarget texture"
               24 68 18 LIGHTGRAY)
    (draw-fps)))
