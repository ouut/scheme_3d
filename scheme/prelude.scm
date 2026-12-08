(require-builtin macroquad)

(provide with-camera-3d
         with-camera-2d
         with-transform
         with-scissor
         with-material)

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
