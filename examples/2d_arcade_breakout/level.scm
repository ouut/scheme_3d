;; examples/2d_arcade_breakout/level.scm
;; Level generator & brick colors for 2D Breakout

(require-builtin macroquad)

(provide make-breakout-bricks
         brick-color-for-row)

(define ROW_COLORS (list RED ORANGE GOLD LIME SKYBLUE))

(define (brick-color-for-row row)
  (list-ref ROW_COLORS (modulo row (length ROW_COLORS))))

;; Returns list of bricks: (list x y w h row)
(define (make-breakout-bricks cols rows)
  (let ([bw 96.0]
        [bh 28.0]
        [gap 10.0]
        [ox 106.0]
        [oy 100.0])
    (let row-loop ([r 0] [acc '()])
      (if (>= r rows)
          acc
          (let col-loop ([c 0] [row-acc acc])
            (if (>= c cols)
                (row-loop (+ r 1) row-acc)
                (let ([x (+ ox (* c (+ bw gap)))]
                      [y (+ oy (* r (+ bh gap)))])
                  (col-loop (+ c 1) (cons (list x y bw bh r) row-acc)))))))))
