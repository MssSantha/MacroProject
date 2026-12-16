//! The names of the built-in palettes' colours in the interface language
//! (#6395), with the Options > Edit switch on. Only what is shown
//! changes: palettes and drawings keep the English names.

use crate::i18n::{tr, trf};
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::LazyLock;
use tracedraw_core::Color;

thread_local! {
    /// The switch as the frame being drawn found it.
    static ON: Cell<bool> = const { Cell::new(false) };
}

/// Show the built-in colour names translated from here on, or as stored.
pub fn set_translated(on: bool) {
    ON.set(on);
}

/// The colours the built-in palettes give each name, in a CMYK and in an
/// RGB drawing.
static BUILT_IN: LazyLock<HashMap<String, Vec<Color>>> = LazyLock::new(|| {
    let cmyk = crate::palette::default_cmyk();
    let gray = crate::palette::gray_palette();
    let as_rgb = [crate::ui::palette::as_rgb(&cmyk), crate::ui::palette::as_rgb(&gray)];
    let mut map: HashMap<String, Vec<Color>> = HashMap::new();
    for (name, c) in [cmyk, gray, crate::palette::default_rgb()]
        .into_iter()
        .chain(as_rgb)
        .flatten()
    {
        map.entry(name).or_default().push(c);
    }
    map
});

/// The name to show for colour `c` called `name`. A name is a built-in
/// one when the name and the colour are a built-in palette's; any other
/// stays as written.
pub fn shown(name: &str, c: Color) -> Cow<'_, str> {
    if !ON.get() || !BUILT_IN.get(name).is_some_and(|v| v.contains(&c)) {
        return Cow::Borrowed(name);
    }
    Cow::Owned(match name.strip_suffix("% Black") {
        Some(n) => trf("colorname.tint_black", &[("n", n)]),
        None => tr(&key(name)),
    })
}

/// The language key of the built-in name `name`.
fn key(name: &str) -> String {
    format!("colorname.{}", name.to_ascii_lowercase().replace(' ', "_"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::with_thread_language;

    fn named(palette: &[(String, Color)], name: &str) -> Color {
        palette.iter().find(|(n, _)| n == name).expect(name).1
    }

    /// Every built-in name has its own translation in every language,
    /// and English shows the name as stored.
    #[test]
    fn every_language_names_every_built_in_colour_apart() {
        let all: Vec<(String, Color)> = crate::palette::default_cmyk()
            .into_iter()
            .chain(crate::palette::default_rgb())
            .chain(crate::palette::gray_palette())
            .collect();
        set_translated(true);
        with_thread_language("en", || {
            for (name, c) in &all {
                assert_eq!(shown(name, *c), name.as_str());
            }
        });
        for language in [
            "ar", "bn", "cs", "de", "eo", "es", "fr", "hi", "hu", "id", "it", "ja", "ko", "lo",
            "nl", "pl", "pt-BR", "ru", "tr", "uk", "vi", "zh-CN", "zh-TW",
        ] {
            with_thread_language(language, || {
                let mut seen: HashMap<String, &str> = HashMap::new();
                for (name, c) in &all {
                    let got = shown(name, *c).into_owned();
                    assert!(!got.is_empty() && !got.starts_with("colorname."), "{language}: {name}");
                    assert!(!got.contains('{'), "{language}: {got}");
                    if let Some(other) = seen.insert(got.clone(), name) {
                        assert_eq!(other, name, "{language}: two colours are called {got}");
                    }
                }
            });
        }
        set_translated(false);
    }

    /// Only a built-in name on its built-in colour is translated, and
    /// only with the switch on.
    #[test]
    fn a_users_own_names_stay_as_written() {
        let white = named(&crate::palette::default_cmyk(), "White");
        let red = Color::rgb8(200, 10, 10);
        with_thread_language("pt-BR", || {
            set_translated(false);
            assert_eq!(shown("White", white), "White");
            set_translated(true);
            assert_eq!(shown("White", white), "Branco");
            assert_eq!(shown("White", Color::rgb8(255, 255, 255)), "Branco");
            assert_eq!(shown("20% Black", named(&crate::palette::gray_palette(), "20% Black")), "Preto 20%");
            assert_eq!(shown("White", red), "White");
            assert_eq!(shown("Shop Red", red), "Shop Red");
            assert!(crate::ui::palette::swatch_tip("White", white).starts_with("Branco\n"));
            set_translated(false);
        });
    }
}
