;; examples/2d_input_text_and_window/main.scm
;; Keyboard/Mouse Monitor, Live Text Input, Extended Text Layout, Window & Audio Diagnostics
;; Run with: cargo run -- examples/2d_input_text_and_window

(require-builtin macroquad)

(define (init)
  (state-set! 'typed "Type here: ")
  (state-set! 'last-key "none")
  (state-set! 'clicks 0)
  (state-set! 'cursor-hidden #f)
  (state-set! 'temp-note "press X to remove me via state-remove!")
  (state-set! 'submitted "(press T to open text input bar)"))

(define (on-text-input kind text)
  (cond
    [(equal? kind 'submit)
     (state-set! 'submitted text)
     (console-log (string-append "[text-input submit] " text))]
    [(equal? kind 'change)
     (state-set! 'typed text)]
    [(equal? kind 'cancel)
     (console-log "[text-input cancel]")]))

(define (update _dt)
  (when (not (text-input-active?))
    (let ([lk (get-last-key-pressed)])
      (when lk
        (state-set! 'last-key (symbol->string lk))))

    (let ([ch (get-char-pressed)])
      (when (and ch (char? ch) (>= (char->integer ch) 32))
        (state-set! 'typed (string-append (state-get 'typed "") (list->string (list ch))))))

    (when (is-key-pressed? 'backspace)
      (let ([s (state-get 'typed "")])
        (when (> (string-length s) 0)
          (state-set! 'typed (substring s 0 (- (string-length s) 1))))))

    (when (is-key-pressed? 't)
      (text-input-open! "Type message (supports Chinese IME in browser)..." ""))

    (when (is-key-released? 'x)
      (state-remove! 'temp-note))

    (when (is-key-pressed? 'h)
      (let ([next (not (state-get 'cursor-hidden #f))])
        (state-set! 'cursor-hidden next)
        (show-mouse (not next))))

    (when (is-key-pressed? 'f11)
      (set-fullscreen #t)))

  (when (is-mouse-button-pressed? 'left)
    (state-set! 'clicks (+ 1 (state-get 'clicks 0)))))

(define (draw)
  (clear-background (rgba8 16 19 28 255))
  (let* ([m (mouse-position)]
         [ml (mouse-position-local)]
         [typed (state-get 'typed "")]
         [dims (measure-text typed 24)]
         [dims-ex (measure-text-ex "Rotated Text-Ex" #f 22 1.0)]
         [note (state-try-get 'temp-note)]
         [any-key (is-any-key-down?)])

    (draw-text "9. Input, Text Layout, Window, Audio & PersistStore Monitor" 24 36 24 WHITE)

    ;; Live typing box using measure-text
    (draw-rounded-rectangle 24 72 780 62 10 6 (rgba8 26 32 48 230))
    (draw-rounded-rectangle-lines 24 72 780 62 10 2.0 6 (if any-key LIME SKYBLUE))
    (draw-text typed 40 110 24 YELLOW)
    (draw-text (string-append "measured width=" (number->string (round (car dims))))
               610 110 16 LIGHTGRAY)

    ;; Extended rotated text & multiline text
    (draw-text-ex "draw-text-ex (scaled & rotated)" 860 170 #f 22 1.15 -0.18 GOLD)
    (draw-multiline-text
     "draw-multiline-text:\nLine 1: Press keys to see live symbols\nLine 2: Press H to toggle cursor\nLine 3: Press X to test state-remove!"
     24 185 20 1.25 WHITE)
    (draw-multiline-text-ex
     (string-append "draw-multiline-text-ex:\nmeasure-text-ex width="
                    (number->string (round (car dims-ex)))
                    "\ntemp-note=" (if note note "(removed)"))
     24 335 #f 20 1.25 SKYBLUE)

    ;; Diagnostics panel covering window/time/mouse/audio APIs
    (draw-rounded-rectangle 24 450 1230 240 12 6 (rgba8 20 26 38 225))
    (draw-rounded-rectangle-lines 24 450 1230 240 12 1.5 6 GRAY)
    (draw-text (string-append "Window: "
                              (number->string (round (screen-width))) "x"
                              (number->string (round (screen-height)))
                              "  dpi=" (number->string (screen-dpi-scale))
                              "  fps=" (number->string (get-fps))
                              "  dt=" (number->string (/ (round (* 10000 (get-frame-time))) 10000.0))
                              "  time=" (number->string (/ (round (* 10 (get-time))) 10.0)) "s"
                              "  quit-req=" (if (is-quit-requested?) "true" "false"))
               44 495 18 WHITE)
    (draw-text (string-append "Input: last-key=" (state-get 'last-key "none")
                              "  any-key-down=" (if any-key "true" "false")
                              "  clicks=" (number->string (state-get 'clicks 0))
                              "  mouse-released=" (if (is-mouse-button-released? 'left) "yes" "no"))
               44 535 18 LIME)
    (draw-text (string-append "Mouse: screen=("
                              (number->string (round (vec2-x m))) ","
                              (number->string (round (vec2-y m)))
                              ")  local=("
                              (number->string (/ (round (* 100 (vec2-x ml))) 100.0)) ","
                              (number->string (/ (round (* 100 (vec2-y ml))) 100.0)) ")")
               44 575 18 GOLD)
    (draw-text (string-append "Audio feature enabled: "
                              (if (audio-enabled?) "YES (--features audio)" "NO (rebuild with --features audio)"))
               44 615 18 ORANGE)
    (draw-text (string-append "Text Input Bar (press T): " (state-get 'submitted ""))
               44 655 18 SKYBLUE)
    (draw-fps)))
