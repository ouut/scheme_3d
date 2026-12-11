;; examples/2d_live_notepad_canvas/main.scm
;; Interactive 2D Sticky-Note Board: click anywhere to place a note and enter its text via text-input-open!
;; Notes persist across hot-reloads via PersistStore.

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (state-set! 'notes
              (list (list 140.0 160.0 "Click anywhere to add a note!" 0)
                    (list 460.0 210.0 "Press C to clear all notes" 1)
                    (list 780.0 175.0 "Supports Chinese IME in browser" 2)))
  (state-set! 'pending-pos #f)
  (state-set! 'color-idx 3))

(define (on-text-input kind text)
  (cond
    [(equal? kind 'submit)
     (let ([pos (state-get 'pending-pos #f)])
       (state-set! 'pending-pos #f)
       (when (and pos (> (string-length text) 0))
         (let* ([idx (state-get 'color-idx 0)]
                [notes (state-get 'notes '())]
                [note (list (car pos) (cadr pos) text idx)])
           (state-set! 'notes (append notes (list note)))
           (state-set! 'color-idx (+ idx 1))
           (console-log (string-append "[notepad] added note: " text)))))]
    [(equal? kind 'cancel)
     (state-set! 'pending-pos #f)]))

(define (update _dt)
  (when (not (text-input-active?))
    (when (is-mouse-button-pressed? 'left)
      (let ([m (mouse-position)])
        (when (> (vec2-y m) 84.0)
          (state-set! 'pending-pos (list (vec2-x m) (vec2-y m)))
          (text-input-open! "Write sticky note text..." ""))))
    (when (is-key-pressed? 'c)
      (state-set! 'notes '())
      (console-log "[notepad] cleared all notes"))))

(define (note-bg idx)
  (let ([colors (list (rgba8 250 228 130 245)
                      (rgba8 160 225 250 245)
                      (rgba8 182 242 178 245)
                      (rgba8 252 195 215 245))])
    (list-ref colors (modulo idx (length colors)))))

(define (draw)
  (clear-background (rgba8 20 24 34 255))
  ;; Subtle dot grid
  (let loop-x ([x 40.0])
    (when (< x (screen-width))
      (let loop-y ([y 100.0])
        (when (< y (screen-height))
          (draw-circle x y 1.5 (rgba8 70 82 105 120))
          (loop-y (+ y 40.0))))
      (loop-x (+ x 40.0))))

  (draw-text "2D Live Sticky-Note Canvas (Click anywhere + Text Input Bar)" 24 38 24 GOLD)
  (draw-text "Left Click: Place Note & Open Input Bar  |  C: Clear Notes  |  State persists across hot-reload"
             24 66 16 LIGHTGRAY)

  ;; Render all sticky notes
  (for-each
    (lambda (n)
      (let* ([x (list-ref n 0)]
             [y (list-ref n 1)]
             [txt (list-ref n 2)]
             [ci (list-ref n 3)]
             [w (max 210.0 (+ 36.0 (car (measure-text txt 18))))]
             [h 74.0])
        (draw-rounded-rectangle (+ x 4.0) (+ y 6.0) w h 10 6 (rgba8 0 0 0 90))
        (draw-rounded-rectangle x y w h 10 6 (note-bg ci))
        (draw-rounded-rectangle-lines x y w h 10 1.5 6 (rgba8 30 35 45 140))
        (draw-text txt (+ x 16.0) (+ y 44.0) 18 BLACK)))
    (state-get 'notes '()))

  ;; Pending placement marker
  (let ([p (state-get 'pending-pos #f)])
    (when p
      (draw-circle-lines (car p) (cadr p) 14.0 2.5 LIME)
      (draw-text "Typing note here..." (+ (car p) 18.0) (+ (cadr p) 6.0) 16 LIME)))

  (draw-fps))
