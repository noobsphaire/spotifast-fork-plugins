(module
  ;; Broad, gentle reveal. Keep the letters on their baseline.
  (func (export "lyrics_v1") (param $delta f32) (result f32 f32)
    (f32.max (f32.const 0.35)
      (f32.min (f32.const 1)
        (f32.add (f32.const 0.68)
          (f32.mul (local.get $delta) (f32.const 1.8)))))
    (f32.const 0)))
