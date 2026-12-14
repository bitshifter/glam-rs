/// Returns a very close approximation of `self.clamp(-1.0, 1.0).acos()`.
#[inline]
fn acos_approx_f32(v: f32) -> f32 {
    // Based on https://github.com/microsoft/DirectXMath `XMScalarAcos`
    // Clamp input to [-1,1].
    let nonnegative = v >= 0.0;
    let mut x = v.abs();
    // Explicit comparison (not f32::min) preserves NaN while clamping |v| to 1.0.
    if x > 1.0 {
        x = 1.0;
    }
    let omx = 1.0 - x;
    let root = sqrt(omx);

    // 7-degree minimax approximation
    #[allow(clippy::approx_constant)]
    let mut result =
        ((((((-0.001_262_491_1 * x + 0.006_670_09) * x - 0.017_088_126) * x + 0.030_891_88) * x
            - 0.050_174_303)
            * x
            + 0.088_978_99)
            * x
            - 0.214_598_8)
            * x
            + 1.570_796_3;
    result *= root;

    // acos(x) = pi - acos(-x) when x < 0
    if nonnegative {
        result
    } else {
        core::f32::consts::PI - result
    }
}

#[cfg(any(feature = "libm", all(feature = "nostd-libm", not(feature = "std"))))]
mod libm_math {
    #[inline(always)]
    pub(crate) fn acos_approx(f: f32) -> f32 {
        super::acos_approx_f32(f)
    }

    #[inline(always)]
    pub(crate) fn atan2(f: f32, other: f32) -> f32 {
        libm::atan2f(f, other)
    }

    #[allow(unused)]
    #[inline(always)]
    pub(crate) fn cos(f: f32) -> f32 {
        libm::cosf(f)
    }

    #[allow(unused)]
    #[inline(always)]
    pub(crate) fn sin(f: f32) -> f32 {
        libm::sinf(f)
    }

    #[inline(always)]
    pub(crate) fn sin_cos(f: f32) -> (f32, f32) {
        libm::sincosf(f)
    }

    #[inline(always)]
    pub(crate) fn sqrt(f: f32) -> f32 {
        libm::sqrtf(f)
    }

    #[inline(always)]
    pub(crate) fn round(f: f32) -> f32 {
        libm::roundf(f)
    }

    #[inline(always)]
    pub(crate) fn trunc(f: f32) -> f32 {
        libm::truncf(f)
    }

    #[inline(always)]
    pub(crate) fn ceil(f: f32) -> f32 {
        libm::ceilf(f)
    }

    #[inline(always)]
    pub(crate) fn floor(f: f32) -> f32 {
        libm::floorf(f)
    }

    #[inline(always)]
    pub(crate) fn exp(f: f32) -> f32 {
        libm::expf(f)
    }

    #[inline(always)]
    pub(crate) fn exp2(f: f32) -> f32 {
        libm::exp2f(f)
    }

    #[inline(always)]
    pub(crate) fn ln(f: f32) -> f32 {
        libm::logf(f)
    }

    #[inline(always)]
    pub(crate) fn log2(f: f32) -> f32 {
        libm::log2f(f)
    }

    #[inline(always)]
    pub(crate) fn powf(f: f32, n: f32) -> f32 {
        libm::powf(f, n)
    }

    #[inline(always)]
    pub(crate) fn mul_add(a: f32, b: f32, c: f32) -> f32 {
        libm::fmaf(a, b, c)
    }

    #[inline]
    pub fn div_euclid(a: f32, b: f32) -> f32 {
        // Based on https://doc.rust-lang.org/src/std/f32.rs.html#293
        let q = libm::truncf(a / b);
        if a % b < 0.0 {
            return if b > 0.0 { q - 1.0 } else { q + 1.0 };
        }
        q
    }

    #[inline]
    pub fn rem_euclid(a: f32, b: f32) -> f32 {
        let r = a % b;
        if r < 0.0 { r + b.abs() } else { r }
    }
}

#[cfg(all(not(feature = "libm"), feature = "std"))]
mod std_math {
    #[inline(always)]
    pub(crate) fn acos_approx(f: f32) -> f32 {
        super::acos_approx_f32(f)
    }

    #[inline(always)]
    pub(crate) fn atan2(f: f32, other: f32) -> f32 {
        f32::atan2(f, other)
    }

    #[allow(unused)]
    #[inline(always)]
    pub(crate) fn cos(f: f32) -> f32 {
        f32::cos(f)
    }

    #[allow(unused)]
    #[inline(always)]
    pub(crate) fn sin(f: f32) -> f32 {
        f32::sin(f)
    }

    #[inline(always)]
    pub(crate) fn sin_cos(f: f32) -> (f32, f32) {
        f32::sin_cos(f)
    }

    #[inline(always)]
    pub(crate) fn sqrt(f: f32) -> f32 {
        f32::sqrt(f)
    }

    #[inline(always)]
    pub(crate) fn round(f: f32) -> f32 {
        f32::round(f)
    }

    #[inline(always)]
    pub(crate) fn trunc(f: f32) -> f32 {
        f32::trunc(f)
    }

    #[inline(always)]
    pub(crate) fn ceil(f: f32) -> f32 {
        f32::ceil(f)
    }

    #[inline(always)]
    pub(crate) fn floor(f: f32) -> f32 {
        f32::floor(f)
    }

    #[inline(always)]
    pub(crate) fn exp(f: f32) -> f32 {
        f32::exp(f)
    }

    #[inline(always)]
    pub(crate) fn exp2(f: f32) -> f32 {
        f32::exp2(f)
    }

    #[inline(always)]
    pub(crate) fn ln(f: f32) -> f32 {
        f32::ln(f)
    }

    #[inline(always)]
    pub(crate) fn log2(f: f32) -> f32 {
        f32::log2(f)
    }

    #[inline(always)]
    pub(crate) fn powf(f: f32, n: f32) -> f32 {
        f32::powf(f, n)
    }

    #[inline(always)]
    pub(crate) fn mul_add(a: f32, b: f32, c: f32) -> f32 {
        f32::mul_add(a, b, c)
    }

    #[inline]
    pub fn div_euclid(a: f32, b: f32) -> f32 {
        f32::div_euclid(a, b)
    }

    #[inline]
    pub fn rem_euclid(a: f32, b: f32) -> f32 {
        f32::rem_euclid(a, b)
    }
}

// Used to reduce the number of compilation errors, in the event that no other
// math backend is specified.
#[cfg(all(
    not(feature = "libm"),
    not(feature = "std"),
    not(feature = "nostd-libm")
))]
mod no_backend_math {
    pub(crate) fn acos_approx(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn atan2(_: f32, _: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn cos(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn sin(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn sin_cos(_: f32) -> (f32, f32) {
        unimplemented!()
    }

    pub(crate) fn sqrt(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn round(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn trunc(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn ceil(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn floor(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn exp(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn exp2(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn ln(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn log2(_: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn powf(_: f32, _: f32) -> f32 {
        unimplemented!()
    }

    pub(crate) fn mul_add(_: f32, _: f32, _: f32) -> f32 {
        unimplemented!()
    }

    pub fn div_euclid(_: f32, _: f32) -> f32 {
        unimplemented!()
    }

    pub fn rem_euclid(_: f32, _: f32) -> f32 {
        unimplemented!()
    }
}

#[cfg(any(feature = "libm", all(feature = "nostd-libm", not(feature = "std"))))]
pub(crate) use libm_math::*;

#[cfg(all(not(feature = "libm"), feature = "std"))]
pub(crate) use std_math::*;

#[cfg(all(
    not(feature = "libm"),
    not(feature = "std"),
    not(feature = "nostd-libm")
))]
pub(crate) use no_backend_math::*;

#[cfg(all(test, any(feature = "std", feature = "libm", feature = "nostd-libm")))]
mod tests {
    use super::acos_approx_f32;

    #[test]
    fn test_acos_approx_f32_out_of_range_and_specials() {
        // Inputs at and above the former P_7 overflow threshold (829_199.75f = 0x494a70fc)
        assert_eq!(acos_approx_f32(1.0), 0.0);
        assert_eq!(acos_approx_f32(10.0), 0.0);
        assert_eq!(acos_approx_f32(829_199.75), 0.0);
        assert_eq!(acos_approx_f32(f32::MAX), 0.0);
        assert_eq!(acos_approx_f32(f32::INFINITY), 0.0);

        assert_eq!(acos_approx_f32(-1.0), core::f32::consts::PI);
        assert_eq!(acos_approx_f32(-10.0), core::f32::consts::PI);
        assert_eq!(acos_approx_f32(-829_199.75), core::f32::consts::PI);
        assert_eq!(acos_approx_f32(f32::MIN), core::f32::consts::PI);
        assert_eq!(acos_approx_f32(f32::NEG_INFINITY), core::f32::consts::PI);

        // Positive zero for out-of-range positive inputs and NaN propagation
        assert!(acos_approx_f32(10.0).is_sign_positive());
        assert!(acos_approx_f32(f32::NAN).is_nan());
        assert!((acos_approx_f32(-0.0) - core::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((acos_approx_f32(0.5) - core::f32::consts::FRAC_PI_3).abs() < 3e-7);
    }
}
