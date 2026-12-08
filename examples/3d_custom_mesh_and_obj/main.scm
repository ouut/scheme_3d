;; examples/3d_custom_mesh_and_obj/main.scm
;; Procedural Torus Mesh, Heightmap Terrain, Custom Vertex Mesh & Wavefront OBJ Model
;; Run with: cargo run -- examples/3d_custom_mesh_and_obj

(require-builtin macroquad)
(require "scheme3d/prelude")

;; Inline low-poly diamond / crystal Wavefront OBJ model (zero external files needed)
(define CRYSTAL_OBJ
  "v 0.0 1.4 0.0
v 0.8 0.0 0.0
v 0.0 0.0 0.8
v -0.8 0.0 0.0
v 0.0 0.0 -0.8
v 0.0 -1.4 0.0
f 1 2 3
f 1 3 4
f 1 4 5
f 1 5 2
f 6 3 2
f 6 4 3
f 6 5 4
f 6 2 5")

(define (make-wave-heights cols rows)
  (let row-loop ([z 0] [acc '()])
    (if (>= z rows)
        (reverse acc)
        (let col-loop ([x 0] [racc acc])
          (if (>= x cols)
              (row-loop (+ z 1) racc)
              (let ([h (* 0.55 (+ (sin (* x 0.6)) (cos (* z 0.6))))])
                (col-loop (+ x 1) (cons h racc))))))))

(define (init)
  (let* ([torus (make-torus-mesh 1.35 0.42 28 18 SKYBLUE)]
         [terrain (make-heightmap-mesh 12 12 0.75 (make-wave-heights 12 12) (rgba8 80 175 120 255))]
         [crystal (parse-obj-string CRYSTAL_OBJ #f GOLD)]
         [tri-mesh (make-mesh (list (list (vec3 -0.9 0.0 0.0) (vec2 0 0) (vec3 0 0 1) RED)
                                    (list (vec3 0.9 0.0 0.0) (vec2 1 0) (vec3 0 0 1) LIME)
                                    (list (vec3 0.0 1.6 0.0) (vec2 0.5 1) (vec3 0 0 1) BLUE))
                              '(0 1 2)
                              #f)]
         [lit (make-lit-material)])
    (state-set! 'torus torus)
    (state-set! 'terrain terrain)
    (state-set! 'crystal crystal)
    (state-set! 'tri-mesh tri-mesh)
    (state-set! 'lit lit)
    (state-set! 'time 0.0)))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw)
  (clear-background (rgba8 14 18 28 255))
  (let* ([t (state-get 'time 0.0)]
         [cam-pos (vec3 (* 10.5 (cos (* t 0.3))) 5.5 (* 10.5 (sin (* t 0.3))))]
         [cam (make-camera-3d cam-pos (vec3 0.0 0.8 0.0) (vec3 0.0 1.0 0.0) (deg->rad 46.0))]
         [lit (state-get 'lit #f)]
         [torus (state-get 'torus #f)]
         [terrain (state-get 'terrain #f)]
         [crystal (state-get 'crystal #f)]
         [tri-mesh (state-get 'tri-mesh #f)])

    (when (material? lit)
      (lit-material-set-light! lit (vec3 0.6 1.0 0.5) WHITE (vec3 0.22 0.26 0.34) cam-pos 48.0))

    (with-camera-3d
     cam
     (lambda ()
       (when (material? lit)
         (with-material
          lit
          (lambda ()
            ;; Heightmap terrain
            (when (mesh? terrain)
              (with-transform-3d
               (lambda ()
                 (translate-3d 0.0 -1.2 0.0)
                 (draw-mesh terrain))))

            ;; Rotating procedural torus
            (when (mesh? torus)
              (with-transform-3d
               (lambda ()
                 (translate-3d -2.5 1.8 0.0)
                 (rotate-x (* t 0.9))
                 (rotate-y (* t 1.2))
                 (draw-mesh torus))))

            ;; Rotating OBJ crystal
            (when (mesh? crystal)
              (with-transform-3d
               (lambda ()
                 (translate-3d 2.5 1.9 0.0)
                 (rotate-y (* t 1.5))
                 (draw-mesh crystal)))))))

       ;; Unlit RGB vertex-colored custom triangle mesh
       (when (mesh? tri-mesh)
         (with-transform-3d
          (lambda ()
            (translate-3d 0.0 1.2 -2.6)
            (rotate-y (* t 0.8))
            (draw-mesh tri-mesh))))))

    (draw-text "3D-2. Custom Mesh, Procedural Torus, Heightmap Terrain & Wavefront OBJ"
               24 36 22 WHITE)
    (when (and (mesh? torus) (mesh? crystal))
      (draw-text (string-append "Torus verts/idx: "
                                (number->string (mesh-vertex-count torus)) "/"
                                (number->string (mesh-index-count torus))
                                "  |  OBJ Crystal verts/idx: "
                                (number->string (mesh-vertex-count crystal)) "/"
                                (number->string (mesh-index-count crystal)))
                 24 68 17 SKYBLUE))
    (draw-fps)))
