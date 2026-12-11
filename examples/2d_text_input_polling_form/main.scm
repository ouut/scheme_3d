;; examples/2d_text_input_polling_form/main.scm
;; Multi-Field 2D Profile Form using `poll-text-events` polling mode (no `on-text-input` callback)
;; Demonstrates clicking UI fields to edit via `text-input-open!` with initial values & live preview.

(require-builtin macroquad)
(require "scheme3d/prelude")

(define FIELD_RECTS
  (list (list 'name   "Player Name"     (rect 40 130 560 76))
        (list 'title  "Banner Title"    (rect 40 230 560 76))
        (list 'motto  "Status Motto"    (rect 40 330 560 76))))

(define (init)
  (state-set! 'name "SchemeHero")
  (state-set! 'title "Dungeon Explorer")
  (state-set! 'motto "Hot-reload everything!")
  (state-set! 'editing #f)
  (state-set! 'backup "")
  (state-set! 'status "Click any field card (or press 1 / 2 / 3) to edit"))

(define (start-edit! field-key label)
  (let ([cur (state-get field-key "")])
    (state-set! 'editing field-key)
    (state-set! 'backup cur)
    (state-set! 'status (string-append "Editing: " label))
    (text-input-open! (string-append "Edit " label "...") cur)))

(define (update _dt)
  ;; Poll text input events directly in (update dt) without defining (on-text-input)
  (for-each
    (lambda (ev)
      (let ([kind (car ev)]
            [text (cadr ev)]
            [field (state-get 'editing #f)])
        (when field
          (cond
            [(equal? kind 'change)
             (state-set! field text)]
            [(equal? kind 'submit)
             (state-set! field text)
             (state-set! 'editing #f)
             (state-set! 'status (string-append "Saved " (symbol->string field) " = " text))
             (console-log (string-append "[form] saved " (symbol->string field) ": " text))]
            [(equal? kind 'cancel)
             (state-set! field (state-get 'backup ""))
             (state-set! 'editing #f)
             (state-set! 'status "Edit cancelled (restored previous value)")]))))
    (poll-text-events))

  ;; Click or hotkey field selection when input bar is inactive
  (when (not (text-input-active?))
    (when (is-mouse-button-pressed? 'left)
      (let ([m (mouse-position)])
        (for-each
          (lambda (f)
            (when (point-in-rect? m (list-ref f 2))
              (start-edit! (list-ref f 0) (list-ref f 1))))
          FIELD_RECTS)))
    (when (is-key-pressed? 'key1) (start-edit! 'name "Player Name"))
    (when (is-key-pressed? 'key2) (start-edit! 'title "Banner Title"))
    (when (is-key-pressed? 'key3) (start-edit! 'motto "Status Motto"))))

(define (draw)
  (clear-background (rgba8 16 20 30 255))
  (let ([editing (state-get 'editing #f)]
        [m (mouse-position)])
    (draw-text "2D Multi-Field Form (poll-text-events polling mode)" 40 44 26 SKYBLUE)
    (draw-text "Click a card or press 1 / 2 / 3 to edit with initial text. Esc restores old value."
               40 76 17 LIGHTGRAY)

    ;; Editable field cards
    (for-each
      (lambda (f)
        (let* ([key (list-ref f 0)]
               [label (list-ref f 1)]
               [r (list-ref f 2)]
               [x (rect-x r)]
               [y (rect-y r)]
               [w (rect-w r)]
               [h (rect-h r)]
               [active (equal? editing key)]
               [hovered (point-in-rect? m r)]
               [border (cond [active LIME] [hovered SKYBLUE] [else GRAY])])
          (draw-rounded-rectangle x y w h 10 6 (rgba8 24 31 46 235))
          (draw-rounded-rectangle-lines x y w h 10 (if active 2.5 1.5) 6 border)
          (draw-text label (+ x 16) (+ y 24) 16 LIGHTGRAY)
          (draw-text (state-get key "") (+ x 16) (+ y 54) 22 (if active YELLOW WHITE))))
      FIELD_RECTS)

    ;; Live preview card on the right
    (draw-rounded-rectangle 650 130 570 276 14 8 (rgba8 22 28 44 240))
    (draw-rounded-rectangle-lines 650 130 570 276 14 2.0 8 GOLD)
    (draw-text "LIVE PROFILE CARD PREVIEW" 680 168 16 GOLD)
    (draw-circle 720 245 34 SKYBLUE)
    (draw-text (state-get 'name "") 774 238 28 WHITE)
    (draw-text (state-get 'title "") 774 268 18 SKYBLUE)
    (draw-line 680 305 1190 305 1.5 (rgba8 80 95 120 180))
    (draw-text (string-append "\"" (state-get 'motto "") "\"") 680 350 20 LIME)

    ;; Status footer
    (draw-text (string-append "Status: " (state-get 'status "")) 40 460 18 ORANGE)
    (draw-text (string-append "text-input-active?: " (if (text-input-active?) "#t" "#f")
                              "   |   text-input-value: \"" (text-input-value) "\"")
               40 492 16 LIGHTGRAY)
    (draw-fps)))
