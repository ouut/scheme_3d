;; examples/3d_fps_camera_arena/main.scm
;; Multi-file 3D First-Person Camera Arena with AABB Collision & Raycast Shooting
;; Run with: cargo run -- examples/3d_fps_camera_arena

(require-builtin macroquad)
(require "scheme3d/prelude")
(require "arena.scm")

(define (init)
  (state-set! 'pos (vec3 0.0 1.6 6.5))
  (state-set! 'yaw (- (* PI 0.5)))
  (state-set! 'pitch 0.0)
  (state-set! 'hits 0)
  (state-set! 'grabbed #f))

(define (on-reload)
  (displayln "[3d_fps_camera_arena] Hot-reloaded preserving player position & hits!"))

(define (update dt)
  (when (is-key-pressed? 'tab)
    (let ([next (not (state-get 'grabbed #f))])
      (state-set! 'grabbed next)
      (set-cursor-grab next)
      (show-mouse (not next))))

  (let* ([yaw (state-get 'yaw (- (* PI 0.5)))]
         [pitch (state-get 'pitch 0.0)]
         [md (mouse-delta-position)]
         [turn-x (+ (if (is-key-down? 'right) (* 1.8 dt) 0.0)
                    (if (is-key-down? 'left) (* -1.8 dt) 0.0)
                    (if (state-get 'grabbed #f) (* (vec2-x md) 2.4) 0.0))]
         [turn-y (+ (if (is-key-down? 'up) (* 1.2 dt) 0.0)
                    (if (is-key-down? 'down) (* -1.2 dt) 0.0)
                    (if (state-get 'grabbed #f) (* (vec2-y md) -1.8) 0.0))]
         [new-yaw (+ yaw turn-x)]
         [new-pitch (clamp (+ pitch turn-y) -1.1 1.1)]
         [fwd (vec3 (cos new-yaw) 0.0 (sin new-yaw))]
         [right (vec3 (- (sin new-yaw)) 0.0 (cos new-yaw))]
         [move-f (+ (if (is-key-down? 'w) 1.0 0.0) (if (is-key-down? 's) -1.0 0.0))]
         [move-r (+ (if (is-key-down? 'd) 1.0 0.0) (if (is-key-down? 'a) -1.0 0.0))]
         [step (vec3* (vec3-normalize (vec3+ (vec3* fwd move-f) (vec3* right move-r))) (* 5.0 dt))]
         [pos (state-get 'pos (vec3 0.0 1.6 6.5))]
         [candidate (vec3+ pos step)]
         [final-pos (if (player-collides-pillars? candidate) pos candidate)])
    (state-set! 'yaw new-yaw)
    (state-set! 'pitch new-pitch)
    (state-set! 'pos final-pos)

    ;; Shoot ray from center crosshair on Left-Click or Space
    (when (or (is-mouse-button-pressed? 'left) (is-key-pressed? 'space))
      (let ([look-dir (vec3 (* (cos new-pitch) (cos new-yaw))
                            (sin new-pitch)
                            (* (cos new-pitch) (sin new-yaw)))])
        (for-each
         (lambda (tgt)
           (when (ray-sphere-hit final-pos look-dir (list-ref tgt 0) (list-ref tgt 1))
             (state-set! 'hits (+ 1 (state-get 'hits 0)))))
         ARENA_TARGETS)))))

(define (draw)
  (clear-background (rgba8 12 16 24 255))
  (let* ([pos (state-get 'pos (vec3 0.0 1.6 6.5))]
         [yaw (state-get 'yaw (- (* PI 0.5)))]
         [pitch (state-get 'pitch 0.0)]
         [look (vec3 (* (cos pitch) (cos yaw))
                     (sin pitch)
                     (* (cos pitch) (sin yaw)))]
         [cam (make-camera-3d pos (vec3+ pos look) (vec3 0.0 1.0 0.0) (deg->rad 60.0))]
         [cx (* (screen-width) 0.5)]
         [cy (* (screen-height) 0.5)])

    (with-camera-3d
     cam
     (lambda ()
       (draw-grid 24 1.0 SKYBLUE DARKGRAY)

       ;; Pillars
       (for-each
        (lambda (pil)
          (draw-cube (list-ref pil 2) (list-ref pil 3) (rgba8 60 85 125 255))
          (draw-cube-wires (list-ref pil 2) (list-ref pil 3) SKYBLUE))
        ARENA_PILLARS)

       ;; Floating sphere targets highlighted when aimed at
       (for-each
        (lambda (tgt)
          (let* ([c (list-ref tgt 0)]
                 [r (list-ref tgt 1)]
                 [aimed (ray-sphere-hit pos look c r)]
                 [near-player (point-in-sphere-3d? pos c (+ r 2.0))])
            (draw-sphere c r (cond [aimed YELLOW] [near-player MAGENTA] [else ORANGE]))
            (draw-sphere-wires c (+ r 0.05) WHITE)))
        ARENA_TARGETS)))

    ;; FPS crosshair
    (draw-line (- cx 10) cy (+ cx 10) cy 2.0 LIME)
    (draw-line cx (- cy 10) cx (+ cy 10) 2.0 LIME)

    (draw-text "3D-9. Multi-File 3D First-Person Arena (AABB Collision & Raycast Shooting)"
               24 36 22 WHITE)
    (draw-text (string-append "WASD: Move | Arrows/Mouse: Look | TAB: Lock Cursor | Space/Click: Shoot | Hits: "
                              (number->string (state-get 'hits 0)))
               24 68 17 SKYBLUE)
    (draw-fps)))
