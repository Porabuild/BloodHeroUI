//! Parity contract verifying `poraui-gpui` against Pora.UI's canonical Blood core
//! (`poraui-blood-compat`).

use gpui::{Hsla, Rgba};
use poraui_blood_compat::{
    date_add_days, date_from_ordinal, date_ordinal, default_tokens, select_step, CivilDate,
    SelectDirection,
};
use poraui_gpui_components::calendar::{add_days, civil_from_days, days_from_civil, Date};
use poraui_gpui_components::list_nav::{self, Move};
use poraui_gpui_theme::ThemeColors;

fn hsla_to_rgba_bytes(color: Hsla) -> [u8; 4] {
    let rgba: Rgba = color.into();
    [
        (rgba.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.a.clamp(0.0, 1.0) * 255.0).round() as u8,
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

fn assert_hsla_near(label: &str, got: Hsla, expected_packed: u32, tol: u8) {
    let actual = hsla_to_rgba_bytes(got);
    let expected = unpack_rgba(expected_packed);
    for ch in 0..4 {
        let diff = actual[ch].abs_diff(expected[ch]);
        assert!(
            diff <= tol,
            "{label}: channel {ch} diverged (gpui={actual:?}, blood={expected:?}, diff={diff})"
        );
    }
}

#[test]
fn gpui_default_theme_matches_blood_canonical_tokens() {
    let light = ThemeColors::light();
    assert_hsla_near(
        "light.background",
        light.background,
        default_tokens::LIGHT_BACKGROUND,
        2,
    );
    assert_hsla_near(
        "light.surface",
        light.surface.background,
        default_tokens::LIGHT_SURFACE,
        1,
    );
    assert_hsla_near(
        "light.foreground",
        light.foreground,
        default_tokens::LIGHT_FOREGROUND,
        2,
    );
    assert_hsla_near(
        "light.accent",
        light.accent.color,
        default_tokens::LIGHT_ACCENT,
        2,
    );
    assert_hsla_near(
        "light.accent_foreground",
        light.accent.foreground,
        default_tokens::LIGHT_ACCENT_FOREGROUND,
        1,
    );

    let dark = ThemeColors::dark();
    assert_hsla_near(
        "dark.foreground",
        dark.foreground,
        default_tokens::DARK_FOREGROUND,
        2,
    );
    assert_hsla_near(
        "dark.accent",
        dark.accent.color,
        default_tokens::DARK_ACCENT,
        2,
    );
    assert_hsla_near(
        "dark.accent_foreground",
        dark.accent.foreground,
        default_tokens::DARK_ACCENT_FOREGROUND,
        1,
    );
}

#[test]
fn gpui_list_nav_matches_blood_select_step() {
    let cases = [
        (
            5u32,
            0b0_0100_u64,
            Some(1u32),
            SelectDirection::Next,
            "down",
            true,
        ),
        (5, 0b0_0100, Some(3), SelectDirection::Prev, "up", true),
        (5, 0b0_0001, None, SelectDirection::Home, "home", false),
        (5, 0b1_0000, None, SelectDirection::End, "end", false),
        (4, 0b0_0000, Some(3), SelectDirection::Next, "down", false),
        (4, 0b0_0000, Some(3), SelectDirection::Next, "down", true),
        (4, 0b0_0000, Some(0), SelectDirection::Prev, "up", false),
        (4, 0b0_0000, Some(0), SelectDirection::Prev, "up", true),
        (5, 0b1_1111, Some(0), SelectDirection::Next, "down", true),
    ];

    for (count, disabled_mask, current, dir, key, wrap) in cases {
        let stops: Vec<usize> = (0..count)
            .filter(|&i| ((disabled_mask >> u64::from(i)) & 1) == 0)
            .map(|i| i as usize)
            .collect();
        let blood = select_step(count, disabled_mask, current, dir, wrap).map(|i| i as usize);
        let gpui = match list_nav::resolve(&stops, current.map(|i| i as usize), key, wrap) {
            Move::To(idx) => Some(idx),
            Move::Activate | Move::Ignore => None,
        };
        assert_eq!(
            gpui, blood,
            "list_nav vs blood select_step mismatch for count={count} mask={disabled_mask:#b} cur={current:?} key={key} wrap={wrap}"
        );
    }
}

#[test]
fn gpui_calendar_civil_math_matches_blood_core() {
    let samples = [
        (1970, 1, 1, 0),
        (2024, 2, 28, 1),
        (2024, 2, 29, 1),
        (2023, 2, 28, 1),
        (2026, 12, 31, 1),
        (2000, 2, 28, 2),
        (1900, 2, 28, 1),
        (2026, 3, 1, -1),
        (2024, 3, 1, -1),
    ];

    for (y, m, d, delta) in samples {
        let gpui_date = Date::new(y, u32::from(m), u32::from(d));
        let blood_date = CivilDate {
            year: y,
            month: m,
            day: d,
        };

        let gpui_ord = days_from_civil(&gpui_date);
        let blood_ord = date_ordinal(blood_date);
        assert_eq!(
            gpui_ord, blood_ord,
            "ordinal mismatch for {y}-{m:02}-{d:02}"
        );

        let gpui_back = civil_from_days(gpui_ord);
        let blood_back = date_from_ordinal(blood_ord).expect("in-range civil date");
        assert_eq!(
            (gpui_back.year, gpui_back.month as u8, gpui_back.day as u8),
            (blood_back.year, blood_back.month, blood_back.day)
        );

        let gpui_shifted = add_days(&gpui_date, i64::from(delta));
        let blood_shifted = date_add_days(blood_date, delta).expect("in-range shifted date");
        assert_eq!(
            (
                gpui_shifted.year,
                gpui_shifted.month as u8,
                gpui_shifted.day as u8
            ),
            (blood_shifted.year, blood_shifted.month, blood_shifted.day),
            "add_days mismatch for {y}-{m:02}-{d:02} + {delta}"
        );
    }
}
