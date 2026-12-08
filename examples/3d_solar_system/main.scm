;; examples/3d_solar_system/main.scm
;; 3D Solar System Hierarchy, Vec3 Vector Math & 3D->2D Projected Labels
;; Run with: cargo run -- examples/3d_solar_system

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (state-set! 'time 0.0))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw)
  (clear-background (rgba8 8 10 18 255))
  (let* ([t (state-get 'time 0.0)]
         [cam (make-camera-3d (vec3 0.0 9.0 14.5)
                              (vec3 0.0 0.0 0.0)
                              (vec3 0.0 1.0 0.0)
                              (deg->rad 45.0))]
         [sun (vec3 0.0 0.0 0.0)]
         [earth (vec3 (* 4.5 (cos (* t 0.7))) 0.0 (* 4.5 (sin (* t 0.7))))]
         [mars (vec3 (* 7.2 (cos (* t 0.42))) 0.4 (* 7.2 (sin (* t 0.42))))]
         [to-earth (vec3- earth sun)]
         [earth-dir (vec3-normalize to-earth)]
         [tangent (vec3-normalize (vec3-cross (vec3 0.0 1.0 0.0) earth-dir))]
         [mid-probe (vec3-lerp earth mars (+ 0.5 (* 0.5 (sin t))))]
         [dist-em (vec3-distance earth mars)]
         [len2-e (vec3-length-squared to-earth)]
         [dot-em (vec3-dot earth-dir (vec3-normalize mars))]
         [earth-screen (camera-3d-world->screen cam (vec3+ earth (vec3 0.0 1.1 0.0)))]
         [mars-screen (camera-3d-world->screen cam (vec3+ mars (vec3 0.0 1.0 0.0)))])

    (with-camera-3d
     cam
     (lambda ()
       (draw-grid 20 1.0 (rgba8 40 50 75 180) (rgba8 24 30 46 180))

       ;; Sun
       (draw-sphere sun 1.4 GOLD)
       (draw-sphere-wires sun 1.55 (color-with-alpha YELLOW 0.5))

       ;; Earth + Moon via nested with-transform-3d
       (with-transform-3d
        (lambda ()
          (translate-3d (vec3-x earth) (vec3-y earth) (vec3-z earth))
          (rotate-y (* t 2.0))
          (draw-sphere (vec3 0.0 0.0 0.0) 0.65 SKYBLUE)
          (with-transform-3d
           (lambda ()
             (rotate-y (* t 3.5))
             (translate-3d 1.35 0.15 0.0)
             (draw-sphere (vec3 0.0 0.0 0.0) 0.22 LIGHTGRAY)))))

       ;; Mars
       (draw-sphere mars 0.52 ORANGE)

       ;; Tangent velocity arrow & lerped probe between Earth and Mars
       (draw-line-3d earth (vec3+ earth (vec3* tangent 2.2)) LIME)
       (draw-line-3d earth mars (color-with-alpha WHITE 0.4))
       (draw-sphere mid-probe 0.22 MAGENTA)))

    ;; Projected 2D labels
    (draw-text "Earth" (- (vec2-x earth-screen) 22) (vec2-y earth-screen) 18 SKYBLUE)
    (draw-text "Mars" (- (vec2-x mars-screen) 18) (vec2-y mars-screen) 18 ORANGE)

    (draw-text "3D-8. 3D Solar System & Full Vec3 Vector Math" 24 36 24 WHITE)
    (draw-text (string-append "vec3?=" (if (vec3? earth) "true" "false")
                              "  |earth|=" (number->string (/ (round (* 100 (vec3-length to-earth))) 100.0))
                              "  |earth|^2=" (number->string (/ (round (* 100 len2-e)) 100.0))
                              "  dist(E,M)=" (number->string (/ (round (* 100 dist-em)) 100.0))
                              "  dot(E,M)=" (number->string (/ (round (* 100 dot-em)) 100.0)))
               24 68 17 SKYBLUE)
    (draw-fps)))
