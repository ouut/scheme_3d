;; examples/3d_primitives_gallery/main.scm
;; Complete 3D Primitives Gallery (All Solid, Wireframe, Custom-Subdivision & Line APIs)
;; Run with: cargo run -- examples/3d_primitives_gallery

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (state-set! 'time 0.0))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw)
  (clear-background (rgba8 14 18 28 255))
  (let* ([t (state-get 'time 0.0)]
         [cam (make-camera-3d (vec3 (* 14.0 (cos (* t 0.25))) 7.5 (* 14.0 (sin (* t 0.25))))
                              (vec3 0.0 1.0 0.0)
                              (vec3 0.0 1.0 0.0)
                              (deg->rad 46.0))])

    (with-camera-3d
     cam
     (lambda ()
       ;; Ground grid & plane
       (draw-grid 24 1.0 SKYBLUE DARKGRAY)
       (draw-plane (vec3 0.0 -0.02 0.0) (vec2 12.0 8.0) (rgba8 30 42 62 180))

       ;; Row 1 (z = -2.2): Cubes & Spheres
       (draw-cube (vec3 -4.5 1.0 -2.2) (vec3 1.5 1.5 1.5) RED)
       (draw-cube-wires (vec3 -2.2 1.0 -2.2) (vec3 1.5 1.5 1.5) ORANGE)
       (draw-sphere (vec3 0.2 1.0 -2.2) 0.85 SKYBLUE)
       (draw-sphere-wires (vec3 2.4 1.0 -2.2) 0.85 LIME)
       (draw-sphere-ex (vec3 4.6 1.0 -2.2) 0.85 6 8 #f VIOLET)
       (draw-sphere-ex (vec3 4.6 1.0 -2.2) 0.90 6 8 #t WHITE)

       ;; Row 2 (z = +2.2): Cylinders (5-arg, 6-arg, ex) & Cones
       (draw-cylinder (vec3 -4.5 0.0 2.2) 0.65 0.65 1.8 GOLD)
       (draw-cylinder (vec3 -2.2 0.0 2.2) 0.35 0.75 1.8 6 MAGENTA)
       (draw-cylinder-wires (vec3 0.2 0.0 2.2) 0.55 0.75 1.8 YELLOW)
       (draw-cylinder-wires (vec3 2.4 0.0 2.2) 0.45 0.45 1.8 8 GREEN)
       (draw-cylinder-ex (vec3 4.6 0.0 2.2) 0.2 0.75 1.8 10 #f PINK)

       ;; Center cones & 3D coordinate axes using draw-line-3d
       (draw-cone (vec3 -1.2 0.0 0.0) 0.65 1.9 14 ORANGE)
       (draw-cone-wires (vec3 1.2 0.0 0.0) 0.65 1.9 14 SKYBLUE)
       (draw-line-3d (vec3 0.0 0.05 0.0) (vec3 3.5 0.05 0.0) RED)
       (draw-line-3d (vec3 0.0 0.05 0.0) (vec3 0.0 3.5 0.0) GREEN)
       (draw-line-3d (vec3 0.0 0.05 0.0) (vec3 0.0 0.05 3.5) BLUE)))

    (draw-text "3D-6. Complete 3D Primitives Gallery" 24 36 24 WHITE)
    (draw-text "Cubes, Spheres (solid/wires/ex), Cylinders (5/6-arg/wires/ex), Cones, Plane, Grid & 3D Axes"
               24 68 17 LIGHTGRAY)
    (draw-fps)))
