//! Minimal reproducers for known bugs, grouped by the backlog item that fixes them.
//!
//! Each `#[ignore]` reason names the item's `BACKLOG.md` details file. The item un-ignores its
//! tests when it lands and moves them under "Fixed bugs". The randomized suite
//! (`tests/randomized`) covers the same bugs more broadly.

use auburn3d::prelude::*;

fn near(got: Option<f32>, want: f32) -> bool {
    got.is_some_and(|t| (t - want).abs() < 1e-3)
}

fn near_span(got: Option<(f32, f32)>, want: (f32, f32)) -> bool {
    got.is_some_and(|(a, b)| (a - want.0).abs() < 1e-3 && (b - want.1).abs() < 1e-3)
}

const X5: Vec3 = Vec3::new(5.0, 0.0, 0.0);

// Fixed bugs.

/// A box with only a support function, so that its casts go through the support functions.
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
    assert!(near_span(r, (0.0, 15.942_11)), "{r:?}");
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
/// the cases.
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
/// from where it went out, and the normal 1e-2 rad off.
#[test]
#[ignore = "backlog/curved-contacts-1000.md"]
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

// Degenerate shapes that work today.

#[test]
fn flat_boxes() {
    let z = Vec3::ZERO;
    let flat = Box3d::new(Vec3::new(1.0, 1.0, 0.0));
    assert!(flat.at(&z).collides(&flat.at(&Vec3::new(0.5, 0.5, 0.0))));
    assert!(Point.at(&z).collides(&flat.at(&z)));
}
