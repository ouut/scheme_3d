;; examples/2d_camera_world/main.scm
;; Interactive 2D Camera (Pan, Zoom, Rotate & World/Screen Coordinate Picking)
;; Run with: cargo run -- examples/2d_camera_world

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (let ([cam (make-camera-2d (vec2 0.0 0.0) (vec2 0.0025 0.0025) 0.0 (vec2 0.0 0.0))])
    (state-set! 'cam cam)
    (state-set! 'selected-cell (vec2 0 0))))

(define (update dt)
  (let* ([cam (state-get 'cam (camera-2d-default))]
         [tgt (camera-2d-target cam)]
         [zm (camera-2d-zoom cam)]
         [rot (camera-2d-rotation cam)]
         [pan-speed (/ 320.0 (max 0.0005 (vec2-x zm)))]
         [dx (+ (if (is-key-down? 'd) (* pan-speed dt) 0.0)
                (if (is-key-down? 'a) (* (- pan-speed) dt) 0.0))]
         [dy (+ (if (is-key-down? 's) (* pan-speed dt) 0.0)
                (if (is-key-down? 'w) (* (- pan-speed) dt) 0.0))]
         [wheel (vec2-y (mouse-wheel))]
         [zoom-scale (+ 1.0 (* wheel 0.12))]
         [new-zx (clamp (* (vec2-x zm) zoom-scale) 0.0006 0.012)]
         [aspect (/ (screen-width) (max 1.0 (screen-height)))]
         [new-zy (* new-zx aspect)]
         [drot (+ (if (is-key-down? 'e) (* 60.0 dt) 0.0)
                  (if (is-key-down? 'q) (* -60.0 dt) 0.0))])
    ;; Also support right-mouse drag panning
    (let* ([md (mouse-delta-position)]
           [drag-x (if (is-mouse-button-down? 'right) (* (vec2-x md) -400.0) 0.0)]
           [drag-y (if (is-mouse-button-down? 'right) (* (vec2-y md) -400.0) 0.0)])
      (camera-2d-set-target! cam (vec2 (+ (vec2-x tgt) dx drag-x)
                                       (+ (vec2-y tgt) dy drag-y)))
      (camera-2d-set-zoom! cam (vec2 new-zx new-zy))
      (camera-2d-set-rotation! cam (+ rot drot))
      (camera-2d-set-offset! cam (vec2 0.0 0.0))
      (when (is-key-pressed? 'r)
        (camera-2d-set-target! cam (vec2 0.0 0.0))
        (camera-2d-set-rotation! cam 0.0))
      (when (is-mouse-button-pressed? 'left)
        (let ([world-pt (camera-2d-screen->world cam (mouse-position))])
          (state-set! 'selected-cell world-pt)))
      (state-set! 'cam cam))))

(define (draw)
  (clear-background (rgba8 16 22 32 255))
  (let* ([cam (state-get 'cam (camera-2d-default))]
         [world-mouse (camera-2d-screen->world cam (mouse-position))]
         [selected (state-get 'selected-cell (vec2 0 0))]
         [sel-screen (camera-2d-world->screen cam selected)])

    ;; Draw world grid & landmarks through 2D camera
    (with-camera-2d
     cam
     (lambda ()
       ;; World axes
       (draw-line -800 0 800 0 3.0 RED)
       (draw-line 0 -800 0 800 3.0 GREEN)
       ;; World landmarks
       (draw-rounded-rectangle -160 -120 120 90 12 6 (rgba8 55 120 210 200))
       (draw-circle 180 -80 48 (rgba8 235 130 60 210))
       (draw-hexagon 160 150 56 3.0 #t LIME (rgba8 40 130 90 210))
       (draw-triangle (vec2 -180 140) (vec2 -120 60) (vec2 -60 140) VIOLET)
       ;; Highlight picked world point & live mouse in world space
       (draw-circle-lines (vec2-x selected) (vec2-y selected) 26 3.0 YELLOW)
       (draw-circle (vec2-x world-mouse) (vec2-y world-mouse) 8.0 WHITE)))

    ;; Screen-space crosshair over world->screen projected marker
    (draw-circle-lines (vec2-x sel-screen) (vec2-y sel-screen) 14 1.5 GOLD)

    ;; HUD
    (draw-rounded-rectangle 16 14 600 96 10 6 (rgba8 10 14 22 210))
    (draw-text "3. 2D Camera World (Pan / Zoom / Rotate / Picking)" 30 42 22 WHITE)
    (draw-text "WASD or Right-Drag: pan | Wheel: zoom | Q/E: rotate | Left-Click: pick | R: reset"
               30 68 15 LIGHTGRAY)
    (draw-text (string-append "camera-2d?=" (if (camera-2d? cam) "true" "false")
                              "  rot=" (number->string (round (camera-2d-rotation cam)))
                              "  offset=(" (number->string (vec2-x (camera-2d-offset cam))) ","
                              (number->string (vec2-y (camera-2d-offset cam))) ")"
                              "  mouse-world=(" (number->string (round (vec2-x world-mouse))) ","
                              (number->string (round (vec2-y world-mouse))) ")")
               30 94 15 SKYBLUE)
    (draw-fps)))
