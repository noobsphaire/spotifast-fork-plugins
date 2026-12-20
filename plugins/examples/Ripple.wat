(module
  (func (export "lyrics_v1") (param $delta f32) (result f32 f32)
    ;; Blend to white over 20% of the lyric line.
    (f32.min (f32.const 1)
      (f32.max (f32.const 0.2)
        (f32.add (f32.const 0.6)
          (f32.mul (local.get $delta) (f32.const 4)))))
    ;; Lift only the letters nearest the moving highlight.
    (f32.max (f32.const 0)
      (f32.sub (f32.const 0.04)
        (f32.mul (f32.abs (local.get $delta)) (f32.const 0.4))))))
