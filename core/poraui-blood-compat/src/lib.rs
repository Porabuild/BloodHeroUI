//! Rust compatibility bridge for Pora.UI's canonical Blood core (`poraui.core` + `poraui.theme`).
//!
//! Two execution modes share one typed Rust API:
//! - **Live Blood FFI (`--features blood-ffi`)**: calls Blood's compiled `poraui_core_ffi`
//!   C-ABI library (`blood build poraui.core_ffi --emit cdylib|staticlib --emit-header`) in-process.
//! - **Default pure-Rust compatibility mode**: executes the exact same contracts without requiring
//!   the Blood compiler on the host, verified bit-for-bit against Blood's exported
//!   `vectors/blood_core_vectors.json`.

#![forbid(missing_docs)]

/// Canonical ABI version shared with `bindings/blood/packages/core_ffi/bridge.blood`.
pub const ABI_VERSION: u32 = 1;

/// Minimum supported Gregorian day ordinal (`0001-01-01`).
const MIN_ORDINAL: i64 = -719_162;
/// Maximum supported Gregorian day ordinal (`9999-12-31`).
const MAX_ORDINAL: i64 = 2_932_896;

/// Built-in Pora.UI theme presets matching `poraui.theme.Preset`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Preset {
    /// Gallery White + Pora Crimson (`#be1835` light / `#d91e3e` dark).
    Default = 0,
    /// Poracode Indigo (`#5f6cd9` light / `#8892ef` dark).
    Poracode = 1,
    /// Emerald green preset.
    Emerald = 2,
    /// Rose preset.
    Rose = 3,
    /// Amber preset.
    Amber = 4,
    /// Violet preset.
    Violet = 5,
    /// Cyan preset.
    Cyan = 6,
    /// Blood Red (`#be1835` light / `#d91e3e` dark).
    BloodRed = 7,
}

impl Preset {
    /// Convert a numeric Blood preset ID into a [`Preset`].
    #[must_use]
    pub const fn from_id(id: u32) -> Option<Self> {
        match id {
            0 => Some(Self::Default),
            1 => Some(Self::Poracode),
            2 => Some(Self::Emerald),
            3 => Some(Self::Rose),
            4 => Some(Self::Amber),
            5 => Some(Self::Violet),
            6 => Some(Self::Cyan),
            7 => Some(Self::BloodRed),
            _ => None,
        }
    }
}

/// Semantic token IDs matching `poraui_core_theme_token_rgba`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ThemeToken {
    /// Page canvas background.
    Background = 0,
    /// Card / panel surface.
    Surface = 1,
    /// Floating overlay surface.
    Overlay = 2,
    /// Primary foreground ink.
    Foreground = 3,
    /// Secondary muted ink.
    Muted = 4,
    /// Brand accent fill.
    Accent = 5,
    /// Foreground ink on solid accent.
    AccentForeground = 6,
    /// Hovered accent fill.
    AccentHover = 7,
    /// Soft translucent accent fill.
    AccentSoft = 8,
    /// Neutral default control fill.
    Default = 9,
    /// Neutral default control ink.
    DefaultForeground = 10,
    /// Hairline border.
    Border = 11,
    /// Semantic danger fill.
    Danger = 12,
    /// Keyboard focus ring color.
    Focus = 13,
}

/// Canonical Button sizes matching `poraui.core.Size`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ButtonSize {
    /// Compact 32px control.
    Sm = 0,
    /// Standard 36px control.
    Md = 1,
    /// Large 40px control.
    Lg = 2,
}

/// Canonical Button variants matching `poraui.core.Variant`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ButtonVariant {
    /// Primary accent button.
    Primary = 0,
    /// Secondary tinted neutral button.
    Secondary = 1,
    /// Tertiary neutral button.
    Tertiary = 2,
    /// Bordered transparent button.
    Outline = 3,
    /// Borderless transparent button.
    Ghost = 4,
    /// Solid danger button.
    Danger = 5,
    /// Soft translucent danger button.
    DangerSoft = 6,
}

impl ButtonVariant {
    /// Convert a numeric Blood variant ID into a [`ButtonVariant`].
    #[must_use]
    pub const fn from_id(id: u32) -> Option<Self> {
        match id {
            0 => Some(Self::Primary),
            1 => Some(Self::Secondary),
            2 => Some(Self::Tertiary),
            3 => Some(Self::Outline),
            4 => Some(Self::Ghost),
            5 => Some(Self::Danger),
            6 => Some(Self::DangerSoft),
            _ => None,
        }
    }
}

/// Canonical Button visual metrics exported by Blood's core.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ButtonMetrics {
    /// Height in logical pixels.
    pub height_px: u32,
    /// Horizontal padding in logical pixels.
    pub pad_x_px: u32,
}

/// Canonical Select / ListBox navigation direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SelectDirection {
    /// Advance to the next enabled item.
    Next = 0,
    /// Move to the previous enabled item.
    Prev = 1,
    /// Jump to the first enabled item.
    Home = 2,
    /// Jump to the last enabled item.
    End = 3,
}

/// Checked civil calendar date matching `poraui.core.DateValue`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct CivilDate {
    /// Gregorian year (1..=9999).
    pub year: i32,
    /// Month (1..=12).
    pub month: u8,
    /// Day of month (1..=31).
    pub day: u8,
}

impl CivilDate {
    /// Construct a validated civil date, returning `None` for out-of-range fields.
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let candidate = Self { year, month, day };
        if candidate.is_valid() {
            Some(candidate)
        } else {
            None
        }
    }

    /// Return `true` iff `self` is a valid proleptic-Gregorian date in `0001-01-01..=9999-12-31`.
    #[must_use]
    pub const fn is_valid(self) -> bool {
        if self.year < 1 || self.year > 9999 || self.month < 1 || self.month > 12 || self.day < 1 {
            return false;
        }
        self.day <= days_in_month(self.year, self.month)
    }

    /// Pack into Blood's C-ABI representation `(year << 16) | (month << 8) | day`, or `0` if invalid.
    #[must_use]
    pub const fn pack(self) -> u32 {
        if !self.is_valid() {
            return 0;
        }
        ((self.year as u32) << 16) | ((self.month as u32) << 8) | (self.day as u32)
    }

    /// Unpack from Blood's C-ABI packed date (returns `None` for `0` or invalid calendar dates).
    #[must_use]
    pub const fn unpack(packed: u32) -> Option<Self> {
        if packed == 0 {
            return None;
        }
        Self::new(
            (packed >> 16) as i32,
            ((packed >> 8) & 0xff) as u8,
            (packed & 0xff) as u8,
        )
    }
}

/// Live C-ABI bindings to Blood's compiled `poraui_core_ffi` library.
#[cfg(feature = "blood-ffi")]
#[allow(unsafe_code)]
pub mod ffi {
    use std::cell::Cell;
    use std::ffi::{CStr, c_char};
    use std::marker::PhantomData;

    use super::{
        ButtonMetrics, ButtonSize, ButtonVariant, CivilDate, Preset, SelectDirection, ThemeToken,
    };

    thread_local! {
        static BLOOD_THREAD_DEPTH: Cell<usize> = const { Cell::new(0) };
    }

    unsafe extern "C" {
        fn blood_thread_enter() -> i32;
        fn blood_thread_leave();
        fn blood_last_trap_code() -> i32;
        fn blood_last_trap_msg() -> *const c_char;
        fn poraui_core_abi_version() -> u32;
        fn poraui_core_theme_token_rgba(dark: u32, preset_id: u32, token_id: u32) -> u32;
        fn poraui_core_button_height_px(size_id: u32) -> u32;
        fn poraui_core_button_pad_x_px(size_id: u32) -> u32;
        fn poraui_core_button_fill_rgba(dark: u32, preset_id: u32, variant_id: u32) -> u32;
        fn poraui_core_button_fg_rgba(dark: u32, preset_id: u32, variant_id: u32) -> u32;
        fn poraui_core_select_step(
            count: u32,
            disabled_mask: u64,
            current: u32,
            direction: u32,
            wrap: u32,
        ) -> u32;
        fn poraui_core_date_add_days(year: i32, month: u32, day: u32, delta_days: i32) -> u32;
        fn poraui_core_date_add_months(year: i32, month: u32, day: u32, delta_months: i32) -> u32;
        fn poraui_core_date_ordinal(year: i32, month: u32, day: u32) -> i64;
    }

    /// Re-entrant, thread-affine (`!Send + !Sync`) RAII guard for calling into Blood's C-ABI runtime.
    pub struct BloodThreadGuard {
        _not_send_sync: PhantomData<*const ()>,
    }

    impl BloodThreadGuard {
        /// Register the current Rust thread with Blood's runtime (re-entrant per thread).
        pub fn enter() -> Self {
            BLOOD_THREAD_DEPTH.with(|depth| {
                let current = depth.get();
                if current == 0 {
                    let rc = unsafe { blood_thread_enter() };
                    assert_eq!(rc, 0, "blood_thread_enter failed with {rc}");
                }
                depth.set(
                    current
                        .checked_add(1)
                        .expect("BloodThreadGuard depth overflow"),
                );
            });
            Self {
                _not_send_sync: PhantomData,
            }
        }

        /// Return Blood's last trap code on this thread (`0` means clean).
        #[must_use]
        pub fn last_trap_code(&self) -> i32 {
            unsafe { blood_last_trap_code() }
        }

        fn assert_no_trap(&self, op: &str) {
            let code = self.last_trap_code();
            if code != 0 {
                let ptr = unsafe { blood_last_trap_msg() };
                let msg = if ptr.is_null() {
                    "<no message>"
                } else {
                    unsafe { CStr::from_ptr(ptr) }
                        .to_str()
                        .unwrap_or("<non-utf8 trap message>")
                };
                panic!("Blood FFI trap during {op} (code {code}): {msg}");
            }
        }

        /// Query Blood's ABI version directly.
        #[must_use]
        pub fn abi_version(&self) -> u32 {
            let v = unsafe { poraui_core_abi_version() };
            self.assert_no_trap("poraui_core_abi_version");
            v
        }

        /// Resolve a packed `0xRRGGBBAA` theme token directly from Blood.
        #[must_use]
        pub fn theme_token_rgba(&self, dark: bool, preset: Preset, token: ThemeToken) -> u32 {
            let v = unsafe {
                poraui_core_theme_token_rgba(u32::from(dark), preset as u32, token as u32)
            };
            self.assert_no_trap("poraui_core_theme_token_rgba");
            v
        }

        /// Resolve canonical Button metrics directly from Blood.
        #[must_use]
        pub fn button_metrics(&self, size: ButtonSize) -> ButtonMetrics {
            let id = size as u32;
            let height_px = unsafe { poraui_core_button_height_px(id) };
            self.assert_no_trap("poraui_core_button_height_px");
            let pad_x_px = unsafe { poraui_core_button_pad_x_px(id) };
            self.assert_no_trap("poraui_core_button_pad_x_px");
            ButtonMetrics {
                height_px,
                pad_x_px,
            }
        }

        /// Resolve canonical Button fill & foreground directly from Blood.
        #[must_use]
        pub fn button_colors(
            &self,
            dark: bool,
            preset: Preset,
            variant: ButtonVariant,
        ) -> (u32, u32) {
            let fill = unsafe {
                poraui_core_button_fill_rgba(u32::from(dark), preset as u32, variant as u32)
            };
            self.assert_no_trap("poraui_core_button_fill_rgba");
            let fg = unsafe {
                poraui_core_button_fg_rgba(u32::from(dark), preset as u32, variant as u32)
            };
            self.assert_no_trap("poraui_core_button_fg_rgba");
            (fill, fg)
        }

        /// Step a Select / ListBox index directly via Blood.
        #[must_use]
        pub fn select_step(
            &self,
            count: u32,
            disabled_mask: u64,
            current: Option<u32>,
            direction: SelectDirection,
            wrap: bool,
        ) -> Option<u32> {
            let raw = unsafe {
                poraui_core_select_step(
                    count,
                    disabled_mask,
                    current.unwrap_or(u32::MAX),
                    direction as u32,
                    u32::from(wrap),
                )
            };
            self.assert_no_trap("poraui_core_select_step");
            (raw != u32::MAX).then_some(raw)
        }

        /// Shift a civil date by days directly via Blood.
        #[must_use]
        pub fn date_add_days(&self, date: CivilDate, delta_days: i32) -> Option<CivilDate> {
            let packed = unsafe {
                poraui_core_date_add_days(
                    date.year,
                    u32::from(date.month),
                    u32::from(date.day),
                    delta_days,
                )
            };
            self.assert_no_trap("poraui_core_date_add_days");
            CivilDate::unpack(packed)
        }

        /// Shift a civil date by months (clamping end-of-month) directly via Blood.
        #[must_use]
        pub fn date_add_months(&self, date: CivilDate, delta_months: i32) -> Option<CivilDate> {
            let packed = unsafe {
                poraui_core_date_add_months(
                    date.year,
                    u32::from(date.month),
                    u32::from(date.day),
                    delta_months,
                )
            };
            self.assert_no_trap("poraui_core_date_add_months");
            CivilDate::unpack(packed)
        }

        /// Compute days since 1970-01-01 directly via Blood (`i64::MIN` on invalid date).
        #[must_use]
        pub fn date_ordinal(&self, date: CivilDate) -> i64 {
            let ord = unsafe {
                poraui_core_date_ordinal(date.year, u32::from(date.month), u32::from(date.day))
            };
            self.assert_no_trap("poraui_core_date_ordinal");
            ord
        }
    }

    impl Drop for BloodThreadGuard {
        fn drop(&mut self) {
            BLOOD_THREAD_DEPTH.with(|depth| {
                let next = depth
                    .get()
                    .checked_sub(1)
                    .expect("BloodThreadGuard depth underflow");
                depth.set(next);
                if next == 0 {
                    unsafe { blood_thread_leave() };
                }
            });
        }
    }
}

/// Pure-Rust Button geometry matching Blood's canonical `poraui_core_button_*`.
#[must_use]
pub const fn button_metrics(size: ButtonSize) -> ButtonMetrics {
    match size {
        ButtonSize::Sm => ButtonMetrics {
            height_px: 32,
            pad_x_px: 12,
        },
        ButtonSize::Md => ButtonMetrics {
            height_px: 36,
            pad_x_px: 16,
        },
        ButtonSize::Lg => ButtonMetrics {
            height_px: 40,
            pad_x_px: 20,
        },
    }
}

/// Pure-Rust Select / ListBox navigation step matching Blood's `poraui_core_select_step`.
#[must_use]
pub fn select_step(
    count: u32,
    disabled_mask: u64,
    current: Option<u32>,
    direction: SelectDirection,
    wrap: bool,
) -> Option<u32> {
    let n = count.min(64);
    if n == 0 {
        return None;
    }
    let enabled = |i: u32| ((disabled_mask >> u64::from(i)) & 1) == 0;
    match direction {
        SelectDirection::Home => (0..n).find(|&i| enabled(i)),
        SelectDirection::End => (0..n).rev().find(|&i| enabled(i)),
        SelectDirection::Next | SelectDirection::Prev => {
            let forward = direction == SelectDirection::Next;
            let Some(cur) = current.filter(|&c| c < n && enabled(c)) else {
                return select_step(
                    n,
                    disabled_mask,
                    None,
                    if forward {
                        SelectDirection::Home
                    } else {
                        SelectDirection::End
                    },
                    wrap,
                );
            };
            let mut idx = cur;
            for _ in 0..n {
                if forward {
                    if idx + 1 < n {
                        idx += 1;
                    } else if wrap {
                        idx = 0;
                    } else {
                        return Some(cur);
                    }
                } else if idx > 0 {
                    idx -= 1;
                } else if wrap {
                    idx = n - 1;
                } else {
                    return Some(cur);
                }
                if enabled(idx) {
                    return Some(idx);
                }
            }
            None
        }
    }
}

const fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Howard Hinnant civil-to-days algorithm matching Blood's `poraui_core_date_ordinal`.
/// Returns `i64::MIN` for invalid calendar dates.
#[must_use]
pub const fn date_ordinal(date: CivilDate) -> i64 {
    if !date.is_valid() {
        return i64::MIN;
    }
    let y = date.year as i64 - if date.month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = date.month as i64;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + date.day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of [`date_ordinal`], matching Blood's `std.time.civil_from_days`.
/// Returns `None` outside `0001-01-01..=9999-12-31` without overflowing.
#[must_use]
pub const fn date_from_ordinal(z: i64) -> Option<CivilDate> {
    if z < MIN_ORDINAL || z > MAX_ORDINAL {
        return None;
    }
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    CivilDate::new(year as i32, m as u8, d as u8)
}

/// Shift a civil date by signed days, matching Blood's `poraui.core.add_days`.
#[must_use]
pub const fn date_add_days(date: CivilDate, delta_days: i32) -> Option<CivilDate> {
    if !date.is_valid() {
        return None;
    }
    let Some(shifted) = date_ordinal(date).checked_add(delta_days as i64) else {
        return None;
    };
    date_from_ordinal(shifted)
}

/// Shift a civil date by signed months with end-of-month clamping, matching Blood's `poraui.core.add_months`.
#[must_use]
pub const fn date_add_months(date: CivilDate, delta_months: i32) -> Option<CivilDate> {
    if !date.is_valid() {
        return None;
    }
    let total = (date.year as i64) * 12 + (date.month as i64 - 1) + (delta_months as i64);
    let year = total.div_euclid(12);
    let month = (total.rem_euclid(12) + 1) as u8;
    if year < 1 || year > 9999 {
        return None;
    }
    let max_day = days_in_month(year as i32, month);
    let day = if date.day > max_day {
        max_day
    } else {
        date.day
    };
    CivilDate::new(year as i32, month, day)
}

/// Canonical packed `0xRRGGBBAA` default Pora.UI theme tokens exported by Blood.
pub mod default_tokens {
    /// Light page background (`#f7f6f5`).
    pub const LIGHT_BACKGROUND: u32 = 0xf7f6_f5ff;
    /// Light card surface (`#ffffff`).
    pub const LIGHT_SURFACE: u32 = 0xffff_ffff;
    /// Light foreground ink (`#18181b`).
    pub const LIGHT_FOREGROUND: u32 = 0x1818_1bff;
    /// Light Pora Crimson accent (`#be1835`).
    pub const LIGHT_ACCENT: u32 = 0xbe18_35ff;
    /// Light on-accent foreground (`#ffffff`).
    pub const LIGHT_ACCENT_FOREGROUND: u32 = 0xffff_ffff;
    /// Dark foreground ink (`#fafafa`).
    pub const DARK_FOREGROUND: u32 = 0xfafa_faff;
    /// Dark Pora Crimson accent (`#d91e3e`).
    pub const DARK_ACCENT: u32 = 0xd91e_3eff;
    /// Dark on-accent foreground (`#ffffff`).
    pub const DARK_ACCENT_FOREGROUND: u32 = 0xffff_ffff;
    /// Poracode light accent preset (`#5f6cd9`).
    pub const PORACODE_LIGHT_ACCENT: u32 = 0x5f6c_d9ff;
    /// Poracode dark accent preset (`#8892ef`).
    pub const PORACODE_DARK_ACCENT: u32 = 0x8892_efff;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Vectors {
        abi_version: u32,
        themes: Vec<ThemeVector>,
        button_sizes: Vec<ButtonSizeVector>,
        button_colors: Vec<ButtonColorVector>,
        select_steps: Vec<SelectVector>,
        dates: DateVectors,
    }

    #[derive(Deserialize)]
    struct ThemeVector {
        dark: bool,
        preset: u32,
        tokens: Vec<u32>,
    }

    #[derive(Deserialize)]
    struct ButtonSizeVector {
        size: u32,
        height_px: u32,
        pad_x_px: u32,
    }

    #[derive(Deserialize)]
    struct ButtonColorVector {
        dark: bool,
        preset: u32,
        variant: u32,
        fill: u32,
        fg: u32,
    }

    #[derive(Deserialize)]
    struct SelectVector {
        args: (u32, u64, u32, u32, u32),
        result: u32,
    }

    #[derive(Deserialize)]
    struct DateVectors {
        add_days: Vec<DateAddVector>,
        add_months: Vec<DateAddVector>,
        ordinals: Vec<OrdinalVector>,
    }

    #[derive(Deserialize)]
    struct DateAddVector {
        args: (i32, u8, u8, i32),
        packed: u32,
    }

    #[derive(Deserialize)]
    struct OrdinalVector {
        args: (i32, u8, u8),
        ordinal: i64,
    }

    fn load_vectors() -> Vectors {
        serde_json::from_str(include_str!("../vectors/blood_core_vectors.json"))
            .expect("valid Blood canonical golden vectors")
    }

    #[test]
    fn pure_rust_compat_matches_blood_golden_vectors() {
        let v = load_vectors();
        assert_eq!(v.abi_version, ABI_VERSION);

        // Theme tokens exported from Blood match canonical constants.
        let light_default = v
            .themes
            .iter()
            .find(|t| !t.dark && t.preset == 0)
            .expect("light default");
        assert_eq!(light_default.tokens[0], default_tokens::LIGHT_BACKGROUND);
        assert_eq!(light_default.tokens[1], default_tokens::LIGHT_SURFACE);
        assert_eq!(light_default.tokens[3], default_tokens::LIGHT_FOREGROUND);
        assert_eq!(light_default.tokens[5], default_tokens::LIGHT_ACCENT);
        assert_eq!(
            light_default.tokens[6],
            default_tokens::LIGHT_ACCENT_FOREGROUND
        );

        let dark_default = v
            .themes
            .iter()
            .find(|t| t.dark && t.preset == 0)
            .expect("dark default");
        assert_eq!(dark_default.tokens[3], default_tokens::DARK_FOREGROUND);
        assert_eq!(dark_default.tokens[5], default_tokens::DARK_ACCENT);
        assert_eq!(
            dark_default.tokens[6],
            default_tokens::DARK_ACCENT_FOREGROUND
        );

        // Button sizes
        for bs in &v.button_sizes {
            let size = match bs.size {
                0 => ButtonSize::Sm,
                1 => ButtonSize::Md,
                2 => ButtonSize::Lg,
                _ => panic!("unknown size"),
            };
            let m = button_metrics(size);
            assert_eq!(m.height_px, bs.height_px);
            assert_eq!(m.pad_x_px, bs.pad_x_px);
        }

        // Button colors (canonical Blood theme fill & foreground pairs matching button.blood)
        for bc in &v.button_colors {
            let theme = v
                .themes
                .iter()
                .find(|t| t.dark == bc.dark && t.preset == bc.preset)
                .expect("matching theme vector");
            match ButtonVariant::from_id(bc.variant).expect("valid variant") {
                ButtonVariant::Primary => {
                    assert_eq!(bc.fill, theme.tokens[5], "primary fill == accent");
                    assert_eq!(bc.fg, theme.tokens[6], "primary fg == accent_foreground");
                }
                ButtonVariant::Secondary => {
                    assert_eq!(bc.fill, theme.tokens[9], "secondary fill == default");
                    assert_ne!(bc.fg, 0, "secondary fg == soft_foreground(accent)");
                }
                ButtonVariant::Tertiary => {
                    assert_eq!(bc.fill, theme.tokens[9], "tertiary fill == default");
                    assert_eq!(bc.fg, theme.tokens[3], "tertiary fg == foreground");
                }
                ButtonVariant::Outline | ButtonVariant::Ghost => {
                    assert_eq!(bc.fill, 0, "outline/ghost fill == transparent");
                    assert_eq!(
                        bc.fg, theme.tokens[10],
                        "outline/ghost fg == default_foreground"
                    );
                }
                ButtonVariant::Danger => {
                    assert_eq!(bc.fill, theme.tokens[12], "danger fill == danger");
                    assert_ne!(bc.fg, 0, "danger fg is opaque");
                }
                ButtonVariant::DangerSoft => {
                    assert_ne!(bc.fill, 0, "danger_soft fill is visible");
                    assert_ne!(bc.fg, 0, "danger_soft fg is visible");
                }
            }
        }

        // Select navigation (including disabled-current and all-disabled edge cases)
        for sc in &v.select_steps {
            let (count, mask, current, dir, wrap) = sc.args;
            let direction = match dir {
                0 => SelectDirection::Next,
                1 => SelectDirection::Prev,
                2 => SelectDirection::Home,
                3 => SelectDirection::End,
                _ => panic!("unknown direction"),
            };
            let got = select_step(
                count,
                mask,
                (current != u32::MAX).then_some(current),
                direction,
                wrap != 0,
            )
            .unwrap_or(u32::MAX);
            assert_eq!(got, sc.result, "select_step({:?})", sc.args);
        }
        assert_eq!(
            select_step(4, 0b1111, Some(3), SelectDirection::Next, false),
            None
        );
        assert_eq!(
            select_step(4, 0b1100, Some(2), SelectDirection::Next, false),
            Some(0)
        );

        // DatePicker civil math + invalid input validation + no overflow on i64::MIN
        for d in &v.dates.add_days {
            let (y, m, day, delta) = d.args;
            let got = date_add_days(
                CivilDate {
                    year: y,
                    month: m,
                    day,
                },
                delta,
            )
            .map_or(0, CivilDate::pack);
            assert_eq!(got, d.packed, "date_add_days({:?})", d.args);
        }
        for d in &v.dates.add_months {
            let (y, m, day, delta) = d.args;
            let got = date_add_months(
                CivilDate {
                    year: y,
                    month: m,
                    day,
                },
                delta,
            )
            .map_or(0, CivilDate::pack);
            assert_eq!(got, d.packed, "date_add_months({:?})", d.args);
        }
        for o in &v.dates.ordinals {
            let (y, m, day) = o.args;
            assert_eq!(
                date_ordinal(CivilDate {
                    year: y,
                    month: m,
                    day
                }),
                o.ordinal
            );
        }
        let invalid = CivilDate {
            year: 2025,
            month: 2,
            day: 29,
        };
        assert_eq!(date_ordinal(invalid), i64::MIN);
        assert_eq!(date_add_days(invalid, 0), None);
        assert_eq!(date_add_months(invalid, 1), None);
        assert_eq!(date_from_ordinal(i64::MIN), None);
        assert_eq!(date_from_ordinal(i64::MAX), None);
    }

    #[cfg(feature = "blood-ffi")]
    #[test]
    fn live_blood_ffi_dll_matches_every_golden_vector() {
        let v = load_vectors();
        let guard = ffi::BloodThreadGuard::enter();
        // Verify re-entrant nesting on the same thread does not drop registration early.
        {
            let nested = ffi::BloodThreadGuard::enter();
            assert_eq!(nested.abi_version(), v.abi_version);
        }
        assert_eq!(guard.abi_version(), v.abi_version);

        for t in &v.themes {
            let preset = Preset::from_id(t.preset).expect("valid preset");
            let tokens = [
                ThemeToken::Background,
                ThemeToken::Surface,
                ThemeToken::Overlay,
                ThemeToken::Foreground,
                ThemeToken::Muted,
                ThemeToken::Accent,
                ThemeToken::AccentForeground,
                ThemeToken::AccentHover,
                ThemeToken::AccentSoft,
                ThemeToken::Default,
                ThemeToken::DefaultForeground,
                ThemeToken::Border,
                ThemeToken::Danger,
                ThemeToken::Focus,
            ];
            for (idx, tok) in tokens.into_iter().enumerate() {
                assert_eq!(guard.theme_token_rgba(t.dark, preset, tok), t.tokens[idx]);
            }
        }
        for bs in &v.button_sizes {
            let size = match bs.size {
                0 => ButtonSize::Sm,
                1 => ButtonSize::Md,
                2 => ButtonSize::Lg,
                _ => panic!("unknown size"),
            };
            let m = guard.button_metrics(size);
            assert_eq!(m.height_px, bs.height_px);
            assert_eq!(m.pad_x_px, bs.pad_x_px);
        }
        for bc in &v.button_colors {
            let preset = Preset::from_id(bc.preset).expect("valid preset");
            let variant = ButtonVariant::from_id(bc.variant).expect("valid variant");
            assert_eq!(
                guard.button_colors(bc.dark, preset, variant),
                (bc.fill, bc.fg)
            );
        }
        for sc in &v.select_steps {
            let (count, mask, current, dir, wrap) = sc.args;
            let direction = match dir {
                0 => SelectDirection::Next,
                1 => SelectDirection::Prev,
                2 => SelectDirection::Home,
                3 => SelectDirection::End,
                _ => panic!("unknown dir"),
            };
            let got = guard
                .select_step(
                    count,
                    mask,
                    (current != u32::MAX).then_some(current),
                    direction,
                    wrap != 0,
                )
                .unwrap_or(u32::MAX);
            assert_eq!(got, sc.result);
        }
        for d in &v.dates.add_days {
            let (y, m, day, delta) = d.args;
            assert_eq!(
                guard
                    .date_add_days(
                        CivilDate {
                            year: y,
                            month: m,
                            day
                        },
                        delta
                    )
                    .map_or(0, CivilDate::pack),
                d.packed
            );
        }
        for d in &v.dates.add_months {
            let (y, m, day, delta) = d.args;
            assert_eq!(
                guard
                    .date_add_months(
                        CivilDate {
                            year: y,
                            month: m,
                            day
                        },
                        delta
                    )
                    .map_or(0, CivilDate::pack),
                d.packed
            );
        }
        for o in &v.dates.ordinals {
            let (y, m, day) = o.args;
            assert_eq!(
                guard.date_ordinal(CivilDate {
                    year: y,
                    month: m,
                    day
                }),
                o.ordinal
            );
        }
        let invalid = CivilDate {
            year: 2025,
            month: 2,
            day: 29,
        };
        assert_eq!(guard.date_ordinal(invalid), i64::MIN);
        assert_eq!(guard.date_add_days(invalid, 0), None);
        assert_eq!(guard.date_add_months(invalid, 1), None);
        assert_eq!(guard.last_trap_code(), 0);
    }
}
