//! The WCAG 2 relative luminance and contrast ratio of sRGB colours: the one
//! copy that the plugins and their tests call.

/// The sRGB transfer threshold: a channel at or below it is linear. The
/// standard (IEC 61966-2-1) says 0.04045; WCAG 2.0 prints 0.03928, an older
/// rounding. No channel of 8 bits lies between the two, so the ratios of
/// the colours of a theme are the same under both.
const LINEAR: f64 = 0.04045;

/// The relative luminance of an sRGB colour, from 0 for black to 1 for
/// white. The channels run from 0 to 1.
#[must_use]
pub fn luminance(colour: [f64; 3]) -> f64 {
    let [r, g, b] = colour.map(|c| {
        if c <= LINEAR {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.0722f64.mul_add(b, 0.2126f64.mul_add(r, 0.7152 * g))
}

/// The contrast ratio of two colours, from 1 to 21 (the order of the colours
/// does not matter).
#[must_use]
pub fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: [f64; 3] = [0.0; 3];
    const WHITE: [f64; 3] = [1.0; 3];

    fn grey(level: u8) -> [f64; 3] {
        [f64::from(level) / 255.0; 3]
    }

    #[test]
    fn black_on_white_is_21_to_1_and_a_colour_on_itself_is_1() {
        assert!((contrast(BLACK, WHITE) - 21.0).abs() < 1e-9);
        assert!((contrast(WHITE, BLACK) - 21.0).abs() < 1e-9);
        assert!((contrast(WHITE, WHITE) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn the_luminance_of_the_primaries_and_of_a_grey_is_the_wcag_value() {
        assert!((luminance(BLACK)).abs() < 1e-12);
        assert!((luminance(WHITE) - 1.0).abs() < 1e-12);
        assert!((luminance([1.0, 0.0, 0.0]) - 0.2126).abs() < 1e-9);
        assert!((luminance([0.0, 1.0, 0.0]) - 0.7152).abs() < 1e-9);
        assert!((luminance([0.0, 0.0, 1.0]) - 0.0722).abs() < 1e-9);
        assert!((luminance(grey(119)) - 0.184_475).abs() < 1e-5);
    }

    #[test]
    fn the_grey_that_passes_4_5_to_1_on_white_is_118() {
        assert!(contrast(grey(118), WHITE) >= 4.5);
        assert!(contrast(grey(119), WHITE) < 4.5);
    }

    #[test]
    fn the_two_thresholds_agree_for_every_8_bit_channel() {
        let value = |threshold: f64, c: f64| {
            if c <= threshold {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        for level in 0..=255_u8 {
            let c = f64::from(level) / 255.0;
            assert!(
                (value(0.03928, c) - value(LINEAR, c)).abs() < 1e-12,
                "{level}"
            );
        }
    }
}
