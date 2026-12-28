//! PoraIcon — draws any embedded Lucide [`IconName`] via [`rune::icon`].
//!
//! Decorative by default (`.a11y_hidden()`). Supply [`PoraIcon::label`] to
//! expose `role="img"` with an accessible name.

use crate::core::{Color, Size, SizeXl};
use crate::theme::{IconName, role_color};
use rune::{El, icon};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

/// Square icon size preset for [`PoraIcon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PoraIconSize {
    /// `12` pt (`size-3`).
    Xs,
    /// `14` pt (`size-3.5`).
    Sm,
    /// `16` pt (`size-4`, the default).
    #[default]
    Md,
    /// `20` pt (`size-5`).
    Lg,
    /// `24` pt (`size-6`).
    Xl,
}

impl PoraIconSize {
    /// Every icon size preset, smallest first.
    pub const ALL: [PoraIconSize; 5] = [
        PoraIconSize::Xs,
        PoraIconSize::Sm,
        PoraIconSize::Md,
        PoraIconSize::Lg,
        PoraIconSize::Xl,
    ];

    /// Edge length in logical points.
    pub const fn px(self) -> f32 {
        match self {
            PoraIconSize::Xs => 12.0,
            PoraIconSize::Sm => 14.0,
            PoraIconSize::Md => 16.0,
            PoraIconSize::Lg => 20.0,
            PoraIconSize::Xl => 24.0,
        }
    }
}

impl From<Size> for PoraIconSize {
    fn from(size: Size) -> Self {
        match size {
            Size::Sm => PoraIconSize::Sm,
            Size::Md => PoraIconSize::Md,
            Size::Lg => PoraIconSize::Lg,
        }
    }
}

impl From<SizeXl> for PoraIconSize {
    fn from(size: SizeXl) -> Self {
        match size {
            SizeXl::Xs => PoraIconSize::Xs,
            SizeXl::Sm => PoraIconSize::Sm,
            SizeXl::Md => PoraIconSize::Md,
            SizeXl::Lg => PoraIconSize::Lg,
            SizeXl::Xl => PoraIconSize::Xl,
        }
    }
}

enum IconTint {
    Foreground,
    Role(Color),
    Explicit(rune::Color),
}

/// Renders an embedded Lucide icon from [`crate::theme::IconName`].
pub struct PoraIcon {
    key: Option<String>,
    name: IconName,
    size: PoraIconSize,
    size_px: Option<f32>,
    tint: IconTint,
    stroke_scale: Option<f32>,
    label: Option<String>,
}

impl PoraIcon {
    /// Creates an icon builder for `name` at `16` pt in `theme.colors.foreground`.
    pub fn new(name: IconName) -> Self {
        Self {
            key: None,
            name,
            size: PoraIconSize::Md,
            size_px: None,
            tint: IconTint::Foreground,
            stroke_scale: None,
            label: None,
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the icon size preset (`PoraIconSize`, `Size`, or `SizeXl`).
    pub fn size(mut self, size: impl Into<PoraIconSize>) -> Self {
        self.size = size.into();
        self.size_px = None;
        self
    }

    /// Sets an explicit square edge length in logical points, overriding [`Self::size`].
    pub fn size_px(mut self, px: f32) -> Self {
        self.size_px = Some(if px.is_finite() && px > 0.0 {
            px
        } else {
            PoraIconSize::Md.px()
        });
        self
    }

    /// Tints the icon with an explicit linear-sRGB [`rune::Color`].
    pub fn color(mut self, color: rune::Color) -> Self {
        self.tint = IconTint::Explicit(color);
        self
    }

    /// Tints the icon using a PoraUI semantic [`Color`] role.
    pub fn role_color(mut self, role: Color) -> Self {
        self.tint = IconTint::Role(role);
        self
    }

    /// Scales Lucide's default `2.0` SVG stroke width by `scale`.
    pub fn stroke_scale(mut self, scale: f32) -> Self {
        self.stroke_scale = Some(scale);
        self
    }

    /// Exposes the icon as `role="img"` with the given accessible label.
    /// Omit for decorative icons.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Builds the icon element using PoraUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let color = match self.tint {
            IconTint::Foreground => theme.colors.foreground,
            IconTint::Role(Color::Default) => theme.colors.foreground,
            IconTint::Role(role) => role_color(theme, role).color,
            IconTint::Explicit(c) => c,
        };
        let px = self.size_px.unwrap_or_else(|| self.size.px());

        let mut el = icon(self.name.to_rune_icon(), px).color(color);
        if let Some(scale) = self.stroke_scale {
            el = el.icon_stroke_scale(scale);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        match self.label {
            Some(label) => el.role("img").label(label),
            None => el.a11y_hidden(),
        }
    }
}
