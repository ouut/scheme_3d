;; examples/2d_transforms_and_scissor/main.scm
;; Hierarchical 2D Transform Stack, Scissor Viewport & Vec2 Math Showcase
;; Run with: cargo run -- examples/2d_transforms_and_scissor

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (state-set! 'time 0.0)
  (state-set! 'scissor-on #t))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt))
  (when (is-key-pressed? 'space)
    (state-set! 'scissor-on (not (state-get 'scissor-on #t)))))

(define (draw-solar-system t)
  ;; Root: Sun at center
  (with-transform
   (lambda ()
     (translate-2d 420 380)
     (draw-circle 0 0 38 GOLD)
     (draw-circle-lines 0 0 46 2.0 YELLOW)

     ;; Planet 1 orbiting sun
     (with-transform
      (lambda ()
        (rotate-2d (* t 0.9))
        (translate-2d 150 0)
        (let ([s (+ 0.85 (* 0.2 (sin (* t 3.0))))])
          (scale-2d s s))
        (draw-circle 0 0 18 SKYBLUE)
        ;; Moon orbiting planet 1
        (with-transform
         (lambda ()
           (rotate-2d (* t 3.2))
           (translate-2d 42 0)
           (draw-circle 0 0 7 LIGHTGRAY)
           ;; Query transformed world coordinate of moon
           (let ([world-moon (transform-point-2d (vec2 0 0))])
             (state-set! 'moon-pos world-moon))))))

     ;; Planet 2 with manual push/pop/reset demo
     (push-transform)
     (rotate-2d (* t -0.55))
     (translate-2d 240 0)
     (draw-hexagon 0 0 22 2.5 #t ORANGE (rgba8 210 90 40 220))
     (pop-transform))))

(define (draw)
  (clear-background (rgba8 12 16 26 255))
  (let* ([t (state-get 'time 0.0)]
         [scissor-on (state-get 'scissor-on #t)]
         [a (vec2 880 340)]
         [b (mouse-position)]
         [delta (vec2- b a)]
         [len (vec2-length delta)]
         [len2 (vec2-length-squared delta)]
         [dir (vec2-normalize delta)]
         [mid (vec2-lerp a b 0.5)]
         [dist (vec2-distance a b)]
         [dot-x (vec2-dot dir (vec2 1 0))]
         [angle-deg (rad->deg (deg->rad (* 45.0 (sin t))))])

    ;; Draw solar system optionally clipped inside a scissor viewport
    (draw-rectangle-lines 140 120 560 520 2.0 (if scissor-on LIME DARKGRAY))
    (if scissor-on
        (with-scissor 140 120 560 520 (lambda () (draw-solar-system t)))
        (draw-solar-system t))

    ;; Ensure clean root transform for HUD & math panel
    (reset-transform)

    ;; Right-side Vec2 Math visualizer
    (draw-rounded-rectangle 760 120 480 520 14 8 (rgba8 22 28 42 220))
    (draw-rounded-rectangle-lines 760 120 480 520 14 2.0 8 SKYBLUE)
    (draw-line (vec2-x a) (vec2-y a) (vec2-x b) (vec2-y b) 2.5 YELLOW)
    (draw-circle (vec2-x a) (vec2-y a) 8.0 GREEN)
    (draw-circle (vec2-x mid) (vec2-y mid) 6.0 MAGENTA)
    (let ([tip (vec2+ a (vec2* dir 80.0))])
      (draw-line (vec2-x a) (vec2-y a) (vec2-x tip) (vec2-y tip) 4.0 RED))

    (draw-text "2. 2D Transform Stack, Scissor & Vec2 Math" 24 36 26 WHITE)
    (draw-text "Press SPACE to toggle scissor viewport clipping" 24 68 18 LIGHTGRAY)
    (draw-text (string-append "dist=" (number->string (round dist))
                              " len=" (number->string (round len))
                              " len^2=" (number->string (round len2)))
               785 160 18 WHITE)
    (draw-text (string-append "dot(dir, +X)=" (number->string (/ (round (* dot-x 100)) 100.0))
                              "  angle=" (number->string (round angle-deg)) " deg"
                              "  PI=" (number->string (/ (round (* PI 100)) 100.0))
                              "  TAU=" (number->string (/ (round (* TAU 100)) 100.0)))
               785 190 16 LIGHTGRAY)
    (let ([mp (state-get 'moon-pos (vec2 0 0))])
      (draw-text (string-append "Moon world pos (transform-point-2d): ("
                                (number->string (round (vec2-x mp))) ", "
                                (number->string (round (vec2-y mp))) ")")
                 785 595 16 SKYBLUE))
    (draw-fps)))
