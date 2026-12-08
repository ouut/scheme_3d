;; examples/3d_picking_and_collision/main.scm
;; Interactive 3D Mouse Raycast Picking & 3D AABB/Sphere Collision Feedback
;; Run with: cargo run -- examples/3d_picking_and_collision

(require-builtin macroquad)
(require "scheme3d/prelude")

(define (init)
  (state-set! 'time 0.0)
  (state-set! 'selected "none")
  (state-set! 'ground-marker (vec3 0.0 0.0 0.0)))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw)
  (clear-background (rgba8 15 19 28 255))
  (let* ([t (state-get 'time 0.0)]
         [cam (make-camera-3d (vec3 0.0 6.0 10.5)
                              (vec3 0.0 1.0 0.0)
                              (vec3 0.0 1.0 0.0)
                              (deg->rad 45.0))]
         [ray (camera-3d-screen->ray cam (mouse-position))]
         [ro (car ray)]
         [rd (cadr ray)]
         [sphere-pos (vec3 -2.6 (+ 1.2 (* 0.4 (sin (* t 2.0)))) 0.0)]
         [sphere-r 1.1]
         [box-min (vec3 1.4 0.0 -1.2)]
         [box-max (vec3 3.6 2.2 1.0)]
         [box-center (vec3 2.5 1.1 -0.1)]
         [rover-pos (vec3 (* 2.8 (sin (* t 1.1))) 0.8 2.4)]
         [rover-r 0.7]
         [hit-sphere (ray-sphere-hit ro rd sphere-pos sphere-r)]
         [hit-box (ray-aabb-3d-hit ro rd box-min box-max)]
         [hit-ground (ray-plane-hit ro rd (vec3 0.0 0.0 0.0) (vec3 0.0 1.0 0.0))]
         [rover-hit-box (sphere-aabb-3d-overlaps? rover-pos rover-r box-min box-max)]
         [rover-hit-sph (sphere-3d-overlaps? rover-pos rover-r sphere-pos sphere-r)]
         [label-screen (camera-3d-world->screen cam (vec3+ sphere-pos (vec3 0.0 1.5 0.0)))])

    (when (is-mouse-button-pressed? 'left)
      (cond
        [hit-sphere (state-set! 'selected "Sphere")]
        [hit-box (state-set! 'selected "Cube AABB")]
        [hit-ground
         (state-set! 'selected "Ground Plane")
         (state-set! 'ground-marker (cadr hit-ground))]
        [else (state-set! 'selected "none")]))

    (with-camera-3d
     cam
     (lambda ()
       (draw-grid 20 1.0 GRAY DARKGRAY)

       ;; Pickable sphere
       (draw-sphere sphere-pos sphere-r (if hit-sphere YELLOW SKYBLUE))
       (draw-sphere-wires sphere-pos (+ sphere-r 0.04) WHITE)

       ;; Pickable cube AABB
       (draw-cube box-center (vec3 2.2 2.2 2.2)
                  (cond [hit-box GOLD] [rover-hit-box RED] [else ORANGE]))
       (draw-cube-wires box-center (vec3 2.26 2.26 2.26) WHITE)

       ;; Moving rover sphere demonstrating sphere-sphere & sphere-AABB 3D overlaps
       (draw-sphere rover-pos rover-r
                    (if (or rover-hit-box rover-hit-sph) MAGENTA LIME))

       ;; Ray hit normal indicator
       (when hit-sphere
         (let ([hp (cadr hit-sphere)] [hn (caddr hit-sphere)])
           (draw-line-3d hp (vec3+ hp (vec3* hn 1.5)) RED)))
       (when hit-box
         (let ([hp (cadr hit-box)] [hn (caddr hit-box)])
           (draw-line-3d hp (vec3+ hp (vec3* hn 1.5)) RED)))

       ;; Clicked ground plane marker
       (let ([gm (state-get 'ground-marker (vec3 0 0 0))])
         (draw-cylinder gm 0.25 0.25 0.08 YELLOW))))

    ;; 2D screen-space floating label projected from 3D world coordinate
    (draw-text "Sphere" (- (vec2-x label-screen) 28) (vec2-y label-screen) 18 WHITE)

    (draw-text "3D-4. Mouse 3D Raycast Picking & 3D Collision Sandbox" 24 36 22 WHITE)
    (draw-text (string-append "Hover/Left-Click objects or ground | Last clicked: "
                              (state-get 'selected "none"))
               24 68 18 SKYBLUE)
    (draw-fps)))
