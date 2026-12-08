;; examples/3d_fps_camera_arena/arena.scm
;; Arena pillars (AABBs) & floating targets for 3D FPS Arena

(require-builtin macroquad)

(provide ARENA_PILLARS
         ARENA_TARGETS
         player-collides-pillars?)

;; Each pillar: (list min-vec3 max-vec3 center-vec3 size-vec3)
(define ARENA_PILLARS
  (list (list (vec3 -4.0 0.0 -4.0) (vec3 -2.0 3.0 -2.0) (vec3 -3.0 1.5 -3.0) (vec3 2.0 3.0 2.0))
        (list (vec3 2.0 0.0 -4.0) (vec3 4.0 3.0 -2.0) (vec3 3.0 1.5 -3.0) (vec3 2.0 3.0 2.0))
        (list (vec3 -4.0 0.0 2.0) (vec3 -2.0 3.0 4.0) (vec3 -3.0 1.5 3.0) (vec3 2.0 3.0 2.0))
        (list (vec3 2.0 0.0 2.0) (vec3 4.0 3.0 4.0) (vec3 3.0 1.5 3.0) (vec3 2.0 3.0 2.0))))

;; Each target: (list center-vec3 radius)
(define ARENA_TARGETS
  (list (list (vec3 0.0 1.8 -5.5) 0.75)
        (list (vec3 -5.5 2.0 0.0) 0.75)
        (list (vec3 5.5 2.0 0.0) 0.75)))

(define (player-collides-pillars? pos)
  (let ([pmin (vec3- pos (vec3 0.45 0.9 0.45))]
        [pmax (vec3+ pos (vec3 0.45 0.9 0.45))])
    (let loop ([rest ARENA_PILLARS])
      (if (null? rest)
          #f
          (let ([pil (car rest)])
            (if (or (point-in-aabb-3d? pos (list-ref pil 0) (list-ref pil 1))
                    (aabb-3d-overlaps? pmin pmax (list-ref pil 0) (list-ref pil 1)))
                #t
                (loop (cdr rest))))))))
