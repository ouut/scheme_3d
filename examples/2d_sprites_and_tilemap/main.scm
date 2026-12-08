;; examples/2d_sprites_and_tilemap/main.scm
;; Procedural Sprite Sheet Animation, Filter Switching & 2D Tilemap Demo
;; Run with: cargo run -- examples/2d_sprites_and_tilemap

(require-builtin macroquad)
(require "scheme3d/prelude")

;; Build an 8x4 RGBA texture containing 2 tiles of 4x4:
;; tile (0,0) = grass block, tile (1,0) = brick wall
(define (make-tileset)
  (let ([g '(65 170 85 255)]
        [d '(45 130 65 255)]
        [b '(185 82 58 255)]
        [m '(120 55 40 255)])
    (let ([row0 (append g g d g b b b m)]
          [row1 (append d g g g b m b b)]
          [row2 (append g d g d m b b b)]
          [row3 (append g g d g b b m b)])
      (let ([tex (texture-from-rgba 8 4 (append row0 row1 row2 row3))])
        (texture-set-filter! tex 'nearest)
        tex))))

;; Small 4x4 hero sprite
(define (make-hero-sprite)
  (let ([t '(0 0 0 0)]
        [y '(255 215 70 255)]
        [c '(70 190 255 255)]
        [w '(255 255 255 255)])
    (let ([rgba (append t y y t
                        y w y w
                        t c c t
                        t c t c)])
      (let ([tex (texture-from-rgba 4 4 rgba)])
        (texture-set-filter! tex 'nearest)
        tex))))

(define TILEMAP
  '((1 1 1 1 1 1 1 1 1 1 1 1)
    (1 0 0 0 0 0 0 0 0 0 0 1)
    (1 0 0 1 1 0 0 0 1 0 0 1)
    (1 0 0 0 0 0 0 0 1 0 0 1)
    (1 0 1 0 0 0 1 0 0 0 0 1)
    (1 0 0 0 0 0 1 1 0 0 0 1)
    (1 1 1 1 1 1 1 1 1 1 1 1)))

(define (init)
  (set-default-texture-filter! 'nearest)
  (state-set! 'tileset (make-tileset))
  (state-set! 'hero (make-hero-sprite))
  (state-set! 'hero-pos (vec2 260.0 260.0))
  (state-set! 'facing-left #f)
  (state-set! 'pixel-filter #t)
  (state-set! 'time 0.0))

(define (update dt)
  (let* ([t (+ (state-get 'time 0.0) dt)]
         [p (state-get 'hero-pos (vec2 260.0 260.0))]
         [speed (* 200.0 dt)]
         [dx (+ (if (is-key-down? 'd) speed 0.0)
                (if (is-key-down? 'a) (- speed) 0.0))]
         [dy (+ (if (is-key-down? 's) speed 0.0)
                (if (is-key-down? 'w) (- speed) 0.0))])
    (state-set! 'time t)
    (when (< dx 0.0) (state-set! 'facing-left #t))
    (when (> dx 0.0) (state-set! 'facing-left #f))
    (state-set! 'hero-pos (vec2 (clamp (+ (vec2-x p) dx) 190.0 870.0)
                                (clamp (+ (vec2-y p) dy) 190.0 520.0)))
    (when (is-key-pressed? 'f)
      (let ([next (not (state-get 'pixel-filter #t))]
            [ts (state-get 'tileset #f)]
            [hero (state-get 'hero #f)])
        (state-set! 'pixel-filter next)
        (let ([mode (if next 'nearest 'linear)])
          (when (texture? ts) (texture-set-filter! ts mode))
          (when (texture? hero) (texture-set-filter! hero mode)))))))

(define (draw)
  (clear-background (rgba8 18 24 34 255))
  (let* ([t (state-get 'time 0.0)]
         [tileset (state-get 'tileset #f)]
         [hero (state-get 'hero #f)]
         [p (state-get 'hero-pos (vec2 260.0 260.0))]
         [flip-x (state-get 'facing-left #f)]
         [tile-size 64.0]
         [ox 120.0]
         [oy 120.0])

    ;; Render Tilemap using sprite-sheet-rect + draw-texture-ex
    (when (texture? tileset)
      (let row-loop ([rows TILEMAP] [r 0])
        (when (not (null? rows))
          (let col-loop ([cols (car rows)] [c 0])
            (when (not (null? cols))
              (let ([tile-id (car cols)]
                    [x (+ ox (* c tile-size))]
                    [y (+ oy (* r tile-size))])
                (draw-texture-ex tileset x y WHITE
                                 (vec2 tile-size tile-size)
                                 (sprite-sheet-rect tile-id 0 4 4)
                                 0.0 #f #f #f))
              (col-loop (cdr cols) (+ c 1))))
          (row-loop (cdr rows) (+ r 1))))

      ;; Preview raw tileset texture in top-right corner with draw-texture
      (draw-texture tileset 1080 30 WHITE)
      (draw-text (string-append "tileset: "
                                (number->string (texture-width tileset)) "x"
                                (number->string (texture-height tileset))
                                " size=" (number->string (vec2-x (texture-size tileset))) "x"
                                (number->string (vec2-y (texture-size tileset))))
                 940 65 16 LIGHTGRAY))

    ;; Render animated hero sprite with bobbing, flip-x, and pivot rotation
    (when (texture? hero)
      (let ([bob (* 4.0 (sin (* t 8.0)))]
            [tilt (* 0.12 (sin (* t 6.0)))])
        (draw-texture-ex hero
                         (vec2-x p) (+ (vec2-y p) bob) WHITE
                         (vec2 52 52) #f tilt flip-x #f
                         (vec2 (+ (vec2-x p) 26) (+ (vec2-y p) 26)))))

    (draw-text "4. 2D Sprites, Atlas Cropping & Tilemap" 24 36 26 WHITE)
    (draw-text (string-append "WASD: move hero | F: toggle filter ("
                              (if (state-get 'pixel-filter #t) "nearest" "linear") ")")
               24 68 18 LIGHTGRAY)
    (draw-fps)))
