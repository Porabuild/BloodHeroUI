//! Gallery asset source — embeds the PoraUI chrome icons and sample image,
//! then falls back to [`PoraUiGpuiAssets`] for the Lucide `IconName` set.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};
use poraui_gpui_components::PoraUiGpuiAssets;

pub struct Assets;

macro_rules! assets {
    ($($name:literal => $file:literal),* $(,)?) => {
        const EMBEDDED: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/", $file)))),*
        ];

        impl AssetSource for Assets {
            fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
                match EMBEDDED.iter().find(|(p, _)| *p == path) {
                    Some((_, data)) => Ok(Some(Cow::Borrowed(*data))),
                    // The Lucide set (`IconName`) is embedded in the
                    // components crate; the gallery serves it from there
                    // rather than keeping a second copy of every file.
                    None => PoraUiGpuiAssets.load(path),
                }
            }

            fn list(&self, path: &str) -> Result<Vec<SharedString>> {
                let mut assets: Vec<SharedString> = EMBEDDED
                    .iter()
                    .filter(|(p, _)| p.starts_with(path))
                    .map(|(p, _)| SharedString::from(*p))
                    .collect();
                for asset in PoraUiGpuiAssets.list(path)? {
                    if !assets.contains(&asset) {
                        assets.push(asset);
                    }
                }
                Ok(assets)
            }
        }
    };
}

assets! {
    "poraui/icons/checkbox-plus.svg" => "poraui/icons/checkbox-plus.svg",
    "poraui/icons/checkbox-heart.svg" => "poraui/icons/checkbox-heart.svg",
    "poraui/icons/worker-pencil.svg" => "poraui/icons/worker-pencil.svg",
    "poraui/icons/worker-eye.svg" => "poraui/icons/worker-eye.svg",
    "poraui/icons/worker-copy.svg" => "poraui/icons/worker-copy.svg",
    "poraui/icons/search-database.svg" => "poraui/icons/search-database.svg",
    "poraui/icons/accordion-arrows-rotate-left.svg" => "poraui/icons/accordion-arrows-rotate-left.svg",
    "poraui/icons/accordion-box.svg" => "poraui/icons/accordion-box.svg",
    "poraui/icons/accordion-chevrons-down.svg" => "poraui/icons/accordion-chevrons-down.svg",
    "poraui/icons/accordion-circle-chevron-down.svg" => "poraui/icons/accordion-circle-chevron-down.svg",
    "poraui/icons/accordion-credit-card.svg" => "poraui/icons/accordion-credit-card.svg",
    "poraui/icons/accordion-planet-earth.svg" => "poraui/icons/accordion-planet-earth.svg",
    "poraui/icons/accordion-receipt.svg" => "poraui/icons/accordion-receipt.svg",
    "poraui/icons/accordion-shopping-bag.svg" => "poraui/icons/accordion-shopping-bag.svg",
    "poraui/icons/accordion-chevron-down.svg" => "poraui/icons/accordion-chevron-down.svg",
    "poraui/icons/accordion-chevron-up.svg" => "poraui/icons/accordion-chevron-up.svg",
    "poraui/icons/accordion-minus.svg" => "poraui/icons/accordion-minus.svg",
    "poraui/icons/accordion-plus.svg" => "poraui/icons/accordion-plus.svg",
    "poraui/icons/search-clear.svg" => "poraui/icons/search-clear.svg",
    "poraui/icons/tray.svg" => "poraui/icons/tray.svg",
    "poraui/icons/tag-square-article.svg" => "poraui/icons/tag-square-article.svg",
    "poraui/icons/tag-rocket.svg" => "poraui/icons/tag-rocket.svg",
    "poraui/icons/tag-circle-xmark-fill.svg" => "poraui/icons/tag-circle-xmark-fill.svg",
    "poraui/icons/input-eye.svg" => "poraui/icons/input-eye.svg",
    "poraui/icons/input-eye-slash.svg" => "poraui/icons/input-eye-slash.svg",
    "poraui/icons/input-copy.svg" => "poraui/icons/input-copy.svg",
    "poraui/icons/switch-power.svg" => "poraui/icons/switch-power.svg",
    "poraui/icons/switch-check.svg" => "poraui/icons/switch-check.svg",
    "poraui/icons/switch-moon.svg" => "poraui/icons/switch-moon.svg",
    "poraui/icons/switch-sun.svg" => "poraui/icons/switch-sun.svg",
    "poraui/icons/switch-microphone.svg" => "poraui/icons/switch-microphone.svg",
    "poraui/icons/switch-microphone-slash.svg" => "poraui/icons/switch-microphone-slash.svg",
    "poraui/icons/switch-bell-slash.svg" => "poraui/icons/switch-bell-slash.svg",
    "poraui/icons/switch-bell-fill.svg" => "poraui/icons/switch-bell-fill.svg",
    "poraui/icons/switch-volume-fill.svg" => "poraui/icons/switch-volume-fill.svg",
    "poraui/icons/switch-volume-slash-fill.svg" => "poraui/icons/switch-volume-slash-fill.svg",
    "poraui/icons/form-check.svg" => "poraui/icons/form-check.svg",
    "poraui/icons/check.svg" => "poraui/icons/check.svg",
    "poraui/icons/calendar.svg" => "poraui/icons/calendar.svg",
    "poraui/icons/chevron_down.svg" => "poraui/icons/chevron_down.svg",
    "poraui/icons/chevron_up.svg" => "poraui/icons/chevron_up.svg",
    "poraui/icons/chevron_left.svg" => "poraui/icons/chevron_left.svg",
    "poraui/icons/chevron_right.svg" => "poraui/icons/chevron_right.svg",
    "poraui/icons/close.svg" => "poraui/icons/close.svg",
    "poraui/icons/search.svg" => "poraui/icons/search.svg",
    "poraui/icons/moon.svg" => "poraui/icons/moon.svg",
    "poraui/icons/sun.svg" => "poraui/icons/sun.svg",
    "poraui/icons/dots_vertical.svg" => "poraui/icons/dots_vertical.svg",
    "poraui/icons/prompt-arrow-up.svg" => "poraui/icons/prompt-arrow-up.svg",
    "poraui/icons/prompt-at.svg" => "poraui/icons/prompt-at.svg",
    "poraui/icons/prompt-microphone.svg" => "poraui/icons/prompt-microphone.svg",
    "poraui/icons/prompt-plug-connection.svg" => "poraui/icons/prompt-plug-connection.svg",
    "poraui/icons/pagination-left.svg" => "poraui/icons/pagination-left.svg",
    "poraui/icons/pagination-right.svg" => "poraui/icons/pagination-right.svg",
    "poraui/icons/plus.svg" => "poraui/icons/plus.svg",
    "poraui/icons/minus.svg" => "poraui/icons/minus.svg",
    "poraui/icons/eye.svg" => "poraui/icons/eye.svg",
    "poraui/icons/eye_off.svg" => "poraui/icons/eye_off.svg",
    "poraui/icons/copy.svg" => "poraui/icons/copy.svg",
    "poraui/icons/external_link.svg" => "poraui/icons/external_link.svg",
    "poraui/icons/arrow_left.svg" => "poraui/icons/arrow_left.svg",
    "poraui/icons/arrow_right.svg" => "poraui/icons/arrow_right.svg",
    "poraui/icons/ellipsis.svg" => "poraui/icons/ellipsis.svg",
    "poraui/icons/mail.svg" => "poraui/icons/mail.svg",
    "poraui/icons/key.svg" => "poraui/icons/key.svg",
    "poraui/icons/globe.svg" => "poraui/icons/globe.svg",
    "poraui/icons/bell.svg" => "poraui/icons/bell.svg",
    "poraui/icons/person.svg" => "poraui/icons/person.svg",
    "poraui/icons/group-stripes-light.svg" => "poraui/icons/group-stripes-light.svg",
    "poraui/icons/group-stripes.svg" => "poraui/icons/group-stripes.svg",
    "poraui/icons/toggle-bold.svg" => "poraui/icons/toggle-bold.svg",
    "poraui/icons/toggle-italic.svg" => "poraui/icons/toggle-italic.svg",
    "poraui/icons/toggle-underline.svg" => "poraui/icons/toggle-underline.svg",
    "poraui/icons/toggle-strikethrough.svg" => "poraui/icons/toggle-strikethrough.svg",
    "poraui/icons/toggle-text-align-left.svg" => "poraui/icons/toggle-text-align-left.svg",
    "poraui/icons/toggle-text-align-center.svg" => "poraui/icons/toggle-text-align-center.svg",
    "poraui/icons/toggle-text-align-right.svg" => "poraui/icons/toggle-text-align-right.svg",
    "poraui/icons/group-code-fork.svg" => "poraui/icons/group-code-fork.svg",
    "poraui/icons/group-qr-code.svg" => "poraui/icons/group-qr-code.svg",
    "poraui/icons/group-star.svg" => "poraui/icons/group-star.svg",
    "poraui/icons/group-pin.svg" => "poraui/icons/group-pin.svg",
    "poraui/icons/group-thumbs-up.svg" => "poraui/icons/group-thumbs-up.svg",
    "poraui/icons/group-thumbs-down.svg" => "poraui/icons/group-thumbs-down.svg",
    "poraui/icons/group-picture.svg" => "poraui/icons/group-picture.svg",
    "poraui/icons/group-video.svg" => "poraui/icons/group-video.svg",
    "poraui/icons/group-text-align-justify.svg" => "poraui/icons/group-text-align-justify.svg",
    "poraui/icons/group-chevron-left.svg" => "poraui/icons/group-chevron-left.svg",
    "poraui/icons/group-chevron-right.svg" => "poraui/icons/group-chevron-right.svg",
    "poraui/icons/paperclip.svg" => "poraui/icons/paperclip.svg",
    "poraui/icons/social-google.svg" => "poraui/icons/social-google.svg",
    "poraui/icons/social-logo-apple.svg" => "poraui/icons/social-logo-apple.svg",
    "poraui/icons/social-github.svg" => "poraui/icons/social-github.svg",
    "poraui/icons/toggle-heart.svg" => "poraui/icons/toggle-heart.svg",
    "poraui/icons/toggle-heart-fill.svg" => "poraui/icons/toggle-heart-fill.svg",
    "poraui/icons/toggle-bookmark.svg" => "poraui/icons/toggle-bookmark.svg",
    "poraui/icons/heart.svg" => "poraui/icons/heart.svg",
    "poraui/icons/heart_fill.svg" => "poraui/icons/heart_fill.svg",
    "poraui/icons/close_circle.svg" => "poraui/icons/close_circle.svg",
    "poraui/icons/trash.svg" => "poraui/icons/trash.svg",
    "poraui/icons/gear.svg" => "poraui/icons/gear.svg",
    "poraui/icons/spinner.svg" => "poraui/icons/spinner.svg",
    "poraui/icons/loader_2.svg" => "poraui/icons/loader_2.svg",
    "poraui/icons/tooltip_arrow.svg" => "poraui/icons/tooltip_arrow.svg",
    "poraui/icons/alert_triangle.svg" => "poraui/icons/alert_triangle.svg",
    "poraui/icons/info_circle.svg" => "poraui/icons/info_circle.svg",
    "poraui/icons/check_circle.svg" => "poraui/icons/check_circle.svg",
    "poraui/icons/circle_exclamation.svg" => "poraui/icons/circle_exclamation.svg",
    "poraui/icons/warning_triangle.svg" => "poraui/icons/warning_triangle.svg",
    "poraui/sample.png" => "poraui/sample.png",
    "poraui/qr-code-native.png" => "poraui/qr-code-native.png",
}
