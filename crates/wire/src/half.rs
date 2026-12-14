//! IEEE 754 binary16 values as the client writes them (spec `_STRUCTS.md` HalfVector3 / Half, `_MACHINERY.md`
//! section 6: "16-bit values in those commands are IEEE half floats"; the client packs with `FUN_1401c9800` and unpacks
//! with `FUN_1401c9770`: sign `h & 0x8000`, exponent `h & 0x7c00`, mantissa `h & 0x3ff`, subnormals normalised).
//!
//! [`F16`] keeps the raw 16 bits, so a decode / encode round trip is exact (NaN payloads included); [`F16::to_f32`] is
//! exact for every value, [`F16::from_f32`] rounds to nearest, ties to even, with overflow to infinity.

/// One half-precision float, as raw bits.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct F16(pub u16);

impl F16 {
    pub const ZERO: F16 = F16(0);
    /// Largest finite half (65504).
    pub const MAX: f32 = 65504.0;

    pub fn to_f32(self) -> f32 {
        let h = self.0 as u32;
        let sign = (h & 0x8000) << 16;
        let exp = (h >> 10) & 0x1F;
        let man = h & 0x3FF;
        let bits = match (exp, man) {
            (0, 0) => sign,
            (0, m) => {
                // subnormal: m * 2^-24, normalised
                let mut e: i32 = -14;
                let mut m = m;
                while m & 0x400 == 0 {
                    m <<= 1;
                    e -= 1;
                }
                sign | (((e + 127) as u32) << 23) | ((m & 0x3FF) << 13)
            }
            (0x1F, 0) => sign | 0x7F80_0000,
            (0x1F, m) => sign | 0x7FC0_0000 | (m << 13),
            (e, m) => sign | ((e + 127 - 15) << 23) | (m << 13),
        };
        f32::from_bits(bits)
    }

    pub fn from_f32(v: f32) -> F16 {
        let b = v.to_bits();
        let sign = ((b >> 16) & 0x8000) as u16;
        let exp = ((b >> 23) & 0xFF) as i32;
        let man = b & 0x7F_FFFF;
        if exp == 0xFF {
            return F16(sign | 0x7C00 | if man != 0 { 0x200 | (man >> 13) as u16 } else { 0 });
        }
        let e = exp - 127 + 15;
        if e >= 0x1F {
            return F16(sign | 0x7C00);
        }
        if e <= 0 {
            if e < -10 {
                return F16(sign);
            }
            // subnormal half: shift the full mantissa (implicit 1) right, round to nearest even
            let m = man | 0x80_0000;
            let shift = (14 - e) as u32;
            let half = m >> shift;
            let rem = m & ((1 << shift) - 1);
            let mid = 1 << (shift - 1);
            let r = if rem > mid || (rem == mid && half & 1 == 1) { half + 1 } else { half };
            return F16(sign | r as u16);
        }
        let half = ((e as u32) << 10) | (man >> 13);
        let rem = man & 0x1FFF;
        let r = if rem > 0x1000 || (rem == 0x1000 && half & 1 == 1) { half + 1 } else { half };
        // a carry out of the mantissa bumps the exponent, up to infinity: still the right encoding
        F16(sign | r as u16)
    }

    pub fn is_finite(self) -> bool {
        self.0 & 0x7C00 != 0x7C00
    }
}

impl From<f32> for F16 {
    fn from(v: f32) -> Self {
        F16::from_f32(v)
    }
}

impl From<F16> for f32 {
    fn from(h: F16) -> Self {
        h.to_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::F16;

    #[test]
    fn every_half_round_trips_through_f32() {
        for h in 0..=u16::MAX {
            let f = F16(h).to_f32();
            if f.is_nan() {
                assert!(F16::from_f32(f).to_f32().is_nan());
                continue;
            }
            assert_eq!(F16::from_f32(f).0, h, "half {h:#06x} -> {f}");
        }
    }

    #[test]
    fn known_values_and_rounding() {
        assert_eq!(F16(0x3C00).to_f32(), 1.0);
        assert_eq!(F16(0xC000).to_f32(), -2.0);
        assert_eq!(F16(0x7BFF).to_f32(), 65504.0);
        assert_eq!(F16(0x0001).to_f32(), 2f32.powi(-24));
        assert_eq!(F16::from_f32(1e6).0, 0x7C00, "overflow to infinity");
        assert_eq!(F16::from_f32(1e-9).0, 0, "underflow to zero");
        assert_eq!(F16::from_f32(7.0).to_f32(), 7.0);
        // 1 + 2^-11 is halfway between 1 and the next half: ties to even (1.0)
        assert_eq!(F16::from_f32(1.0 + 2f32.powi(-11)).0, 0x3C00);
        assert_eq!(F16::from_f32(1.0 + 3.0 * 2f32.powi(-11)).0, 0x3C02);
        assert!(!F16(0x7C00).is_finite() && F16(0x7BFF).is_finite());
    }
}
