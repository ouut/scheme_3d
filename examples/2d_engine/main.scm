;; examples/2d_engine/main.scm
;; Comprehensive 2D Engine Core showcase
;; Run with: cargo run -- examples/2d_engine

(require-builtin macroquad)
(require "scheme3d/prelude")

;; Build a 4x4 procedural checkerboard RGBA sprite (no external image files required).
(define (make-checker-sprite)
  (let ([rgba '(255 210 80 255   60 170 255 255   255 210 80 255   60 170 255 255
                60 170 255 255   255 90 120 255   60 170 255 255   255 90 120 255
                255 210 80 255   60 170 255 255   255 210 80 255   60 170 255 255
                60 170 255 255   255 90 120 255   60 170 255 255   255 90 120 255)])
    (let ([tex (texture-from-rgba 4 4 rgba)])
      (texture-set-filter! tex 'nearest)
      tex)))

(define (init)
  (rand-seed! 2026)
  (state-set! 'time 0.0)
  (state-set! 'player (vec2 320.0 360.0))
  (state-set! 'sprite (make-checker-sprite))
  (state-set! 'stars
              (list (vec2 (rand-range 40 1240) (rand-range 100 680))
                    (vec2 (rand-range 40 1240) (rand-range 100 680))
                    (vec2 (rand-range 40 1240) (rand-range 100 680))
                    (vec2 (rand-range 40 1240) (rand-range 100 680))
                    (vec2 (rand-range 40 1240) (rand-range 100 680))
                    (vec2 (rand-range 40 1240) (rand-range 100 680)))))

(define (on-reload)
  (displayln "[2d_engine] Hot-reloaded with persistent state & texture handle!"))

(define (update dt)
  (let* ([t (+ (state-get 'time 0.0) dt)]
         [p (state-get 'player (vec2 320.0 360.0))]
         [speed (* 240.0 dt)]
         [dx (+ (if (or (is-key-down? 'd) (is-key-down? 'right)) speed 0.0)
                (if (or (is-key-down? 'a) (is-key-down? 'left)) (- speed) 0.0))]
         [dy (+ (if (or (is-key-down? 's) (is-key-down? 'down)) speed 0.0)
                (if (or (is-key-down? 'w) (is-key-down? 'up)) (- speed) 0.0))]
         [next-p (vec2 (clamp (+ (vec2-x p) dx) 40.0 (- (screen-width) 40.0))
                       (clamp (+ (vec2-y p) dy) 110.0 (- (screen-height) 40.0)))])
    (state-set! 'time t)
    (state-set! 'player next-p)))

(define (draw)
  (clear-background (rgba8 16 20 30 255))

  (let* ([t (state-get 'time 0.0)]
         [p (state-get 'player (vec2 320.0 360.0))]
         [px (vec2-x p)]
         [py (vec2-y p)]
         [mouse (mouse-position)]
         [obstacle (rect 540 280 200 140)]
         [player-hit (circle-rect-overlaps? p 28.0 obstacle)]
         [ray-dir (vec2-normalize (vec2- mouse p))]
         [ray-hit (ray-rect-hit p ray-dir obstacle)])

    ;; 1. Procedural stars from seeded RNG
    (for-each (lambda (s)
                (draw-circle (vec2-x s) (vec2-y s) 2.5 (rgba8 180 200 255 160)))
              (state-get 'stars '()))

    ;; 2. Concave arrow polygon (ear-clipping triangulation)
    (draw-polygon '((100 500) (220 550) (100 600) (145 550)) (rgba8 130 90 240 220))
    (draw-polygon-lines '((100 500) (220 550) (100 600) (145 550)) 2.0 VIOLET)

    ;; 3. Rounded rectangle obstacle with collision highlight
    (draw-rounded-rectangle 540 280 200 140 18 8
                            (if player-hit (rgba8 230 70 90 210) (rgba8 45 95 145 210)))
    (draw-rounded-rectangle-lines 540 280 200 140 18 2.5 8
                                  (if player-hit YELLOW SKYBLUE))

    ;; 4. Rotated rectangle & hexagon
    (draw-rectangle-ex 940 350 120 48 (vec2 0.5 0.5) (* t 1.1) (rgba8 255 150 60 220))
    (draw-rectangle-lines-ex 940 350 132 60 2.0 (vec2 0.5 0.5) (* t -0.7) GOLD)
    (draw-hexagon 1110 350 48 3.0 #t LIME (rgba8 40 130 90 200))

    ;; 5. Sector & ring gauges
    (let ([sweep (+ 60.0 (* 260.0 (ease-in-out-cubic (+ 0.5 (* 0.5 (sin t))))))])
      (draw-sector 180 220 46 0 sweep 24 (rgba8 80 200 240 160))
      (draw-ring 180 220 54 66 0 sweep 32 SKYBLUE))

    ;; 6. Cubic Bezier curve
    (draw-bezier-cubic (vec2 280 580)
                       (vec2 460 (+ 480 (* 60 (sin (* t 2.0)))))
                       (vec2 740 (+ 640 (* 60 (cos (* t 2.0)))))
                       (vec2 960 560)
                       24 3.0 MAGENTA)

    ;; 7. 2D Transform stack + sprite drawing
    (when (state-has? 'sprite)
      (let ([tex (state-get 'sprite #f)])
        (with-transform
         (lambda ()
           (translate-2d px py)
           (rotate-2d (* t 0.8))
           (draw-texture-ex tex -28 -28 WHITE (vec2 56 56) #f 0.0 #f #f #f)))))
    (draw-circle-lines px py 28.0 2.0 (if player-hit RED LIME))

    ;; 8. 2D Raycast from player toward mouse against obstacle AABB
    (draw-line px py (vec2-x mouse) (vec2-y mouse) 1.5 (rgba8 255 255 255 80))
    (when ray-hit
      (let ([hit-pt (cadr ray-hit)])
        (draw-line px py (vec2-x hit-pt) (vec2-y hit-pt) 2.5 YELLOW)
        (draw-circle (vec2-x hit-pt) (vec2-y hit-pt) 6.0 RED)))

    ;; HUD panel
    (draw-rounded-rectangle 16 14 540 82 10 6 (rgba8 10 14 22 200))
    (draw-rounded-rectangle-lines 16 14 540 82 10 1.5 6 SKYBLUE)
    (draw-text "scheme_3d - 2D Engine Core Showcase" 30 42 26 WHITE)
    (draw-text "WASD/Arrows: move sprite | Mouse: 2D raycast | Edit .scm to hot-reload"
               30 68 16 LIGHTGRAY)
    (draw-fps)))
