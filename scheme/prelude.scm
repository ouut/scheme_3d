(require-builtin macroquad)

(provide with-camera-3d
         with-camera-2d
         with-transform
         with-transform-3d
         with-scissor
         with-material
         sprite-sheet-rect
         smoothstep
         ease-in-quad
         ease-out-quad
         ease-in-out-cubic)

(define (with-camera-3d cam thunk)
  (push-camera-state)
  (set-camera-3d cam)
  (let ([result (call-with-exception-handler
                 (lambda (err)
                   (pop-camera-state)
                   (raise-error err))
                 (lambda ()
                   (thunk)))])
    (pop-camera-state)
    result))

(define (with-camera-2d cam thunk)
  (push-camera-state)
  (set-camera-2d cam)
  (let ([result (call-with-exception-handler
                 (lambda (err)
                   (pop-camera-state)
                   (raise-error err))
                 (lambda ()
                   (thunk)))])
    (pop-camera-state)
    result))

(define (with-transform thunk)
  (push-transform)
  (let ([result (call-with-exception-handler
                 (lambda (err)
                   (pop-transform)
                   (raise-error err))
                 (lambda ()
                   (thunk)))])
    (pop-transform)
    result))

(define (with-transform-3d thunk)
  (push-transform-3d)
  (let ([result (call-with-exception-handler
                 (lambda (err)
                   (pop-transform-3d)
                   (raise-error err))
                 (lambda ()
                   (thunk)))])
    (pop-transform-3d)
    result))

(define (with-scissor x y w h thunk)
  (set-scissor-rect x y w h)
  (let ([result (call-with-exception-handler
                 (lambda (err)
                   (clear-scissor-rect)
                   (raise-error err))
                 (lambda ()
                   (thunk)))])
    (clear-scissor-rect)
    result))

(define (with-material mat thunk)
  (use-material mat)
  (let ([result (call-with-exception-handler
                 (lambda (err)
                   (use-default-material)
                   (raise-error err))
                 (lambda ()
                   (thunk)))])
    (use-default-material)
    result))

;; Computes source rectangle (MqRect) for a sprite sheet tile at (col, row).
(define (sprite-sheet-rect col row tile-w tile-h)
  (rect (* col tile-w) (* row tile-h) tile-w tile-h))

;; Smoothstep and common 2D tween easing curves (t in [0.0, 1.0]).
(define (smoothstep edge0 edge1 x)
  (let ([t (clamp (/ (- x edge0) (- edge1 edge0)) 0.0 1.0)])
    (* t t (- 3.0 (* 2.0 t)))))

(define (ease-in-quad t)
  (let ([x (clamp t 0.0 1.0)])
    (* x x)))

(define (ease-out-quad t)
  (let ([x (clamp t 0.0 1.0)])
    (- 1.0 (* (- 1.0 x) (- 1.0 x)))))

(define (ease-in-out-cubic t)
  (let ([x (clamp t 0.0 1.0)])
    (if (< x 0.5)
        (* 4.0 x x x)
        (- 1.0 (* 0.5 (expt (+ (* -2.0 x) 2.0) 3.0))))))
