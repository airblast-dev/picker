use crate::color::AppColor;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ColorBlindness {
    Protanopia,
    Deuteranopia,
    Tritanopia,
    Achromatopsia,
}

impl ColorBlindness {
    pub const ALL: [ColorBlindness; 4] = [
        ColorBlindness::Protanopia,
        ColorBlindness::Deuteranopia,
        ColorBlindness::Tritanopia,
        ColorBlindness::Achromatopsia,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            ColorBlindness::Protanopia => "Protanopia",
            ColorBlindness::Deuteranopia => "Deuteranopia",
            ColorBlindness::Tritanopia => "Tritanopia",
            ColorBlindness::Achromatopsia => "Achromatopsia",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            ColorBlindness::Protanopia => "No red cones (~1% of males)",
            ColorBlindness::Deuteranopia => "No green cones (~1% of males)",
            ColorBlindness::Tritanopia => "No blue cones (rare)",
            ColorBlindness::Achromatopsia => "Complete color blindness (very rare)",
        }
    }
}

type Mat3 = [[f32; 3]; 3];

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn mat3_mul_vec(m: &Mat3, v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut result = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                result[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    result
}

fn mat3_inv(m: &Mat3) -> Mat3 {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);

    let inv_det = 1.0 / det;

    let cof00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
    let cof01 = -(m[1][0] * m[2][2] - m[1][2] * m[2][0]);
    let cof02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
    let cof10 = -(m[0][1] * m[2][2] - m[0][2] * m[2][1]);
    let cof11 = m[0][0] * m[2][2] - m[0][2] * m[2][0];
    let cof12 = -(m[0][0] * m[2][1] - m[0][1] * m[2][0]);
    let cof20 = m[0][1] * m[1][2] - m[0][2] * m[1][1];
    let cof21 = -(m[0][0] * m[1][2] - m[0][2] * m[1][0]);
    let cof22 = m[0][0] * m[1][1] - m[0][1] * m[1][0];

    [
        [
            cof00 * inv_det,
            cof10 * inv_det,
            cof20 * inv_det,
        ],
        [
            cof01 * inv_det,
            cof11 * inv_det,
            cof21 * inv_det,
        ],
        [
            cof02 * inv_det,
            cof12 * inv_det,
            cof22 * inv_det,
        ],
    ]
}

const RGB_TO_LMS: Mat3 = [
    [0.4002, 0.7076, -0.0808],
    [-0.2263, 1.1653, 0.0457],
    [0.0000, 0.0448, 0.9552],
];

struct SimMatrices {
    protan: Mat3,
    deutan: Mat3,
    tritan: Mat3,
}

static SIM_MATRICES: OnceLock<SimMatrices> = OnceLock::new();

fn compute_sim_matrices() -> SimMatrices {
    let lms_to_rgb = mat3_inv(&RGB_TO_LMS);

    let lms_white = mat3_mul_vec(&RGB_TO_LMS, [1.0, 1.0, 1.0]);
    let [l_w, m_w, s_w] = lms_white;

    let protan_lms: Mat3 = [
        [0.0, l_w / m_w, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ];

    let deutan_lms: Mat3 = [
        [1.0, 0.0, 0.0],
        [m_w / l_w, 0.0, 0.0],
        [0.0, 0.0, 1.0],
    ];

    let s_scale = s_w / (l_w + m_w);
    let tritan_lms: Mat3 = [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [s_scale, s_scale, 0.0],
    ];

    SimMatrices {
        protan: mat3_mul(&lms_to_rgb, &mat3_mul(&protan_lms, &RGB_TO_LMS)),
        deutan: mat3_mul(&lms_to_rgb, &mat3_mul(&deutan_lms, &RGB_TO_LMS)),
        tritan: mat3_mul(&lms_to_rgb, &mat3_mul(&tritan_lms, &RGB_TO_LMS)),
    }
}

fn get_sim_matrices() -> &'static SimMatrices {
    SIM_MATRICES.get_or_init(compute_sim_matrices)
}

fn simulate_dichromat(color: AppColor, sim_matrix: &Mat3) -> AppColor {
    let (r, g, b) = color.to_rgb_f32();
    let lr = srgb_to_linear(r);
    let lg = srgb_to_linear(g);
    let lb = srgb_to_linear(b);
    let [sr, sg, sb] = mat3_mul_vec(sim_matrix, [lr, lg, lb]);
    AppColor::from_rgb_f32(
        linear_to_srgb(sr.clamp(0.0, 1.0)),
        linear_to_srgb(sg.clamp(0.0, 1.0)),
        linear_to_srgb(sb.clamp(0.0, 1.0)),
    )
}

pub fn simulate(color: AppColor, cb_type: ColorBlindness) -> AppColor {
    let matrices = get_sim_matrices();
    match cb_type {
        ColorBlindness::Protanopia => simulate_dichromat(color, &matrices.protan),
        ColorBlindness::Deuteranopia => simulate_dichromat(color, &matrices.deutan),
        ColorBlindness::Tritanopia => simulate_dichromat(color, &matrices.tritan),
        ColorBlindness::Achromatopsia => {
            let (r, g, b) = color.to_rgb_f32();
            let luma = 0.2126 * srgb_to_linear(r)
                + 0.7152 * srgb_to_linear(g)
                + 0.0722 * srgb_to_linear(b);
            AppColor::from_rgb_f32(
                linear_to_srgb(luma),
                linear_to_srgb(luma),
                linear_to_srgb(luma),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn achromatopsia_white_stays_white() {
        let white = AppColor::from_rgb(255, 255, 255);
        let result = simulate(white, ColorBlindness::Achromatopsia);
        let (r, g, b) = result.to_rgb_u8();
        assert_eq!((r, g, b), (255, 255, 255));
    }

    #[test]
    fn achromatopsia_black_stays_black() {
        let black = AppColor::from_rgb(0, 0, 0);
        let result = simulate(black, ColorBlindness::Achromatopsia);
        let (r, g, b) = result.to_rgb_u8();
        assert_eq!((r, g, b), (0, 0, 0));
    }

    #[test]
    fn achromatopsia_produces_gray() {
        let red = AppColor::from_rgb(255, 0, 0);
        let result = simulate(red, ColorBlindness::Achromatopsia);
        let (r, g, b) = result.to_rgb_u8();
        assert!(
            r == g && g == b,
            "achromatopsia should produce equal RGB, got ({r}, {g}, {b})"
        );
    }

    #[test]
    fn protanopia_red_shifts() {
        let red = AppColor::from_rgb(255, 0, 0);
        let result = simulate(red, ColorBlindness::Protanopia);
        let (r, g, b) = result.to_rgb_f32();
        assert!(
            g > 0.01 || b > 0.01,
            "protanopia simulation of red should shift color, got ({r:.3}, {g:.3}, {b:.3})"
        );
    }

    #[test]
    fn deuteranopia_green_shifts() {
        let green = AppColor::from_rgb(0, 255, 0);
        let result = simulate(green, ColorBlindness::Deuteranopia);
        let (r, g, b) = result.to_rgb_f32();
        assert!(
            r > 0.01 || b > 0.01,
            "deuteranopia simulation of green should shift, got ({r:.3}, {g:.3}, {b:.3})"
        );
    }

    #[test]
    fn tritanopia_blue_shifts() {
        let blue = AppColor::from_rgb(0, 0, 255);
        let result = simulate(blue, ColorBlindness::Tritanopia);
        let (r, g, _) = result.to_rgb_f32();
        assert!(
            r > 0.01 || g > 0.01,
            "tritanopia simulation of blue should shift towards cyan"
        );
    }

    #[test]
    fn srgb_linear_round_trip() {
        for v in [0.0f32, 0.1, 0.5, 0.9, 1.0] {
            let linear = srgb_to_linear(v);
            let back = linear_to_srgb(linear);
            assert_relative_eq!(back, v, epsilon = 0.001);
        }
    }

    #[test]
    fn simulation_preserves_white() {
        let white = AppColor::from_rgb(255, 255, 255);
        for cb in ColorBlindness::ALL {
            let result = simulate(white, cb);
            let (r, g, b) = result.to_rgb_f32();
            assert_relative_eq!(r, 1.0, epsilon = 0.01);
            assert_relative_eq!(g, 1.0, epsilon = 0.01);
            assert_relative_eq!(b, 1.0, epsilon = 0.01);
        }
    }

    #[test]
    fn simulation_preserves_black() {
        let black = AppColor::from_rgb(0, 0, 0);
        for cb in ColorBlindness::ALL {
            let result = simulate(black, cb);
            let (r, g, b) = result.to_rgb_u8();
            assert_eq!((r, g, b), (0, 0, 0), "black should be preserved for {:?}", cb);
        }
    }

    #[test]
    fn simulation_preserves_neutral_gray() {
        let gray = AppColor::from_rgb(128, 128, 128);
        for cb in ColorBlindness::ALL {
            let result = simulate(gray, cb);
            let (r, g, b) = result.to_rgb_u8();
            assert!(
                (r as i16 - g as i16).unsigned_abs() <= 2,
                "gray R≈G for {:?}, got ({r}, {g}, {b})",
                cb
            );
            assert!(
                (g as i16 - b as i16).unsigned_abs() <= 2,
                "gray G≈B for {:?}, got ({r}, {g}, {b})",
                cb
            );
        }
    }

    #[test]
    fn mat3_inv_round_trip() {
        let identity = mat3_mul(&RGB_TO_LMS, &mat3_inv(&RGB_TO_LMS));
        for i in 0..3 {
            for j in 0..3 {
                let expected = if i == j { 1.0f32 } else { 0.0f32 };
                assert_relative_eq!(identity[i][j], expected, epsilon = 0.001);
            }
        }
    }
}