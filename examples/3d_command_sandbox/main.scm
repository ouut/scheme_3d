;; examples/3d_command_sandbox/main.scm
;; Interactive 3D Scene Controlled by Text Commands (`on-text-input` + `console-log` + 3D Primitives & Torus)
;; Press T to open the text input bar and type: cube | sphere | cone | torus | clear | spin fast | spin slow | cam top | cam orbit

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (spawn-3d! shape-sym)
  (let* ([objs (state-get 'objects '())]
         [x (rand-range -5.5 5.5)]
         [z (rand-range -5.5 5.5)]
         [y (rand-range 0.8 2.6)]
         [ci (rand-int 0 5)])
    (state-set! 'objects (append objs (list (list shape-sym x y z ci))))
    (state-set! 'last-msg (string-append "Spawned 3D " (symbol->string shape-sym)))
    (console-log (string-append "[3d_command_sandbox] spawned " (symbol->string shape-sym)))))

(define (init)
  (rand-seed! 3030)
  (state-set! 'yaw 0.6)
  (state-set! 'spin-speed 0.45)
  (state-set! 'cam-mode 'orbit)
  (state-set! 'objects
              (list (list 'cube   -2.0 1.0  0.0 0)
                    (list 'sphere  0.0 1.2  0.0 1)
                    (list 'cone    2.0 1.0  0.0 2)))
  (state-set! 'last-msg "Press T and type: cube | sphere | cone | torus | clear | spin fast | cam top")
  (state-set! 'torus-mesh (make-torus-mesh 0.75 0.25 24 14 GOLD)))

(define (on-reload)
  (when (not (state-has? 'torus-mesh))
    (state-set! 'torus-mesh (make-torus-mesh 0.75 0.25 24 14 GOLD))))

(define (on-text-input kind text)
  (when (equal? kind 'submit)
    (cond
      [(equal? text "cube")      (spawn-3d! 'cube)]
      [(equal? text "sphere")    (spawn-3d! 'sphere)]
      [(equal? text "cone")      (spawn-3d! 'cone)]
      [(equal? text "torus")     (spawn-3d! 'torus)]
      [(equal? text "clear")
       (state-set! 'objects '())
       (state-set! 'last-msg "Cleared all 3D objects")
       (console-log "[3d_command_sandbox] cleared scene")]
      [(equal? text "spin fast")
       (state-set! 'spin-speed 1.6)
       (state-set! 'last-msg "Orbit speed -> FAST")]
      [(equal? text "spin slow")
       (state-set! 'spin-speed 0.25)
       (state-set! 'last-msg "Orbit speed -> SLOW")]
      [(equal? text "cam top")
       (state-set! 'cam-mode 'top)
       (state-set! 'last-msg "Camera -> TOP-DOWN")]
      [(equal? text "cam orbit")
       (state-set! 'cam-mode 'orbit)
       (state-set! 'last-msg "Camera -> ORBIT")]
      [else
       (state-set! 'last-msg (string-append "Unknown command: " text " (try: cube, sphere, cone, torus, clear)"))
       (console-log (string-append "[3d_command_sandbox] unknown: " text))])))

(define (update dt)
  (state-set! 'yaw (+ (state-get 'yaw 0.0) (* dt (state-get 'spin-speed 0.45))))
  (when (not (text-input-active?))
    (when (or (is-key-pressed? 't) (is-key-pressed? 'enter))
      (text-input-open! "3D command: cube | sphere | cone | torus | clear | spin fast | cam top" ""))))

(define (shape-color idx)
  (let ([palette (list SKYBLUE GOLD LIME MAGENTA ORANGE RED)])
    (list-ref palette (modulo idx (length palette)))))

(define (draw)
  (clear-background (rgba8 12 16 24 255))
  (let* ([yaw (state-get 'yaw 0.0)]
         [mode (state-get 'cam-mode 'orbit)]
         [cam-pos (if (equal? mode 'top)
                      (vec3 0.1 16.0 0.1)
                      (vec3 (* 11.5 (cos yaw)) 6.5 (* 11.5 (sin yaw))))]
         [cam (make-camera-3d cam-pos (vec3 0.0 1.0 0.0) (vec3 0.0 1.0 0.0) 45.0)]
         [torus (state-get 'torus-mesh #f)])
    (with-camera-3d cam
      (lambda ()
        (draw-grid 16 1.0 GRAY DARKGRAY)
        (for-each
          (lambda (obj)
            (let* ([kind (list-ref obj 0)]
                   [pos (vec3 (list-ref obj 1) (list-ref obj 2) (list-ref obj 3))]
                   [col (shape-color (list-ref obj 4))])
              (cond
                [(equal? kind 'cube)
                 (draw-cube pos (vec3 1.2 1.2 1.2) col)
                 (draw-cube-wires pos (vec3 1.22 1.22 1.22) WHITE)]
                [(equal? kind 'sphere)
                 (draw-sphere pos 0.75 col)
                 (draw-sphere-wires pos 0.77 WHITE)]
                [(equal? kind 'cone)
                 (draw-cone pos 0.75 1.6 16 col)
                 (draw-cone-wires pos 0.77 1.62 16 WHITE)]
                [(and (equal? kind 'torus) torus)
                 (with-transform-3d
                   (lambda ()
                     (translate-3d (vec3-x pos) (vec3-y pos) (vec3-z pos))
                     (rotate-y yaw)
                     (draw-mesh torus)))])))
          (state-get 'objects '()))))

    (draw-rounded-rectangle 16 14 820 82 10 6 (rgba8 12 16 24 215))
    (draw-rounded-rectangle-lines 16 14 820 82 10 1.5 6 SKYBLUE)
    (draw-text "3D Command Sandbox (on-text-input + console-log)" 30 42 22 SKYBLUE)
    (draw-text (state-get 'last-msg "") 30 72 17 YELLOW)
    (draw-fps)))
