;; examples/3d_transforms_and_textures/main.scm
;; Hierarchical 3D Transform Stack, Textured 3D Primitives, Cones & Affine Solids
;; Run with: cargo run -- examples/3d_transforms_and_textures

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (make-checker-tex)
  (let ([tex (texture-from-rgba
              4 4
              '(240 240 250 255   70 150 230 255   240 240 250 255   70 150 230 255
                70 150 230 255    240 240 250 255  70 150 230 255    240 240 250 255
                240 240 250 255   70 150 230 255   240 240 250 255   70 150 230 255
                70 150 230 255    240 240 250 255  70 150 230 255    240 240 250 255))])
    (texture-set-filter! tex 'nearest)
    tex))

(define (init)
  (state-set! 'time 0.0)
  (state-set! 'tex (make-checker-tex)))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw)
  (clear-background (rgba8 16 20 30 255))
  (let* ([t (state-get 'time 0.0)]
         [tex (state-get 'tex #f)]
         [cam (make-camera-3d (vec3 (* 11.0 (cos (* t 0.35))) 6.5 (* 11.0 (sin (* t 0.35))))
                              (vec3 0.0 1.2 0.0)
                              (vec3 0.0 1.0 0.0)
                              (deg->rad 48.0))])

    (with-camera-3d
     cam
     (lambda ()
       ;; Tilted & standard reference grid via draw-grid-ex
       (draw-grid-ex 20 1.0 SKYBLUE DARKGRAY (vec3 0.0 0.0 0.0) (vec3 0.0 0.0 0.0))

       ;; Textured floor plane
       (draw-plane-textured (vec3 0.0 -0.02 0.0) (vec2 10.0 10.0) tex (rgba8 220 230 255 200))

       ;; Hierarchical 3D robotic arm using with-transform-3d
       (with-transform-3d
        (lambda ()
          (translate-3d 0.0 0.6 0.0)
          (rotate-y (* t 0.9))
          (draw-cube-textured (vec3 0.0 0.0 0.0) (vec3 1.4 1.2 1.4) tex WHITE)

          (with-transform-3d
           (lambda ()
             (translate-3d 0.0 0.9 0.0)
             (rotate-z (* 0.55 (sin (* t 1.8))))
             (draw-cylinder-textured (vec3 0.0 0.9 0.0) 0.25 0.35 1.8 tex GOLD)

             (with-transform-3d
              (lambda ()
                (translate-3d 0.0 1.9 0.0)
                (rotate-axis-angle (vec3 1.0 1.0 0.0) (* t 2.2))
                (scale-3d 1.1 1.1 1.1)
                (draw-sphere-textured (vec3 0.0 0.0 0.0) 0.55 tex LIME)
                (state-set! 'tip-pos (transform-point-3d (vec3 0.0 0.0 0.0)))))))))

       ;; Cones & Affine Parallelepiped / Parallelogram
       (draw-cone (vec3 -3.5 0.0 1.5) 0.9 2.2 16 ORANGE)
       (draw-cone-wires (vec3 -3.5 0.0 1.5) 0.95 2.25 16 YELLOW)

       (draw-affine-parallelepiped (vec3 2.5 0.0 -1.5)
                                   (vec3 1.4 0.3 0.0)
                                   (vec3 0.3 1.5 0.2)
                                   (vec3 0.0 0.2 1.4)
                                   tex
                                   PINK)
       (draw-affine-parallelogram (vec3 -2.5 0.1 -3.0)
                                  (vec3 1.8 0.0 0.4)
                                  (vec3 0.2 1.4 0.0)
                                  tex
                                  SKYBLUE)
       (reset-transform-3d)))

    (let ([tip (state-get 'tip-pos (vec3 0 0 0))])
      (draw-text "3D-1. 3D Transform Stack, Textured Primitives, Cones & Affine Solids"
                 24 36 22 WHITE)
      (draw-text (string-append "Arm tip world pos: ("
                                (number->string (/ (round (* 100 (vec3-x tip))) 100.0)) ", "
                                (number->string (/ (round (* 100 (vec3-y tip))) 100.0)) ", "
                                (number->string (/ (round (* 100 (vec3-z tip))) 100.0)) ")")
                 24 68 18 SKYBLUE))
    (draw-fps)))
