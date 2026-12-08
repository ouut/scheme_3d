;; examples/2d_shapes_gallery/main.scm
;; Full 2D Vector Shapes & Color Palette Gallery
;; Run with: cargo run -- examples/2d_shapes_gallery

(require-builtin macroquad)

(define (init)
  (state-set! 'time 0.0))

(define (update dt)
  (state-set! 'time (+ (state-get 'time 0.0) dt)))

(define (draw)
  (clear-background (color-from-hex #x111521))

  (let* ([t (state-get 'time 0.0)]
         [pulse (+ 0.5 (* 0.5 (sin (* t 2.2))))]
         [custom-c (rgba 0.95 0.45 0.25 0.9)]
         [custom-rgb (rgb 0.25 0.85 0.65)]
         [custom-rgb8 (rgb8 180 120 255)]
         [palette (list LIGHTGRAY GRAY DARKGRAY YELLOW GOLD ORANGE PINK RED MAROON
                        GREEN LIME DARKGREEN SKYBLUE BLUE DARKBLUE PURPLE VIOLET
                        DARKPURPLE BEIGE BROWN DARKBROWN WHITE BLACK MAGENTA)])

    ;; Header
    (draw-text "1. 2D Shapes & Color Gallery (All 24 Vector Primitives + 25 Colors)"
               24 34 24 WHITE)

    ;; Row 1: Lines, Rectangles, Rotated Rectangles, Hexagon
    (draw-line 36 80 160 150 4.0 custom-c)
    (draw-line 36 150 160 80 2.0 (color-with-alpha YELLOW 0.8))
    (draw-text "draw-line" 48 180 16 LIGHTGRAY)

    (draw-rectangle 200 78 110 68 custom-rgb)
    (draw-rectangle-lines 194 72 122 80 2.5 WHITE)
    (draw-text "rectangle / lines" 190 180 16 LIGHTGRAY)

    (draw-rectangle-ex 415 112 96 42 (vec2 0.5 0.5) (* t 1.1) ORANGE)
    (draw-rectangle-lines-ex 415 112 108 54 2.0 (vec2 0.5 0.5) (* t -0.8) GOLD)
    (draw-text "rectangle-ex" 366 180 16 LIGHTGRAY)

    (draw-hexagon 590 112 44 3.0 #t LIME (rgba8 35 120 85 210))
    (draw-hexagon 685 112 34 2.5 #f SKYBLUE (rgba8 35 80 140 210))
    (draw-text "draw-hexagon" 585 180 16 LIGHTGRAY)

    ;; Row 1 right: Circles, Triangles
    (draw-circle 820 112 (+ 24 (* 10 pulse)) PINK)
    (draw-circle-lines 820 112 42 2.5 MAGENTA)
    (draw-text "circle / lines" 770 180 16 LIGHTGRAY)

    (draw-triangle (vec2 940 150) (vec2 1005 74) (vec2 1065 150) custom-rgb8)
    (draw-triangle-lines (vec2 934 154) (vec2 1005 66) (vec2 1072 154) 2.0 VIOLET)
    (draw-text "triangle / lines" 942 180 16 LIGHTGRAY)

    ;; Row 2: Regular Poly, Ellipse, Arc, Rounded Rect
    (draw-poly 105 290 5 44 (* t 35.0) SKYBLUE)
    (draw-poly-lines 105 290 5 52 (* t -20.0) 2.0 BLUE)
    (draw-text "poly / lines" 58 368 16 LIGHTGRAY)

    (draw-ellipse 275 290 56 30 (* t 40.0) GOLD)
    (draw-ellipse-lines 275 290 64 38 (* t 40.0) 2.0 YELLOW)
    (draw-text "ellipse / lines" 220 368 16 LIGHTGRAY)

    (draw-arc 445 290 28 42 (* t 60.0) 6.0 240.0 LIME)
    (draw-text "draw-arc" 412 368 16 LIGHTGRAY)

    (draw-rounded-rectangle 540 250 140 80 18 8 (rgba8 70 120 220 210))
    (draw-rounded-rectangle-lines 540 250 140 80 18 2.5 8 SKYBLUE)
    (draw-text "rounded-rect" 558 368 16 LIGHTGRAY)

    ;; Row 2 right: Sector & Ring
    (draw-sector 790 290 46 0 (+ 90 (* 220 pulse)) 24 (rgba8 255 110 90 190))
    (draw-ring 790 290 52 64 0 (+ 90 (* 220 pulse)) 32 ORANGE)
    (draw-text "sector & ring" 740 368 16 LIGHTGRAY)

    ;; Row 2 far right: Concave Polygon (ear-clipping)
    (let ([star '((970 245) (992 276) (1030 282) (1002 308) (1010 344)
                  (970 326) (930 344) (938 308) (910 282) (948 276))])
      (draw-polygon star (rgba8 160 95 255 215))
      (draw-polygon-lines star 2.0 WHITE))
    (draw-text "concave polygon" 912 368 16 LIGHTGRAY)

    ;; Row 3: Polyline & Quadratic / Cubic Beziers
    (draw-polyline '((40 480) (95 430) (150 510) (210 445) (270 495)) 3.0 GREEN)
    (draw-text "draw-polyline" 90 545 16 LIGHTGRAY)

    (draw-bezier-quad (vec2 330 510)
                      (vec2 450 (+ 390 (* 45 (sin (* t 2.0)))))
                      (vec2 570 510)
                      24 3.5 YELLOW)
    (draw-text "bezier-quad" 405 545 16 LIGHTGRAY)

    (draw-bezier-cubic (vec2 640 500)
                       (vec2 740 (+ 410 (* 50 (sin (* t 2.5)))))
                       (vec2 880 (+ 560 (* 50 (cos (* t 2.5)))))
                       (vec2 1020 480)
                       28 3.5 MAGENTA)
    (draw-text "bezier-cubic" 780 545 16 LIGHTGRAY)

    ;; Bottom color palette strip + color channel readback check
    (let loop ([cols palette] [idx 0])
      (when (not (null? cols))
        (let* ([c (car cols)]
               [x (+ 36 (* idx 48))])
          (draw-rectangle x 610 40 34 c)
          (draw-rectangle-lines x 610 40 34 1.0 DARKGRAY)
          (loop (cdr cols) (+ idx 1)))))
    (when (color? custom-c)
      (draw-text (string-append "Color channels sample: r="
                                (number->string (round (* 100 (color-r custom-c))))
                                "% g=" (number->string (round (* 100 (color-g custom-c))))
                                "% b=" (number->string (round (* 100 (color-b custom-c))))
                                "% a=" (number->string (round (* 100 (color-a custom-c)))) "%")
                 36 675 18 LIGHTGRAY))
    (draw-fps)))
