//! Minimal reproducers for known bugs, grouped by the backlog item that fixes them.
//!
//! Each `#[ignore]` reason names the item's `BACKLOG.md` details file. The item un-ignores its
//! tests when it lands and moves them under "Fixed bugs". The randomized suite
//! (`tests/randomized`) covers the same bugs more broadly.

use auburn3d::prelude::*;
use auburn3d::transformation::Transformation3d;
use glam::DVec3;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};
use std::fmt::Debug;

fn near(got: Option<f32>, want: f32) -> bool {
    got.is_some_and(|t| (t - want).abs() < 1e-3)
}

fn near_span(got: Option<(f32, f32)>, want: (f32, f32)) -> bool {
    got.is_some_and(|(a, b)| (a - want.0).abs() < 1e-3 && (b - want.1).abs() < 1e-3)
}

const X5: Vec3 = Vec3::new(5.0, 0.0, 0.0);

/// Draws numbers from -1 to 1, the same ones each time, by a xorshift.
fn drawn() -> impl FnMut() -> f32 {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        ((state >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

// Fixed bugs.

/// A box with only a support function, so that its casts go through the support functions.
#[derive(Debug)]
struct Crate(Vec3);

impl Shape for Crate {
    fn support(&self, dir: Vec3) -> Vec3 {
        self.0.copysign(dir)
    }
}

/// The GJK ray cast stalled short of the set for two boxes turned different ways, and took what
/// it reached for the exit: 0.4796, 0.06 further along the path than where they part. The ray
/// runs 6.5e-5 from a face of their Minkowski difference, at 1.1e-3 rad to it, and the simplex
/// went back to a triangle that reaches across the set beside that face, as near by rounding as
/// the one on it with the new point, and whose normal is 5e-4 rad off. Found by the randomized
/// suite at 1000 times the cases, for two `Box3d`s, which have the separating axis test now: see
/// `turned_boxes_part_where_they_do`.
#[test]
fn ray_cast_parts_turned_boxes_where_they_do() {
    let (a, ta, b, tb, vel) = parting_boxes();
    let r = Crate(a.half_size)
        .at(&ta)
        .toi_and_exit(&Crate(b.half_size).at(&tb), vel);
    assert!(near_span(r, (0.0, 0.469_951)), "{r:?}");
}

/// The same stall, found among 20 million pairs of a box turned by a quarter turn, as above,
/// and one turned any way, moving along an axis: 16.777, where they part at 15.942, 0.092
/// further along the path.
///
/// Its path leaves nearly along a face, so it is good to the tolerance over the angle between them:
/// nudged by 1e-4 and 0.01, the exit is up to 2.9e-3 off along the path, 0.026 in time.
#[test]
fn ray_cast_parts_a_box_turned_by_a_quarter_turn_where_they_do() {
    let a = Crate(Vec3::new(1.594_218, 1.498_185_4, 0.549_445_8));
    let ta = Transform3d {
        translation: Vec3::new(0.044_409_275, -0.837_713_7, 0.261_143_2),
        rotation: Quat::from_xyzw(-0.227_092_1, -0.737_215_16, 0.563_674_7, -0.295_320_03),
        scale: 1.0,
    };
    let b = Crate(Vec3::new(1.268_111_5, 1.227_741_8, 0.299_092_17));
    let tb = Transform3d {
        translation: Vec3::new(-2.849_666, -1.039_823_8, -0.601_810_93),
        rotation: Quat::from_xyzw(0.0, 0.0, 0.707_106_77, 0.707_106_77),
        scale: 1.0,
    };
    let vel = Vec3::new(0.0, -0.109_715_46, 0.0);
    let r = a.at(&ta).toi_and_exit(&b.at(&tb), vel);
    let near = |(entry, exit): (f32, f32)| entry == 0.0 && (exit - 15.942_11).abs() < 0.05;
    assert!(r.is_some_and(near), "{r:?}");
}

/// The boxes of [`ray_cast_parts_turned_boxes_where_they_do`], and how the first moves.
fn parting_boxes() -> (Box3d, Transform3d, Box3d, Transform3d, Vec3) {
    let a = Box3d::new(Vec3::new(0.402_245_94, 1.393_772_2, 1.127_872_1));
    let ta = Transform3d {
        translation: Vec3::new(-1.616_545_6, 0.069_453_72, -0.310_398_58),
        rotation: Quat::from_xyzw(-0.613_367_86, 0.302_434_15, -0.639_594_14, 0.351_045_3),
        scale: 1.0,
    };
    let b = Box3d::new(Vec3::new(1.112_700_8, 1.079_027_8, 0.782_723_37));
    let tb = Transform3d {
        translation: Vec3::new(-2.247_762_7, 0.770_112_04, -2.384_212_7),
        rotation: Quat::from_xyzw(0.0, 0.0, 0.707_106_77, 0.707_106_77),
        scale: 1.0,
    };
    (a, ta, b, tb, Vec3::new(-6.136_607_6, -0.0, 0.0))
}

/// A capsule of a game's own, with only a support function, so that its casts go through the
/// support functions.
struct Pill(Capsule);

impl Shape for Pill {
    fn support(&self, dir: Vec3) -> Vec3 {
        let c = self.0;
        let end = if dir.dot(c.b - c.a) >= 0.0 { c.b } else { c.a };
        end + dir.normalize_or_zero() * c.radius
    }
}

/// How far along `vel` a `Pill` of `capsule`, at `at`, enters `point` before the capsule's own
/// formula has it.
fn pill_early(capsule: Capsule, at: Vec3, point: Vec3, vel: Vec3) -> f32 {
    let (b, toi) = (Point.at(&point), |t: Option<f32>| t.expect("they meet"));
    let pill = toi(Pill(capsule).at(&at).toi(&b, vel));
    (toi(capsule.at(&at).toi(&b, vel)) - pill) * vel.length()
}

/// GJK's support points pile up near the touch, and on a capsule's side come from both of its
/// ends, so the ray cast's simplex had slivers, two points 0.02 apart and one 2 away: by the
/// normal of a face at its far corner, across its two long edges, `f32` put the ray's point
/// 1.5e-4 inside the face, where it was 2.3e-4 outside, and the cast entered 1.1e-4 early, from
/// 10 away. Found by the randomized suites' `far` tests at 1000 times the cases, in a few casts
/// of 2000, a game's own ball against a segment, or capsule against a point: the normal is now
/// at the corner across from the longest edge.
#[test]
fn ray_cast_takes_a_slivers_normal_from_its_short_edge() {
    let capsule = Capsule::new(
        Vec3::new(-1.439_361_3, -0.407_367_3, -1.327_239_6),
        Vec3::new(0.587_532, 1.349_674_5, 0.736_598_6),
        1.613_835_1,
    );
    let early = pill_early(
        capsule,
        Vec3::new(-3.779_544_6, 4.211_438_7, 8.644_733),
        Vec3::new(0.820_599_1, 1.068_251_6, 0.496_052_27),
        Vec3::new(3.890_352_5, -2.797_631_3, -6.078_788),
    );
    assert!(early.abs() < 4e-5, "{early}");
}

/// The same, where the ray's point, 1.6e-4 from a sliver's plane, was 1.9e-5 from it by the
/// normal at its far corner, within the ray cast's tolerance: it entered 8.2e-5 early.
#[test]
fn ray_cast_takes_a_slivers_distance_from_its_short_edge() {
    let capsule = Capsule::new(
        Vec3::new(-0.651_375_8, 0.185_630_89, -1.477_441_3),
        Vec3::new(0.286_776_45, -0.832_335_23, 1.040_487),
        0.747_825_86,
    );
    let early = pill_early(
        capsule,
        Vec3::new(-1.437_407_6, 12.691_003, -1.789_911_9),
        Vec3::new(0.537_770_03, 2.609_394_6, -1.659_498_5),
        Vec3::new(1.335_635_7, -6.041_072, 0.215_988_68),
    );
    assert!(early.abs() < 4e-5, "{early}");
}

/// A ball of a game's own, with only a support function, so that its casts go through the
/// support functions, where it is curved.
struct Round(f32);

impl Shape for Round {
    fn support(&self, dir: Vec3) -> Vec3 {
        dir.normalize_or_zero() * self.0
    }
}

fn at(translation: [f32; 3], rotation: [f32; 4], scale: f32) -> Transform3d {
    let [x, y, z, w] = rotation;
    Transform3d {
        translation: Vec3::from(translation),
        rotation: Quat::from_xyzw(x, y, z, w),
        scale,
    }
}

/// From 1e4 away, the support points are rounded to 1e-3, and a `Round` that touched a box's
/// edge, beyond the face its normal was left on, 6e-3 rad from where it touched, put the point
/// 4.3e-2 along the face: the support point jumped back across the face, which Newton's
/// method on where the support points are took for a flat way, and stopped. Found by the
/// randomized suites' `far` tests at 100 times the cases.
#[test]
fn a_round_touches_past_a_faces_edge_from_far_away() {
    let ta = at(
        [10_002.645, -10_001.737, 9_999.104],
        [0.0, 0.707_106_77, 0.0, 0.707_106_77],
        2.265_372,
    );
    let b = Box3d::new(Vec3::new(0.846_022_25, 0.898_981_1, 0.477_037_73));
    let tb = at(
        [10_001.758, -10_002.014, 9_998.957],
        [0.376_826_2, -0.393_540_68, -0.836_514_53, -0.058_062_922],
        1.0,
    );
    let vel = Vec3::new(-2.284_907_8, -0.726_158_4, -0.463_946_9);
    let hit = Round(1.822_148_1).at(&ta).cast(&b.at(&tb), vel);
    let want = Vec3::new(10_002.689, -10_001.724, 9_999.145_5);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 5e-3), "{hit:?}, {off:?} off");
}

/// From a sliver, a `Round` whose center was 2e-6 from its edge went out 0.24 rad off the
/// shortest way, 4.8e-7 further, where the turn of the normal where it left stepped by 6e-3 rad
/// at a time: along a flat way where `a` touches an edge, the normal turns by the depth over
/// the radius, whatever the way out. Found by the randomized suites' `tiny` tests at 100 times
/// the cases, and fixed by doubling a step by the turn while the set reached less far along it,
/// which it no longer needs.
#[test]
fn a_round_goes_out_of_a_sliver_the_shortest_way() {
    let ta = at(
        [-0.000_233_965_33, 5.323_981e-5, -0.000_113_528_964],
        [0.202_187_9, 0.416_680_84, -0.880_240_6, -0.103_313_94],
        2.987_109_2,
    );
    let b = Poly3d::new(vec![
        Vec3::new(-2.211_545_3e-5, -4.961_828e-5, -0.000_124_513_07),
        Vec3::new(-4.195_706_4e-5, -3.654_875e-5, -0.000_105_175_26),
        Vec3::new(-2.048_124_4e-5, 6.885_329_6e-9, -0.000_110_340_654),
        Vec3::new(8.068_342e-6, -3.747_011e-6, 4.761_095_6e-6),
    ]);
    let tb = at(
        [-0.000_154_895_34, 7.703_504_5e-5, -0.000_132_877_87],
        [-0.762_563_5, 0.063_886_61, -0.426_465_8, 0.482_226_46],
        1.0,
    );
    let vel = Vec3::new(0.0, 0.0, -0.000_656_689_9);
    let hit = Round(0.000_190_926_37).at(&ta).cast(&b.at(&tb), vel);
    // The normal of the face across which it goes out.
    let want = Vec3::new(-0.160_897_52, 0.844_004_4, 0.511_633_2);
    let off = hit.map(|hit| hit.normal.angle_between(want));
    assert!(
        off.is_some_and(|off| off < 1e-2),
        "{hit:?}, {off:?} rad off"
    );
}

/// GJK's points on a capsule's side, both nearly below the ray's, were found again along the
/// normal tilted away from the ray's point, any way across the side: both came back at one
/// end, and Newton's method on where they are put the point 5.4e-3 from where a `Round`
/// touched the side. Each is tilted away from the simplex's middle now. Found, as the five
/// below, by the randomized suites at 1000 times the cases.
#[test]
fn a_round_touches_a_capsules_side_where_it_does() {
    let hit = Round(1.930_029_6)
        .at(&Vec3::new(-0.621_984, 1.469_964_5, -0.709_936_6))
        .cast(
            &Capsule::new(
                Vec3::new(-0.767_238_9, 0.009_951_83, -0.623_290_2),
                Vec3::new(1.213_470_7, -0.268_841_92, -0.166_856_29),
                1.309_761,
            )
            .at(&Vec3::new(-2.224_235_5, -1.837_622_9, -2.202_491_8)),
            Vec3::new(-2.310_025, -4.990_917_7, -1.688_185_7),
        );
    let want = Vec3::new(-0.979_698_1, -0.932_005_64, -1.790_422_1);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 5e-4), "{hit:?}, {off:?} off");
}

/// The exits along the ways out of a polyhedron that a `Round` overlaps are good only to the
/// ray cast's tolerance of the set's length, 5e-5 here, while near the shortest way they differ
/// by 5e-6: the steps toward it were taken for further, and the point was left 3.7e-3 from
/// where it went out. The ways out are compared by how far the set reaches along them now.
#[test]
fn a_round_goes_out_of_a_polyhedron_the_shortest_way() {
    let b = Poly3d::new(vec![
        Vec3::new(1.735_798_5, -0.166_524, -2.684_205_5),
        Vec3::new(-2.991_081_2, -1.676_317_7, 1.242_627_6),
        Vec3::new(1.762_505_2, 0.963_191_57, 0.489_824),
        Vec3::new(1.120_184_5, -2.378_005, -1.113_643_2),
        Vec3::new(-1.582_608_6, -3.525_987_1, 0.922_778_4),
        Vec3::new(2.347_650_5, 1.909_973_9, -2.127_753_3),
    ]);
    let ta = at(
        [-1.585_698_4, -1.630_509_5, 0.933_890_8],
        [-0.804_903, -0.455_049_25, -0.256_584_02, -0.281_471_5],
        1.057_119_8,
    );
    let tb = at(
        [-0.002_306_699_8, -1.212_291_6, 2.565_901_8],
        [0.0, 0.0, 0.0, 1.0],
        1.0,
    );
    let vel = Vec3::new(3.551_605_2, 1.708_146_2, 4.426_471_7);
    let hit = Round(1.947_028).at(&ta).cast(&b.at(&tb), vel);
    let want = Vec3::new(-0.651_168_8, -2.140_490_5, 1.862_741_8);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 5e-4), "{hit:?}, {off:?} off");
}

/// From far away, the point where a `Round` touched a box's face was taken from the box's corner
/// beside it, which held the ray's point within a rounding as well as the `Round`'s own point
/// did, and 1e-4 better: it was 5.9e-2 from where they touched. The point is now taken only from
/// a shape whose face along the normal is one point.
#[test]
fn a_round_touches_a_boxs_face_by_its_own_point_from_far_away() {
    let ta = at(
        [10_002.331, -9_999.47, 9_999.07],
        [0.0, 0.0, 0.707_106_77, -0.707_106_77],
        2.493_150_5,
    );
    let b = Box3d::new(Vec3::new(0.154_035_88, 1.894_785_8, 0.105_107_07));
    let tb = at(
        [10_000.104_5, -9_999.473, 10_002.094],
        [0.707_106_77, 0.0, 0.0, -0.707_106_77],
        0.529_424_67,
    );
    let vel = Vec3::new(-1.190_675, 0.875_002_44, 1.070_564_4);
    let hit = Round(1.862_829_3).at(&ta).cast(&b.at(&tb), vel);
    let want = Vec3::new(10_000.187, -9_999.47, 10_001.091);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 1e-2), "{hit:?}, {off:?} off");
}

/// From far away, Newton's method measured how far the face missed from the ray's point, the
/// radius above the cores', so that a normal tilted along a capsule's side missed by the radius
/// times the tilt, and drifted along it: the point was 4.5e-2 from where a `Round` touched.
#[test]
fn a_round_touches_a_capsule_where_it_does_from_far_away() {
    let ta = at(
        [9_998.604_5, -10_000.255, 10_002.757],
        [0.951_306_7, 0.044_546_932, 0.117_359_43, 0.281_527_5],
        2.320_165_2,
    );
    let b = Capsule::new(
        Vec3::new(-1.067_732_1, -1.187_812_8, -0.538_034_5),
        Vec3::new(0.479_136_05, 0.305_137_46, 0.871_926_5),
        1.315_142_2,
    );
    let tb = at(
        [10_000.58, -10_002.196, 9_997.497],
        [0.0, 0.707_106_77, 0.0, 0.707_106_77],
        1.593_827_7,
    );
    let vel = Vec3::new(2.918_511_9, -3.689_561_4, -6.535_226_3);
    let hit = Round(0.785_983_4).at(&ta).cast(&b.at(&tb), vel);
    let want = Vec3::new(9_999.456, -10_002.385, 10_000.395_5);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 1e-2), "{hit:?}, {off:?} off");
}

/// From far away, Newton's method took a triangle's face for where a `Round` went out of a
/// polyhedron, as along each of two ways across it the support point jumped across the face,
/// where it was 2.6e-2 past the face's slanted edge, on the curve beyond: the point was 4.4e-2
/// from where it went out, and the normal 1e-2 rad off. The face missed the point by where GJK's
/// points, found again, were on it, which were not where its edge was. Found, as the five below,
/// by the randomized suites at 1000 times the cases.
#[test]
fn a_round_goes_out_past_a_slanted_edge_from_far_away() {
    let b = Poly3d::new(vec![
        Vec3::new(0.390_664_13, 2.337_187_8, -1.307_179_9),
        Vec3::new(0.675_953_9, 1.418_077_7, -1.541_726_4),
        Vec3::new(1.880_82, -2.573_957_2, 0.564_148_8),
        Vec3::new(-0.315_087_62, -1.999_251_2, -0.624_945_6),
        Vec3::new(-1.009_429_3, 0.443_281_53, 0.635_986_27),
    ]);
    let ta = at(
        [9_998.536, -10_002.991, 10_002.407],
        [-0.540_794_6, -0.269_713_25, 0.329_552_17, 0.725_390_4],
        2.483_392_2,
    );
    let tb = at(
        [9_997.061, -10_000.611, 10_000.733],
        [-0.209_892_2, 0.145_568_37, 0.757_072_4, -0.601_328_97],
        1.0,
    );
    let vel = Vec3::new(-2.395_855, 5.674_038_4, -4.282_025);
    let hit = Round(1.046_013_1).at(&ta).cast(&b.at(&tb), vel);
    let want = Vec3::new(9_998.763, -10_001.554, 10_000.502);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 1e-2), "{hit:?}, {off:?} off");
}

/// A huge `Round` touched a polyhedron's edge 9.2e-4 rad past one of its faces, which GJK's
/// three points, found again, spanned only as far as another edge, 8750 from the point where
/// the face's edge was 17 from it: Newton's method took the face for flat both ways, and the
/// point was 26 from where they touched.
#[test]
fn a_huge_round_touches_past_a_faces_edge() {
    let ta = at(
        [-18_005.404, -29_417.814, -8_585.086],
        [0.816_198_9, -0.331_141_5, -0.457_762_24, 0.120_906_18],
        1.114_766_8,
    );
    let b = Poly3d::new(vec![
        Vec3::new(-4_931.781_7, -614.553_2, 1_663.101_1),
        Vec3::new(8_198.638, -4_251.067, -2_240.28),
        Vec3::new(16_277.923, 6_466.962_4, 12_487.106),
        Vec3::new(-14_925.319, -9_926.141, -20_987.502),
        Vec3::new(-18_914.52, -7_186.05, -11_863.327),
        Vec3::new(16_728.754, 6_142.654, -7_286.276),
        Vec3::new(-8_483.3, -11_585.596, -6_114.378),
        Vec3::new(-3_523.669_4, -149.283_45, -14_882.141),
    ]);
    let tb = at(
        [21_947.523, 8_384.316, 15_107.816],
        [-0.127_707_05, -0.488_039_17, -0.753_771_66, -0.421_113_88],
        2.682_916_9,
    );
    let vel = Vec3::new(36_546.59, 33_283.418, 24_952.969);
    let hit = Round(18_022.166).at(&ta).cast(&b.at(&tb), vel);
    let want = Vec3::new(1_124.86, -19_103.14, -1_632.612_5);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 2.0), "{hit:?}, {off:?} off");
}

/// A tiny `Round` touched a prism's end, a pentagon, where GJK's points were three of its
/// corners, which held the point 3e-7 from the fifth's corner only as each was found along
/// another normal, and so as far off: the point was 3.3e-7 from where they touched, a third of
/// the tiny tests' tolerance.
#[test]
fn a_tiny_round_touches_a_pentagon_where_it_does() {
    let ta = at(
        [-0.000_146_096_51, -3.734_108_8e-6, -0.000_162_973_37],
        [0.104_425_16, -0.177_036_37, 0.971_890_3, -0.114_816_81],
        0.958_114_3,
    );
    let b = Poly3d::new(vec![
        Vec3::new(7.805_967_5e-5, 0.000_153_818_7, -7.241_972e-5),
        Vec3::new(7.805_967_5e-5, 0.000_153_818_7, -2.894_765_2e-5),
        Vec3::new(0.000_108_537_075, 4.469_117e-6, -7.241_972e-5),
        Vec3::new(0.000_108_537_075, 4.469_117e-6, -2.894_765_2e-5),
        Vec3::new(0.000_108_797_73, 3.876_47e-5, -7.241_972e-5),
        Vec3::new(0.000_108_797_73, 3.876_47e-5, -2.894_765_2e-5),
        Vec3::new(-4.911_77e-5, 4.602_528_5e-5, -7.241_972e-5),
        Vec3::new(-4.911_77e-5, 4.602_528_5e-5, -2.894_765_2e-5),
        Vec3::new(-3.090_932_3e-6, -0.000_124_834_94, -7.241_972e-5),
        Vec3::new(-3.090_932_3e-6, -0.000_124_834_94, -2.894_765_2e-5),
    ]);
    let tb = at(
        [0.000_224_943_88, 1.046_404_9e-5, 4.352_932e-5],
        [0.0, 0.707_106_77, 0.0, 0.707_106_77],
        1.092_159_9,
    );
    let vel = Vec3::splat(0.000_404_430_26);
    let hit = Round(0.000_194_861_57).at(&ta).cast(&b.at(&tb), vel);
    let want = Vec3::new(0.000_145_849_97, 0.000_101_511_09, -5.772_817e-5);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 5e-8), "{hit:?}, {off:?} off");
}

/// A tiny `Pill`'s normal was on its rounding beside a face of a polyhedron, which it touched,
/// within 2.5e-3 rad: tilted toward the point, the support point jumped onto the face, but the
/// other way, it jumped too, past 2.5e-3 rad, so Newton's method took both ways for flat and
/// left the normal there, and the plane across it cut 5e-7 into the shapes.
#[test]
fn a_tiny_pill_touches_a_face_beside_its_rounding() {
    let capsule = Capsule::new(
        Vec3::new(-0.000_122_884_67, -0.000_151_143_4, -6.490_02e-5),
        Vec3::new(2.139_664_9e-5, 0.000_154_199_62, 7.376_354e-5),
        9.109_42e-5,
    );
    let ta = at(
        [-4.940_925_3e-5, 0.000_166_364_51, 4.060_854_6e-5],
        [0.534_245_6, -0.428_565_98, 0.610_647_9, 0.397_519_8],
        1.802_079_9,
    );
    let vertices = vec![
        Vec3::new(-0.000_164_055_08, 0.000_179_065_86, -0.000_245_306_3),
        Vec3::new(5.875_437_6e-5, -0.000_188_624_69, -0.000_148_984_08),
        Vec3::new(-0.000_115_810_5, 0.000_130_841_04, -0.000_218_084_39),
        Vec3::new(0.000_127_828_07, -0.000_275_642_5, 0.000_125_109_3),
        Vec3::new(4.100_718_8e-5, -0.000_164_973_68, -0.000_152_659_84),
        Vec3::new(-0.000_144_206_58, 0.000_139_056_43, 0.000_153_150_69),
        Vec3::new(-0.000_171_231_02, 0.000_202_604_4, 3.436_930_6e-5),
        Vec3::new(-0.000_132_243_24, 0.000_156_398_44, -2.020_225_7e-5),
    ];
    let tb = at(
        [-0.000_134_285_4, -0.000_253_481_97, -0.000_229_864_93],
        [-0.328_585_27, -0.169_609_6, -0.808_574_4, -0.457_680_88],
        2.127_761,
    );
    let vel = Vec3::new(0.000_661_444_85, -0.000_661_444_85, -0.000_661_444_85);
    let b = Poly3d::new(vertices.clone());
    let hit = Pill(capsule)
        .at(&ta)
        .cast(&b.at(&tb), vel)
        .expect("they touch");
    // How far apart the plane across the normal keeps them once `a` has moved: in `f64`, as the
    // tiny tests' tolerance is 2e-7.
    let world = |t: &Transform3d, p: Vec3| (t.translation + t.rotation * (p * t.scale)).as_dvec3();
    let n = hit.normal.as_dvec3();
    let shift = (vel * hit.time).as_dvec3();
    let on_a = [capsule.a, capsule.b].map(|p| (world(&ta, p) + shift).dot(n));
    let on_b = vertices.iter().map(|&p| world(&tb, p).dot(n));
    let gap = on_a[0].min(on_a[1])
        - f64::from(capsule.radius * ta.scale)
        - on_b.fold(f64::NEG_INFINITY, f64::max);
    assert!(gap > -5e-8, "{hit:?}, the plane cuts {:e} into them", -gap);
}

/// From far away, a `Round` went out of a polyhedron past its face's edge, as Newton's method
/// took the way the support point jumped across that face, 39° from the edge, for flat: the miss
/// across it was then along the edge, and the point was 4e-2 from where it went out.
#[test]
fn a_round_goes_out_past_an_edge_from_far_away() {
    let ta = at(
        [10_002.963, -10_000.898, 10_002.744],
        [-0.879_389_35, -0.226_573_9, 0.076_094_89, 0.411_762_33],
        1.665_541_4,
    );
    let b = Poly3d::new(vec![
        Vec3::new(-0.908_926_67, 2.267_426_7, 2.079_898_8),
        Vec3::new(-2.143_689_2, 1.968_201_6, 2.137_980_7),
        Vec3::new(3.446_909, 1.561_981_9, 1.331_587_7),
        Vec3::new(-2.700_288_8, 1.321_061_8, 2.256_623_7),
        Vec3::new(-0.342_754_54, -0.925_476_73, -2.352_428_4),
    ]);
    let tb = at(
        [9_999.593, -9_999.352, 10_000.572],
        [0.787_653_5, 0.042_935_774, 0.366_394_9, 0.493_470_73],
        1.0,
    );
    let vel = Vec3::new(-3.529_787, 1.033_259_6, -1.948_301_4);
    let hit = Round(1.614_581_8).at(&ta).cast(&b.at(&tb), vel);
    let want = Vec3::new(10_002.003, -10_000.104, 10_003.044);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 2e-2), "{hit:?}, {off:?} off");
}

/// From far away, the support points are rounded to 1e-3, and GJK's normal was 9.9e-4 rad off a
/// face 0.4 across, which a `Round` touched: the support points along it tilted by `TILT` were
/// one corner, and the point was left 3.6e-2 from where they touched, by GJK's points.
#[test]
fn a_round_touches_a_small_face_from_far_away() {
    let ta = at(
        [10_002.988, -10_000.666, 9_999.133],
        [0.561_923_8, 0.343_059_1, 0.470_965_65, -0.587_148_6],
        2.914_015_3,
    );
    let b = Poly3d::new(vec![
        Vec3::new(-0.422_597_44, 1.850_465_5, -0.612_450_96),
        Vec3::new(-0.422_597_44, 1.850_465_5, 1.583_586_8),
        Vec3::new(-0.547_926_4, -0.194_515_66, -0.612_450_96),
        Vec3::new(-0.547_926_4, -0.194_515_66, 1.583_586_8),
        Vec3::new(-0.288_991_3, -2.978_590_7, -0.612_450_96),
        Vec3::new(-0.288_991_3, -2.978_590_7, 1.583_586_8),
        Vec3::new(0.065_783_456, -2.442_911_6, -0.612_450_96),
        Vec3::new(0.065_783_456, -2.442_911_6, 1.583_586_8),
    ]);
    let tb = at(
        [9_998.832, -10_000.14, 10_001.195],
        [-0.192_724_1, 0.291_459_92, -0.935_911_8, -0.044_473_47],
        0.304_502_58,
    );
    let vel = Vec3::new(-3.977_779_4, 0.792_201_7, 2.905_281_5);
    let hit = Round(1.214_532_1).at(&ta).cast(&b.at(&tb), vel);
    let want = Vec3::new(9_998.998, -10_000.435, 10_001.181);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 1e-2), "{hit:?}, {off:?} off");
}

/// Two capsules' cores nearly met past the end of one, where the other leaves on the rounded
/// edge whatever the way out across it: the exit changed by under 1e-9 while the way out went
/// 3.4e-3 rad past the edge's normals, where the set reached 7e-7 further, 3.5 times the `tiny`
/// tests' slack. Found by the randomized suites at 1000 times the cases.
#[test]
fn a_pill_goes_out_of_a_pill_square_to_where_their_cores_are_nearest() {
    let a = Pill(Capsule::new(
        Vec3::new(-9.274_323e-5, -5.939_182_7e-5, 0.000_159_885_94),
        Vec3::new(6.453_793e-5, 0.000_107_611_31, -0.000_120_069_83),
        0.000_161_053_69,
    ));
    let ta = at(
        [-0.000_178_391_78, -6.328_453e-5, 7.874_894e-5],
        [0.479_527_18, -0.342_725_96, 0.794_839_4, -0.144_301_73],
        1.621_381_5,
    );
    let b = Pill(Capsule::new(
        Vec3::new(-8.580_099e-5, 8.046_401_5e-6, -0.000_129_542_92),
        Vec3::new(-2.087_724_4e-5, -7.071_072e-5, 0.000_112_699_796),
        0.000_174_228_77,
    ));
    let tb = at(
        [-0.000_266_978_2, -0.000_262_603_22, 0.000_242_813_99],
        [-0.243_024_68, 0.767_633_74, 0.474_586_13, -0.355_591_77],
        2.261_850_8,
    );
    let vel = Vec3::new(0.000_618_644, -0.000_618_644, 0.000_618_644);
    let hit = a.at(&ta).cast(&b.at(&tb), vel).expect("they overlap");
    // How far the set of the moves that put `a` onto `b` reaches along `n`, which along the
    // shortest way out, from where their cores are nearest, the end of `b`'s, to `a`'s, is how
    // deep they are.
    let reach = |n: Vec3| {
        let ends = |c: Capsule, t: &Transform3d| {
            [c.a, c.b].map(|p| (t.translation + t.rotation * (p * t.scale)).dot(n))
        };
        let (on_a, on_b) = (ends(a.0, &ta), ends(b.0, &tb));
        on_b[0].max(on_b[1]) + b.0.radius * tb.scale - on_a[0].min(on_a[1]) + a.0.radius * ta.scale
    };
    let further = reach(hit.normal) - reach(Vec3::new(0.335_165, -0.287_023, -0.897_375));
    assert!(
        further < 5e-8,
        "{hit:?}, the set reaches {further:e} further"
    );
}

/// Two capsules 99,216 deep in each other, 2,160 short of where their cores cross, so that the
/// set of the moves that put one onto the other is nearly a ball about the origin, and EPA
/// stops on a way out 0.13 rad off. The way out is brought from there to where the set's face
/// along it holds the point straight out from the origin, by Newton's method on where the
/// support points are: its step went past the normals of the edge that the way out is square
/// on to, where the support point jumps to the edge's other end, and it stopped where it
/// started, with the set reaching 25 further, 1.3 times the `huge` tests' slack. Kept only
/// where the set's normal where `a` leaves is the way out, as it is now, the way out is found
/// from EPA's as it was before. Found by the randomized suites at 20 times the cases, before
/// that check. With `b` nudged by 0.01 to 30, the way out it finds reaches 6 further at most,
/// of 2000 nudges each, so the test allows half the slack: a platform rounds otherwise.
#[test]
fn a_huge_pill_goes_out_of_a_pill_it_is_deep_in_the_shortest_way() {
    let a = Pill(Capsule::new(
        Vec3::new(-3_038.703_1, 2_408.952_4, -9_334.449),
        Vec3::new(611.090_94, 4_141.684_6, 12_895.625),
        19_076.012,
    ));
    let ta = at(
        [-5_661.144_5, -24_408.768, 26_130.16],
        [0.0, 0.0, 0.707_106_77, 0.707_106_77],
        2.953_656_2,
    );
    let b = Pill(Capsule::new(
        Vec3::new(-7_248.642_6, -1_115.269_5, 2_679.734_9),
        Vec3::new(9_290.443, 11_080.479, 6_648.667_5),
        15_158.553,
    ));
    let tb = at(
        [-15_738.348, -13_973.071, -12_160.797],
        [-0.563_818_75, -0.733_075_86, 0.231_227_43, -0.302_062_87],
        2.970_693_6,
    );
    let vel = Vec3::new(-20_903.492, 17_483.508, -49_932.074);
    let hit = a.at(&ta).cast(&b.at(&tb), vel).expect("they overlap");
    // How far the set of the moves that put `a` onto `b` reaches along `n`, which along the
    // shortest way out, from where their cores are nearest, is how deep they are.
    let reach = |n: Vec3| {
        let ends = |c: Capsule, t: &Transform3d| {
            [c.a, c.b].map(|p| (t.translation + t.rotation * (p * t.scale)).dot(n))
        };
        let (on_a, on_b) = (ends(a.0, &ta), ends(b.0, &tb));
        on_b[0].max(on_b[1]) + b.0.radius * tb.scale - on_a[0].min(on_a[1]) + a.0.radius * ta.scale
    };
    let further = reach(hit.normal) - reach(Vec3::new(0.277_786_2, 0.646_063, 0.710_941_2));
    assert!(further < 10.0, "{hit:?}, the set reaches {further} further");
}

/// A `Round` 51,610 deep in a `Pill`, its center 96 from the capsule's core, so that the set of
/// the moves that put one onto the other is nearly a ball about the origin: every way out is
/// within 192 of the shortest, and EPA stops on one 1.9 rad off. From there the way out went by
/// Newton's method on how far the normal where `a` leaves turns from it, which changes by 2e-3
/// of the tilt there, within that normal's rounding: with `b` nudged by 0.01, it stopped more
/// than the `huge` tests' slack of 20 past the shortest way, 122 at most, on 57% of 2000
/// nudges, and on 3.6% while a step that found no slope was doubled (#189 to #213). The case as
/// drawn, found by the randomized suites at 1000 times the cases, passed by rounding on x86-64
/// and failed on macOS, 21.75 past (#219). The way out now goes down how far the set reaches,
/// by its support points: of 2000 nudges each of 0.01, 1, 30 and 300, the furthest is 0.21
/// past the shortest way, so the test allows 2, a tenth of the slack, over 50 of each: in a
/// debug build, EPA checks its polytope at every step, and each cast takes 6 ms.
#[test]
fn a_round_deep_in_a_pill_near_its_core_goes_out_the_shortest_way() {
    let a = Pill(Capsule::new(
        Vec3::new(2_377.381_8, -5_327.553, -1_207.723_4),
        Vec3::new(1_363.963_9, -6_186.250_5, 399.206_85),
        15_810.473,
    ));
    let ta = at(
        [-21_017.656, 15_132.172, 2_091.412],
        [-0.936_760_66, 0.244_532_84, -0.248_671_03, 0.029_081_438],
        1.983_877_9,
    );
    let (b, scale) = (Round(10_398.621), 1.956_078_3);
    let vel = Vec3::splat(63_752.34);
    let ends = [a.0.a, a.0.b].map(|p| (ta.translation + ta.rotation * (p * ta.scale)).as_dvec3());
    let radii = f64::from(a.0.radius * ta.scale) + f64::from(b.0 * scale);
    // Each nudge's coordinates are drawn from -1 to 1.
    let mut draw = drawn();
    for nudge in [0.01, 1.0, 30.0, 300.0] {
        for _ in 0..50 {
            let center = Vec3::new(-13_378.637, 23_753.441, 6_169.086)
                + Vec3::new(draw(), draw(), draw()) * nudge;
            let tb = at(
                center.into(),
                [0.0, 0.0, 0.707_106_77, -0.707_106_77],
                scale,
            );
            let hit = a.at(&ta).cast(&b.at(&tb), vel).expect("they overlap");
            assert_eq!(hit.time, 0.0, "{hit:?}");
            // How far the set of the moves that put `a` onto `b` reaches along the way out,
            // and how deep they are, which is how far it reaches along the shortest: the radii
            // less how far `b`'s center is from `a`'s core.
            let c = center.as_dvec3();
            let n = hit.normal.as_dvec3();
            let reach = (c - ends[0]).dot(n).max((c - ends[1]).dot(n)) + radii;
            let along = ends[1] - ends[0];
            let s = ((c - ends[0]).dot(along) / along.length_squared()).clamp(0.0, 1.0);
            let depth = radii - (ends[0] + along * s - c).length();
            let further = reach - depth;
            assert!(
                further < 2.0,
                "`b` at {center:?}: {hit:?}, the set reaches {further} further than {depth}"
            );
        }
    }
}

/// A game's own shape was asked for its support points in the world, each rounded where it was,
/// by 1e-3 at 1e4 from the origin, which
/// turned 8% of its ways out by more than 1e-2 rad, up to 0.19, before Newton's method on the turn
/// brought most of them back. It is measured from its own origin now, so where the
/// shapes' places are exact, as here, so is every answer but the point, which is in the world.
#[test]
fn a_round_far_from_the_origin_answers_as_near_it() {
    let mut draw = drawn();
    let far = Vec3::new(8_192.0, -8_192.0, 8_192.0);
    let (round, square) = (Round(0.8), Box3d::new(Vec3::new(0.7, 1.1, 0.4)));
    let pill = Pill(Capsule::new(
        Vec3::new(-0.8, 0.3, 0.0),
        Vec3::new(0.9, 0.2, -0.5),
        0.6,
    ));
    let mut hits = 0;
    for i in 0..500 {
        let mut place = || {
            // To a 1024th, which `f32` holds as far away as `far`.
            let p = Vec3::new(draw(), draw(), draw()) * 1.5;
            let t = Transform3d {
                translation: (p * 1024.0).round() / 1024.0,
                rotation: Quat::from_xyzw(draw(), draw(), draw(), draw()).normalize(),
                scale: 1.5 + draw(),
            };
            let away = Transform3d {
                translation: t.translation + far,
                ..t
            };
            [t, away]
        };
        let ([t, t_away], [u, u_away]) = (place(), place());
        let vel = Vec3::new(draw(), draw(), draw());
        macro_rules! check {
            ($a:expr, $b:expr) => {
                let near = ($a.at(&t), $b.at(&u));
                let away = ($a.at(&t_away), $b.at(&u_away));
                let what = concat!(stringify!($a), " and ", stringify!($b));
                assert_eq!(
                    near.0.collides(&near.1),
                    away.0.collides(&away.1),
                    "{i}: {what}"
                );
                assert_eq!(
                    near.0.penetrates(&near.1),
                    away.0.penetrates(&away.1),
                    "{i}: {what}"
                );
                let [near, away] =
                    [near.0.cast(&near.1, vel), away.0.cast(&away.1, vel)].map(|hit| {
                        hits += usize::from(hit.is_some());
                        hit.map(|hit| (hit.time, hit.normal))
                    });
                assert_eq!(near, away, "{i}: {what}");
            };
        }
        check!(round, square);
        check!(round, pill);
        check!(pill, square);
    }
    assert!(hits > 1500, "{hits} hits");
}

/// Two balls of a game's own with the same center, or one on a point: GJK's first two points are
/// opposite, with the origin on the edge between them but for a rounding, and it turned around
/// that edge until it gave up, on 1.1% of balls drawn so, and 0.2% of points. In the world, far
/// from its origin, the centers were a rounding apart, which hid it. Found by the randomized
/// suites' `deep` tests at 1000 times the cases, once each shape was measured from its own origin.
#[test]
fn a_round_overlaps_what_is_at_its_center() {
    let mut draw = drawn();
    for center in [Vec3::ZERO, Vec3::new(9_998.0, -10_002.0, 10_001.0)] {
        for i in 0..2000 {
            let (r, s) = (1.2 + draw(), 1.2 + draw());
            let t = Transform3d {
                translation: center,
                rotation: Quat::from_xyzw(draw(), draw(), draw(), draw()).normalize(),
                scale: 1.0,
            };
            let (a, b) = (Round(r), Ball::new(s));
            let (a, b) = (a.at(&t), b.at(&t));
            assert!(a.collides(&b) && b.collides(&a), "{r} and {s} at {t:?}");
            assert!(a.collides(&Point.at(&center)), "{r} at {t:?}");
            // EPA checks its polytope at every step in a debug build, so a few go out.
            if i % 100 != 0 {
                continue;
            }
            let hit = a.cast(&b, Vec3::ZERO);
            assert!(hit.is_some(), "{r} and {s} at {t:?}: no hit");
            // Any way out is the shortest.
            let depth = a.penetrates(&b).map(Vec3::length);
            assert!(
                depth.is_some_and(|depth| (depth - r - s).abs() < 1e-2 * (r + s)),
                "{r} and {s} at {t:?}: {depth:?} deep"
            );
        }
    }
}

/// How far `p` is outside the hull of `points`, in `f64`, by brute force: as far as from the
/// nearest of the triangles through three of them, or not at all, if no plane through three of
/// them that has the rest on one side has `p` on the other.
fn outside(p: DVec3, points: &[DVec3]) -> f64 {
    let mut nearest = f64::INFINITY;
    // Fewer than four are a segment, or flat, with no inside.
    let mut cut_off = points.len() < 4;
    for (i, &a) in points.iter().enumerate() {
        for (j, &b) in points.iter().enumerate().skip(i + 1) {
            let along = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            nearest = nearest.min((a + (b - a) * along - p).length());
            for &c in &points[j + 1..] {
                let n = (b - a).cross(c - a).normalize();
                let side = |q: DVec3| (q - a).dot(n);
                // Over the triangle, its plane is the nearest of it, and otherwise an edge.
                let edges = [(a, b), (b, c), (c, a)];
                if edges
                    .iter()
                    .all(|&(u, v)| (v - u).cross(p - u).dot(n) >= 0.0)
                {
                    nearest = nearest.min(side(p).abs());
                }
                let (lo, hi) = points.iter().fold((0.0_f64, 0.0_f64), |(lo, hi), &q| {
                    (lo.min(side(q)), hi.max(side(q)))
                });
                cut_off |= (lo > -1e-9 && side(p) < 0.0) || (hi < 1e-9 && side(p) > 0.0);
            }
        }
    }
    if cut_off { nearest } else { 0.0 }
}

fn wide(v: Vec3) -> DVec3 {
    DVec3::new(v.x.into(), v.y.into(), v.z.into())
}

/// `points`, in a shape's frame, where `t` puts them, in `f64`.
fn placed(points: &[Vec3], t: &Transform3d) -> Vec<DVec3> {
    let q = t.rotation;
    let (u, w) = (wide(Vec3::new(q.x, q.y, q.z)), f64::from(q.w));
    let turned = |v: DVec3| v + 2.0 * (w * u.cross(v) + u.cross(u.cross(v)));
    let place = |p: &Vec3| wide(t.translation) + turned(wide(*p) * f64::from(t.scale));
    points.iter().map(place).collect()
}

/// A box's corners, in its frame.
fn corners(half: Vec3) -> [Vec3; 8] {
    let corner = |i: usize| {
        let sign = |bit: usize| if i >> bit & 1 == 0 { -1.0 } else { 1.0 };
        half * Vec3::new(sign(0), sign(1), sign(2))
    };
    std::array::from_fn(corner)
}

/// The furthest that a cast's point is outside either shape, in `f64`, once `a` has moved at
/// `vel` for the hit's time, over 200 starts each with `a` nudged by up to 0.01 and by up to 1
/// along each axis, drawn by a xorshift: `cast` takes the nudge and gives `a`'s corners where
/// it starts and the hit, if it hits, and `b` is `b`'s corners.
fn furthest_outside(
    vel: Vec3,
    b: &[DVec3],
    cast: impl Fn(Vec3) -> (Vec<DVec3>, Option<CastHit>),
) -> f64 {
    let mut draw = drawn();
    let mut furthest = 0.0_f64;
    for nudge in [0.01, 1.0] {
        for _ in 0..200 {
            let (a, hit) = cast(Vec3::new(draw(), draw(), draw()) * nudge);
            let Some(hit) = hit else { continue };
            let moved = wide(vel) * f64::from(hit.time);
            let a: Vec<DVec3> = a.iter().map(|&q| q + moved).collect();
            let p = wide(hit.point);
            furthest = furthest.max(outside(p, &a)).max(outside(p, b));
        }
    }
    furthest
}

/// A cast's time is good to a rounding of how far the shape came, so the separating axis test
/// picked the slab it enters last among those it enters within that, and found the features
/// that face each other with the shapes a rounding of the path from where they touch. From 1000
/// away, a segment that lands on a polyhedron's edge was left facing none of it, and the point
/// was the middle of that edge, 0.35 off the segment: on 5.6% of 2000 nudges of the segment by
/// 0.01, up to 0.37 off, and by 1, up to 2.4 (the fifteenth review, by the randomized suite's
/// `far` test with the contact held). The contact is taken again from where the segment is
/// the shapes' size short of that: of 2000 nudges each by 0.01 and by 1, the furthest point is
/// 4.0e-4 outside either shape, so the test allows 2e-3.
#[test]
fn a_segment_touches_a_polyhedron_on_both_from_far_away() {
    let ends = [
        Vec3::new(0.925_693_87, 0.310_200_87, 1.666_832_7),
        Vec3::new(-0.209_003_93, 0.802_569_7, -0.640_334_1),
    ];
    let points = [
        Vec3::new(2.281_81, 0.904_677_6, 1.622_933_4),
        Vec3::new(-1.751_482_7, -0.797_624_8, 1.933_335_3),
        Vec3::new(-2.713_704_3, -0.656_649_8, 1.309_543_6),
        Vec3::new(-0.265_507_22, 0.215_623_23, -1.875_217),
    ];
    let (a, b) = (Segment::new(ends[0], ends[1]), Poly3d::new(points.to_vec()));
    let start = Vec3::new(620.209_7, 785.313_66, -31.203_4);
    let tb = Vec3::new(1.307_040_2, 1.991_287_7, 2.626_114);
    let vel = Vec3::new(-5.287_420_7, -6.687_074, 0.290_559_8);
    let still = |p: Vec3| at(p.into(), [0.0, 0.0, 0.0, 1.0], 1.0);
    let furthest = furthest_outside(vel, &placed(&points, &still(tb)), |nudge| {
        let ta = start + nudge;
        (placed(&ends, &still(ta)), a.at(&ta).cast(&b.at(&tb), vel))
    });
    assert!(furthest < 2e-3, "{furthest}");
}

/// The same, for two boxes turned different ways from 1e5 away: the point was 0.17 outside the
/// moving box, and past 0.1 on 69% of 2000 nudges of it by 0.01, and by 1, up to 3.8. Now the
/// furthest of 2000 each is 1.2e-2, where a rounding of the path is that, so the test allows
/// 0.05.
#[test]
fn turned_boxes_touch_on_both_from_far_away() {
    let half_a = Vec3::new(1.170_673, 1.101_885_6, 0.184_316_58);
    let half_b = Vec3::new(1.976_637_6, 1.847_316_4, 1.436_118_2);
    let (a, b) = (Box3d::new(half_a), Box3d::new(half_b));
    let start = Vec3::new(19_888.39, 29_601.207, -93_423.52);
    let tb = at(
        [-1.572_715_8, 1.363_400_5, 1.522_929_2],
        [0.704, 0.454_310_72, -0.264_345_88, 0.477_605_55],
        1.278_520_6,
    );
    let vel = Vec3::new(-1.400_889_3, -2.084_775_2, 6.580_109_6);
    let furthest = furthest_outside(vel, &placed(&corners(half_b), &tb), |nudge| {
        let ta = at(
            (start + nudge).into(),
            [-0.144_062_82, 0.850_756_8, -0.056_977_462, -0.502_207_34],
            2.308_084_2,
        );
        (
            placed(&corners(half_a), &ta),
            a.at(&ta).cast(&b.at(&tb), vel),
        )
    });
    assert!(furthest < 0.05, "{furthest}");
}

/// A box whose face meets a segment that lies along it, within 8e-6 rad, from 100 away: by a
/// rounding of that path, the test took the cross product of the segment and one of the box's
/// edges for the normal, 2e-5 rad from the face's, and the point was the box's corner, 0.40
/// off the segment, on 85% of 2000 nudges of the box by 0.01 (the randomized suite's `far` test
/// at 20 times the cases, with the contact held). Now the furthest of them is 2.1e-5, and of
/// 2000 by 1, which turn the path, 3.4e-3, so the test allows 0.02.
#[test]
fn a_box_touches_a_segment_along_its_face_on_both_from_far_away() {
    let half = Vec3::new(0.965_306_76, 0.480_132, 1.629_193);
    let ends = [
        Vec3::new(0.365_881_62, 0.110_342_44, 1.616_256_8),
        Vec3::new(0.365_881_62, 0.110_342_44, -0.635_587_33),
    ];
    let (a, b) = (Box3d::new(half), Segment::new(ends[0], ends[1]));
    let start = Vec3::new(63.721_382, -29.784_1, 69.907_08);
    let tb = at(
        [-0.314_434_3, -0.772_122_14, -0.616_636_75],
        [0.712_014_56, -0.681_897_8, -0.115_840_06, -0.120_961_934],
        1.0,
    );
    let vel = Vec3::new(-2.831_092_8, 1.272_480_2, -3.139_169_5);
    let furthest = furthest_outside(vel, &placed(&ends, &tb), |nudge| {
        let ta = at(
            (start + nudge).into(),
            [0.707_106_77, 0.0, 0.0, 0.707_106_77],
            0.304_968_8,
        );
        (placed(&corners(half), &ta), a.at(&ta).cast(&b.at(&tb), vel))
    });
    assert!(furthest < 0.02, "{furthest}");
}

/// A box's edge that lies 2.8e-6 rad from the face of another that it lands on, past the face's
/// side: the slabs across the face and across the two edges that cross are entered within a
/// rounding of each other. Where the face's came out the last, the point was the box's corner,
/// past the face's side, kept to the face: of 2000 nudges of the box by 0.01, up to 0.21 outside
/// it, and past 1e-3 on 995, and by 1, up to 0.31. It is GJK's nearest now where the box doesn't
/// hold it: the furthest of 2000 each is 5.8e-6, so the test allows 1e-4. Found as 1 of the 28
/// million casts of the randomized suite's `far` tests at 1000 times the cases.
#[test]
fn a_box_touches_a_face_its_edge_lies_along_on_both() {
    let half_a = Vec3::new(0.986_545_6, 0.928_852_3, 0.433_833_24);
    let half_b = Vec3::new(1.807_216_5, 1.685_677_8, 1.464_865_4);
    let (a, b) = (Box3d::new(half_a), Box3d::new(half_b));
    let start = Vec3::new(-9.083_585, -11.261_87, 1.135_229_1);
    let tb = at(
        [-1.671_277_8, -1.528_020_7, 1.661_380_8],
        [-0.299_663_54, -0.755_944_6, 0.530_521, -0.239_367_9],
        1.0,
    );
    let vel = Vec3::new(3.716_957_6, 3.871_978_3, 0.118_800_44);
    let furthest = furthest_outside(vel, &placed(&corners(half_b), &tb), |nudge| {
        let ta = at(
            (start + nudge).into(),
            [-0.792_227_7, 0.141_307_09, -0.590_090_16, 0.064_816_62],
            1.0,
        );
        (
            placed(&corners(half_a), &ta),
            a.at(&ta).cast(&b.at(&tb), vel),
        )
    });
    assert!(furthest < 1e-4, "{furthest}");
}

/// The same, for a segment that lies 1.7e-6 rad from a box's face: the point was up to 0.17 off
/// the segment, and past 1e-3 on 60 of 2000 nudges of it by 0.01, and the furthest is 3.4e-6 now.
#[test]
fn a_segment_touches_a_face_it_lies_along_on_both() {
    let half = Vec3::new(1.166_590_1, 1.309_784_5, 0.578_783_6);
    let ends = [Vec3::X * -1.860_297, Vec3::X * 1.860_297];
    let (a, b) = (Segment::new(ends[0], ends[1]), Box3d::new(half));
    let start = Vec3::new(6.980_422, 5.779_742, 2.142_239_6);
    let tb = at(
        [-1.575_825_1, 1.752_557_4, -0.546_991],
        [-0.426_850_5, 0.769_187_8, 0.134_506_96, 0.456_132_32],
        1.0,
    );
    let vel = Vec3::new(-2.284_628_2, -0.808_991_5, -0.819_731_8);
    let furthest = furthest_outside(vel, &placed(&corners(half), &tb), |nudge| {
        let ta = at(
            (start + nudge).into(),
            [0.578_031_3, 0.668_669_1, 0.148_267_79, -0.443_596_75],
            1.0,
        );
        (placed(&ends, &ta), a.at(&ta).cast(&b.at(&tb), vel))
    });
    assert!(furthest < 1e-4, "{furthest}");
}

/// A capsule that lies along an edge of a box made a [`Poly3d`]: the cross product of the two was
/// all rounding, and where they are nearest, a rounding over its square. Of 2000 nudges each by
/// 0.01 and by 1 of a capsule turned as the box is, 186 hit the `Poly3d` where they miss the same
/// box as a `Box3d`, and of the rest, 668 had no point, and 687 touched it more than 1e-3 off along
/// the way, by up to 0.93. Now the two agree on whether they touch, and when, within 7.7e-6 along the
/// way, and the furthest point is 7.0e-6 off, so the test allows 1e-4.
#[test]
fn a_capsule_that_lies_along_a_polyhedrons_edges_touches_it_as_it_does_the_box() {
    // A capsule turned as the box is, and one turned another way, which lies along an edge of it
    // within 5e-8 rad: half its length, its radius, and the box's half size, where each is, and
    // the velocity.
    let turned_alike = [-0.651_948_1, 0.077_224_23, 0.123_553_87, 0.744_133_4];
    let cases = [
        (
            (1.184_953_3, 0.805_709_6),
            Vec3::new(1.191_799_4, 0.905_493_1, 1.161_760_8),
            ([-1.535_663_7, 2.599_340_4, -2.368_439], turned_alike),
            ([-0.046_895_33, 0.201_131_69, -0.690_012_8], turned_alike),
            Vec3::new(0.978_906_2, -0.187_496_26, -0.084_786_22),
        ),
        (
            (0.991_476_9, 0.372_847_8),
            Vec3::new(1.581_399_7, 0.402_871_22, 0.536_248_8),
            (
                [-2.736_547_5, 1.482_465_6, -3.233_688_6],
                [-0.860_030_4, 0.507_250_37, 0.014_465_873, 0.053_249_065],
            ),
            (
                [-1.288_012_7, 0.163_914_01, -1.787_821_8],
                [-0.495_033_3, -0.854_268_1, 0.112_801_544, 0.111_552_81],
            ),
            Vec3::new(-0.360_501_38, 0.528_544_55, 1.219_171_5),
        ),
    ];
    for ((x, radius), half, start, (b_at, b_turn), vel) in cases {
        let ends = [Vec3::X * -x, Vec3::X * x];
        let a = Capsule::new(ends[0], ends[1], radius);
        let (cuboid, b) = (Box3d::new(half), Poly3d::new(corners(half).to_vec()));
        let tb = at(b_at, b_turn, 1.0);
        let placed_b = placed(&corners(half), &tb);
        let mut draw = drawn();
        for nudge in [0.01, 1.0] {
            for _ in 0..200 {
                let nudge = Vec3::new(draw(), draw(), draw()) * nudge;
                let ta = at((Vec3::from(start.0) + nudge).into(), start.1, 1.0);
                let a = a.at(&ta);
                let (hit, by_box) = (a.cast(&b.at(&tb), vel), a.cast(&cuboid.at(&tb), vel));
                assert_eq!(hit.is_some(), by_box.is_some(), "{hit:?}, {by_box:?}");
                // One that starts in the box isn't moved out of it.
                let (Some(hit), Some(by_box)) = (hit, by_box.filter(|hit| hit.time > 0.0)) else {
                    continue;
                };
                let early = (by_box.time - hit.time).abs() * vel.length();
                let moved = wide(vel) * f64::from(hit.time);
                let segment: Vec<DVec3> = placed(&ends, &ta).iter().map(|&q| q + moved).collect();
                let p = wide(hit.point);
                let off = (outside(p, &segment) - f64::from(radius)).abs();
                let off = off.max(outside(p, &placed_b));
                assert!(
                    early < 1e-4 && off < 1e-4 && hit.point.is_finite(),
                    "{early}, {off}, {hit:?}, {by_box:?}"
                );
            }
        }
    }
}

/// A capsule that starts in a box made a [`Poly3d`], its segment 1e-5 to 1e-3 rad from the face
/// that it lies along: its way out is by GJK's distance, whose normal is that much off, and the
/// features that face each other across it miss. Moved apart along it by the tolerance, they still
/// overlapped, and the point was the middle of the box's face, 3.05 off the capsule. Now it is
/// 1.1e-4 off, as the way out itself is by GJK's distance, so the test allows 1e-3.
#[test]
fn a_capsule_in_a_polyhedrons_face_it_lies_along_touches_it_on_both() {
    let half = Vec3::new(1.570_690_2, 1.854_387_9, 0.441_758_2);
    let (x, radius) = (1.733_06, 0.468_967_8);
    let ends = [Vec3::X * -x, Vec3::X * x];
    let ta = at(
        [-0.194_098_55, -0.662_082_4, -2.008_941_2],
        [-0.430_222_33, 0.644_562_2, -0.069_604_21, -0.628_174_9],
        1.0,
    );
    let tb = at(
        [0.500_561_95, 0.809_237, -0.869_390_6],
        [-0.336_475_76, 0.581_524_85, 0.267_058_82, -0.690_863_6],
        1.0,
    );
    let (a, b) = (
        Capsule::new(ends[0], ends[1], radius),
        Poly3d::new(corners(half).to_vec()),
    );
    let (a, b) = (a.at(&ta), b.at(&tb));
    let hit = a.cast(&b, Vec3::ZERO).expect("they overlap");
    let out = wide(a.penetrates(&b).expect("they overlap"));
    let segment: Vec<DVec3> = placed(&ends, &ta).iter().map(|&q| q + out).collect();
    let p = wide(hit.point);
    let off = (outside(p, &segment) - f64::from(radius)).abs();
    let off = off.max(outside(p, &placed(&corners(half), &tb)));
    assert!(off < 1e-3, "{off}: {hit:?}");
}

/// Two capsules turned alike but about their own axis, and a capsule and a segment, beside each
/// other: the way between their segments was along their cross product, which was all rounding.
/// `collides` had 46 of these 2000 pairs that are apart touching, and 2 of the 2000 that overlap
/// apart, and 94 of those parted by up to 1.32 more or less than they overlap. Now it is by the part
/// of one across the other, and where that is all rounding, by the ends.
#[test]
fn capsules_that_lie_along_each_other_part_by_the_shortest_way() {
    let mut draw = drawn();
    let mut between = |lo: f32, hi: f32| lo + (hi - lo) * (0.5 * draw() + 0.5);
    for i in 0..2000 {
        let turn = Quat::from_xyzw(
            between(-1.0, 1.0),
            between(-1.0, 1.0),
            between(-1.0, 1.0),
            1.0,
        )
        .normalize();
        // About its own axis, x, which leaves it lying along the other but for a rounding.
        let spun = turn * Quat::from_rotation_x(between(0.0, 6.0));
        let (half_a, half_b) = (between(0.2, 2.0), between(0.2, 2.0));
        let (r, s) = (between(0.1, 1.0), between(0.1, 1.0));
        // Beside each other, overlapping by a tenth of the radii, or as far apart.
        let overlaps = i % 2 == 0;
        let apart = (r + s) * if overlaps { 0.9 } else { 1.1 };
        let along = between(-1.0, 1.0) * (half_a + half_b);
        let ta = at(
            (spun * Vec3::new(along, apart, 0.0)).into(),
            spun.into(),
            1.0,
        );
        let tb = at([0.0; 3], turn.into(), 1.0);
        let capsule = |half: f32, radius| Capsule::new(Vec3::X * -half, Vec3::X * half, radius);
        let (a, b) = (capsule(half_a, r), capsule(half_b, s));
        let segment = Segment::new(Vec3::X * -half_b, Vec3::X * half_b);
        // The segment, from a capsule as wide as both.
        let wide = capsule(half_a, r + s);
        for (collides, way) in [
            (
                a.at(&ta).collides(&b.at(&tb)),
                a.at(&ta).penetrates(&b.at(&tb)),
            ),
            (
                wide.at(&ta).collides(&segment.at(&tb)),
                wide.at(&ta).penetrates(&segment.at(&tb)),
            ),
        ] {
            assert_eq!(collides, overlaps, "{apart} apart, of {r} and {s}: {way:?}");
            let depth = way.map_or(0.0, Vec3::length);
            let want = if overlaps { r + s - apart } else { 0.0 };
            assert!(
                (depth - want).abs() < 1e-5,
                "{depth} deep, not {want}: {way:?}"
            );
        }
    }
}

/// How far segments `a` and `b`, each by its ends, are apart, in `f64`: from an end of one to the
/// other, or where they cross, between the lines.
fn segments_apart([a, b]: [DVec3; 2], [c, d]: [DVec3; 2]) -> f64 {
    let from = |p: DVec3, [a, b]: [DVec3; 2]| {
        let e = b - a;
        let squared = e.length_squared().max(f64::MIN_POSITIVE);
        let along = ((p - a).dot(e) / squared).clamp(0.0, 1.0);
        (p - a - e * along).length()
    };
    let (e, f, w) = (b - a, d - c, a - c);
    let n = e.cross(f);
    // Where along each the lines are nearest, from 0 to the square of `n`.
    let squared = n.length_squared();
    let within = |along: f64| (0.0..=squared).contains(&along);
    if squared > 1e-12 * e.length_squared() * f.length_squared()
        && within(f.cross(w).dot(n))
        && within(e.cross(w).dot(n))
    {
        return w.dot(n).abs() / squared.sqrt();
    }
    let ends = [
        from(a, [c, d]),
        from(b, [c, d]),
        from(c, [a, b]),
        from(d, [a, b]),
    ];
    ends.into_iter().fold(f64::INFINITY, f64::min)
}

/// The ends of a capsule's segment where `t` puts them, in `f64`.
fn segment_of(capsule: &Capsule, t: &Transform3d) -> [DVec3; 2] {
    let ends = placed(&[capsule.a, capsule.b], t);
    [ends[0], ends[1]]
}

/// Two links of a chain that hang from the origin, as an arm and its forearm hang from an elbow:
/// capsules 1 long whose segments meet at an end but for a rounding, as each is held as its middle and
/// half its length. The way out was along the way between those two ends, which was that rounding and
/// pointed anywhere: one link went out by 0.4, its radii, straight down another that leaned by 10
/// degrees from it, and was 0.33 in it still. At whole tens of degrees, 317 of the 1836 here that bend
/// were more than 0.1 in each other still (the nineteenth review). In one line, they were right.
#[test]
fn links_that_hang_from_one_point_go_out_of_each_other() {
    let link = Capsule::new(Vec3::Y * -0.5, Vec3::Y * 0.5, 0.2);
    let hung = |spin: i32, lean: i32| {
        let turn = Quat::from_rotation_y((spin as f32).to_radians())
            * Quat::from_rotation_z((lean as f32).to_radians());
        Transform3d::from_translation(turn * link.a).with_rotation(turn)
    };
    for bend in (0..=180).step_by(10) {
        for lean in (0..180).step_by(10) {
            for spin in (0..180).step_by(30) {
                let (ta, tb) = (hung(spin, lean), hung(spin, lean + bend));
                let out = link.at(&ta).penetrates(&link.at(&tb));
                let out = wide(out.expect("they hang from one point"));
                let moved = segment_of(&link, &ta).map(|end| end + out);
                let still = 0.4 - segments_apart(moved, segment_of(&link, &tb));
                assert!(
                    still < 1e-5 && out.length() < 0.4 + 1e-5,
                    "{still} in each other, moved by {out}: {bend} from {lean}, about {spin}"
                );
            }
        }
    }
}

/// Capsules, and a capsule and a segment, that a game joins at an end of each, or at an end of one and
/// a place along the other, by its own `f32`s, as the links above. Of 2000 pairs each at the origin and
/// up to 5 from it, 98 and 84 were in each other still by over a hundredth of their radii, by up to 0.92
/// of them, whether by `penetrates`, along a `cast`'s normal or after a move at rest, and up to 100 from
/// it, 55 along the normal of the deepest of `each_touch`. By `f64`, now each is within 1.4e-4 of the
/// radii, so the test allows 1e-3.
#[test]
fn capsules_joined_at_an_end_go_out_of_each_other() {
    let mut draw = drawn();
    let mut between = |lo: f32, hi: f32| lo + (hi - lo) * (0.5 * draw() + 0.5);
    for away in [0.0, 5.0, 100.0] {
        for i in 0..2000 {
            let [u, v] = [(); 2].map(|()| {
                let mut part = || between(-1.0, 1.0);
                Quat::from_xyzw(part(), part(), part(), part()).normalize()
            });
            let [x, y, z] = [(); 3].map(|()| between(-away, away));
            let joint = Vec3::new(x, y, z);
            let [(half_a, r), (half_b, s)] =
                [(); 2].map(|()| (between(0.1, 0.6), between(0.05, 0.3)));
            let capsule = |half: f32, radius| Capsule::new(Vec3::Y * -half, Vec3::Y * half, radius);
            let (a, b) = (capsule(half_a, r), capsule(half_b, s));
            // `a` by its lower end, and `b` by its upper one or by a place along it.
            let on_b = if i % 2 == 0 {
                half_b
            } else {
                between(-0.8, 0.8) * half_b
            };
            let ta = Transform3d::from_translation(joint - u * a.a).with_rotation(u);
            let tb = Transform3d::from_translation(joint - v * (Vec3::Y * on_b)).with_rotation(v);
            // The segment, from a capsule as wide as both.
            let (wider, segment) = (capsule(half_a, r + s), Segment::new(b.a, b.b));
            let (at_a, at_b) = (a.at(&ta), b.at(&tb));

            let out = at_a.penetrates(&at_b);
            let of_segment = wider.at(&ta).penetrates(&segment.at(&tb));
            let hit = at_a.cast(&at_b, Vec3::NEG_Y);
            let mut touches = Vec::new();
            at_a.each_touch(&at_b, 0.0, |touch| touches.push(touch));
            let deepest = touches.iter().max_by(|t, u| t.depth.total_cmp(&u.depth));
            let moved = at_a.move_and_slide([at_b], Vec3::ZERO, 0.0).moved;

            let radii = f64::from(r) + f64::from(s);
            let (ends_a, ends_b) = (segment_of(&a, &ta), segment_of(&b, &tb));
            // How far they are in each other once `a` has moved by `way`, as a share of the radii.
            let still =
                |way: DVec3| 1.0 - segments_apart(ends_a.map(|end| end + way), ends_b) / radii;
            for (what, way) in [
                ("way out", out.map(wide)),
                ("way out of a segment", of_segment.map(wide)),
                ("cast's normal", hit.map(|hit| wide(hit.normal) * radii)),
                ("touch", deepest.map(|touch| wide(touch.normal) * radii)),
            ] {
                let way = way.expect("they are joined");
                let (still, long) = (still(way), way.length() / radii - 1.0);
                assert!(
                    still < 1e-3 && long < 1e-3,
                    "{still} in by its {what}, {way}, {long} too long: {a:?} at {ta:?}, {b:?} at {tb:?}"
                );
            }
            let still = still(wide(moved));
            assert!(
                still < 0.0,
                "moved by {moved}, {still} in: {a:?} at {ta:?}, {b:?} at {tb:?}"
            );
        }
    }
}

/// A segment from `half` one way along `axis` to `half` the other, rounded by `radius`: a ball or a
/// point where it has no length.
fn rounded_segment(axis: Vec3, half: f32, radius: f32) -> Shape3d {
    let end = axis * half;
    match (half > 0.0, radius > 0.0) {
        (false, false) => Shape3d::Point(Point),
        (false, true) => Shape3d::Ball(Ball::new(radius)),
        (true, false) => Shape3d::Segment(Segment::new(-end, end)),
        (true, true) => Shape3d::Capsule(Capsule::new(-end, end, radius)),
    }
}

/// Shapes that touch but for a rounding, by a side of each or an end of each, and then move along each
/// other, square on to the normal there, as a game's do that takes what leads into a wall off its
/// velocity and goes on from where a `cast` stopped. They near each other by a rounding alone, and when
/// they touch, one rounding over another, came out as any time: of a million of each pair here, 1 to 4%
/// of the hits were with the two apart, and 8% of two segments', by up to 9100, where the shapes are about
/// 1, and a point along a segment had 12, by up to 0.04. A point that moved along the segment it was on
/// had a normal along it too. Now none is over 3.1e-5 apart, and the plane across a normal, which a graze
/// has to the root of a rounding, goes no more than 4.4e-3 into either, so the test allows 1e-4 and 1e-2.
/// Found by the randomized suite, as its `touching` tests go on from a cast.
#[test]
fn shapes_that_go_on_along_each_other_hit_only_where_they_touch() {
    let mut draw = drawn();
    // Half its length and its radius, about which each is drawn.
    let (point, ball) = ((0.0, 0.0), (0.0, 1.0));
    let (segment, capsule) = ((1.0, 0.0), (1.0, 1.0));
    for (one, other) in [
        (ball, point),
        (ball, ball),
        (ball, segment),
        (capsule, point),
        (capsule, ball),
        (capsule, segment),
        (capsule, capsule),
        (point, segment),
        (segment, segment),
    ] {
        let mut hits = 0;
        for i in 0..2000 {
            let mut way = || Vec3::new(draw(), draw(), draw()).normalize();
            let (n, at, u, v, w) = (way(), way() * 5.0, way(), way(), way());
            let mut size = |(half, radius)| (half * (1.1 + draw()), radius * (1.1 + draw()));
            let ((half_a, r), (half_b, s)) = (size(one), size(other));
            let along = |way: Vec3| way.reject_from_normalized(n).normalize();
            let out = |way: Vec3| way * way.dot(n).signum();
            // Where on each they touch, across `n`: of `a`, its lower end, and of `b`, its upper one.
            let (u, v, on_a, on_b) = if i % 2 == 0 {
                (along(u), along(v), half_a * draw(), half_b * draw())
            } else {
                (out(u), out(v), -half_a, half_b)
            };
            let from = at + v * on_b + n * (r + s) - u * on_a;
            // Two in three nearly along `b`'s axis.
            let vel = match i % 3 {
                0 => along(w),
                _ => along(v) + along(w) * 10.0_f32.powf(-6.0 + 3.0 * draw()),
            };
            let vel = vel * (1.1 + draw());
            let (a, b) = (rounded_segment(u, half_a, r), rounded_segment(v, half_b, s));
            let (a, b) = (a.at(&from), b.at(&at));
            let (toi, span, hit) = (a.toi(&b, vel), a.toi_and_exit(&b, vel), a.cast(&b, vel));

            let ends = |at: Vec3, end: Vec3| [wide(at) - wide(end), wide(at) + wide(end)];
            let moved = |t: f32| ends(from, u * half_a).map(|end| end + wide(vel) * f64::from(t));
            let of_b = ends(at, v * half_b);
            let (entry, exit) = span.unzip();
            for t in [toi, entry, exit, hit.map(|hit| hit.time)]
                .into_iter()
                .flatten()
            {
                let apart = segments_apart(moved(t), of_b) - f64::from(r) - f64::from(s);
                assert!(
                    apart < 1e-4,
                    "{apart} apart at {t}: {a:?} at {vel}, {b:?}: {hit:?}, {span:?}"
                );
            }
            let Some(hit) = hit else { continue };
            hits += 1;
            let (p, n) = (wide(hit.point), wide(hit.normal));
            let a_cut = moved(hit.time).map(|end| (p - end).dot(n) + f64::from(r));
            let b_cut = of_b.map(|end| (end - p).dot(n) + f64::from(s));
            let cut = a_cut.into_iter().chain(b_cut).fold(0.0, f64::max);
            assert!(cut < 1e-2, "cut by {cut}: {a:?} at {vel}, {b:?}: {hit:?}");
        }
        assert!(hits > 400, "{hits} hits of {one:?} and {other:?}");
    }
}

/// How far a cast's contact is, at most, from the one that the same cast has from nearby: the
/// angle between their normals, and how far apart their points are. Over 200 starts each with
/// `a` nudged from `start` by up to 0.01 and by up to 1 along each axis, drawn by a xorshift:
/// `cast` casts `a` from where it is put, at `vel`, and from nearby is `ahead` later on the same
/// path, worked out in `f64`.
fn furthest_from_nearby(
    start: Vec3,
    vel: Vec3,
    ahead: f64,
    cast: impl Fn(Vec3) -> Option<CastHit>,
) -> (f32, f32) {
    let mut draw = drawn();
    let (mut turned, mut off) = (0.0_f32, 0.0_f32);
    for nudge in [0.01, 1.0] {
        for _ in 0..200 {
            let far = start + Vec3::new(draw(), draw(), draw()) * nudge;
            let near = wide(far) + wide(vel) * ahead;
            let near = Vec3::new(near.x as f32, near.y as f32, near.z as f32);
            if let (Some(far), Some(near)) = (cast(far), cast(near)) {
                turned = turned.max(far.normal.angle_between(near.normal));
                off = off.max(far.point.distance(near.point));
            }
        }
    }
    (turned, off)
}

/// A box grown by the skin of a move has no formula, so its moves go through GJK, with the skin for
/// a radius: against a box 150 times its reach, that is a few roundings of the points GJK finds, by
/// `f32`, and it stalled with a normal whose plane cut up to 0.45 into the two on 38% of 4000 starts
/// nudged by 1e-3, 20% by 0.01 and 4% by 0.1. By `f64`, the two are 2.7e-3 apart along it at least,
/// half the skin, as the docs promise.
#[test]
fn a_box_hits_a_far_larger_box_by_a_normal_that_parts_them() {
    let a = Box3d::new(Vec3::new(1.137_832_4, 0.653_207_36, 1.393_895_1));
    let b = Box3d::new(Vec3::new(34.804_142, 168.474_08, 81.560_91));
    let tb = at(
        [198.603_59, 106.732_21, -30.252_24],
        [-0.685_838_5, 0.475_765_47, 0.479_524_17, -0.270_793_8],
        1.939_385_7,
    );
    let turn = [0.476_810_84, -0.265_637_7, -0.704_077_8, -0.454_271_35];
    let start = Vec3::new(2.089_502_6, -1.127_002_7, 0.002_489_825_7);
    let vel = Vec3::new(-2.532_769_4, 3.099_695_4, 3.507_891);
    let of_b = placed(&corners(b.half_size), &tb);
    let mut draw = drawn();
    let mut hits = 0;
    for nudge in [0.001, 0.01, 0.1] {
        for _ in 0..500 {
            let start = start + Vec3::new(draw(), draw(), draw()) * nudge;
            let mut ta = at(start.into(), turn, 0.998_524_96);
            let slide = a.at(&ta).move_and_collide([b.at(&tb)], vel, 0.080_875_315);
            let Some(hit) = slide.hits().first() else {
                continue;
            };
            hits += 1;
            ta.translation += slide.moved;
            let along = |p: DVec3| p.dot(wide(hit.normal));
            let of_a = placed(&corners(a.half_size), &ta);
            let of_a = of_a.into_iter().map(along).fold(f64::INFINITY, f64::min);
            let of_b = (of_b.iter().copied().map(along)).fold(f64::NEG_INFINITY, f64::max);
            let apart = of_a - of_b;
            assert!(apart > 1e-3, "{apart} apart from {start}: {slide:?}");
        }
    }
    assert!(hits > 1000, "{hits} hits");
}

/// A capsule's sweep took it for touching a polyhedron where it is by its tolerance, 1e-5 of the
/// polyhedron's size, which reaches past a sharp edge by itself over the edge's angle, and slid it
/// along the normal of a face that it wasn't over, into the edge: 0.038 at most, over 2000 starts
/// each nudged by 1e-3, 0.01 and 0.1. None ends in it now.
#[test]
fn a_capsule_stops_at_the_sharp_edge_of_a_far_larger_polyhedron() {
    let x = -0.398_393_15;
    let z = -0.057_538_15;
    let a = Capsule::new(
        Vec3::new(x, 1.375_863_1, z),
        Vec3::new(x, -1.327_217_3, z),
        0.261_908_1,
    );
    let b = Poly3d::new([
        Vec3::new(110.386_12, 189.655_75, -210.970_23),
        Vec3::new(-117.317_184, 12.392_178, -98.127_335),
        Vec3::new(303.290_3, 127.520_92, -0.606_048_6),
        Vec3::new(-3.732_639_3, 152.310_91, -205.341_77),
        Vec3::new(-155.017_9, -111.864_88, 132.768_04),
    ]);
    let tb = at(
        [-163.257_66, 701.660_34, 264.766_9],
        [-0.366_359, -0.028_326_763, -0.727_465_9, 0.579_458_36],
        2.687_119_7,
    );
    let turn = [0.702_987_85, 0.214_822_68, -0.136_316_85, -0.664_136_3];
    let place = |p: Vec3| at(p.into(), turn, 0.423_389_73);
    let start = Vec3::new(0.193_649_41, 2.397_011_8, -1.269_563_3);
    let vel = Vec3::new(-0.026_837_692, 4.063_043_6, -0.067_233_5);
    let mut draw = drawn();
    let (mut hits, mut deepest) = (0, 0.0_f32);
    for nudge in [0.001, 0.01, 0.1] {
        for _ in 0..2000 {
            let mut ta = place(start + Vec3::new(draw(), draw(), draw()) * nudge);
            if a.at(&ta).collides(&b.at(&tb)) {
                continue;
            }
            let slide = a.at(&ta).move_and_slide([b.at(&tb)], vel, 0.008_844_692);
            hits += u32::from(!slide.hits().is_empty());
            ta.translation += slide.moved;
            let out = a.at(&ta).penetrates(&b.at(&tb));
            deepest = deepest.max(out.map_or(0.0, Vec3::length));
        }
    }
    assert!(hits > 100, "{hits} moves met it");
    assert!(deepest < 1e-3, "{deepest} in");
}

/// The sweep of a capsule's segment across a box turned another way starts where the path enters
/// the slabs across the box's faces, which is good only to a rounding of how far the capsule came.
/// From 1e4 away, that was past where it touched the box on 73% of 400 nudges, and the normal was
/// that from the box to the capsule there: up to 5.2e-2 rad off, over 2000 nudges each by 0.01 and
/// by 1. The contact is taken again from the shapes' size short of that: the furthest is 3.5e-4
/// rad, within `angle_between`'s own rounding, and 2.0e-4. Found, as the four below, by the
/// randomized suite's `far` test, once it held the contact of rounded shapes.
#[test]
fn a_capsule_touches_a_box_from_far_away_as_from_nearby() {
    let a = Capsule::new(
        Vec3::new(-0.044_681_888, -1.349_545_6, -0.282_251_48),
        Vec3::new(0.017_052_87, 2.145_403_9, 1.074_491),
        0.696_638,
    );
    let b = Box3d::new(Vec3::new(0.463_895_4, 1.596_627, 1.783_815_1));
    let tb = Vec3::new(-2.139_000_2, 1.688_657_8, -2.126_763_3);
    let start = Vec3::new(-9_939.576, -1_100.278_4, -185.858_58);
    let vel = Vec3::new(5.581_856_3, 0.618_750_3, 0.102_979_474);
    let (turned, off) =
        furthest_from_nearby(start, vel, 1779.0, |p| a.at(&p).cast(&b.at(&tb), vel));
    assert!(turned < 1.5e-3 && off < 2e-3, "{turned} rad, {off}");
}

/// The same, for a box against a capsule, which the sweep takes the other way round: up to 5.0e-2
/// rad and 0.11 off, and now 1.1e-3 rad and 6.1e-4.
#[test]
fn a_box_touches_a_capsule_from_far_away_as_from_nearby() {
    let a = Box3d::new(Vec3::new(0.600_654_84, 0.218_468_58, 0.253_355_77));
    let b = Capsule::new(
        Vec3::new(-0.079_340_175, 0.597_622_33, -2.377_399),
        Vec3::new(-0.157_294_5, 0.376_074_4, 1.365_376_5),
        0.466_575_8,
    );
    let tb = at(
        [-0.000_306_129_46, 0.329_939_37, -2.003_955_6],
        [-0.288_671_14, 0.538_495_84, 0.354_450_26, -0.707_853_2],
        0.636_836_05,
    );
    let start = Vec3::new(-3_420.643_6, 9_314.793, 1_239.971_1);
    let vel = Vec3::new(0.767_295_3, -2.089_081_8, -0.278_534_98);
    let (turned, off) = furthest_from_nearby(start, vel, 4457.0, |p| {
        let ta = at(p.into(), [0.0, 1.0, 0.0, 0.0], 2.453_410_1);
        a.at(&ta).cast(&b.at(&tb), vel)
    });
    assert!(turned < 3e-3 && off < 3e-3, "{turned} rad, {off}");
}

/// The same, for a capsule's segment against another one, from 1e5 away: the sweep took the
/// segment's other end for the one that touches, 0.36 off, and now the point is where it is from
/// nearby.
#[test]
fn a_capsule_touches_a_segment_from_far_away_as_from_nearby() {
    let a = Capsule::new(
        Vec3::new(-1.895_501_4, -0.526_063_26, 0.018_794_477),
        Vec3::new(1.874_919_4, -0.526_063_26, 0.018_794_477),
        1.842_074_3,
    );
    let b = Segment::new(
        Vec3::new(0.229_696_6, 0.225_243_3, -0.036_475_424),
        Vec3::new(0.375_798_02, 0.400_995_17, 0.058_199_05),
    );
    let tb = at(
        [2.505_275_7, -0.240_471_36, -1.107_605],
        [0.916_057_05, 0.253_121_76, -0.250_630_2, -0.184_264_88],
        1.456_086_6,
    );
    let start = Vec3::new(45_278.05, -11_625.46, 88_401.48);
    let vel = Vec3::new(-4.439_703_5, 1.140_01, -8.668_883);
    let (turned, off) = furthest_from_nearby(start, vel, 10_197.0, |p| {
        let rotation = [0.208_708_24, 0.907_664_66, 0.286_532_13, -0.224_688_3];
        a.at(&at(p.into(), rotation, 1.0)).cast(&b.at(&tb), vel)
    });
    assert!(turned < 3e-3 && off < 1e-2, "{turned} rad, {off}");
}

/// The same, for a capsule's segment against a polyhedron's edge, from 1e5 away: the sweep started
/// again from nearby already, but from the segment in the polyhedron's frame, whose ends are each
/// good only to a rounding of how far they are, which turned it. A short and thick capsule's normal
/// was up to 3.2e-2 rad off, and its point 6.1e-2, and now 1.8e-3 rad and 6.4e-3, where a rounding
/// of the path is 7.8e-3.
#[test]
fn a_capsule_touches_a_polyhedrons_edge_from_far_away_as_from_nearby() {
    let a = Capsule::new(
        Vec3::new(-0.2, 0.03, -0.07),
        Vec3::new(0.25, -0.05, 0.08),
        2.0,
    );
    // A wedge, with its edge along x at the top.
    let b = Poly3d::new(vec![
        Vec3::new(-2.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(-2.0, -1.0, 1.0),
        Vec3::new(2.0, -1.0, 1.0),
        Vec3::new(-2.0, -1.0, -1.0),
        Vec3::new(2.0, -1.0, -1.0),
    ]);
    let tb = at(
        [0.7, -0.4, 1.1],
        [0.208_708_24, 0.107_664_66, 0.286_532_13, 0.924_688_3],
        1.0,
    );
    let vel = Vec3::new(1.3, -4.4, -2.1);
    let start = tb.translation - vel.normalize() * 1e5;
    let ahead = (1e5 - 6.0) / f64::from(vel.length());
    let (turned, off) = furthest_from_nearby(start, vel, ahead, |p| a.at(&p).cast(&b.at(&tb), vel));
    assert!(turned < 5e-3 && off < 2e-2, "{turned} rad, {off}");
}

/// The same, for a game's own ball through the support functions, against a capsule's side: the
/// point was up to 3.7e-2 along it from where they touch, and is 2.7e-4.
#[test]
fn a_round_touches_a_capsules_side_from_far_away_as_from_nearby() {
    let b = Capsule::new(
        Vec3::new(0.346_545_46, 1.507_326_8, -1.090_658_4),
        Vec3::new(-0.016_259_775, -1.795_581_3, 0.551_054_95),
        1.618_331_7,
    );
    let tb = at(
        [2.902_253_2, -0.266_255_38, 0.841_911_3],
        [0.0, 0.707_106_77, 0.0, 0.707_106_77],
        1.0,
    );
    let start = Vec3::new(-9_860.777, 1_501.207_6, 677.645_6);
    let vel = Vec3::new(2.606_4, -0.396_801_65, -0.178_888_6);
    let (turned, off) = furthest_from_nearby(start, vel, 3782.0, |p| {
        let rotation = [-0.747_807_74, 0.632_683_75, 0.201_197_37, 0.003_804_389_4];
        let ta = at(p.into(), rotation, 0.652_657);
        Round(1.555_941).at(&ta).cast(&b.at(&tb), vel)
    });
    assert!(turned < 1.5e-3 && off < 2e-3, "{turned} rad, {off}");
}

/// Two boxes turned different ways went through the GJK ray cast, which stalled short of the set
/// and took what it reached for the exit: 0.4796, 0.06 further along the path than where they
/// part. They have the separating axis test now.
#[test]
fn turned_boxes_part_where_they_do() {
    let (a, ta, b, tb, vel) = parting_boxes();
    let r = a.at(&ta).toi_and_exit(&b.at(&tb), vel);
    assert!(near_span(r, (0.0, 0.469_951)), "{r:?}");
}

/// The same stall, for two turned boxes that overlap now: the exit's ray cast stopped 0.0125
/// from the set, which is 11.7 across, and the cast gave `None`.
#[cfg(feature = "bevy")]
#[test]
fn turned_boxes_that_overlap_part() {
    use bevy::prelude::{Quat, Transform};
    let a = Box3d::new(Vec3::new(1.526_616_1, 1.875_923_4, 1.510_261));
    let ta = Transform {
        translation: Vec3::new(2.822_753_4, -0.938_939_6, 0.992_677),
        rotation: Quat::from_xyzw(0.252_292_63, -0.131_222_3, 0.806_131_66, -0.518_922_9),
        scale: Vec3::splat(1.750_676_4),
    };
    let b = Box3d::new(Vec3::new(0.216_372_68, 0.718_185_37, 1.242_573_1));
    let tb = Transform {
        translation: Vec3::new(2.943_335_5, -1.357_085_8, -0.443_443_54),
        rotation: Quat::from_xyzw(-0.440_467, -0.880_017_6, 0.037_786_048, 0.173_580_53),
        scale: Vec3::ONE,
    };
    let vel = Vec3::new(0.0, 0.0, -9.437_617);
    let r = a.at(&ta).toi_and_exit(&b.at(&tb), vel);
    assert!(near_span(r, (0.0, 0.656_837)), "{r:?}");
}

/// A capsule in a box turned another way, its segment outside the box, and nearest an edge's
/// side just short of its end: the end's distance from the box tied with the side's within a
/// rounding, and won by 2e-8 in their squares, so the way out was from the edge to the end,
/// 7.8e-4 rad off square on to the segment. Found by the randomized suite at 1000 times the cases.
#[test]
fn a_capsule_in_a_turned_box_beside_its_end_parts_square_on_to_it() {
    let a = Box3d::new(Vec3::new(1.094_237_3, 1.120_739_1, 0.521_913_95));
    let ta = Transform3d {
        translation: Vec3::new(-1.961_427_6, 1.596_986_3, -0.248_493_2),
        rotation: Quat::from_xyzw(0.821_851_55, 0.312_256_8, 0.083_113_76, -0.469_199_12),
        scale: 1.0,
    };
    let b = Capsule::new(
        Vec3::new(-0.857_697_5, 0.308_664_68, -0.702_651_14),
        Vec3::new(2.013_292, 0.817_221_05, 0.285_929_35),
        1.511_506_4,
    );
    let tb = Transform3d {
        translation: Vec3::new(-2.393_990_5, 2.509_820_5, 1.508_242_1),
        rotation: Quat::from_xyzw(-0.554_181_04, 0.354_859_26, -0.729_881_17, -0.185_018_23),
        scale: 1.0,
    };
    let (cuboid, capsule) = (a.at(&ta), b.at(&tb));
    let along = (tb.rotation * (b.b - b.a)).normalize();
    let out = capsule.penetrates(&cuboid).unwrap();
    assert!(out.normalize().dot(along).abs() < 1e-5, "{out}");
    let hit = cuboid.cast(&capsule, Vec3::ZERO).unwrap();
    assert!(hit.normal.dot(along).abs() < 1e-5, "{hit:?}");
}

/// A capsule at rest deep in a thin box, each turned another way, the capsule's segment outside
/// the box: `cast` gave the right normal and depth, but its point was on the box's corner, and
/// 1.27 outside the capsule once it had moved out. The normal, by GJK's distance, is 4e-5 rad off
/// square on to the box's edge that the segment crosses, which took it for the corner. Found by
/// the randomized suite at 1000 times the cases.
#[cfg(feature = "bevy")]
#[test]
fn a_capsule_deep_in_a_turned_box_touches_it_on_both() {
    use bevy::prelude::{Quat, Transform};
    let a = Capsule::new(
        Vec3::new(0.294_899_43, 1.281_479_8, -0.496_750_98),
        Vec3::new(-0.776_298_9, -0.296_996_18, 0.361_523_54),
        1.757_421_6,
    );
    let ta = Transform {
        translation: Vec3::new(-2.929_540_9, -0.683_694_84, 2.117_876),
        rotation: Quat::from_xyzw(-0.202_491_2, 0.235_371_7, 0.779_911_9, -0.543_447_2),
        scale: Vec3::splat(2.990_559),
    };
    let b = Box3d::new(Vec3::new(0.379_200_13, 0.176_069_23, 1.717_523_5));
    let tb = Transform {
        translation: Vec3::new(1.762_939_5, -1.409_824_1, -0.079_091_55),
        rotation: Quat::from_xyzw(-0.172_123_48, -0.638_802_35, -0.585_009, 0.469_115_8),
        scale: Vec3::splat(2.438_571_2),
    };
    // How far `point` is outside each, in the world, once the capsule has moved by `shift`.
    let outside = |point: Vec3, shift: Vec3| {
        let (p, q) = (
            ta.transform_point(a.a) + shift,
            ta.transform_point(a.b) + shift,
        );
        let along = (point - p).dot(q - p) / (q - p).length_squared();
        let from_segment = (point - p.lerp(q, along.clamp(0.0, 1.0))).length();
        let local = tb.rotation.inverse() * (point - tb.translation) / tb.scale;
        let from_box = (local.abs() - b.half_size).max(Vec3::ZERO).length() * tb.scale.x;
        (from_segment - a.radius * ta.scale.x, from_box)
    };
    let (capsule, cuboid) = (a.at(&ta), b.at(&tb));
    let out = capsule.penetrates(&cuboid).unwrap();
    let hit = capsule.cast(&cuboid, Vec3::ZERO).unwrap();
    let (outside_a, outside_b) = outside(hit.point, out);
    let msg = format!("{hit:?}: {outside_a} outside a, {outside_b} outside b");
    assert!(outside_a < 1e-3 && outside_b < 1e-3, "{msg}");
    // The box, moved out of the capsule, touches it where the capsule, moved out, touched it.
    let hit = cuboid.cast(&capsule, Vec3::ZERO).unwrap();
    let (outside_a, outside_b) = outside(hit.point + out, out);
    let msg = format!("{hit:?}: {outside_a} outside b, {outside_b} outside a");
    assert!(outside_a < 1e-3 && outside_b < 1e-3, "{msg}");
}

/// 3D casts involving boxes used conservative advancement, which stopped at t = 1, stalled once
/// the shapes' projections along the motion overlapped, stepped exit times by 0.01 and never
/// went below 0. They are a GJK ray cast now.
#[test]
fn box_casts_past_t_one() {
    let z = Vec3::ZERO;
    let cube = Box3d::cube(1.0);
    let r = cube
        .at(&z)
        .toi(&cube.at(&Vec3::new(10.0, 0.0, 0.0)), Vec3::X);
    assert!(near(r, 8.0), "toi {r:?}");
    let r = cube.at(&z).toi_and_exit(
        &cube.at(&Vec3::new(3.0, 0.0, 0.0)),
        Vec3::new(2.0, 0.0, 0.0),
    );
    assert!(near_span(r, (0.5, 2.5)), "toi_and_exit {r:?}");
    // Overlapping, they part at 1.5 moving right and at 0.5 moving left.
    let (b, vel) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0));
    let r = cube.at(&z).toi_and_exit(&cube.at(&b), vel);
    assert!(near_span(r, (0.0, 1.5)), "overlapping {r:?}");
    let r = cube.at(&z).toi_and_exit(&cube.at(&b), -vel);
    assert!(near_span(r, (0.0, 0.5)), "overlapping, moving left {r:?}");
}

#[test]
fn box_cast_does_not_stall() {
    let (a, b) = (
        Vec3::new(0.734_034_06, -1.500_807_9, -0.983_083_25),
        Vec3::new(-2.359_465, 2.231_857_3, -2.132_815_8),
    );
    let ba = Box3d::new(Vec3::new(1.888_601_7, 1.540_556_1, 1.050_958_3));
    let bb = Box3d::new(Vec3::new(1.635_752_7, 1.587_372, 1.962_005_4));
    let vel = Vec3::new(-8.827_759, 8.827_759, -8.827_759);
    let r = ba.at(&a).toi(&bb.at(&b), vel);
    assert!(near(r, 0.0685), "{r:?}");
}

#[test]
fn box_ball_toi_and_exit() {
    let r = Box3d::cube(1.0)
        .at(&Vec3::ZERO)
        .toi_and_exit(&Ball::new(1.0).at(&X5), X5);
    assert!(near_span(r, (0.6, 1.4)), "{r:?}");
}

/// Ball–Point casts over all of time never went below 0, so a ball over a point exited at the
/// wrong time, and one past it hit it.
#[test]
fn ball_point_casts_from_inside_and_past() {
    let z = Vec3::ZERO;
    let ball = Ball::new(1.0);
    let (inside, behind) = (Vec3::new(0.5, 0.0, 0.0), Vec3::new(-3.0, 0.0, 0.0));
    let inside = Point.at(&inside);
    let r = ball.at(&z).toi_and_exit(&inside, Vec3::X);
    assert!(near_span(r, (0.0, 1.5)), "{r:?}");
    let r = ball.at(&z).toi_and_exit(&inside, Vec3::NEG_X);
    assert!(near_span(r, (0.0, 0.5)), "{r:?}");
    let behind = Point.at(&behind);
    let r = ball.at(&z).toi_and_exit(&behind, Vec3::X);
    assert_eq!(r, None, "contact in the past");
    let r = ball.at(&z).toi_and_exit(&behind, Vec3::NEG_X);
    assert!(near_span(r, (2.0, 4.0)), "{r:?}");
}

/// At zero velocity, Ball–Point casts solved a linear equation that has no solution and gave
/// `None` for overlapping shapes.
#[test]
fn overlap_at_rest() {
    let z = Vec3::ZERO;
    let ball = Ball::new(1.0);
    let r = ball
        .at(&z)
        .toi(&Point.at(&Vec3::new(0.5, 0.0, 0.0)), Vec3::ZERO);
    assert_eq!(r, Some(0.0));
    let r = ball.at(&z).toi(&ball.at(&Vec3::X), Vec3::ZERO);
    assert_eq!(r, Some(0.0));
    let r = ball.at(&z).toi_and_exit(&ball.at(&Vec3::X), Vec3::ZERO);
    assert_eq!(r, Some((0.0, f32::INFINITY)));
    let r = ball.at(&z).toi(&ball.at(&X5), Vec3::ZERO);
    assert_eq!(r, None);
    let r = ball.at(&z).toi_and_exit(&ball.at(&X5), Vec3::ZERO);
    assert_eq!(r, None);
}

/// Ball–Point casts took a velocity with a squared length below 1e-10 as linear motion.
#[test]
fn slow_cast() {
    let z = Vec3::ZERO;
    let ball = Ball::new(1.0);
    let r = ball.at(&z).toi(
        &ball.at(&Vec3::new(3.0, 0.0, 0.0)),
        Vec3::new(1e-6, 0.0, 0.0),
    );
    assert!(r.is_some_and(|t| (t - 1e6).abs() < 1e3), "{r:?}");
}

/// Point–Point `toi_and_exit` gave an exit of infinity. A point passes through another in no time.
#[test]
fn point_point_exit() {
    let z = Vec3::ZERO;
    assert!(near_span(
        Point.at(&z).toi_and_exit(&Point.at(&X5), Vec3::X),
        (5.0, 5.0)
    ));
    assert_eq!(Point.at(&z).toi_and_exit(&Point.at(&X5), -Vec3::X), None);
    let r = Point.at(&z).toi_and_exit(&Point.at(&z), Vec3::ZERO);
    assert_eq!(r, Some((0.0, f32::INFINITY)));
}

/// GJK searched along an edge's perpendicular in its triangle's plane rather than from the
/// edge to the origin, so it cycled through the same edges and triangles and missed.
#[test]
fn ball_box_shallow_overlap() {
    let ball = Ball::new(1.831_465_7);
    let cube = Box3d::new(Vec3::new(1.752_178_4, 1.970_524_4, 1.287_569_6));
    let (a, b) = (
        Vec3::new(-0.940_023_4, -0.721_455_6, 1.826_620_1),
        Vec3::new(1.542_484_3, 1.137_287_1, -1.097_314_2),
    );
    // About 0.0395 deep.
    assert!(ball.at(&a).collides(&cube.at(&b)));
    assert!(cube.at(&b).collides(&ball.at(&a)));
    let p = ball.at(&a).penetrates(&cube.at(&b));
    assert!(
        p.is_some_and(|p| (p.length() - 0.0395).abs() < 1e-3),
        "{p:?}"
    );
    let p = cube.at(&b).penetrates(&ball.at(&a));
    assert!(
        p.is_some_and(|p| (p.length() - 0.0395).abs() < 1e-3),
        "{p:?}"
    );
}

/// EPA oriented faces by which side of them the origin was on, so a face through the origin
/// pointed inwards and the polytope folded onto itself.
#[test]
fn ball_point_penetration_depth() {
    let (a, b) = (
        Vec3::new(2.008_430_5, 1.023_615_4, -2.408_577_4),
        Vec3::new(2.746_634_5, 0.946_395_9, -2.165_105_3),
    );
    let p = Ball::new(1.804_701_3).at(&a).penetrates(&Point.at(&b));
    assert!(
        p.is_some_and(|p| (p.length() - 1.02356).abs() < 1e-2),
        "{p:?}"
    );
}

#[test]
fn box_box_penetration_depth() {
    let (a, b) = (
        Vec3::new(-0.052_579_165, 2.863_538_7, 2.765_394_7),
        Vec3::new(-0.422_937_87, 2.543_839_5, 1.649_674_9),
    );
    let ba = Box3d::new(Vec3::new(1.278_554_9, 1.694_450_7, 0.182_445_94));
    let bb = Box3d::new(Vec3::new(0.850_196_7, 0.184_416_8, 1.903_317_3));
    let p = bb.at(&b).penetrates(&ba.at(&a));
    assert!(
        p.is_some_and(|p| (p.length() - 0.97004).abs() < 1e-2),
        "{p:?}"
    );
}

/// Round shapes need more EPA iterations than boxes. Where it stops short, the answer is the
/// shortest boundary vector it found, so concentric balls get their full depth.
#[test]
fn ball_ball_penetration() {
    let (a, b) = (
        Vec3::new(-1.640_698_3, -0.115_837_81, 2.472_049_7),
        Vec3::new(-2.496_988_8, -1.151_876_4, 0.250_179_77),
    );
    let p = Ball::new(1.301_190_9)
        .at(&a)
        .penetrates(&Ball::new(1.995_153_3).at(&b));
    assert!(
        p.is_some_and(|p| (p.length() - 0.69955).abs() < 1e-2),
        "{p:?}"
    );
    let z = Vec3::ZERO;
    let p = Ball::new(1.0)
        .at(&z)
        .penetrates(&Ball::new(1.0).at(&Vec3::X));
    assert!(
        p.is_some_and(|p| (p - Vec3::NEG_X).length() < 1e-2),
        "{p:?}"
    );
    let p = Ball::new(1.0).at(&z).penetrates(&Ball::new(2.0).at(&z));
    assert!(
        p.is_some_and(|p| (p.length() - 3.0).abs() < 2e-2),
        "concentric {p:?}"
    );
}

#[test]
/// GJK exited early on an absolute `first_point.length_squared() < 1e-10`.
fn tiny_shapes_apart() {
    let z = Vec3::ZERO;
    // A gap of 8e-6.
    let ball = Ball::new(1e-6);
    assert!(!ball.at(&z).collides(&ball.at(&Vec3::new(1e-5, 0.0, 0.0))));
    assert!(!Point.at(&z).collides(&Point.at(&Vec3::new(5e-6, 0.0, 0.0))));
    // A gap of 3e-6.
    let cube = Box3d::cube(1e-6);
    assert!(!cube.at(&z).collides(&cube.at(&Vec3::new(0.0, 0.0, 5e-6))));
}

/// The same scenes at every scale give the same answers, scaled.
#[test]
fn scale_invariance() {
    // Rotated and scaled, so `Collider::support` maps every direction.
    let placed = |p: Vec3| {
        let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
        Transform3d::from_rotation(Quat::from_axis_angle(axis, 0.7))
            .with_translation(p)
            .with_scale(2.0)
    };
    let dirs = [
        Vec3::X,
        Vec3::NEG_Y,
        Vec3::new(1.0, 1.0, 1.0).normalize(),
        Vec3::new(-0.3, 0.8, -0.5).normalize(),
    ];
    for k in [1e-6f32, 1e-3, 1.0, 1e3, 1e6] {
        let (ball, cube) = (Ball::new(k), Box3d::cube(k));
        let z = Vec3::ZERO;
        for (i, dir) in dirs.into_iter().enumerate() {
            let (apart, overlapping) = (dir * (2.2 * k), dir * (1.8 * k));
            let msg = format!("k = {k}, {i}");
            assert!(!ball.at(&z).collides(&ball.at(&apart)), "{msg}");
            assert!(!ball.at(&apart).collides(&ball.at(&z)), "{msg}");
            assert!(ball.at(&z).collides(&ball.at(&overlapping)), "{msg}");
            // Scaled by 2, so 0.4k apart and overlapping by 0.4k.
            let c = Vec3::new(0.5 * k, -0.25 * k, 0.75 * k);
            let (pa, pb) = (placed(c), placed(c + dir * (4.4 * k)));
            assert!(!ball.at(&pa).collides(&ball.at(&pb)), "{msg}");
            assert!(!ball.at(&pb).collides(&ball.at(&pa)), "{msg}");
            assert!(
                ball.at(&pa)
                    .collides(&ball.at(&placed(c + dir * (3.6 * k)))),
                "{msg}"
            );
        }
        // Cubes overlapping by 0.2k along x, and 0.2k apart.
        let p = cube
            .at(&z)
            .penetrates(&cube.at(&Vec3::new(1.8 * k, 0.3 * k, -0.4 * k)));
        assert!(
            p.is_some_and(|p| (p - Vec3::new(-0.2 * k, 0.0, 0.0)).length() < 1e-4 * k),
            "k = {k}: {p:?}"
        );
        let apart = Vec3::new(2.2 * k, 0.3 * k, -0.4 * k);
        assert!(!cube.at(&z).collides(&cube.at(&apart)), "k = {k}");
    }
}

/// Coincident points touch, as they do in 2D.
#[test]
fn coincident_points_touch() {
    for p in [Vec3::ZERO, Vec3::new(3.0, -2.0, 1.0)] {
        assert!(Point.at(&p).collides(&Point.at(&p)), "{p}");
        assert_eq!(
            Point.at(&p).penetrates(&Point.at(&p)),
            Some(Vec3::ZERO),
            "{p}"
        );
        let dot = Ball::new(0.0);
        assert!(dot.at(&p).collides(&dot.at(&p)), "{p}");
        assert!(Point.at(&p).collides(&dot.at(&p)), "{p}");
        assert!(!Point.at(&p).collides(&Point.at(&(p + Vec3::X))), "{p}");
    }
}

/// The reversed 3D casts swapped entry and exit.
#[test]
fn reversed_toi_and_exit_keeps_entry_first() {
    let z = Vec3::ZERO;
    let ball = Ball::new(1.0);
    let r = Point.at(&z).toi_and_exit(&ball.at(&X5), Vec3::X);
    assert!(near_span(r, (4.0, 6.0)), "point-ball {r:?}");
    let r = ball.at(&z).toi_and_exit(&ball.at(&X5), Vec3::X);
    assert!(near_span(r, (3.0, 7.0)), "ball-ball {r:?}");
}

/// `Collider::support` mapped directions through the inverse transformation, adding and then
/// subtracting its translation, so far from the origin short directions came out as zero.
#[test]
fn far_from_origin_support_keeps_short_directions() {
    let c = Vec3::new(1e4, -1e4, 1e4);
    let ball = Ball::new(1.0);
    for len in [1e-4f32, 1e-8] {
        let d = Vec3::X * len;
        let want = c + Vec3::X;
        let got = [
            ball.at(&c).support(d),
            ball.at(&ScaleTranslate3d::from_translation(c)).support(d),
            ball.at(&Transform3d::from_translation(c)).support(d),
        ];
        for (i, s) in got.into_iter().enumerate() {
            assert!((s - want).length() < 1e-2, "{len}, {i}: {s}");
        }
    }

    // Turned and scaled by 2.
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    let t = Transform3d::from_rotation(Quat::from_axis_angle(axis, 0.7))
        .with_translation(c)
        .with_scale(2.0);
    let dirs = [
        Vec3::X,
        Vec3::NEG_Y,
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(-0.3, 0.8, -0.5),
    ];
    for (i, d) in dirs.into_iter().enumerate() {
        let d = d.normalize() * 1e-4;
        let s = ball.at(&t).support(d);
        let want = c + 2.0 * d.normalize();
        assert!((s - want).length() < 1e-2, "ball {i}: {s}, want {want}");
        let local = t.rotation.inverse() * d;
        let corner = Vec3::ONE.copysign(local);
        let (s, want) = (Box3d::cube(1.0).at(&t).support(d), t.apply(corner));
        assert!((s - want).length() < 1e-2, "cube {i}: {s}, want {want}");
    }
}

/// GJK searched perpendicular to a line through the origin and, on a flat Minkowski
/// difference, could find only points it already had, so it gave up and missed.
#[test]
fn points_on_flat_boxes() {
    for (axis, half) in [
        (0, Vec3::new(0.0, 1.0, 1.0)),
        (1, Vec3::new(1.0, 0.0, 1.0)),
        (2, Vec3::new(1.0, 1.0, 0.0)),
    ] {
        let flat = Box3d::new(half);
        for at in [Vec3::ZERO, Vec3::new(3.0, -2.0, 5.0)] {
            for offset in [
                Vec3::ZERO,
                Vec3::new(0.5, 0.5, 0.5),
                Vec3::new(-0.25, 0.75, -0.5),
            ] {
                let p = at + offset * half;
                let msg = format!("axis {axis}, at {at}, point {p}");
                assert!(Point.at(&p).collides(&flat.at(&at)), "{msg}");
                assert!(flat.at(&at).collides(&Point.at(&p)), "{msg}");
            }
        }
    }
}

/// `Collider::support` went through `inverse`, which collapses bevy's per-axis scale to its
/// largest, while `apply` keeps it.
#[cfg(feature = "bevy")]
mod bevy_transform {
    use super::*;
    use auburn3d::transformation::Transform3d;
    use bevy::prelude::Transform;

    #[test]
    fn uneven_scale_ball() {
        // Ball(1) under scale (1, 4, 1): an ellipsoid. Its support along (1, 1, 0) is the
        // point maximizing x + y.
        let t = Transform::from_scale(Vec3::new(1.0, 4.0, 1.0));
        let ball = Ball::new(1.0);
        let s = ball.at(&t).support(Vec3::new(1.0, 1.0, 0.0));
        let want = Vec3::new(1.0, 16.0, 0.0) / 17f32.sqrt();
        assert!((s - want).length() < 1e-3, "{s:?}, want {want:?}");
        // 0.36 + 0.36 < 1 is inside; 0.64 + 0.4225 > 1 is outside.
        assert!(Point.at(&Vec3::new(0.6, 2.4, 0.0)).collides(&ball.at(&t)));
        assert!(!Point.at(&Vec3::new(0.8, 2.6, 0.0)).collides(&ball.at(&t)));
    }

    #[test]
    fn mirrored_box() {
        let t = Transform::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        let cube = Box3d::cube(1.0);
        assert!(Point.at(&Vec3::new(0.5, 0.0, 0.0)).collides(&cube.at(&t)));
        let s = cube.at(&t).support(Vec3::X);
        assert!((s.x - 1.0).abs() < 1e-5, "{s:?}");
    }

    #[test]
    fn uneven_scale_box() {
        let t = Transform::from_scale(Vec3::new(1.0, 4.0, 1.0));
        assert!(
            Point
                .at(&Vec3::new(0.5, 3.5, 0.0))
                .collides(&Box3d::cube(1.0).at(&t))
        );
    }

    /// `Transform3d` has one scale, so the conversion keeps it exactly only when every axis
    /// agrees.
    #[test]
    fn into_transform3d() {
        let scale = |x, y, z| Transform3d::from(Transform::from_scale(Vec3::new(x, y, z))).scale;
        assert_eq!(scale(-2.0, -2.0, -2.0), -2.0);
        // Uneven: the largest magnitude, which covers a ball.
        assert_eq!(scale(-1.0, -1.0, 0.5), 1.0);
        assert_eq!(scale(1.0, -4.0, 1.0), 4.0);
    }
}

/// `penetrates` went through EPA for every pair, which stopped at its cap of 64 iterations on
/// these two balls, off by 7%. Points, balls and boxes have exact formulas now.
#[test]
fn turned_balls_penetrate_exactly() {
    // Pair 678 of the turned benchmarks.
    let at = |pos: [f32; 3], rot: [f32; 4]| Transform3d {
        translation: Vec3::from_array(pos),
        rotation: Quat::from_array(rot),
        scale: 1.0,
    };
    let ta = at(
        [5.422267, -1.1981211, -5.8299394],
        [-0.59898335, -0.17183474, -0.7819134, 0.01741162],
    );
    let tb = at(
        [5.3515234, -1.2901306, -5.6765985],
        [-0.21941993, -0.013420136, -0.25052252, -0.942822],
    );
    let (a, b) = (Ball::new(1.4826869), Ball::new(1.0987806));
    let d = ta.translation - tb.translation;
    let want = d.normalize() * (a.radius + b.radius - d.length());
    let p = a.at(&ta).penetrates(&b.at(&tb));
    assert!(
        p.is_some_and(|p| (p - want).length() < 1e-5),
        "{p:?}, not {want:?}"
    );
    let p = b.at(&tb).penetrates(&a.at(&ta));
    assert!(
        p.is_some_and(|p| (p + want).length() < 1e-5),
        "{p:?}, not {:?}",
        -want
    );
}

/// A polyhedron with only a support function, as a game's own is.
struct Hull(Poly3d);

impl Shape for Hull {
    fn support(&self, dir: Vec3) -> Vec3 {
        self.0.support(dir)
    }
}

/// A polyhedron whose first three corners are the furthest along every axis, and points on the face
/// between them, whose plane is x + y + z = 0.
fn wide_face() -> (Poly3d, Vec<Vec3>) {
    let corners = [
        Vec3::new(2.0, -1.0, -1.0),
        Vec3::new(-1.0, 2.0, -1.0),
        Vec3::new(-1.0, -1.0, 2.0),
    ];
    let mut draw = drawn();
    let points = (0..2000).map(|_| {
        let [a, b, c] = [draw(), draw(), draw()].map(|w| 1.05 + w);
        (corners[0] * a + corners[1] * b + corners[2] * c) / (a + b + c)
    });
    let points = points.collect();
    let [a, b, c] = corners;
    (Poly3d::new([a, b, c, Vec3::ONE]), points)
}

/// The way out of shapes that only touch went along a ray through their middles, where GJK and EPA
/// found none, each the mean of its support points along the axes: on this polyhedron, all of them on
/// the face that the point is on, so that the ray ran along it, and a move by nothing went up to 1.7
/// out.
#[test]
fn a_polyhedron_that_touches_a_point_stays() {
    let (hull, points) = wide_face();
    let out = Vec3::ONE.normalize();
    for on in points {
        let slide = hull
            .at(&Vec3::ZERO)
            .move_and_slide([Point.at(&on)], Vec3::ZERO, 0.0);
        // Out by the skin: 1/256 of its half size, 1.5, and 1/16 of that more.
        let skin = 1.5 / 256.0;
        let moved = slide.moved;
        assert!(moved.length() < 1.07 * skin, "{on}: moved by {moved}");
        assert!(
            moved == Vec3::ZERO || moved.dot(out) > 0.99 * moved.length(),
            "{on}: {moved}"
        );
    }
}

/// The normal of a cast from there was that ray's too, and where the point is a rounding outside, that
/// rounding's way: up to 125° off. The polyhedron's own is right, by its separating axis test.
#[test]
fn a_point_that_touches_a_hull_of_a_games_own_hits_its_face() {
    let (poly, points) = wide_face();
    let (hull, origin) = (Hull(poly.clone()), Vec3::ZERO);
    let (vel, normal) = (Vec3::new(0.5, 1.0, 0.75), -Vec3::ONE.normalize());
    for on in points {
        let own = Point
            .at(&on)
            .cast(&hull.at(&origin), vel)
            .expect("they touch");
        assert!((own.normal - normal).length() < 1e-3, "{on}: {own:?}");
        assert!((own.point - on).length() < 1e-4, "{on}: {own:?}");
        let known = Point
            .at(&on)
            .cast(&poly.at(&origin), vel)
            .expect("they touch");
        assert!((known.normal - normal).length() < 1e-3, "{on}: {known:?}");
    }
}

/// A stick 0.4 thick and 4 long, turned an eighth of a turn about its length, and a cylinder of
/// radius 1 across it, 0.6 in from its end and 0.1 off its middle, so that its side lies along the
/// end's face. The shortest way out is off the stick's edge, 1.18 along x. None of the cylinder is
/// as far in from the stick's sides as it is deep in the end, 1.6, so the end's way is not known
/// to be the shortest: but a slab drawn in by more than half its width was taken for what lay
/// between its swapped bounds, and the way out was by the end, 35% longer, with a `cast` from
/// there by the end's normal. The randomized suites found it at 1000 times the cases, 48 times,
/// each with a cylinder along an axis in a prism. It is no rounding: of 2000 nudges of the
/// cylinder by 0.01 and as many by 0.1, every way out was more than 2% past the shortest of those
/// along the stick's and the cylinder's axes, up to 56%, and 144 of those by 1. Now the furthest
/// is 1e-4 of it past, so the test allows 1e-3, over 50 of each.
#[test]
fn a_cylinder_across_a_thin_stick_goes_out_off_its_edge() {
    let stick = Box3d::new(Vec3::new(0.2, 0.2, 2.0));
    let turn = Transform3d::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4));
    let cylinder = Cylinder3d::new(Vec3::new(0.0, -1.5, 0.0), Vec3::new(0.0, 1.5, 0.0), 1.0);
    let h = 0.5f64.sqrt();
    // How far the cylinder at `c` has to go along `n` to be out of the stick: how far each
    // reaches along it, less how far apart they are.
    let reach = |n: DVec3, c: DVec3| {
        let stick = 0.2 * (h * (n.x + n.y)).abs() + 0.2 * (h * (n.y - n.x)).abs() + 2.0 * n.z.abs();
        let cylinder = 1.5 * n.y.abs() + (n.x * n.x + n.z * n.z).sqrt();
        stick + cylinder - n.dot(c)
    };
    let axes = [
        DVec3::X,
        DVec3::Y,
        DVec3::Z,
        DVec3::new(h, h, 0.0),
        DVec3::new(-h, h, 0.0),
    ];
    // Each nudge's coordinates are drawn from -1 to 1.
    let mut draw = drawn();
    for nudge in [0.0, 0.01, 0.1, 1.0] {
        for _ in 0..50 {
            let at = Vec3::new(0.1, 0.0, 1.4) + Vec3::new(draw(), draw(), draw()) * nudge;
            let (a, b) = (cylinder.at(&at), stick.at(&turn));
            let c = wide(at);
            let shortest = (axes.iter())
                .flat_map(|&n| [reach(n, c), reach(-n, c)])
                .fold(f64::INFINITY, f64::min);
            let Some(out) = a.penetrates(&b) else {
                // Nudged by 1, it can be clear of the stick, past its end.
                assert!(nudge == 1.0, "at {at:?}: they overlap by {shortest}");
                continue;
            };
            let out = wide(out);
            let past = out.length() - shortest;
            assert!(
                past < 1e-3 * shortest,
                "at {at:?}: out by {out:?}, {past} past {shortest}"
            );
            let left = reach(out.normalize(), c) - out.length();
            assert!(
                left < 1e-3 * shortest,
                "at {at:?}: {left} still in after {out:?}"
            );
            let hit = a.cast(&b, Vec3::ZERO).expect("they overlap");
            let past = reach(wide(hit.normal), c) - shortest;
            assert!(
                hit.time == 0.0 && past < 1e-3 * shortest,
                "at {at:?}: {hit:?}, {past} past {shortest}"
            );
        }
    }
}

/// A box's corner that came up to a capsule's side just beside where its end begins had the end's
/// normal: the corner's touch with the side and the end's with the corner come within a rounding
/// of each other, and rounding put the end's first, 1.1e-4 rad from square to the capsule's core,
/// so that the plane across it cut 3.1 of the box's skins into a capsule 150 times the box's size
/// (the randomized suite's `moves` test at 20 times the cases, since #298). Its first touch is now
/// held to how far apart its normal has the two. By `f64`, a move's plane is to be a skin from the
/// capsule, as the box is then, and a cast's to touch it.
///
/// The scene as found, with the box nudged along the capsule's core by up to 1e-3, which leaves
/// its corner beside the end, and any way by up to 0.01: of 2000 nudges each, 0.7.63 had a move's
/// plane in the capsule on 237 and on 33, by up to 13.9 skins, and a cast's on 237 of the first.
/// Now a move's is 0.94 to 1.11 skins from it on every one, a skin being 5.8e-4, and a cast's
/// no more than 0.074 in it, so the test asks for 0.75 to 1.25, and for no more than 0.25 in it.
#[test]
fn a_box_at_a_capsules_side_beside_its_end_hits_the_side() {
    let a = Box3d::new(Vec3::new(0.369_863_78, 0.201_358_6, 0.148_266_42));
    let start = Vec3::new(-0.306_675_55, -2.567_188_7, 1.279_851_2);
    let turn = [-0.279_838_83, -0.303_096_32, 0.600_756_9, 0.684_772_97];
    let b = Capsule::new(
        Vec3::new(1.789_682_4, -17.426_32, 5.502_448),
        Vec3::new(1.789_682_4, 11.598_551, 5.502_448),
        2.841_190_3,
    );
    let tb = at(
        [9.457_433, -12.192_066, 3.212_698],
        [0.339_820_83, 0.337_436_17, 0.840_919_7, -0.252_017_2],
        0.766_697_76,
    );
    let vel = Vec3::new(1.929_172_2, 4.761_095, -0.229_093_6);
    let time = 0.030_422_918;
    let skin = f64::from(a.half_size.min_element()) / 256.0;
    let ends = placed(&[b.a, b.b], &tb);
    let radius = f64::from(b.radius) * f64::from(tb.scale);
    let core = (ends[1] - ends[0]).normalize();
    // Each nudge's coordinates are drawn from -1 to 1.
    let mut draw = drawn();
    let mut nudges = vec![Vec3::ZERO];
    nudges.extend((0..200).map(|_| {
        let along = core * (f64::from(draw()) * 1e-3);
        Vec3::new(along.x as f32, along.y as f32, along.z as f32)
    }));
    nudges.extend((0..200).map(|_| Vec3::new(draw(), draw(), draw()) * 0.01));
    for nudge in nudges {
        let ta = at((start + nudge).into(), turn, 1.0);
        let (moving, still) = (a.at(&ta), b.at(&tb));
        let corners = placed(&corners(a.half_size), &ta);
        // How far the plane across `normal` through the box's nearest corner, once the box has
        // moved by `moved`, is from the capsule, in skins.
        let apart = |normal: Vec3, moved: DVec3| {
            let n = wide(normal);
            let least = (corners.iter())
                .map(|&corner| (corner + moved).dot(n))
                .fold(f64::INFINITY, f64::min);
            (least - ends[0].dot(n).max(ends[1].dot(n)) - radius) / skin
        };
        // Out of the skin first, as each move goes.
        let out = moving.move_and_collide([still], Vec3::ZERO, 0.0).moved;
        let slide = moving.move_and_slide([still], vel, time);
        let hit = slide.hits().first().expect("it moves into the capsule");
        let from = apart(hit.normal, wide(out) + wide(vel) * f64::from(hit.time));
        assert!(
            (0.75..1.25).contains(&from),
            "nudged by {nudge:?}: the plane of {hit:?} is {from} skins from the capsule"
        );
        let hit = moving.cast(&still, vel).expect("it moves into the capsule");
        // Nudged into the capsule, they part by the shortest way, however deep.
        let from = apart(hit.normal, wide(vel) * f64::from(hit.time));
        assert!(
            hit.time == 0.0 || (-0.25..0.25).contains(&from),
            "nudged by {nudge:?}: the plane of {hit:?} is {from} skins from the capsule"
        );
    }
}

/// How far the plane across `normal`, through the lowest point along it of a ball or a capsule of
/// `radius` about `core`, is from the polyhedron of `vertices`, in `f64`.
fn plane_from_polyhedron(core: &[DVec3], radius: f32, vertices: &[DVec3], normal: Vec3) -> f64 {
    let n = wide(normal);
    let least = core.iter().map(|p| p.dot(n)).fold(f64::INFINITY, f64::min);
    let most = vertices
        .iter()
        .map(|v| v.dot(n))
        .fold(f64::NEG_INFINITY, f64::max);
    least - f64::from(radius) - most
}

/// A ball centered on a corner of a polyhedron but for a rounding, and a capsule with an end there: as
/// the links above, the way between the core and the polyhedron was that rounding, and pointed anywhere.
/// The plane across it cut up to 0.97 of the radius into the polyhedron once the ball had moved, on 1272
/// of 2000 nudges of the two alike by 0.01, and on 720 by 1, and the capsule's on 561 by 1 (the
/// randomized suite's `joined` tests, 1 Jan 2027). It takes a rock: no ball on a corner of a ramp or a
/// regular prism did so. Now the way out there is along the axis that has the two the furthest apart,
/// and none is further in than 3.9e-7 of the radius, so the test allows 1e-5.
#[test]
fn a_ball_centered_on_a_polyhedrons_corner_goes_out_of_it() {
    let points = [
        Vec3::new(-1.830_281_5, -2.051_316_7, -0.650_419_6),
        Vec3::new(-0.082_320_39, 1.423_502_1, -1.477_955_2),
        Vec3::new(1.985_431_9, 0.469_129_92, -1.493_048_2),
        Vec3::new(-3.246_228, -1.035_697_9, 0.148_915_02),
        Vec3::new(1.481_767_2, 0.329_502_08, 0.458_063_75),
    ];
    let b = Poly3d::new(points);
    let on_b = at(
        [-0.785_831_5, 1.902_018_7, -1.853_462_1],
        [0.665_633_4, -0.498_863_34, 0.217_350_3, 0.510_711_67],
        0.738_471_4,
    );
    let corner = Vec3::new(-0.629_717_6, 1.119_614_6, -0.996_448_5);
    let radius = 1.131_699_7;
    let away = (corner - on_b.translation).normalize();
    let (ball, capsule) = (Ball::new(radius), Capsule::new(Vec3::ZERO, away, radius));
    let mut draw = drawn();
    for nudge in [0.01, 1.0] {
        for _ in 0..2000 {
            // The two alike, so that only the rounding of where they are changes.
            let by = Vec3::new(draw(), draw(), draw()) * nudge;
            let ta = corner + by;
            let tb = on_b.with_translation(on_b.translation + by);
            let (ball, capsule, b) = (ball.at(&ta), capsule.at(&ta), b.at(&tb));
            let vertices = placed(&points, &tb);
            for (out, hit, end) in [
                (ball.penetrates(&b), ball.cast(&b, Vec3::ZERO), Vec3::ZERO),
                (capsule.penetrates(&b), capsule.cast(&b, Vec3::ZERO), away),
            ] {
                let (out, hit) = (out.expect("it is in it"), hit.expect("it is in it"));
                let core = [Vec3::ZERO, end].map(|p| wide(p) + wide(ta) + wide(out));
                let apart = plane_from_polyhedron(&core, radius, &vertices, hit.normal);
                let long = out.length() - radius;
                assert!(
                    apart > f64::from(-1e-5 * radius) && long < 1e-5 * radius,
                    "the plane of {hit:?} is {apart} from it, moved by {out} from {ta}"
                );
            }
        }
    }
}

/// The starts of a regression test's moves: `start`, 200 of it nudged along the unit vector
/// `along` by up to 1e-3, and 200 any way by up to 0.01, drawn by a xorshift.
fn nudged(start: Vec3, along: Vec3) -> Vec<Vec3> {
    let mut draw = drawn();
    let mut starts = vec![start];
    starts.extend((0..200).map(|_| start + along * (draw() * 1e-3)));
    starts.extend((0..200).map(|_| start + Vec3::new(draw(), draw(), draw()) * 0.01));
    starts
}

/// A ball that came up to an edge of a polyhedron 350 times its size, 339 long, 4e-3 from the
/// corner at its end, had the corner's normal: it touches the two within a rounding of the same
/// moment, and the corner's came first, 1.8e-3 rad from square to the edge, so that the plane
/// across it cut 88 of the ball's skins into the polyhedron (the randomized suite's `moves` test
/// at 20 times the cases, 29 Dec 2026). A cast's first touch by an edge or a corner is now held
/// to how far apart its normal has the two, and an edge's is square to it. By `f64`, a move's
/// plane is to be a skin from the polyhedron, as the ball is then, and a cast's to touch it.
///
/// The scene as found, and with the ball nudged along the edge by up to 1e-3 and any way by up to
/// 0.01. Of 2000 nudges each, 0.7.64 had a move's plane less than half a skin from the polyhedron
/// on 695 and on 150, up to 146 skins in it, and a cast's half a skin in it on 32 of the second.
/// Now a move's is 0.61 to 1.11 skins from it on every one, where the cast's tolerance is half a
/// skin, and a cast's within 0.01, so the test asks for 0.25 to 1.25, and 0.25.
#[test]
fn a_ball_at_a_large_polyhedrons_edge_beside_its_corner_hits_the_edge() {
    let a = Ball::new(1.658_870_5);
    let start = Vec3::new(3.882_501_8, 2.304_967_2, 1.753_620_9);
    let corners = [
        Vec3::new(4.880_279_5, -229.622_57, 314.381_32),
        Vec3::new(-48.581_333, -147.177_64, -216.701_25),
        Vec3::new(-22.688_305, -128.810_87, -267.140_23),
        Vec3::new(147.152_08, -357.177_64, -83.691_47),
    ];
    let b = Poly3d::new(corners);
    let tb = Vec3::new(-144.691_88, 358.678_2, 85.767_84);
    let vel = Vec3::new(1.430_355_9, -2.405_465, 7.027_362_3);
    let time = 0.206_349_36;
    let skin = f64::from(a.radius) / 256.0;
    let vertices: Vec<DVec3> = corners.iter().map(|&v| wide(v) + wide(tb)).collect();
    let edge = (corners[3] - corners[2]).normalize();
    for ta in nudged(start, edge) {
        let (moving, still) = (a.at(&ta), b.at(&tb));
        // Out of the skin first, as each move goes.
        let out = moving.move_and_collide([still], Vec3::ZERO, 0.0).moved;
        let slide = moving.move_and_slide([still], vel, time);
        let hit = slide.hits().first().expect("it moves into the polyhedron");
        let at = wide(ta) + wide(out) + wide(vel) * f64::from(hit.time);
        let from = plane_from_polyhedron(&[at], a.radius, &vertices, hit.normal) / skin;
        assert!(
            (0.25..1.25).contains(&from),
            "from {ta:?}: the plane of {hit:?} is {from} skins from the polyhedron"
        );
        let hit = moving
            .cast(&still, vel)
            .expect("it moves into the polyhedron");
        let at = wide(ta) + wide(vel) * f64::from(hit.time);
        let from = plane_from_polyhedron(&[at], a.radius, &vertices, hit.normal) / skin;
        assert!(
            hit.time == 0.0 || (-0.25..0.25).contains(&from),
            "from {ta:?}: the plane of {hit:?} is {from} skins from the polyhedron"
        );
    }
}

/// A capsule's move up to a polyhedron 150 times its size, as the ball's above: the plane of its
/// hit cut 34 of its skins into the polyhedron (the randomized suite's `moves` test at 1000 times
/// the cases, 1 Jan 2027). Nudged along x by up to 1e-3 and any way by up to 0.01, 2000 times
/// each, 0.7.64 had the plane less than half a skin from the polyhedron on 62 and on 3, up to 79
/// skins in it, and a cast's half a skin in it on 3. Now a move's is 0.66 to 1.13 skins from it
/// on every one, where the cast's tolerance is 0.4 of a skin, and a cast's within 0.01, so the
/// test asks for 0.25 to 1.25, and 0.25.
#[test]
fn a_capsule_at_a_large_polyhedrons_edge_hits_it_by_a_plane_outside_it() {
    let a = Capsule::new(
        Vec3::new(-0.604_282_8, 1.842_722, 0.431_973_52),
        Vec3::new(1.263_820_6, -0.848_824_6, -0.371_500_9),
        1.224_667_7,
    );
    let start = Vec3::new(1.940_709, 2.894_318_6, -2.146_737_3);
    let corners = [
        Vec3::new(-40.323_063, -158.296_02, -105.367_584),
        Vec3::new(-21.035_13, -73.288_77, -106.831_77),
        Vec3::new(-6.504_402, -11.684_27, -75.158_46),
        Vec3::new(-173.511_83, -209.327_79, -46.477_657),
        Vec3::new(113.746_42, 145.851_17, 80.800_92),
        Vec3::new(143.133_33, 55.333_49, -67.542_01),
    ];
    let b = Poly3d::new(corners);
    let tb = Vec3::new(-140.842_9, -54.036_568, 65.379_56);
    let vel = Vec3::new(-5.453_739, 6.875_069, 3.240_815_2);
    let time = 0.094_167_29;
    let skin = f64::from(a.radius) / 256.0;
    let vertices: Vec<DVec3> = corners.iter().map(|&v| wide(v) + wide(tb)).collect();
    for ta in nudged(start, Vec3::X) {
        let (moving, still) = (a.at(&ta), b.at(&tb));
        let core = |moved: DVec3| [a.a, a.b].map(|end| wide(end) + wide(ta) + moved);
        let out = moving.move_and_collide([still], Vec3::ZERO, 0.0).moved;
        let slide = moving.move_and_slide([still], vel, time);
        // Nudged away from it, it may not reach it.
        if let Some(hit) = slide.hits().first() {
            let at = core(wide(out) + wide(vel) * f64::from(hit.time));
            let from = plane_from_polyhedron(&at, a.radius, &vertices, hit.normal) / skin;
            assert!(
                (0.25..1.25).contains(&from),
                "from {ta:?}: the plane of {hit:?} is {from} skins from the polyhedron"
            );
        }
        if let Some(hit) = moving.cast(&still, vel) {
            let at = core(wide(vel) * f64::from(hit.time));
            let from = plane_from_polyhedron(&at, a.radius, &vertices, hit.normal) / skin;
            assert!(
                hit.time == 0.0 || (-0.25..0.25).contains(&from),
                "from {ta:?}: the plane of {hit:?} is {from} skins from the polyhedron"
            );
        }
    }
}

// Degenerate shapes that work today.

#[test]
fn flat_boxes() {
    let z = Vec3::ZERO;
    let flat = Box3d::new(Vec3::new(1.0, 1.0, 0.0));
    assert!(flat.at(&z).collides(&flat.at(&Vec3::new(0.5, 0.5, 0.0))));
    assert!(Point.at(&z).collides(&flat.at(&z)));
}

/// A transformation of a game's own with uneven scale, which `Transformation3d` allows.
#[derive(Debug, Clone, Copy)]
struct Stretch {
    t: Vec3,
    s: Vec3,
}

impl Transformation3d for Stretch {
    fn apply_to_origin(&self) -> Vec3 {
        self.t
    }
    fn apply(&self, p: Vec3) -> Vec3 {
        p * self.s + self.t
    }
    fn support_direction(&self, dir: Vec3) -> Vec3 {
        dir * self.s
    }
}

/// How far the shortest way out of a shape goes was where a ray cast back along it meets the shape. From a
/// corner the way runs along a face, so by a rounding the ray met that face anywhere, or nothing, and a
/// move by nothing took what was at the corner through the shape, a segment at a box's 1 time in 500 here. So
/// was the point of a `cast` at a stretched shape's up to 2.7 from the corner, 1 time in 70. Both are where
/// the shape reaches furthest along the way out now.
#[test]
fn what_is_at_a_corner_is_not_moved_through_the_shape() {
    let mut draw = drawn();
    for _ in 0..5_000 {
        let half = Vec3::new(draw(), draw(), draw()).abs() + 0.1;
        let corners = corners(half);
        let turned = Transform3d {
            translation: Vec3::new(draw(), draw(), draw()) * 3.0,
            rotation: Quat::from_xyzw(draw(), draw(), draw(), draw()).normalize(),
            scale: 1.0,
        };
        let stretched = Stretch {
            t: turned.translation,
            s: Vec3::new(draw(), draw(), draw()).abs() + 0.3,
        };
        let vel = Vec3::new(draw(), draw(), draw());
        // A box, a game's own, and a built-in shape stretched as a game's own transformation does.
        stays_at(Box3d::new(half).at(&turned), turned.apply(corners[0]), vel);
        let own = Hull(Poly3d::new(corners));
        stays_at(own.at(&turned), turned.apply(corners[0]), vel);
        let corners = corners.map(|corner| turned.rotation * corner);
        let built_in = Poly3d::new(corners);
        stays_at(built_in.at(&stretched), stretched.apply(corners[0]), vel);
    }
}

/// A point at a `corner` of `b`, and a segment from there on, away from `b`'s origin, which is its middle:
/// a move by nothing leaves them there, and a cast that finds them touching has them touch there.
fn stays_at<S: Shape, T: Transformation3d>(b: Collider<'_, S, T>, corner: Vec3, vel: Vec3) {
    let away = Segment::new(Vec3::ZERO, corner - b.transformation.apply_to_origin());
    let (point, segment) = (Point.at(&corner), away.at(&corner));
    let moves = [
        point.move_and_slide([b], Vec3::ZERO, 0.0),
        segment.move_and_slide([b], Vec3::ZERO, 0.0),
    ];
    for slide in moves {
        assert!(slide.moved.length() < 1e-5, "{corner}: {slide:?}");
    }
    for hit in [point.cast(&b, vel), segment.cast(&b, vel)] {
        if let Some(hit) = hit.filter(|hit| hit.time == 0.0) {
            let off = (hit.point - corner).length();
            assert!(off < 1e-5, "{corner}: {hit:?}");
        }
    }
}

/// A hit on the side of a segment or a capsule has a normal square to it. The way from the side's nearest
/// point has a part along it by rounding alone, which leaned the normal by that over the mover's radius,
/// and tipped the plane across it into the two by as much times the side's length: on a segment 100 times
/// its size, a capsule's hits leaned by up to 2.6e-5, and the plane was over a skin in on 1 of 120, up to
/// 5.3. On a capsule as long, a capsule's leaned by up to 1.9e-5 and a box's by 6.9e-5.
///
/// Of 400,000 hits of each pair, none leans by more than 5.2e-7 now.
#[test]
fn a_normal_from_a_long_side_is_square_to_it() {
    let mut draw = drawn();
    let mut hits = 0;
    for _ in 0..2_000 {
        let small = Vec3::new(draw(), draw(), draw());
        let (capsule, cuboid) = (
            Capsule::new(-small, small, 1.0),
            Box3d::new(small.abs() + 0.5),
        );
        let end = Vec3::new(draw(), draw(), draw()) * 100.0;
        let (segment, pill) = (Segment::new(-end, end), Capsule::new(-end, end, 0.5));
        let mut turn = || Quat::from_xyzw(draw(), draw(), draw(), draw()).normalize();
        let (turn_a, turn_b) = (turn(), turn());
        let tb = Transform3d {
            translation: Vec3::new(draw(), draw(), draw()) * 100.0,
            rotation: turn_b,
            scale: 1.0,
        };
        // To within 1 of a point of the side, along each axis, from 10 times `vel` away.
        let vel = Vec3::new(draw(), draw(), draw());
        let to = tb.apply(end * (0.9 * draw())) + Vec3::new(draw(), draw(), draw());
        let ta = Transform3d {
            translation: to - vel * 10.0,
            rotation: turn_a,
            scale: 1.0,
        };
        let ends = placed(&[-end, end], &tb);
        hits += square_hits(capsule.at(&ta), segment.at(&tb), &ends, vel);
        hits += square_hits(capsule.at(&ta), pill.at(&tb), &ends, vel);
        hits += square_hits(cuboid.at(&ta), pill.at(&tb), &ends, vel);
    }
    assert!(hits > 10_000, "{hits}");
}

/// How many of a cast and a move of `a` at `vel` hit `b`'s side, between its core's `ends`, each by a normal
/// square to it. Past them, the normal is the end's.
fn square_hits<A: Shape, B: Shape>(
    a: Collider<'_, A, Transform3d>,
    b: Collider<'_, B, Transform3d>,
    ends: &[DVec3],
    vel: Vec3,
) -> usize {
    let cast = a.cast(&b, vel).map(|hit| (hit.normal, hit.point));
    let slide = a.move_and_slide([b], vel, 20.0);
    let moved = slide.hits().first().map(|hit| (hit.normal, hit.point));
    let side = ends[1] - ends[0];
    let along = |point: Vec3| (wide(point) - ends[0]).dot(side) / side.length_squared();
    (cast.into_iter().chain(moved))
        .filter(|&(_, point)| (0.02..0.98).contains(&along(point)))
        .inspect(|&(normal, point)| {
            let lean = wide(normal).dot(side.normalize());
            assert!(
                lean.abs() < 1e-6,
                "{normal} at {point} leans by {lean:e} along {side}"
            );
        })
        .count()
}

/// A pane that flies side on into a block's upright edge has its contact in the middle of where the edge is
/// on the pane: its side, which reaches no further than the rest of it, was taken for a corner, and the point
/// was 1.3 off the pane. An eighth of a pane's contacts with blocks at simple angles were so.
#[test]
fn a_blocks_edge_touches_a_pane_on_both() {
    let pane = Box3d::new(Vec3::new(0.0, 2.0, 2.0));
    let pane_at = Transform3d {
        translation: Vec3::new(0.3, 0.5, -6.0),
        rotation: Quat::from_rotation_y(1.0),
        scale: 1.0,
    };
    let block = Box3d::new(Vec3::new(2.0, 1.5, 1.0));
    let block_at = Transform3d {
        rotation: Quat::from_rotation_y(0.5),
        ..Transform3d::IDENTITY
    };
    let (pane, block) = (pane.at(&pane_at), block.at(&block_at));
    // The block's edge, from y = -1.5 to 1.5, where the pane is from -1.5 to 2.5.
    let want = block_at.rotation * Vec3::new(2.0, 0.0, -1.0);
    for (hit, moved) in [
        (pane.cast(&block, Vec3::Z), Vec3::ZERO),
        (block.cast(&pane, Vec3::NEG_Z), Vec3::NEG_Z),
    ] {
        let hit = hit.expect("the block is in its way");
        let want = want + moved * hit.time;
        assert!(hit.point.distance(want) < 1e-5, "{hit:?}, not {want}");
    }
}

/// A segment of one point touches a polyhedron where it is: every point of the face was on it, and the
/// contact was the middle of a part of the face.
#[test]
fn a_segment_of_one_point_touches_a_polyhedron_where_it_is() {
    let block = Poly3d::from(Box3d::new(Vec3::new(1.0, 0.5, 1.0)));
    let dot = Segment::new(Vec3::ZERO, Vec3::ZERO);
    let at = Vec3::new(0.3, 2.0, 0.4);
    let (block, dot) = (block.at(&Vec3::ZERO), dot.at(&at));
    for (hit, want) in [
        (dot.cast(&block, Vec3::NEG_Y), Vec3::new(0.3, 0.5, 0.4)),
        (block.cast(&dot, Vec3::Y), at),
    ] {
        let hit = hit.expect("the block is below it");
        assert!(hit.point.distance(want) < 1e-5, "{hit:?}, not {want}");
    }
}

/// A capsule of no radius that meets a polyhedron's edge with its side has a normal square on to both, as a
/// segment has: it was the way between the two where they touch, as long as the radius, so with none a
/// rounding's, and it was off for 41% of these casts.
#[test]
fn a_capsule_of_no_radius_meets_a_polyhedrons_edge_square_on_to_both() {
    let mut draw = drawn();
    for _ in 0..1_000 {
        let half = Vec3::new(2.0, 1.0 + 0.5 * draw(), 1.0 + 0.5 * draw());
        let block = Poly3d::from(Box3d::new(half));
        let block_at = Transform3d {
            translation: Vec3::new(draw(), draw(), draw()) * 3.0,
            rotation: Quat::from_xyzw(draw(), draw(), draw(), draw()).normalize(),
            scale: 1.0,
        };
        // Against the edge along x that is up and ahead, less than 1 from its middle: a capsule that crosses
        // it at 45° or more, and goes down past it on either side.
        let edge = Vec3::new(draw(), half.y, half.z);
        let along = Vec3::new(0.5 * draw(), 1.0 + 0.5 * draw(), -1.0 + 0.5 * draw()).normalize();
        let normal = along.cross(Vec3::X).normalize();
        let normal = normal * normal.y.signum();
        let time = 1.0 + 0.5 * draw();
        let vel = -3.0 * (normal + 0.5 * (Vec3::X * draw() + along * draw()));
        let end = |way: f32, far: f32| along * (way * (1.0 + 0.5 * far));
        let capsule = Capsule::new(end(-1.0, draw()), end(1.0, draw()), 0.0);

        let turn = block_at.rotation;
        let capsule_at = Transform3d {
            translation: block_at.translation + turn * (edge - vel * time),
            ..block_at
        };
        let (a, b) = (capsule.at(&capsule_at), block.at(&block_at));
        let (vel, normal) = (turn * vel, turn * normal);
        let touch = block_at.translation + turn * edge;
        for (hit, normal, moved) in [
            (a.cast(&b, vel), normal, Vec3::ZERO),
            (b.cast(&a, -vel), -normal, -vel * time),
        ] {
            let hit = hit.expect("the block is in its way");
            let off = (
                (hit.time - time).abs(),
                hit.normal.distance(normal),
                hit.point.distance(touch + moved),
            );
            let right = off.0 < 1e-5 && off.1 < 1e-5 && off.2 < 1e-5;
            assert!(right, "{a:?}, {b:?}, {vel}: {hit:?}, off by {off:?}");
        }
        let slide = a.move_and_slide([b], vel, 1.0);
        let left = (time * vel - slide.moved).dot(-normal);
        assert!(left > -1e-4, "{a:?}, {b:?}, {vel}: {slide:?}");
    }
}

/// A capsule that moves along a segment on its top, which lies along it but for a rounding, leaves it once
/// it is past its end: their sides, which have no crossing, had one by rounding, and the capsule left the
/// segment at 0.475, 1.2 past it.
#[test]
fn a_capsule_along_a_segment_leaves_it_at_its_end() {
    let at = |translation: Vec3| Transform3d {
        translation,
        // A quarter turn about y.
        rotation: Quat::from_xyzw(0.0, FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2),
        scale: 1.0,
    };
    let capsule = Capsule::new(Vec3::new(-1.5, 0.0, 1.0), Vec3::new(1.5, 0.0, -2.0), 1.5);
    let segment = Segment::new(Vec3::new(0.5, 0.5, -0.5), Vec3::new(-0.5, 0.5, 0.5));
    // The capsule's rear end is at x = 1, and the segment's front one at x = 4.88243.
    let (capsule_at, segment_at) = (
        at(Vec3::new(3.0, 0.0, -0.5)),
        at(Vec3::new(4.38243, 1.0, 1.38243)),
    );
    let (capsule, segment) = (capsule.at(&capsule_at), segment.at(&segment_at));
    let along = Vec3::new(10.0, 0.0, 10.0);
    let spans = [
        capsule.toi_and_exit(&segment, along),
        segment.toi_and_exit(&capsule, -along),
    ];
    for span in spans {
        assert!(near_span(span, (0.0, 0.388_243)), "{span:?}");
    }
}

/// Two flat shapes touch for one moment as they pass through each other, and two axes square on to both had
/// that moment a rounding apart, so that the later entry came after the sooner exit. At random turns, a pane
/// went through another that lay along it on 59% of casts, a rod through a pane on 47%, and a bar of no
/// width through another it crossed on 81%. The ray cast through the support functions had it so for a shape
/// that flew straight on: a point went through a flat polygon on 25%. A move took a point through a pane on
/// 14%, by a normal from where a rounding left it, on either side of the pane, and a capsule of no radius
/// through another on 48%, by one as long as the radius.
#[test]
fn flat_shapes_do_not_pass_through_each_other() {
    let mut draw = drawn();
    for scene in 0..1_000 {
        let at = |translation: Vec3, rotation: Quat| Transform3d {
            translation,
            rotation,
            scale: 1.0,
        };
        let turn = Quat::from_xyzw(draw(), draw(), draw(), draw()).normalize();
        let ta = at(Vec3::new(draw(), draw(), draw()) * 3.0, turn);
        let normal = turn * Vec3::Y;
        // Down onto the other, which it meets less than 1 from its middle: straight, or at a slant.
        let height = 2.5 + 1.5 * draw();
        let aside = turn * Vec3::new(0.3 * draw(), 0.0, 0.3 * draw());
        let to = ta.translation - normal * height + aside;
        let slant = turn * Vec3::new(0.2 * draw(), 0.0, 0.2 * draw());
        let slant = if scene % 2 == 0 { Vec3::ZERO } else { slant };
        let meet = Meeting {
            vel: slant - normal * height * (2.0 + draw()),
            height,
            normal,
        };
        let mut half = || Vec3::new(1.5 + 0.5 * draw(), 0.0, 1.5 + 0.5 * draw());
        let (half_a, half_b) = (half(), half());
        // The other is turned about the normal, and lies across its own y, or its own x.
        let spun = turn * Quat::from_rotation_y(draw() * 3.2);
        let over = spun * Quat::from_rotation_z(FRAC_PI_2);
        let half_over = Vec3::new(0.0, half_b.x, half_b.z);
        for (half_b, tb) in [(half_b, at(to, spun)), (half_over, at(to, over))] {
            meet.each(Box3d::new(half_b).at(&tb), &ta, half_a);
            meet.each(Poly3d::new(corners(half_b)).at(&tb), &ta, half_a);
            meet.each(Crate(half_b).at(&tb), &ta, half_a);
        }
        // Rods that cross, at 45° or more.
        let end = Vec3::X * half_a.x;
        let across = at(
            to,
            turn * Quat::from_rotation_y(FRAC_PI_2 * (1.0 + 0.5 * draw())),
        );
        meet.each_rod(Segment::new(-end, end).at(&across), &ta, end);
        meet.each_rod(Capsule::new(-end, end, 0.0).at(&across), &ta, end);
        meet.each_rod(Box3d::new(end).at(&across), &ta, end);
        meet.each_rod(Crate(end).at(&across), &ta, end);
    }
}

/// How a flat shape moves onto another, which lies along it, `height` below it along `normal`: at `vel`.
struct Meeting {
    vel: Vec3,
    height: f32,
    normal: Vec3,
}

impl Meeting {
    /// Each shape of no width that reaches `half`, whose y is 0, and a point, where `ta` puts it, stops at
    /// `b`.
    fn each<B: Shape + Debug>(
        &self,
        b: Collider<'_, B, Transform3d>,
        ta: &Transform3d,
        half: Vec3,
    ) {
        self.stops(Point.at(ta), b);
        self.stops(Ball::new(0.0).at(ta), b);
        self.each_rod(b, ta, Vec3::X * half.x);
        self.stops(Box3d::new(half).at(ta), b);
        self.stops(Poly3d::new(corners(half)).at(ta), b);
        self.stops(Crate(half).at(ta), b);
        // No thicker than a rounding.
        self.stops(Box3d::new(half + Vec3::Y * 1e-7).at(ta), b);
    }

    /// Each shape of no width from `-end` to `end`, where `ta` puts it, stops at `b`.
    fn each_rod<B: Shape + Debug>(
        &self,
        b: Collider<'_, B, Transform3d>,
        ta: &Transform3d,
        end: Vec3,
    ) {
        self.stops(Segment::new(-end, end).at(ta), b);
        self.stops(Capsule::new(-end, end, 0.0).at(ta), b);
        self.stops(Box3d::new(end).at(ta), b);
        self.stops(Crate(end).at(ta), b);
    }

    /// Every cast of `a` hits `b` as they meet, either way round, and a move of it doesn't go through `b`.
    fn stops<A: Shape + Debug, B: Shape + Debug>(
        &self,
        a: Collider<'_, A, Transform3d>,
        b: Collider<'_, B, Transform3d>,
    ) {
        let &Self {
            vel,
            height,
            normal,
        } = self;
        let want = -height / vel.dot(normal);
        let casts = [(a.cast(&b, vel), normal), (b.cast(&a, -vel), -normal)];
        let times = [a.toi(&b, vel), b.toi(&a, -vel)];
        let spans = [a.toi_and_exit(&b, vel), b.toi_and_exit(&a, -vel)];
        // Along the path, to the casts' tolerance.
        let near = |time: f32| (time - want).abs() * vel.length() < 1e-4;
        let right = casts.iter().all(|(hit, normal)| {
            hit.is_some_and(|hit| near(hit.time) && hit.normal.distance(*normal) < 3e-5)
        }) && times.iter().all(|time| time.is_some_and(near))
            && (spans.iter())
                .all(|span| span.is_some_and(|(entry, exit)| near(entry) && near(exit)));
        assert!(
            right,
            "{a:?}, {b:?}, {vel}: {casts:?}, {times:?}, {spans:?}, not {want}, {normal}"
        );
        let slide = a.move_and_slide([b], vel, 1.0);
        let left = height + slide.moved.dot(normal);
        assert!(left > -1e-4, "{a:?}, {b:?}, {vel}: {slide:?}");
    }
}

/// A box that stands on a pane's edge, its own edge along it, starts a move by going out of the pane by
/// the skin. Three of GJK's points were on a line there, and EPA took the face between them, whose normal
/// is only rounding, over and over: the moves went 19 and 21 skins.
#[test]
fn a_box_on_a_panes_edge_goes_out_by_the_skin() {
    let turned = |translation, [x, y, z, w]: [f32; 4], scale| Transform3d {
        translation,
        rotation: Quat::from_xyzw(x, y, z, w),
        scale,
    };
    let scenes = [
        (
            Box3d::new(Vec3::new(0.5, 1.5, 0.5)),
            turned(
                Vec3::new(-1.4777734, 0.46761632, 2.8013427),
                [-0.7544175, 0.20770049, -0.57463294, 0.23981637],
                -1.5,
            ),
            Box3d::new(Vec3::new(0.0, 1.5, 1.5)),
            turned(
                Vec3::new(0.23379469, 3.5851595, 8.538411),
                [-0.022709347, 0.9397805, 0.3164422, -0.1271269],
                2.5,
            ),
        ),
        (
            Box3d::new(Vec3::new(1.0, 1.0, 2.0)),
            turned(
                Vec3::new(-1.1700625, 2.195135, 2.462181),
                [0.011897222, -0.40526298, -0.33689985, -0.8497758],
                2.0,
            ),
            Box3d::new(Vec3::new(0.5, 1.5, 0.0)),
            turned(
                Vec3::new(4.2230654, 1.8420964, 3.1060264),
                [0.36265805, 0.8391064, -0.29497677, -0.27815157],
                2.5,
            ),
        ),
    ];
    for (a, ta, b, tb) in scenes {
        let moved = (a.at(&ta))
            .move_and_collide([b.at(&tb)], Vec3::ZERO, 0.0)
            .moved;
        let skin = a.half_size.min_element() * ta.scale.abs() / 256.0;
        assert!(
            moved.length() < 2.0 * skin,
            "{moved} out, by a skin of {skin}"
        );
    }
}

/// At rest, a flat triangle whose edge a capsule's segment crosses is hit along a shortest way out, the
/// capsule's radius long, as `penetrates` has it. By the same face of three points on a line, the normal
/// was one along which the two reach 0.19 further into each other.
#[test]
fn a_triangle_across_a_capsules_middle_is_hit_along_a_shortest_way_out() {
    let a = Poly3d::new([
        Vec3::new(0.99999994, 2.5, -0.99999994),
        Vec3::new(-0.99999994, 0.5, 0.99999994),
        Vec3::new(0.0, 0.5, -0.99999994),
    ]);
    let b = Capsule::new(Vec3::new(-0.5, 0.0, 0.5), Vec3::new(0.5, 1.0, -0.5), 1.5);
    let ta = Vec3::new(0.8508754, -0.6491246, 1.6491246);
    let tb = Vec3::new(1.0, 0.5, 1.5);
    let hit = a.at(&ta).cast(&b.at(&tb), Vec3::ZERO).unwrap();
    let along = |p: Vec3| p.dot(hit.normal);
    let least = a
        .vertices()
        .iter()
        .map(|&p| along(p + ta))
        .fold(f32::INFINITY, f32::min);
    let depth = along(b.a + tb).max(along(b.b + tb)) + b.radius - least;
    assert!(depth < b.radius + 1e-3, "{hit:?}, {depth} deep along it");
}

/// A capsule that lies along a box's face, as far as its corner or past it by less than shows in how far
/// its end is from there, has the face's normal where they touch, either way round, in a cast and in a move
/// that starts a skin away. It was the way from the corner to that end, up to 7.7e-4 rad off.
#[test]
fn a_capsule_along_a_face_to_its_corner_has_the_faces_normal() {
    let (crate_, pill) = (
        Box3d::new(Vec3::new(0.5, 1.5, 1.5)),
        Capsule::new(Vec3::new(-0.5, -2.0, -2.0), Vec3::new(-0.5, 1.0, 1.0), 0.5),
    );
    // The face is at x = -1, its corners where the capsule's ends are.
    let place = Vec3::new(0.0, 3.0, 2.5);
    let vel = Vec3::new(7.8248234, -7.8248234, -7.8248234);
    let mut draw = drawn();
    for _ in 0..1000 {
        let nudge = 1e-3 * Vec3::new(draw(), draw(), draw());
        // The gap is a skin, or half of the box's size.
        for gap in [0.0020752, 0.25] {
            let at = Vec3::new(-1.5 - gap, 2.5, 2.0) + nudge;
            let (a, b) = (crate_.at(&at), pill.at(&place));
            let casts = [
                a.cast(&b, vel).unwrap().normal,
                -b.cast(&a, -vel).unwrap().normal,
                a.move_and_collide([b], vel, 1.0).hits()[0].normal,
                -b.move_and_collide([a], -vel, 1.0).hits()[0].normal,
            ];
            for normal in casts {
                assert!(
                    normal.distance(Vec3::NEG_X) < 1e-6,
                    "{at}, {gap} away: {casts:?}"
                );
            }
        }
    }
}

/// A capsule of a game's own that touches a box's edge or its corner goes out to its skin by a move by
/// nothing. By `f32`, GJK saw no gain in its step towards a point 8 along the edge, and stopped 2.9e-3 from
/// where the two touch, which is further off than the skin.
#[test]
fn a_pill_on_a_boxs_edge_goes_out_to_its_skin() {
    // Both are 0.5 thick, and a move leaves them 17/16 of the skin of that away.
    fn goes_out<T: Transformation3d>(
        a: Collider<'_, Pill, T>,
        b: Collider<'_, Box3d, T>,
        edge: Vec3,
    ) {
        let moved = a.move_and_collide([b], Vec3::ZERO, 0.0).moved;
        let want = edge * (0.5 / 256.0 * 17.0 / 16.0);
        assert!(moved.distance(want) < 1e-4, "{moved}, not {want}");
    }
    let edge = Vec3::new(-FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2);

    let lying = Capsule::new(Vec3::new(0.0, -0.5, -1.5), Vec3::new(0.0, -0.5, 1.5), 1.0);
    let ta = Transform3d::from_translation(Vec3::new(1.0, 0.5, 1.0)).with_scale(0.5);
    let tb = Transform3d {
        translation: Vec3::new(2.3535533, -3.75, -1.1035533),
        rotation: Quat::from_xyzw(0.0, FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2),
        scale: -2.0,
    };
    let post = Box3d::new(Vec3::new(0.5, 2.0, 0.5));
    goes_out(Pill(lying).at(&ta), post.at(&tb), edge);

    let pill = Pill(Capsule::new(Vec3::ZERO, 3.5 * Vec3::Z, 0.5));
    let at = Vec3::new(-0.5, 4.0, 1.0) + 0.5 * edge;
    let post = Box3d::new(Vec3::new(0.5, 4.0, 1.0));
    goes_out(pill.at(&at), post.at(&Vec3::ZERO), edge);
}
