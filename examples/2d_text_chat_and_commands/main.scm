;; examples/2d_text_chat_and_commands/main.scm
;; Interactive 2D Chat & Slash-Command Console using `on-text-input` callback + `console-log`
;; Run desktop: cargo run -- examples/2d_text_chat_and_commands
;; Run web:     ./scheme_3d_serve examples/2d_text_chat_and_commands

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (str-prefix? s pre)
  (let ([sl (string-length s)]
        [pl (string-length pre)])
    (and (>= sl pl) (equal? (substring s 0 pl) pre))))

(define (take-last lst n)
  (let ([len (length lst)])
    (if (<= len n)
        lst
        (list-tail lst (- len n)))))

(define (push-log! tag msg)
  (let ([logs (state-get 'logs '())])
    (state-set! 'logs (take-last (append logs (list (list tag msg))) 12))
    (console-log (string-append "[" tag "] " msg))))

(define (spawn-orb!)
  (let* ([orbs (state-get 'orbs '())]
         [x (rand-range 120.0 1160.0)]
         [y (rand-range 140.0 540.0)]
         [r (rand-range 18.0 42.0)]
         [vx (rand-range -90.0 90.0)]
         [vy (rand-range -70.0 70.0)]
         [palette (list SKYBLUE GOLD LIME MAGENTA ORANGE PINK)]
         [idx (rand-int 0 (- (length palette) 1))])
    (state-set! 'orbs (append orbs (list (list x y r vx vy idx))))))

(define (init)
  (rand-seed! 2026)
  (state-set! 'accent 'cyan)
  (state-set! 'draft "")
  (state-set! 'orbs '())
  (state-set! 'logs
              (list (list "sys" "Welcome! Press T or Enter to open text input bar.")
                    (list "sys" "Commands: /spawn, /color gold|lime|cyan|pink, /clear, /help")))
  (spawn-orb!)
  (spawn-orb!)
  (console-log "[2d_text_chat_and_commands] Ready!"))

(define (on-reload)
  (push-log! "sys" "Hot-reloaded while preserving chat history & orbs!"))

(define (handle-command cmd)
  (cond
    [(equal? cmd "/spawn")
     (spawn-orb!)
     (push-log! "cmd" "Spawned a new floating orb.")]
    [(equal? cmd "/clear")
     (state-set! 'logs '())
     (state-set! 'orbs '())
     (push-log! "cmd" "Cleared chat history and orbs.")]
    [(equal? cmd "/color gold")
     (state-set! 'accent 'gold)
     (push-log! "cmd" "Accent color -> GOLD")]
    [(equal? cmd "/color lime")
     (state-set! 'accent 'lime)
     (push-log! "cmd" "Accent color -> LIME")]
    [(equal? cmd "/color pink")
     (state-set! 'accent 'pink)
     (push-log! "cmd" "Accent color -> PINK")]
    [(equal? cmd "/color cyan")
     (state-set! 'accent 'cyan)
     (push-log! "cmd" "Accent color -> CYAN")]
    [(equal? cmd "/help")
     (push-log! "help" "/spawn | /clear | /color gold|lime|cyan|pink | or any chat text")]
    [else
     (push-log! "warn" (string-append "Unknown command: " cmd " (try /help)"))]))

(define (on-text-input kind text)
  (cond
    [(equal? kind 'change)
     (state-set! 'draft text)]
    [(equal? kind 'submit)
     (state-set! 'draft "")
     (when (> (string-length text) 0)
       (if (str-prefix? text "/")
           (handle-command text)
           (push-log! "chat" text)))]
    [(equal? kind 'cancel)
     (state-set! 'draft "")
     (console-log "[chat] input cancelled")]))

(define (update dt)
  ;; Update bouncing background orbs
  (let* ([w (screen-width)]
         [h (screen-height)]
         [orbs (state-get 'orbs '())]
         [next (map (lambda (o)
                      (let* ([x (+ (list-ref o 0) (* (list-ref o 3) dt))]
                             [y (+ (list-ref o 1) (* (list-ref o 4) dt))]
                             [r (list-ref o 2)]
                             [vx (list-ref o 3)]
                             [vy (list-ref o 4)]
                             [c (list-ref o 5)]
                             [nvx (if (or (< x r) (> x (- w r))) (- vx) vx)]
                             [nvy (if (or (< y (+ 80.0 r)) (> y (- h r 80.0))) (- vy) vy)])
                        (list (clamp x r (- w r))
                              (clamp y (+ 80.0 r) (- h r 80.0))
                              r nvx nvy c)))
                    orbs)])
    (state-set! 'orbs next))

  ;; Only process hotkeys when text input bar is closed
  (when (not (text-input-active?))
    (when (or (is-key-pressed? 't) (is-key-pressed? 'enter))
      (text-input-open! "Type chat message or /help (Chinese IME supported in browser)..." ""))
    (when (is-key-pressed? 'space)
      (spawn-orb!))))

(define (accent-color)
  (let ([a (state-get 'accent 'cyan)])
    (cond
      [(equal? a 'gold) GOLD]
      [(equal? a 'lime) LIME]
      [(equal? a 'pink) PINK]
      [else SKYBLUE])))

(define (orb-color idx)
  (let ([palette (list SKYBLUE GOLD LIME MAGENTA ORANGE PINK)])
    (list-ref palette (modulo idx (length palette)))))

(define (draw)
  (clear-background (rgba8 13 17 26 255))
  (let ([accent (accent-color)]
        [orbs (state-get 'orbs '())]
        [logs (state-get 'logs '())])
    ;; Background animated orbs
    (for-each
      (lambda (o)
        (let ([col (orb-color (list-ref o 5))])
          (draw-circle (list-ref o 0) (list-ref o 1) (list-ref o 2) (color-with-alpha col 0.35))
          (draw-circle-lines (list-ref o 0) (list-ref o 1) (list-ref o 2) 2.0 col)))
      orbs)

    ;; Header
    (draw-text "2D Text Chat & Command Console (on-text-input callback)" 24 38 26 accent)
    (draw-text "Press T / Enter: Open Input Bar  |  Space: Spawn Orb  |  Commands: /spawn /color /clear /help"
               24 66 16 LIGHTGRAY)

    ;; Chat log panel
    (draw-rounded-rectangle 24 92 780 460 12 8 (rgba8 16 22 34 220))
    (draw-rounded-rectangle-lines 24 92 780 460 12 2.0 8 accent)
    (let loop ([items logs] [y 128.0])
      (when (not (null? items))
        (let* ([entry (car items)]
               [tag (car entry)]
               [msg (cadr entry)]
               [col (cond
                      [(equal? tag "cmd") LIME]
                      [(equal? tag "warn") ORANGE]
                      [(equal? tag "help") GOLD]
                      [(equal? tag "sys") LIGHTGRAY]
                      [else WHITE])])
          (draw-text (string-append "[" tag "] " msg) 42 y 19 col)
          (loop (cdr items) (+ y 34.0)))))

    ;; Live draft status box
    (draw-rounded-rectangle 24 568 780 48 8 6 (rgba8 22 30 46 230))
    (draw-rounded-rectangle-lines 24 568 780 48 8 1.5 6 (if (text-input-active?) LIME GRAY))
    (draw-text (if (text-input-active?)
                   (string-append "Typing draft: " (state-get 'draft ""))
                   "Input bar closed — press T or Enter to type")
               40 598 18 (if (text-input-active?) YELLOW LIGHTGRAY))
    (draw-fps)))
