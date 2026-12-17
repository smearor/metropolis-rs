//! The Metropolis typeface, embedded.
//!
//! All 18 OpenType variants ship as [`EmbeddedFont`] entries,
//! feature-gated per variant (`regular`, `bold-italic`, ...) so a
//! binary only carries the weights it declares - plus `all` for the
//! whole family and `core` for the design-system set. Constants:
//! [`METROPOLIS`] (regular, medium, bold) and [`METROPOLIS_ALL`].
//! The font is public domain (`assets/FONT-LICENSE.txt`, the
//! Unlicense) and upstream at <https://github.com/dw5/Metropolis>.

/// A named embedded font file - `name` is the on-disk file name a
/// consumer extracts to its font cache, `bytes` the font data.
#[derive(Debug, Clone, Copy)]
pub struct EmbeddedFont {
    /// The on-disk file name (e.g. `"Metropolis-Regular.otf"`).
    pub name: &'static str,
    /// The font file contents (`include_bytes!` form).
    pub bytes: &'static [u8],
}

/// `Metropolis-Black.otf` - black weight.
#[cfg(feature = "black")]
pub const METROPOLIS_BLACK: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-Black.otf",
    bytes: include_bytes!("../assets/Metropolis-Black.otf"),
};

/// `Metropolis-BlackItalic.otf` - black italic weight.
#[cfg(feature = "black-italic")]
pub const METROPOLIS_BLACK_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-BlackItalic.otf",
    bytes: include_bytes!("../assets/Metropolis-BlackItalic.otf"),
};

/// `Metropolis-Bold.otf` - bold weight.
#[cfg(feature = "bold")]
pub const METROPOLIS_BOLD: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-Bold.otf",
    bytes: include_bytes!("../assets/Metropolis-Bold.otf"),
};

/// `Metropolis-BoldItalic.otf` - bold italic weight.
#[cfg(feature = "bold-italic")]
pub const METROPOLIS_BOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-BoldItalic.otf",
    bytes: include_bytes!("../assets/Metropolis-BoldItalic.otf"),
};

/// `Metropolis-ExtraBold.otf` - extra bold weight.
#[cfg(feature = "extra-bold")]
pub const METROPOLIS_EXTRABOLD: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-ExtraBold.otf",
    bytes: include_bytes!("../assets/Metropolis-ExtraBold.otf"),
};

/// `Metropolis-ExtraBoldItalic.otf` - extra bold italic weight.
#[cfg(feature = "extra-bold-italic")]
pub const METROPOLIS_EXTRABOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-ExtraBoldItalic.otf",
    bytes: include_bytes!("../assets/Metropolis-ExtraBoldItalic.otf"),
};

/// `Metropolis-ExtraLight.otf` - extra light weight.
#[cfg(feature = "extra-light")]
pub const METROPOLIS_EXTRALIGHT: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-ExtraLight.otf",
    bytes: include_bytes!("../assets/Metropolis-ExtraLight.otf"),
};

/// `Metropolis-ExtraLightItalic.otf` - extra light italic weight.
#[cfg(feature = "extra-light-italic")]
pub const METROPOLIS_EXTRALIGHT_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-ExtraLightItalic.otf",
    bytes: include_bytes!("../assets/Metropolis-ExtraLightItalic.otf"),
};

/// `Metropolis-Light.otf` - light weight.
#[cfg(feature = "light")]
pub const METROPOLIS_LIGHT: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-Light.otf",
    bytes: include_bytes!("../assets/Metropolis-Light.otf"),
};

/// `Metropolis-LightItalic.otf` - light italic weight.
#[cfg(feature = "light-italic")]
pub const METROPOLIS_LIGHT_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-LightItalic.otf",
    bytes: include_bytes!("../assets/Metropolis-LightItalic.otf"),
};

/// `Metropolis-Medium.otf` - medium weight.
#[cfg(feature = "medium")]
pub const METROPOLIS_MEDIUM: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-Medium.otf",
    bytes: include_bytes!("../assets/Metropolis-Medium.otf"),
};

/// `Metropolis-MediumItalic.otf` - medium italic weight.
#[cfg(feature = "medium-italic")]
pub const METROPOLIS_MEDIUM_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-MediumItalic.otf",
    bytes: include_bytes!("../assets/Metropolis-MediumItalic.otf"),
};

/// `Metropolis-Regular.otf` - regular weight.
#[cfg(feature = "regular")]
pub const METROPOLIS_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-Regular.otf",
    bytes: include_bytes!("../assets/Metropolis-Regular.otf"),
};

/// `Metropolis-RegularItalic.otf` - regular italic weight.
#[cfg(feature = "regular-italic")]
pub const METROPOLIS_REGULAR_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-RegularItalic.otf",
    bytes: include_bytes!("../assets/Metropolis-RegularItalic.otf"),
};

/// `Metropolis-SemiBold.otf` - semi bold weight.
#[cfg(feature = "semi-bold")]
pub const METROPOLIS_SEMIBOLD: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-SemiBold.otf",
    bytes: include_bytes!("../assets/Metropolis-SemiBold.otf"),
};

/// `Metropolis-SemiBoldItalic.otf` - semi bold italic weight.
#[cfg(feature = "semi-bold-italic")]
pub const METROPOLIS_SEMIBOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-SemiBoldItalic.otf",
    bytes: include_bytes!("../assets/Metropolis-SemiBoldItalic.otf"),
};

/// `Metropolis-Thin.otf` - thin weight.
#[cfg(feature = "thin")]
pub const METROPOLIS_THIN: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-Thin.otf",
    bytes: include_bytes!("../assets/Metropolis-Thin.otf"),
};

/// `Metropolis-ThinItalic.otf` - thin italic weight.
#[cfg(feature = "thin-italic")]
pub const METROPOLIS_THIN_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "Metropolis-ThinItalic.otf",
    bytes: include_bytes!("../assets/Metropolis-ThinItalic.otf"),
};

/// The Smearor design-system core set - regular for card text,
/// medium and bold for rendered table text.
#[cfg(feature = "core")]
pub const METROPOLIS: &[EmbeddedFont] = &[METROPOLIS_REGULAR, METROPOLIS_MEDIUM, METROPOLIS_BOLD];

/// All 18 bundled variants, thin to black italic.
#[cfg(feature = "all")]
pub const METROPOLIS_ALL: &[EmbeddedFont] = &[
    METROPOLIS_BLACK,
    METROPOLIS_BLACK_ITALIC,
    METROPOLIS_BOLD,
    METROPOLIS_BOLD_ITALIC,
    METROPOLIS_EXTRABOLD,
    METROPOLIS_EXTRABOLD_ITALIC,
    METROPOLIS_EXTRALIGHT,
    METROPOLIS_EXTRALIGHT_ITALIC,
    METROPOLIS_LIGHT,
    METROPOLIS_LIGHT_ITALIC,
    METROPOLIS_MEDIUM,
    METROPOLIS_MEDIUM_ITALIC,
    METROPOLIS_REGULAR,
    METROPOLIS_REGULAR_ITALIC,
    METROPOLIS_SEMIBOLD,
    METROPOLIS_SEMIBOLD_ITALIC,
    METROPOLIS_THIN,
    METROPOLIS_THIN_ITALIC,
];
