(module
  ;; Signed distance behind the playhead, in fractions of a lyric line.
  (func (export "lyrics_v1") (param $delta f32) (result f32 f32)
    (local $t f32)
    (local.set $t (f32.max (f32.const 0) (f32.min (f32.const 1)
      (f32.add (f32.const 0.5) (f32.mul (local.get $delta) (f32.const 7))))))
    ;; Smooth white reveal and a small lift at its leading edge.
    (f32.add (f32.const 0.24)
      (f32.mul (f32.const 0.76)
        (f32.mul (f32.mul (local.get $t) (local.get $t))
          (f32.sub (f32.const 3) (f32.mul (f32.const 2) (local.get $t))))))
    (f32.mul (f32.const 0.24)
      (f32.mul (local.get $t) (f32.sub (f32.const 1) (local.get $t))))))
