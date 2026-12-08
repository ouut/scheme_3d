;; examples/2d_arcade_breakout/main.scm
;; Multi-file 2D Arcade Breakout Mini-Game with Hot-Reload Persistent Score
;; Run with: cargo run -- examples/2d_arcade_breakout

(require-builtin macroquad)
(require "scheme3d/prelude")
(require "level.scm")

(define PADDLE_W 140.0)
(define PADDLE_H 18.0)
(define BALL_R 10.0)

(define (reset-game!)
  (state-set! 'paddle-x 570.0)
  (state-set! 'ball-pos (vec2 640.0 520.0))
  (state-set! 'ball-vel (vec2 260.0 -310.0))
  (state-set! 'bricks (make-breakout-bricks 10 5))
  (state-set! 'score 0)
  (state-set! 'shake 0.0))

(define (init)
  (reset-game!))

(define (on-reload)
  (displayln "[2d_arcade_breakout] Hot-reloaded without losing score or bricks!"))

(define (collide-bricks ball-pos bricks)
  (let loop ([rest bricks] [kept '()] [hit #f])
    (if (null? rest)
        (list kept hit)
        (let* ([b (car rest)]
               [br (rect (list-ref b 0) (list-ref b 1) (list-ref b 2) (list-ref b 3))])
          (if (and (not hit) (circle-rect-overlaps? ball-pos BALL_R br))
              (loop (cdr rest) kept #t)
              (loop (cdr rest) (cons b kept) hit))))))

(define (update dt)
  (when (is-key-pressed? 'r)
    (reset-game!))

  (let* ([w (screen-width)]
         [h (screen-height)]
         [px (state-get 'paddle-x 570.0)]
         [speed (* 540.0 dt)]
         [dx (+ (if (or (is-key-down? 'd) (is-key-down? 'right)) speed 0.0)
                (if (or (is-key-down? 'a) (is-key-down? 'left)) (- speed) 0.0))]
         [new-px (clamp (+ px dx) 20.0 (- w PADDLE_W 20.0))]
         [paddle-rect (rect new-px (- h 58.0) PADDLE_W PADDLE_H)]
         [bp (state-get 'ball-pos (vec2 640.0 520.0))]
         [bv (state-get 'ball-vel (vec2 260.0 -310.0))]
         [nx (+ (vec2-x bp) (* (vec2-x bv) dt))]
         [ny (+ (vec2-y bp) (* (vec2-y bv) dt))]
         [vx (if (or (< nx BALL_R) (> nx (- w BALL_R))) (- (vec2-x bv)) (vec2-x bv))]
         [vy (if (< ny (+ 72.0 BALL_R)) (abs (vec2-y bv)) (vec2-y bv))]
         [clamped-pos (vec2 (clamp nx BALL_R (- w BALL_R))
                            (max ny (+ 72.0 BALL_R)))]
         [vy2 (if (and (> vy 0.0) (circle-rect-overlaps? clamped-pos BALL_R paddle-rect))
                  (- (abs vy))
                  vy)]
         [brick-res (collide-bricks clamped-pos (state-get 'bricks '()))]
         [new-bricks (car brick-res)]
         [brick-hit (cadr brick-res)]
         [vy3 (if brick-hit (- vy2) vy2)]
         [shake (max 0.0 (- (state-get 'shake 0.0) (* dt 4.0)))])

    (state-set! 'paddle-x new-px)
    (state-set! 'bricks new-bricks)
    (when brick-hit
      (state-set! 'score (+ 10 (state-get 'score 0)))
      (state-set! 'shake 1.0))
    (when (not brick-hit)
      (state-set! 'shake shake))

    ;; Respawn ball if it falls off bottom or all bricks cleared
    (if (or (> (vec2-y clamped-pos) (+ h 30.0)) (null? new-bricks))
        (begin
          (state-set! 'ball-pos (vec2 (+ new-px (* PADDLE_W 0.5)) (- h 90.0)))
          (state-set! 'ball-vel (vec2 260.0 -310.0))
          (when (null? new-bricks)
            (state-set! 'bricks (make-breakout-bricks 10 5))))
        (begin
          (state-set! 'ball-pos clamped-pos)
          (state-set! 'ball-vel (vec2 vx vy3))))))

(define (draw)
  (clear-background (rgba8 14 16 26 255))
  (let* ([h (screen-height)]
         [px (state-get 'paddle-x 570.0)]
         [bp (state-get 'ball-pos (vec2 640.0 520.0))]
         [shake (* 7.0 (ease-out-quad (state-get 'shake 0.0)))]
         [sx (* shake (rand-range -1.0 1.0))]
         [sy (* shake (rand-range -1.0 1.0))])

    (with-transform
     (lambda ()
       (translate-2d sx sy)
       ;; Bricks
       (for-each
        (lambda (b)
          (let ([x (list-ref b 0)]
                [y (list-ref b 1)]
                [bw (list-ref b 2)]
                [bh (list-ref b 3)]
                [col (brick-color-for-row (list-ref b 4))])
            (draw-rounded-rectangle x y bw bh 6 4 col)
            (draw-rounded-rectangle-lines x y bw bh 6 1.5 4 (color-with-alpha WHITE 0.5))))
        (state-get 'bricks '()))

       ;; Paddle & Ball
       (draw-rounded-rectangle px (- h 58.0) PADDLE_W PADDLE_H 8 5 SKYBLUE)
       (draw-rounded-rectangle-lines px (- h 58.0) PADDLE_W PADDLE_H 8 2.0 5 WHITE)
       (draw-circle (vec2-x bp) (vec2-y bp) BALL_R GOLD)
       (draw-circle-lines (vec2-x bp) (vec2-y bp) (+ BALL_R 2.0) 1.5 WHITE)))

    ;; HUD
    (draw-rectangle 0 0 (screen-width) 64 (rgba8 10 12 20 220))
    (draw-text (string-append "10. 2D Arcade Breakout  |  Score: "
                              (number->string (state-get 'score 0))
                              "  |  Bricks: "
                              (number->string (length (state-get 'bricks '()))))
               24 40 24 WHITE)
    (draw-text "A/D or Arrows: Move  |  R: Reset" 820 40 18 LIGHTGRAY)
    (draw-fps 1180 40)))
