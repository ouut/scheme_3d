;; examples/2d_collision_sandbox/main.scm
;; Interactive 2D Collision Detection Sandbox (AABB, Circle, Polygon, Segment, Raycast)
;; Run with: cargo run -- examples/2d_collision_sandbox

(require-builtin macroquad)

(define (init)
  (state-set! 'time 0.0)
  (state-set! 'cursor-radius 28.0))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt))
  (let* ([wheel (vec2-y (mouse-wheel))]
         [r (clamp (+ (state-get 'cursor-radius 28.0) (* wheel 4.0)) 10.0 90.0)])
    (state-set! 'cursor-radius r)))

(define (draw)
  (clear-background (rgba8 14 18 28 255))
  (let* ([t (state-get 'time 0.0)]
         [m (mouse-position)]
         [mx (vec2-x m)]
         [my (vec2-y m)]
         [r (state-get 'cursor-radius 28.0)]
         [box-a (rect 120 180 210 140)]
         [box-b (rect (- mx 55) (- my 35) 110 70)]
         [inter (rect-intersection box-a box-b)]
         [circ-c (vec2 560 250)]
         [circ-r 62.0]
         [poly '((820 170) (990 210) (950 340) (860 285) (780 320))]
         [seg-a1 (vec2 140 520)]
         [seg-a2 (vec2 460 610)]
         [seg-b1 (vec2 300 440)]
         [seg-b2 m]
         [seg-hit (segment-intersects? seg-a1 seg-a2 seg-b1 seg-b2)]
         [ray-origin (vec2 640 560)]
         [ray-dir (vec2-normalize (vec2- m ray-origin))]
         [ray-box (rect 840 460 210 150)]
         [ray-hit (ray-rect-hit ray-origin ray-dir ray-box)])

    ;; 1. AABB overlap + rect-intersection + rect accessors
    (let ([ov (rect-overlaps? box-a box-b)]
          [pt-in (point-in-rect? m box-a)]
          [c (rect-center box-a)])
      (draw-rectangle (rect-x box-a) (rect-y box-a) (rect-w box-a) (rect-h box-a)
                      (if ov (rgba8 220 75 85 170) (rgba8 45 100 165 170)))
      (draw-rectangle-lines (rect-left box-a) (rect-top box-a)
                            (- (rect-right box-a) (rect-left box-a))
                            (- (rect-bottom box-a) (rect-top box-a))
                            2.5 (if pt-in YELLOW SKYBLUE))
      (draw-circle (vec2-x c) (vec2-y c) 4.0 WHITE))
    (when (rect? inter)
      (draw-rectangle (rect-x inter) (rect-y inter) (rect-w inter) (rect-h inter)
                      (rgba8 255 230 80 210)))

    ;; 2. Circle-Circle & Point-in-Circle
    (let ([c-ov (circle-overlaps? m r circ-c circ-r)]
          [p-in (point-in-circle? m circ-c circ-r)])
      (draw-circle (vec2-x circ-c) (vec2-y circ-c) circ-r
                   (if c-ov (rgba8 230 95 140 175) (rgba8 55 145 125 175)))
      (draw-circle-lines (vec2-x circ-c) (vec2-y circ-c) circ-r 2.5 (if p-in YELLOW LIME)))

    ;; 3. Point-in-Polygon (concave)
    (let ([in-poly (point-in-polygon? m poly)])
      (draw-polygon poly (if in-poly (rgba8 240 160 60 200) (rgba8 120 80 210 175)))
      (draw-polygon-lines poly 2.5 (if in-poly YELLOW VIOLET)))

    ;; 4. Segment-Segment Intersection
    (draw-line (vec2-x seg-a1) (vec2-y seg-a1) (vec2-x seg-a2) (vec2-y seg-a2) 3.0 SKYBLUE)
    (draw-line (vec2-x seg-b1) (vec2-y seg-b1) (vec2-x seg-b2) (vec2-y seg-b2) 2.0 LIGHTGRAY)
    (when seg-hit
      (draw-circle (vec2-x seg-hit) (vec2-y seg-hit) 7.0 YELLOW))

    ;; 5. Ray-Rect Slab Hit with surface normal
    (draw-rectangle (rect-x ray-box) (rect-y ray-box) (rect-w ray-box) (rect-h ray-box)
                    (if ray-hit (rgba8 90 175 110 175) (rgba8 50 70 100 175)))
    (draw-rectangle-lines (rect-x ray-box) (rect-y ray-box) (rect-w ray-box) (rect-h ray-box)
                          2.0 WHITE)
    (draw-line (vec2-x ray-origin) (vec2-y ray-origin) mx my 1.5 (rgba8 255 255 255 70))
    (when ray-hit
      (let ([hit-pt (cadr ray-hit)]
            [normal (caddr ray-hit)])
        (draw-line (vec2-x ray-origin) (vec2-y ray-origin)
                   (vec2-x hit-pt) (vec2-y hit-pt) 3.0 YELLOW)
        (draw-circle (vec2-x hit-pt) (vec2-y hit-pt) 6.0 RED)
        (let ([ntip (vec2+ hit-pt (vec2* normal 36.0))])
          (draw-line (vec2-x hit-pt) (vec2-y hit-pt) (vec2-x ntip) (vec2-y ntip) 3.0 LIME))))

    ;; Cursor probe (circle + rect)
    (let ([cr-hit (circle-rect-overlaps? m r ray-box)])
      (draw-rectangle-lines (rect-x box-b) (rect-y box-b) (rect-w box-b) (rect-h box-b) 1.5 WHITE)
      (draw-circle-lines mx my r 2.0 (if cr-hit RED GOLD)))

    (draw-text "6. 2D Collision Detection Sandbox (All 10 Geometry & Hit APIs)" 24 36 24 WHITE)
    (draw-text "Move mouse to test AABB / Circle / Concave Polygon / Segment / Raycast | Wheel: resize circle"
               24 68 17 LIGHTGRAY)
    (draw-fps)))
