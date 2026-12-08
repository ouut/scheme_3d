;; examples/3d_procedural_city/main.scm
;; Seeded Procedural 3D Neon City with Textured Skyscrapers & Orbiting Sky-Traffic
;; Run with: cargo run -- examples/3d_procedural_city

(require-builtin macroquad)
(require "scheme3d/prelude")

(define BUILDING_TINTS (list SKYBLUE VIOLET ORANGE PINK LIME GOLD))

(define (make-window-tex)
  (let ([tex (texture-from-rgba
              4 4
              '(25 32 52 255    255 230 140 255  25 32 52 255    255 230 140 255
                25 32 52 255    25 32 52 255     25 32 52 255    25 32 52 255
                25 32 52 255    130 220 255 255  25 32 52 255    255 230 140 255
                25 32 52 255    25 32 52 255     25 32 52 255    25 32 52 255))])
    (texture-set-filter! tex 'nearest)
    tex))

(define (generate-city seed)
  (rand-seed! seed)
  (let row-loop ([gz -2] [acc '()])
    (if (> gz 2)
        acc
        (let col-loop ([gx -2] [racc acc])
          (if (> gx 2)
              (row-loop (+ gz 1) racc)
              (if (and (= gx 0) (= gz 0))
                  (col-loop (+ gx 1) racc)
                  (let ([h (rand-range 1.4 6.5)]
                        [w (rand-range 0.9 1.5)]
                        [cidx (rand-int 0 (length BUILDING_TINTS))])
                    (col-loop (+ gx 1)
                              (cons (list (* gx 2.6) (* gz 2.6) w h cidx) racc)))))))))

(define (init)
  (state-set! 'seed 1024)
  (state-set! 'time 0.0)
  (state-set! 'win-tex (make-window-tex))
  (state-set! 'buildings (generate-city 1024)))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt))
  (when (is-key-pressed? 'space)
    (let ([next-seed (+ 1 (state-get 'seed 1024))])
      (state-set! 'seed next-seed)
      (state-set! 'buildings (generate-city next-seed)))))

(define (draw)
  (clear-background (rgba8 8 10 18 255))
  (let* ([t (state-get 'time 0.0)]
         [tex (state-get 'win-tex #f)]
         [cam (make-camera-3d (vec3 (* 14.5 (cos (* t 0.22))) 8.5 (* 14.5 (sin (* t 0.22))))
                              (vec3 0.0 2.0 0.0)
                              (vec3 0.0 1.0 0.0)
                              (deg->rad 46.0))])

    (with-camera-3d
     cam
     (lambda ()
       (draw-grid 24 1.0 (rgba8 45 90 140 200) (rgba8 24 34 52 200))

       ;; Central spire
       (draw-cone (vec3 0.0 0.0 0.0) 1.0 5.8 8 SKYBLUE)
       (draw-cone-wires (vec3 0.0 0.0 0.0) 1.04 5.84 8 WHITE)

       ;; Procedural skyscrapers
       (for-each
        (lambda (b)
          (let* ([x (list-ref b 0)]
                 [z (list-ref b 1)]
                 [w (list-ref b 2)]
                 [h (list-ref b 3)]
                 [col (list-ref BUILDING_TINTS (list-ref b 4))]
                 [center (vec3 x (* h 0.5) z)]
                 [size (vec3 w h w)])
            (draw-cube-textured center size tex (color-with-alpha col 0.92))
            (draw-cube-wires center (vec3 (+ w 0.03) (+ h 0.03) (+ w 0.03))
                             (color-with-alpha col 0.6))))
        (state-get 'buildings '()))

       ;; Orbiting neon sky-traffic rings
       (draw-sphere (vec3 (* 4.2 (cos (* t 1.4))) 4.2 (* 4.2 (sin (* t 1.4)))) 0.22 YELLOW)
       (draw-sphere (vec3 (* 6.8 (cos (* t -0.9))) 3.0 (* 6.8 (sin (* t -0.9)))) 0.22 MAGENTA)))

    (draw-text "3D-10. Seeded Procedural 3D Neon City" 24 36 24 WHITE)
    (draw-text (string-append "Press SPACE to regenerate city with a new random seed | seed="
                              (number->string (state-get 'seed 1024)))
               24 68 18 SKYBLUE)
    (draw-fps)))
