[← Backlog](../BACKLOG.md)

# A capsule's cast against a polyhedron: the normal or the point off by about 1e-3 of its size

Found by the tenth review, with 3D's randomized suite at 1000 times the cases:

```sh
AUBURN_RANDOMIZED_SCALE=1000 cargo test --profile randomized --all-features -p auburn3d --test randomized -- cast::
```

11 cases of about 2.7 million, in 9 tests. #145's code gives the same answers, so they are older
than #146 to #154. The time is right in each, within the check's slack, and no cast stalls: the
`cast` puts its normal or its point off.

| Case | Time, got and true | The plane across the normal cuts into them | The point outside `a` | outside `b` |
|---|---|---:|---:|---:|
| Capsule–Poly3d, `Vec3` | 0.3444202, 0.3444202 | 2.4e-3 | −2.0e-7 | 1.8e-7 |
| Poly3d–Capsule, `Transform3d` (rigid) | 0.0331896, 0.0331894 | 2.4e-3 | −2.7e-8 | −1.1e-7 |
| Capsule–Poly3d, `ScaleTranslate3d` | 0.3154108, 0.3154108 | 3.7e-3 | 7.9e-8 | 7.7e-8 |
| Poly3d–Capsule, `Transform3d` (tiny, about 1e-4 across) | 0.0250990, 0.0250994 | 3.3e-11 | 2.4e-7 | −7.0e-9 |
| Poly3d–Capsule, bevy (mirrored) | 0.3841817, 0.3841818 | 2.4e-3 | 9.3e-8 | 6.1e-7 |
| Poly3d–Capsule, bevy (mirrored) | 0.0022234, 0.0022233 | 4.8e-3 | 1.8e-7 | 2.2e-7 |
| Poly3d–Capsule, bevy (mirrored) | 0.0366037, 0.0366039 | 1.4e-7 | 2.4e-3 | −8.6e-5 |
| Poly3d–Capsule, bevy and `Transform3d` (mirrored) | 0.3401215, 0.3401223 | 3.7e-7 | 3.9e-3 | −8.9e-5 |
| Poly3d–Capsule, `Transform3d` (huge, about 30,000 across) | 1.1920984, 1.1920982 | 25.8 | 2.0e-5 | −2.5e-3 |
| Poly3d–Capsule, `Transform3d` | 0.0978733, 0.0978734 | −3.4e-7 | 3.3e-3 | −1.6e-4 |
| Poly3d–Capsule, `Vec3` (huge) | 0.5785271, 0.5785277 | 3.6e-4 | 22.2 | −0.35 |

The shapes are about 3 to 10 across, but where the row says otherwise, and each case is 1.2 to 2.4
times past the suite's slack, 1e-3 of the largest size a scene draws: 2e-3 for these, but the
huge and the tiny. So two things go wrong, by a little, in #134's sweep of the capsule's segment
across the polyhedron's slabs, edges and corners:

- In six cases, the point is on both shapes, but the normal is off by about 1e-3 rad: the plane
  across it cuts into them by that times their size. Where to look first: which feature the
  sweep takes the normal from, where it enters two slabs at about the same moment, or a face's
  slab and an edge's cylinder.
- In five, the normal is right, and the point is off the polyhedron, `a` in each, by about 1e-3
  of its size, inside the capsule. Where to look first: `touching`, which #134 made take two
  sides as parallel within a rounding, and #146's fallback to GJK where the facing features
  miss.

The cases, as the suite gives them. A `Poly3d` is the hull of the vertices it prints.

- Cast Capsule-Poly3d @Vec3 (base), in `cast::vec3`:

  ```text
  a = Capsule { a: Vec3(-0.30123574, -2.0396812, 0.46512204), b: Vec3(1.0174091, 1.0910861, 0.7065448), radius: 0.40064844 } at Vec3(-2.2888331, -1.8101209, 2.2762775), b = Poly3d { vertices: [Vec3(-0.5956774, -0.174429, 2.303681), Vec3(-0.9375595, 0.45568958, 3.193246), Vec3(0.89215326, -1.5361912, -2.6246629), Vec3(2.293621, -0.4245802, -2.253165), Vec3(-0.5580956, 0.5789838, 3.4027033)], volume: 0.7458785, .. } at Vec3(-0.9996958, 1.061029, -0.39354753), vel = Vec3(2.6549864, 5.5166626, -4.445352)
  got Contact(Some(CastHit { time: 0.3444202, normal: Vec3(0.800382, -0.37256372, 0.46966463), point: Vec3(-0.67766476, 1.3302824, 1.263583) }), Some(0.3444202)), want (entry, exit) = Some((0.34442016370802253, 0.8735489609450282)): the plane across the normal cuts 2.399e-3 into them, the point is -2.011e-7 outside a and 1.813e-7 outside b, and 0.000e0 from where they touch
  ```

- Cast Poly3d-Capsule @Transform3d (rigid), in `cast::transform3d_rigid`:

  ```text
  a = Poly3d { vertices: [Vec3(1.2974515, -0.2234115, 1.2509046), Vec3(0.99999875, -0.6520575, 0.9676554), Vec3(-0.7235282, -0.36942667, 1.4813192), Vec3(1.621073, 0.45704305, -0.02974391), Vec3(0.37900734, -0.9258537, 1.0617447), Vec3(-0.4067273, 0.6750616, -1.0037886), Vec3(-0.5638031, 1.679967, 0.32727343), Vec3(0.072519496, -0.99277425, 0.4506374)], volume: 3.7221932, .. } at Transform3d { translation: Vec3(-1.5820574, -1.4842014, -1.402413), rotation: Quat(-0.057848744, 0.85685074, -0.3226764, 0.39791986), scale: 1.0 }, b = Capsule { a: Vec3(-1.2335804, 0.55634445, 0.32885718), b: Vec3(0.18687087, -1.723597, 0.08644044), radius: 0.164155 } at Transform3d { translation: Vec3(-1.1163243, 0.084469795, -1.6014694), rotation: Quat(-0.31446156, 0.9113619, 0.095178306, 0.24794073), scale: 1.0 }, vel = Vec3(0.9724773, 1.6902382, -0.9823972)
  got Contact(Some(CastHit { time: 0.033189625, normal: Vec3(-0.95074654, -0.18166697, 0.25115347), point: Vec3(-0.29616678, -1.3666563, -1.7603718) }), Some(0.033189625)), want (entry, exit) = Some((0.03318939960729972, 0.7344932778815194)): the plane across the normal cuts 2.358e-3 into them, the point is -2.725e-8 outside a and -1.088e-7 outside b, and 0.000e0 from where they touch
  ```

- Cast Capsule-Poly3d @ScaleTranslate3d (base), in `cast::scale_translate3d`:

  ```text
  a = Capsule { a: Vec3(1.4087344, -0.0903953, 1.1086886), b: Vec3(-0.5125679, -1.0224192, -0.5459567), radius: 0.27159882 } at ScaleTranslate3d { translation: Vec3(0.6408241, -0.7504406, 1.012949), scale: 1.613378 }, b = Poly3d { vertices: [Vec3(-2.7708418, -0.8424357, -1.4465971), Vec3(-2.6264095, 0.3656883, 2.4333153), Vec3(2.2739227, -2.8611453, 1.9940535), Vec3(3.274231, -2.688458, 0.19820458)], volume: 4.4593086, .. } at ScaleTranslate3d { translation: Vec3(-2.436528, -0.24554539, 1.7973671), scale: 0.7974647 }, vel = Vec3(0.0, 0.0, 3.3179939)
  got Contact(Some(CastHit { time: 0.31541082, normal: Vec3(0.37130028, 0.55548084, -0.7440277), point: Vec3(0.17455578, -2.3894958, 1.9554282) }), Some(0.31541082)), want (entry, exit) = Some((0.3154107586907494, 1.0065489311143212)): the plane across the normal cuts 3.725e-3 into them, the point is 7.899e-8 outside a and 7.687e-8 outside b, and 0.000e0 from where they touch
  ```

- Cast Poly3d-Capsule @Transform3d (tiny), in `cast::transform3d_tiny`:

  ```text
  a = Poly3d { vertices: [Vec3(0.00024259978, 8.023786e-5, 2.5049729e-5), Vec3(2.8612227e-5, 2.0101153e-5, 0.00017740297), Vec3(-0.000107277185, -8.196023e-5, -0.0002215493), Vec3(0.00021120555, 8.0179714e-5, 7.8476405e-5)], volume: 8.41602e-14, .. } at Transform3d { translation: Vec3(0.00015398528, -0.00029683733, 2.58566e-5), rotation: Quat(-0.45809305, -0.52445585, -0.011656885, -0.7176078), scale: 2.0874 }, b = Capsule { a: Vec3(0.0002477184, 4.2071846e-5, -4.5006567e-5), b: Vec3(-0.00015115202, 4.2071846e-5, -4.5006567e-5), radius: 7.063285e-5 } at Transform3d { translation: Vec3(8.748582e-6, -0.00021688813, 0.00016362657), rotation: Quat(-0.34977046, -0.6712776, -0.6502691, 0.06478592), scale: 0.99853915 }, vel = Vec3(-0.00090328354, 0.00090328354, 0.00090328354)
  got Contact(Some(CastHit { time: 0.025098996, normal: Vec3(-0.17896424, -0.42704856, -0.8863416), point: Vec3(0.00011558361, -0.0003502286, 6.0664912e-5) }), Some(0.025098996)), want (entry, exit) = Some((0.025099365496345095, 0.27717607235311614)): the plane across the normal cuts 3.286e-11 into them, the point is 2.387e-7 outside a and -6.982e-9 outside b, and 0.000e0 from where they touch
  ```

- Cast Poly3d-Capsule @bevy Transform (mirrored), in `cast::bevy_transform_mirrored`:

  ```text
  a = Poly3d { vertices: [Vec3(-0.1312728, -0.96450496, -0.13513643), Vec3(-0.7586638, 1.8622456, 1.4942254), Vec3(-1.3878099, 1.8185878, 0.6284375), Vec3(0.07375744, 1.8595517, 0.14669156)], volume: 0.73453623, .. } at Transform { translation: Vec3(0.72792387, 0.8660538, 2.4861126), rotation: Quat(-0.8941159, 0.38161984, 0.041095592, -0.23072484), scale: Vec3(-2.7168982, -2.7168982, -2.7168982) }, b = Capsule { a: Vec3(-0.068734124, 0.44805896, 1.1069813), b: Vec3(0.080779746, -1.6359285, -0.4980957), radius: 1.1961097 } at Transform { translation: Vec3(-2.8313963, -2.6337342, -2.5628335), rotation: Quat(-0.65400696, -0.12806074, -0.6318168, -0.39583167), scale: Vec3(2.2824237, 2.2824237, 2.2824237) }, vel = Vec3(-6.4895697, -6.4895697, -6.4895697)
  got Contact(Some(CastHit { time: 0.3841817, normal: Vec3(-0.09041171, 0.5656489, 0.81967473), point: Vec3(-1.1007308, -2.7621913, 0.5384817) }), Some(0.3841817)), want (entry, exit) = Some((0.38418178826091975, 1.3415925029341031)): the plane across the normal cuts 2.352e-3 into them, the point is 9.328e-8 outside a and 6.113e-7 outside b, and 0.000e0 from where they touch
  ```

- Cast Poly3d-Capsule @bevy Transform (mirrored), in `cast::bevy_transform_mirrored`:

  ```text
  a = Poly3d { vertices: [Vec3(0.027647257, 1.9994478, -1.1859154), Vec3(-0.17141521, 2.3418067, 0.6530088), Vec3(-0.58857125, -0.4184549, -0.70037234), Vec3(-0.66448915, -0.07116443, 0.9110449)], volume: 0.06756705, .. } at Transform { translation: Vec3(2.0933285, 1.4851933, 2.6735191), rotation: Quat(0.0, 0.0, 0.70710677, -0.70710677), scale: Vec3(2.8371136, 2.8371136, 2.8371136) }, b = Capsule { a: Vec3(-1.5569957, -0.0069132447, -1.2211134), b: Vec3(1.8888937, -0.634036, 0.46412838), radius: 1.063996 } at Transform { translation: Vec3(-1.573838, -2.850204, -0.79419756), rotation: Quat(0.0, 0.0, 0.70710677, -0.70710677), scale: Vec3(-2.7556775, -2.7556775, -2.7556775) }, vel = Vec3(4.6095076, -4.6095076, -4.6095076)
  got Contact(Some(CastHit { time: 0.0022234041, normal: Vec3(0.27388266, 0.38185284, 0.88270986), point: Vec3(0.91637325, 3.1447878, 0.6762346) }), Some(0.0022234041)), want (entry, exit) = Some((0.0022232921337424286, 0.4345838444332386)): the plane across the normal cuts 4.757e-3 into them, the point is 1.790e-7 outside a and 2.153e-7 outside b, and 0.000e0 from where they touch
  ```

- Cast Poly3d-Capsule @bevy Transform (mirrored), in `cast::bevy_transform_mirrored`:

  ```text
  a = Poly3d { vertices: [Vec3(-1.2761693, -3.009107, -1.527162), Vec3(1.860614, 0.8253584, -1.068754), Vec3(-2.0986152, -2.8999872, -0.6816932), Vec3(-1.4318613, -0.013772905, 0.89474857)], volume: 0.18386745, .. } at Transform { translation: Vec3(1.2143979, 0.7609482, -2.8924694), rotation: Quat(0.70710677, 0.0, 0.0, -0.70710677), scale: Vec3(-2.7950127, -2.7950127, -2.7950127) }, b = Capsule { a: Vec3(0.36885104, -0.32189447, -0.32696596), b: Vec3(0.5019425, -0.558509, 0.1555554), radius: 0.85241455 } at Transform { translation: Vec3(1.3928323, 2.5913248, -0.9437933), rotation: Quat(0.2414581, 0.62258804, 0.6247984, -0.4046097), scale: Vec3(1.0, 1.0, 1.0) }, vel = Vec3(9.324904, 9.324904, 9.324904)
  got Contact(Some(CastHit { time: 0.036603704, normal: Vec3(-0.5319876, -0.6717507, -0.5154997), point: Vec3(0.5405158, 1.5921816, -1.3089703) }), Some(0.036603704)), want (entry, exit) = Some((0.03660394401063026, 0.14962743130839343)): the plane across the normal cuts 1.445e-7 into them, the point is 2.364e-3 outside a and -8.603e-5 outside b, and 0.000e0 from where they touch
  ```

- Cast Poly3d-Capsule @bevy Transform and Transform3d (mirrored), in `cast::bevy_transform_and_transform3d`:

  ```text
  a = Poly3d { vertices: [Vec3(-1.1336473, 1.8208733, 1.6496418), Vec3(2.3030357, 2.4126163, -0.20312518), Vec3(2.4156442, 1.7109287, -0.27258074), Vec3(1.157028, -2.522263, -0.05086118)], volume: 0.16855264, .. } at Transform { translation: Vec3(2.585762, 0.7579355, 0.18667841), rotation: Quat(-0.6157674, -0.5488397, -0.29041895, -0.48503852), scale: Vec3(2.0727205, 2.0727205, 2.0727205) }, b = Capsule { a: Vec3(0.10782027, 1.1230229, -0.4694183), b: Vec3(0.10782027, -0.4048518, -0.4694183), radius: 0.41160333 } at Transform3d { translation: Vec3(-0.58804893, 0.8124268, -1.0042881), rotation: Quat(0.19855966, 0.2411945, 0.949861, -0.012775619), scale: 2.8386264 }, vel = Vec3(-8.479079, 0.0, -0.0)
  got Contact(Some(CastHit { time: 0.3401215, normal: Vec3(0.8521362, 0.21487021, -0.47717384), point: Vec3(-0.50660324, 1.4829276, -3.0374875) }), Some(0.3401215)), want (entry, exit) = Some((0.34012230244753966, 0.7023110805810032)): the plane across the normal cuts 3.661e-7 into them, the point is 3.941e-3 outside a and -8.880e-5 outside b, and 0.000e0 from where they touch
  ```

- Cast Poly3d-Capsule @Transform3d (huge), in `cast::transform3d_huge`:

  ```text
  a = Poly3d { vertices: [Vec3(-38.13867, -10925.343, -6242.618), Vec3(-11975.887, -9658.854, -13332.949), Vec3(9554.635, 13348.791, 17973.996), Vec3(4927.4014, 23300.238, 11289.199), Vec3(-10984.605, -17581.746, 1029.5356), Vec3(-14852.301, -7360.7114, 3195.104), Vec3(9840.434, 23909.34, 22451.389), Vec3(2218.6465, 18012.121, 21118.176)], volume: 4521223000000.0, .. } at Transform3d { translation: Vec3(17032.828, -10128.371, -19140.652), rotation: Quat(0.0, 1.0, 0.0, 0.0), scale: 2.3409011 }, b = Capsule { a: Vec3(-17599.453, 271.6963, -11560.73), b: Vec3(10186.708, -7073.2607, 13421.885), radius: 7661.7207 } at Transform3d { translation: Vec3(-4907.873, -11206.992, 25512.91), rotation: Quat(-0.13252313, -0.24040219, 0.4120564, 0.86882323), scale: 1.0 }, vel = Vec3(0.0, -0.0, 62821.723)
  got Contact(Some(CastHit { time: 1.1920984, normal: Vec3(0.9580046, 0.11774289, -0.2614649), point: Vec3(5523.326, -6353.2617, 41081.664) }), Some(1.1920984)), want (entry, exit) = Some((1.1920981953018122, 1.3107755574956073)): the plane across the normal cuts 2.578e1 into them, the point is 1.966e-5 outside a and -2.489e-3 outside b, and 0.000e0 from where they touch
  ```

- Cast Poly3d-Capsule @Transform3d (base), in `cast::transform3d`:

  ```text
  a = Poly3d { vertices: [Vec3(2.611186, -1.4636726, -2.0194142), Vec3(2.7057157, -1.322917, -2.0577917), Vec3(2.0424733, -2.7920566, 0.6245706), Vec3(-2.6266146, 1.9849639, -1.6361951)], volume: 0.41439414, .. } at Transform3d { translation: Vec3(-2.059448, -2.352017, 2.18498), rotation: Quat(0.23051892, -0.6375029, 0.20702833, -0.7054009), scale: 2.3331256 }, b = Capsule { a: Vec3(1.2445601, 0.55718505, 0.060408056), b: Vec3(-1.7777094, 0.55718505, 0.060408056), radius: 1.4420624 } at Transform3d { translation: Vec3(-0.8406706, 0.48997307, -2.0875626), rotation: Quat(0.46380195, -0.5455541, 0.09703892, -0.6912611), scale: 2.6367881 }, vel = Vec3(3.3886368, 7.445967, -9.869115)
  got Contact(Some(CastHit { time: 0.09787328, normal: Vec3(-0.554528, -0.32432783, 0.7663617), point: Vec3(-5.169931, 3.1522288, 2.838104) }), Some(0.09787328)), want (entry, exit) = Some((0.09787342852069555, 1.0872832551423133)): the plane across the normal cuts -3.356e-7 into them, the point is 3.324e-3 outside a and -1.594e-4 outside b, and 0.000e0 from where they touch
  ```

- Cast Poly3d-Capsule @Vec3 (huge), in `cast::vec3_huge`:

  ```text
  a = Poly3d { vertices: [Vec3(-1920.6709, -23777.057, 10745.907), Vec3(-5225.879, 21944.295, -4397.905), Vec3(10154.54, 4618.947, 9111.02), Vec3(-22571.465, 1197.3088, -7589.3457)], volume: 32488720000.0, .. } at Vec3(23693.195, -16910.215, -7269.67), b = Capsule { a: Vec3(-7199.6597, 4264.916, -467.21777), b: Vec3(-1115.8706, 5407.41, -11426.256), radius: 7246.632 } at Vec3(-25010.115, 15259.48, 19478.3), vel = Vec3(-64460.832, 31980.035, 24709.21)
  got Contact(Some(CastHit { time: 0.5785271, normal: Vec3(0.46056655, -0.2542384, -0.850436), point: Vec3(-22788.607, 18824.482, 1889.5693) }), Some(0.5785271)), want (entry, exit) = Some((0.578527664656294, 1.0262883450332123)): the plane across the normal cuts 3.579e-4 into them, the point is 2.220e1 outside a and -3.453e-1 outside b, and 0.000e0 from where they touch
  ```
