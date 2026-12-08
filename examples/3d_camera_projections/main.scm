;; examples/3d_camera_projections/main.scm
;; Interactive Perspective vs Orthographic 3D Camera & Full Camera3D Inspector
;; Run with: cargo run -- examples/3d_camera_projections

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (let ([cam (camera-3d-default)])
    (camera-3d-set-position! cam (vec3 8.0 7.0 8.0))
    (camera-3d-set-target! cam (vec3 0.0 1.0 0.0))
    (camera-3d-set-up! cam (vec3 0.0 1.0 0.0))
    (camera-3d-set-fovy! cam (deg->rad 45.0))
    (camera-3d-set-aspect! cam #f)
    (camera-3d-set-projection! cam 'perspective)
    (camera-3d-set-clip! cam 0.1 200.0)
    (state-set! 'cam cam)
    (state-set! 'time 0.0)))

(define (update dt)
  (let* ([t (+ (state-get 'time 0.0) dt)]
         [cam (state-get 'cam (camera-3d-default))]
         [proj (camera-3d-projection cam)])
    (state-set! 'time t)

    ;; Press P to toggle between Perspective and Orthographic isometric view
    (when (is-key-pressed? 'p)
      (if (equal? proj 'perspective)
          (begin
            (camera-3d-set-projection! cam 'orthographic)
            (camera-3d-set-fovy! cam 12.0))
          (begin
            (camera-3d-set-projection! cam 'perspective)
            (camera-3d-set-fovy! cam (deg->rad 45.0)))))

    ;; Adjust FOV / Ortho scale with Up/Down
    (when (is-key-down? 'up)
      (camera-3d-set-fovy! cam (+ (camera-3d-fovy cam) (* dt (if (equal? proj 'perspective) 0.6 6.0)))))
    (when (is-key-down? 'down)
      (camera-3d-set-fovy! cam (max 0.25 (- (camera-3d-fovy cam) (* dt (if (equal? proj 'perspective) 0.6 6.0))))))

    (camera-3d-set-position! cam (vec3 (* 9.5 (cos (* t 0.35))) 6.5 (* 9.5 (sin (* t 0.35)))))
    (state-set! 'cam cam)))

(define (draw)
  (clear-background (rgba8 16 20 30 255))
  (let ([cam (state-get 'cam (camera-3d-default))])
    (set-camera-3d cam)
    (draw-grid 20 1.0 SKYBLUE DARKGRAY)
    ;; Repeating identical cubes along depth to highlight perspective vs orthographic
    (for-each
     (lambda (z)
       (draw-cube (vec3 -2.0 1.0 z) (vec3 1.4 1.4 1.4) ORANGE)
       (draw-cube-wires (vec3 -2.0 1.0 z) (vec3 1.45 1.45 1.45) YELLOW)
       (draw-cube (vec3 2.0 1.0 z) (vec3 1.4 1.4 1.4) SKYBLUE)
       (draw-cube-wires (vec3 2.0 1.0 z) (vec3 1.45 1.45 1.45) WHITE))
     '(-4.0 -2.0 0.0 2.0 4.0))
    (set-default-camera)

    (draw-rounded-rectangle 16 14 780 100 10 6 (rgba8 10 14 22 215))
    (draw-text "3D-7. Perspective vs Orthographic 3D Camera Inspector" 30 42 22 WHITE)
    (draw-text "Press P: toggle Perspective / Orthographic | Up/Down: adjust FOV / Ortho height"
               30 68 16 LIGHTGRAY)
    (draw-text (string-append "proj=" (symbol->string (camera-3d-projection cam))
                              "  fovy=" (number->string (/ (round (* 100 (camera-3d-fovy cam))) 100.0))
                              "  near=" (number->string (camera-3d-near cam))
                              "  far=" (number->string (camera-3d-far cam))
                              "  up-y=" (number->string (vec3-y (camera-3d-up cam)))
                              "  target-y=" (number->string (vec3-y (camera-3d-target cam))))
               30 96 15 SKYBLUE)
    (draw-fps)))
