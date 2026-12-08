;; examples/2d_particles_and_easing/main.scm
;; Seeded RNG Particle Emitter & Easing Curve Laboratory
;; Run with: cargo run -- examples/2d_particles_and_easing

(require-builtin macroquad)
(require "scheme3d/prelude")

(define PALETTE (list GOLD ORANGE PINK SKYBLUE LIME VIOLET YELLOW))

(define (spawn-particle origin)
  (let* ([angle (rand-range 0.0 TAU)]
         [speed (rand-range 60.0 260.0)]
         [vx (* (cos angle) speed)]
         [vy (* (sin angle) speed)]
         [life (rand-range 0.6 1.6)]
         [radius (rand-range 3.0 9.0)]
         [hollow (rand-bool 0.35)]
         [col-idx (rand-int 0 (length PALETTE))])
    (list (vec2-x origin) (vec2-y origin) vx vy life life radius hollow col-idx)))

(define (spawn-burst origin n acc)
  (if (<= n 0)
      acc
      (spawn-burst origin (- n 1) (cons (spawn-particle origin) acc))))

(define (step-particles pts dt)
  (let loop ([rest pts] [out '()])
    (if (null? rest)
        out
        (let* ([p (car rest)]
               [x (list-ref p 0)]
               [y (list-ref p 1)]
               [vx (list-ref p 2)]
               [vy (+ (list-ref p 3) (* 220.0 dt))]
               [life (- (list-ref p 4) dt)]
               [max-life (list-ref p 5)]
               [r (list-ref p 6)]
               [hollow (list-ref p 7)]
               [cidx (list-ref p 8)])
          (if (> life 0.0)
              (loop (cdr rest)
                    (cons (list (+ x (* vx dt)) (+ y (* vy dt)) vx vy life max-life r hollow cidx)
                          out))
              (loop (cdr rest) out))))))

(define (init)
  (rand-seed! 777)
  (state-set! 'time 0.0)
  (state-set! 'particles (spawn-burst (vec2 360 360) 24 '()))
  (state-set! 'sample-tag (rand-choose '("alpha" "beta" "gamma" "delta"))))

(define (update dt)
  (let* ([t (+ (state-get 'time 0.0) dt)]
         [pts (step-particles (state-get 'particles '()) dt)]
         [pts2 (if (is-mouse-button-down? 'left)
                   (spawn-burst (mouse-position) 4 pts)
                   pts)])
    (when (is-key-pressed? 'space)
      (state-set! 'sample-tag (rand-choose '("alpha" "beta" "gamma" "delta")))
      (state-set! 'particles (spawn-burst (vec2 360 360) 32 pts2)))
    (when (not (is-key-pressed? 'space))
      (state-set! 'particles pts2))
    (state-set! 'time t)))

(define (draw)
  (clear-background (rgba8 14 17 26 255))
  (let* ([t (state-get 'time 0.0)]
         [phase (- (* t 0.5) (floor (* t 0.5)))]
         [pts (state-get 'particles '())])

    ;; Draw live particles
    (for-each
     (lambda (p)
       (let* ([x (list-ref p 0)]
              [y (list-ref p 1)]
              [life (list-ref p 4)]
              [max-life (list-ref p 5)]
              [alpha (clamp (/ life max-life) 0.0 1.0)]
              [r (* (list-ref p 6) (+ 0.3 (* 0.7 alpha)))]
              [hollow (list-ref p 7)]
              [col (color-with-alpha (list-ref PALETTE (list-ref p 8)) alpha)])
         (if hollow
             (draw-circle-lines x y r 2.0 col)
             (draw-circle x y r col))))
     pts)

    ;; Right-side Easing Curves comparison tracks
    (draw-rounded-rectangle 720 120 520 500 14 8 (rgba8 22 27 40 225))
    (draw-rounded-rectangle-lines 720 120 520 500 14 2.0 8 SKYBLUE)
    (draw-text "Easing Curves (t in [0, 1])" 750 160 22 WHITE)

    (let ([tracks (list (list "linear (lerp)" phase SKYBLUE 220)
                        (list "smoothstep" (smoothstep 0.0 1.0 phase) LIME 300)
                        (list "ease-in-quad" (ease-in-quad phase) GOLD 380)
                        (list "ease-out-quad" (ease-out-quad phase) ORANGE 460)
                        (list "ease-in-out-cubic" (ease-in-out-cubic phase) MAGENTA 540))])
      (for-each
       (lambda (tr)
         (let* ([label (list-ref tr 0)]
                [e (list-ref tr 1)]
                [col (list-ref tr 2)]
                [y (list-ref tr 3)]
                [x (lerp 760.0 1190.0 e)])
           (draw-text label 760 (- y 18) 16 LIGHTGRAY)
           (draw-line 760 y 1190 y 3.0 DARKGRAY)
           (draw-circle x y 12.0 col)))
       tracks))

    (draw-text "8. Random Particle Emitter & Easing Curve Lab" 24 36 26 WHITE)
    (draw-text (string-append "Hold Left-Click: emit particles | SPACE: burst | rand-choose="
                              (state-get 'sample-tag "alpha")
                              " | rand-f32=" (number->string (/ (round (* 100 (rand-f32))) 100.0)))
               24 68 17 LIGHTGRAY)
    (draw-fps)))
