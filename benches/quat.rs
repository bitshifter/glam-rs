#[path = "support/macros.rs"]
#[macro_use]
mod macros;
mod support;

use criterion::{Criterion, criterion_group, criterion_main};
use glam::{Quat, Vec2, Vec3};
use std::ops::Mul;
use support::*;

fn random_unit_vec2_pair(rng: &mut PCG32) -> (Vec2, Vec2) {
    (
        random_nonzero_vec2(rng).normalize(),
        random_nonzero_vec2(rng).normalize(),
    )
}

fn random_unit_vec3_pair(rng: &mut PCG32) -> (Vec3, Vec3) {
    (
        random_nonzero_vec3(rng).normalize(),
        random_nonzero_vec3(rng).normalize(),
    )
}

#[inline]
fn from_rotation_arc(input: (Vec3, Vec3)) -> Quat {
    Quat::from_rotation_arc(input.0, input.1)
}

#[inline]
fn from_rotation_arc_2d(input: (Vec2, Vec2)) -> Quat {
    Quat::from_rotation_arc_2d(input.0, input.1)
}
bench_unop!(
    quat_conjugate,
    "quat conjugate",
    op => conjugate,
    from => random_quat
);

bench_binop!(
    quat_mul_vec3,
    "quat mul vec3",
    op => mul,
    from1 => random_quat,
    from2 => random_vec3
);

bench_binop!(
    quat_mul_vec3a,
    "quat mul vec3a",
    op => mul,
    from1 => random_quat,
    from2 => random_vec3a
);

bench_binop!(
    quat_mul_quat,
    "quat mul quat",
    op => mul,
    from => random_quat
);

bench_binop!(
    quat_dot,
    "quat dot",
    op => dot,
    from => random_quat
);

bench_unop!(
    quat_is_near_identity,
    "quat is_near_identity",
    op => is_near_identity,
    from => random_quat
);

bench_trinop!(
    quat_lerp,
    "quat lerp",
    op => lerp,
    from1 => random_quat,
    from2 => random_quat,
    from3 => random_f32
);

bench_trinop!(
    quat_slerp,
    "quat slerp",
    op => slerp,
    from1 => random_quat,
    from2 => random_quat,
    from3 => random_f32
);

bench_func!(
    quat_from_rotation_arc,
    "quat from_rotation_arc",
    op => from_rotation_arc,
    from => random_unit_vec3_pair
);

bench_func!(
    quat_from_rotation_arc_2d,
    "quat from_rotation_arc_2d",
    op => from_rotation_arc_2d,
    from => random_unit_vec2_pair
);

bench_from_ypr!(quat_from_ypr, "quat from ypr", ty => Quat);

criterion_group!(
    benches,
    quat_conjugate,
    quat_dot,
    quat_is_near_identity,
    quat_lerp,
    quat_slerp,
    quat_mul_quat,
    quat_mul_vec3,
    quat_mul_vec3a,
    quat_from_ypr,
    quat_from_rotation_arc,
    quat_from_rotation_arc_2d,
);

criterion_main!(benches);
