//! Parity contract verifying `poraui-rune` against Pora.UI's canonical Blood core
//! (`poraui-blood-compat`).

#![cfg(feature = "components")]

use poraui_blood_compat::{
    ButtonSize, CivilDate, button_metrics, date_add_days, date_add_months, date_ordinal,
    default_tokens,
};
use poraui_rune::core::{Size, Variant};
use poraui_rune::headless::date_time::DateValue as RuneDateValue;
use poraui_rune::theme::{Theme, button_skin};

fn linear_to_srgb_u8(linear: f32) -> u8 {
    let c = linear.clamp(0.0, 1.0);
    let srgb = if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (srgb.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn rune_color_to_rgba(c: poraui_rune::RgbaColor) -> [u8; 4] {
    [
        linear_to_srgb_u8(c.r),
        linear_to_srgb_u8(c.g),
        linear_to_srgb_u8(c.b),
        (c.a.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

fn unpack_rgba(packed: u32) -> [u8; 4] {
    [
        ((packed >> 24) & 0xff) as u8,
        ((packed >> 16) & 0xff) as u8,
        ((packed >> 8) & 0xff) as u8,
        (packed & 0xff) as u8,
    ]
}

fn assert_rgba_near(label: &str, got: poraui_rune::RgbaColor, expected_packed: u32, tol: u8) {
    let actual = rune_color_to_rgba(got);
    let expected = unpack_rgba(expected_packed);
    for ch in 0..4 {
        let diff = actual[ch].abs_diff(expected[ch]);
        assert!(
            diff <= tol,
            "{label}: channel {ch} diverged (rune={actual:?}, blood={expected:?}, diff={diff})"
        );
    }
}

#[test]
fn rune_default_theme_matches_blood_canonical_tokens() {
    let light = Theme::light();
    assert_rgba_near(
        "light.background",
        light.colors.background,
        default_tokens::LIGHT_BACKGROUND,
        2,
    );
    assert_rgba_near(
        "light.surface",
        light.colors.surface.background,
        default_tokens::LIGHT_SURFACE,
        1,
    );
    assert_rgba_near(
        "light.foreground",
        light.colors.foreground,
        default_tokens::LIGHT_FOREGROUND,
        2,
    );
    assert_rgba_near(
        "light.accent",
        light.colors.accent.color,
        default_tokens::LIGHT_ACCENT,
        2,
    );
    assert_rgba_near(
        "light.accent_foreground",
        light.colors.accent.foreground,
        default_tokens::LIGHT_ACCENT_FOREGROUND,
        1,
    );

    let dark = Theme::dark();
    assert_rgba_near(
        "dark.foreground",
        dark.colors.foreground,
        default_tokens::DARK_FOREGROUND,
        2,
    );
    assert_rgba_near(
        "dark.accent",
        dark.colors.accent.color,
        default_tokens::DARK_ACCENT,
        2,
    );
    assert_rgba_near(
        "dark.accent_foreground",
        dark.colors.accent.foreground,
        default_tokens::DARK_ACCENT_FOREGROUND,
        1,
    );
}

#[test]
fn rune_button_skins_and_all_sizes_match_blood_core() {
    let light = Theme::light();
    let dark = Theme::dark();

    for (theme, accent, accent_fg, label) in [
        (
            &light,
            default_tokens::LIGHT_ACCENT,
            default_tokens::LIGHT_ACCENT_FOREGROUND,
            "light",
        ),
        (
            &dark,
            default_tokens::DARK_ACCENT,
            default_tokens::DARK_ACCENT_FOREGROUND,
            "dark",
        ),
    ] {
        let primary = button_skin(theme, Variant::Primary);
        assert_rgba_near(&format!("{label}.primary.fill"), primary.fill, accent, 2);
        assert_rgba_near(&format!("{label}.primary.ink"), primary.ink, accent_fg, 1);

        let secondary = button_skin(theme, Variant::Secondary);
        let tertiary = button_skin(theme, Variant::Tertiary);
        assert_eq!(
            secondary.fill, tertiary.fill,
            "{label}: Secondary and Tertiary share default fill like Blood button.blood"
        );
        assert_eq!(
            secondary.ink,
            theme.colors.accent.soft_foreground(theme.colors.foreground),
            "{label}: Secondary ink matches soft_foreground(accent)"
        );
        assert_eq!(
            tertiary.ink, theme.colors.foreground,
            "{label}: Tertiary ink matches foreground"
        );

        let outline = button_skin(theme, Variant::Outline);
        let ghost = button_skin(theme, Variant::Ghost);
        assert_eq!(outline.fill.a, 0.0, "{label}: Outline fill is transparent");
        assert_eq!(ghost.fill.a, 0.0, "{label}: Ghost fill is transparent");

        let danger = button_skin(theme, Variant::Danger);
        assert_eq!(danger.fill, theme.colors.danger.color);
        let danger_soft = button_skin(theme, Variant::DangerSoft);
        assert_eq!(
            danger_soft.ink,
            theme.colors.danger.soft_foreground(theme.colors.foreground)
        );
    }

    for (rune_size, blood_size) in [
        (Size::Sm, ButtonSize::Sm),
        (Size::Md, ButtonSize::Md),
        (Size::Lg, ButtonSize::Lg),
    ] {
        assert_eq!(
            rune_size.control_height() as u32,
            button_metrics(blood_size).height_px,
            "control_height mismatch for {rune_size:?}"
        );
    }
}

#[test]
fn rune_date_value_validation_and_bounds_match_blood_core() {
    let valid_cases = [
        (1970, 1u8, 1u8, 0i64),
        (2024, 2, 29, 19_782),
        (2026, 12, 31, 20_818),
    ];
    for (y, m, d, expected_ord) in valid_cases {
        let rune_date = RuneDateValue::new(y, m, d).expect("Rune accepts valid civil date");
        let blood_date = CivilDate::new(y, m, d).expect("Blood compat accepts valid civil date");
        assert_eq!(rune_date.year(), blood_date.year);
        assert_eq!(rune_date.month(), blood_date.month);
        assert_eq!(rune_date.day(), blood_date.day);
        assert_eq!(date_ordinal(blood_date), expected_ord);
    }

    // Invalid calendar dates are rejected identically by both Rune and Blood core.
    for (y, m, d) in [(2025, 2, 29), (2024, 4, 31), (2024, 13, 1), (2024, 0, 10)] {
        assert!(RuneDateValue::new(y, m, d).is_none());
        assert!(CivilDate::new(y, m, d).is_none());
    }

    let jan31 = CivilDate::new(2024, 1, 31).expect("valid");
    let feb29 = date_add_months(jan31, 1).expect("leap Feb clamp");
    assert!(RuneDateValue::new(feb29.year, feb29.month, feb29.day).is_some());
    let mar1 = date_add_days(feb29, 1).expect("leap rollover");
    assert_eq!(
        RuneDateValue::new(mar1.year, mar1.month, mar1.day),
        RuneDateValue::new(2024, 3, 1)
    );
}
