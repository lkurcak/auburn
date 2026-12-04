# Transformations that never turn, by type, in 2D

From the pairs by their shapes' types (#82), whose details file proposed it. 3D has it since
#83: see "Transformations that never turn, by type" under Design in `CLAUDE.md`.

## Why

2D's turned boxes' test is inlined (#72), but what of it moved the other basic pairs' loops,
which never run it, stays a call: `toi_and_exit`'s span and the contact point
(`turned_boxes.rs`). As a call, the span took `toi_and_exit` to 16 ns, and inlined, the contact
point took 0.7 ns off `cast`, which took 45 then (#72). With the test left out of the other pairs'
code by type, both can be inlined without moving their loops.

## What #83 found in 3D

- The `if` goes in each query itself, on an inline `const` of `Transformation3d::TURNS` and
  `Shape::BOX` (`can_be_turned_boxes`). In the helper that finds the boxes, the call of it
  stayed, and loops at `Vec3` moved. With `TURNS` alone, the test moved the other pairs' loops
  under `Transform3d`, though they never ran it.
- `collides` stays `#[inline]`: forced inline, it made ball–box `collides` at `Vec3` store its
  forms and read them back with wider loads.
- A `debug_assert` in `Form::of` checks both constants against the primitive and the rotation.

## How, in 2D

2D picks the turned boxes' test inside the matches on the forms: `basic_overlaps` and
`basic_way_out` (`generic.rs`), `rect_rect_penetration`, `rect_rect_touch`,
`rect_rect_entry_and_exit` and `rect_contact_point` (`cast.rs`). `rect_contact_point` is also
reached from `rounded_contact_point`, for two capsules' cores turned different ways, so it
keeps its turned branch there.

## Steps

1. `Transformation2d::TURNS`, `false` for `Vec2` and `ScaleTranslate2d`, and `Shape::BOX`,
   `false` for the shapes whose form is never a `Rect`: a point, a ball, a segment, a capsule
   and a polygon (check `Form::of`). `Shape2d` keeps `true`. Each query takes two turned boxes
   first, as 3D's do, and the basic matches' box arms keep the formula of boxes turned the same
   way. Diff the loops: those at `Vec2`, and the other pairs' under `Transform2d`, should not
   move.
2. Inline `toi_and_exit`'s span and the contact point, and time two turned boxes before and
   after.
