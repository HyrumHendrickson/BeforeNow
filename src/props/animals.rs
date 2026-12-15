//! The animal props: yak, snow monkey and elephant.

use super::*;

/// A shaggy yak: dark coat hanging almost to the ground, pale horns and a white blaze.
pub(super) fn yak() -> Sprite {
    let mut cv = Cv::new(96, 64);
    let fur = ramp([66, 50, 42]);
    cv.blob(52.0, 30.0, 28.0, 18.0, &fur, 41, 0.12);
    cv.blob(22.0, 28.0, 13.0, 12.0, &fur, 42, 0.08);
    // the long skirt of hair
    cv.poly(
        &[
            (24.0, 36.0),
            (80.0, 36.0),
            (78.0, 54.0),
            (70.0, 50.0),
            (62.0, 55.0),
            (52.0, 50.0),
            (42.0, 55.0),
            (32.0, 50.0),
            (26.0, 54.0),
        ],
        fur[1],
    );
    cv.rect(30, 52, 6, 6, fur[0]);
    cv.rect(66, 52, 6, 6, fur[0]);
    cv.rect(18, 50, 6, 6, fur[0]);
    cv.rect(44, 52, 6, 6, fur[0]);
    // horns, ear, blaze and eye
    cv.thick(12.0, 20.0, 6.0, 10.0, 3.0, 1.0, [236, 228, 204]);
    cv.thick(28.0, 20.0, 34.0, 10.0, 3.0, 1.0, [236, 228, 204]);
    cv.rect(18, 22, 3, 6, [226, 220, 208]);
    cv.set(17, 24, [20, 16, 16]);
    cv.rect(10, 36, 8, 5, [40, 30, 28]);
    cv.thick(80.0, 30.0, 88.0, 46.0, 3.0, 2.0, fur[0]);
    finish(cv, 48, 56)
}

/// A snow monkey (macaque) sitting in the water with its red face and thick grey coat.
pub(super) fn snow_monkey() -> Sprite {
    let mut cv = Cv::new(40, 44);
    let fur = ramp([168, 162, 156]);
    cv.ell(20.0, 28.0, 10.0, 11.0, fur[2]);
    cv.ell(17.0, 25.0, 6.0, 7.0, fur[3]);
    cv.ell(20.0, 15.0, 8.0, 8.0, fur[2]);
    cv.ell(20.0, 16.0, 5.0, 5.0, [226, 120, 108]);
    cv.rect(17, 14, 2, 2, [24, 20, 20]);
    cv.rect(22, 14, 2, 2, [24, 20, 20]);
    cv.rect(18, 18, 5, 1, [140, 60, 56]);
    cv.rect(10, 26, 4, 10, fur[1]);
    cv.rect(27, 26, 4, 10, fur[1]);
    cv.ell(20.0, 40.0, 11.0, 3.0, [180, 214, 224]);
    finish(cv, 20, 40)
}

pub(super) fn elephant() -> Sprite {
    let mut cv = Cv::new(104, 84);
    let sk = ramp([132, 130, 134]);
    cv.blob(46.0, 40.0, 34.0, 24.0, &sk, 21, 0.03);
    cv.blob(78.0, 32.0, 17.0, 17.0, &sk, 22, 0.03);
    // trunk, tusk and ear
    cv.thick(86.0, 38.0, 92.0, 66.0, 6.0, 3.0, sk[2]);
    cv.thick(84.0, 42.0, 98.0, 48.0, 2.0, 1.0, [244, 240, 226]);
    cv.blob(70.0, 30.0, 11.0, 13.0, &sk, 23, 0.04);
    cv.set(84, 26, [30, 26, 30]);
    // legs
    for x in [24, 36, 56, 68] {
        cv.rect(x - 4, 56, 9, 22, sk[1]);
        cv.rect(x - 4, 56, 3, 22, sk[2]);
        cv.rect(x - 4, 76, 9, 2, [210, 204, 190]);
    }
    cv.thick(14.0, 36.0, 10.0, 62.0, 2.0, 1.0, sk[0]);
    // a richly coloured cloth and a canopy
    cv.rect(26, 22, 40, 26, [186, 44, 60]);
    cv.rect(26, 22, 40, 3, [226, 176, 60]);
    cv.rect(26, 46, 40, 3, [226, 176, 60]);
    for i in 0..6 {
        cv.rect(30 + i * 6, 30, 3, 3, [226, 176, 60]);
    }
    finish(cv, 52, 78)
}
