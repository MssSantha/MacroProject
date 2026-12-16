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
