//! The nine scenes: their words, colours, sliders and suggested widgets.
//! `c` feeds the artwork; `ui` colours the widgets and the hub, so both always match the wallpaper.
use crate::state::{Face, Kind, Material};

pub type Hex = u32;

#[derive(Clone, Copy)]
pub struct Ui { pub bg: Hex, pub panel: Hex, pub ink: Hex, pub accent: Hex, pub on_accent: Hex, /** Text set straight on the wallpaper. */ pub bare: Hex }
pub struct Variant { pub name: &'static str, pub c: [Hex; 5], pub ui: Ui }
pub struct Look { pub kind: Kind, pub fx: f32, pub fy: f32, pub material: Option<Material>, pub scale: f32, pub face: Face }
pub struct Scene {
    pub id: &'static str, pub name: &'static str, pub about: &'static str,
    pub params: [(&'static str, f32); 3], pub variants: [Variant; 3], pub look: &'static [Look],
}

const fn look(kind: Kind, fx: f32, fy: f32, material: Option<Material>, scale: f32, face: Face) -> Look { Look { kind, fx, fy, material, scale, face } }

pub static SCENES: [Scene; 9] = [
    Scene {
        id: "ryu", name: "Ryū", about: "A dragon that follows your pointer through the clouds.",
        params: [("Speed", 0.5), ("Length", 0.6), ("Clouds", 0.6)],
        variants: [
            Variant { name: "Celadon", c: [0x9cc4b2, 0xe0432c, 0x16264a, 0xf0b73c, 0xf3efe2], ui: Ui { bg: 0xb9d5c7, panel: 0xe9f1ea, ink: 0x14213f, accent: 0xd83a24, on_accent: 0xffffff, bare: 0x14213f } },
            Variant { name: "Midnight", c: [0x1b2157, 0xf3dca0, 0xe1503a, 0xf3c65a, 0x39459a], ui: Ui { bg: 0x1f2660, panel: 0x2c3679, ink: 0xf7ecd0, accent: 0xf0684f, on_accent: 0x1b2157, bare: 0xf7ecd0 } },
            Variant { name: "Gold leaf", c: [0xdba637, 0xa81f1c, 0x0f3d3e, 0xee6a3b, 0xf6dfa0], ui: Ui { bg: 0xe5b956, panel: 0xf7e2a8, ink: 0x0d3233, accent: 0xa81f1c, on_accent: 0xffffff, bare: 0x0d3233 } },
        ],
        look: &[look(Kind::Clock, 0.09, 0.06, None, 1.0, Face::Poster), look(Kind::Weather, 0.97, 0.06, None, 1.0, Face::Poster), look(Kind::Tasks, 0.97, 0.56, None, 1.0, Face::Poster), look(Kind::Media, 0.09, 0.94, None, 1.0, Face::Poster)],
    },
    Scene {
        id: "tide", name: "Tide", about: "Seigaiha waves, every scale rising on its own.",
        params: [("Speed", 0.4), ("Scale size", 0.5), ("Swell", 0.6)],
        variants: [
            Variant { name: "Indigo", c: [0x173a8c, 0x2f6fd0, 0xeaf2f4, 0xe8573f, 0x0f2560], ui: Ui { bg: 0xa9c6ee, panel: 0xeaf2f4, ink: 0x10265f, accent: 0xe04a31, on_accent: 0xffffff, bare: 0xffffff } },
            Variant { name: "Coral", c: [0xef6a5a, 0xf79d84, 0xfff1e4, 0x1f5f6b, 0xc23f45], ui: Ui { bg: 0xf7a592, panel: 0xfff1e4, ink: 0x5a1524, accent: 0x17606c, on_accent: 0xffffff, bare: 0x5a1524 } },
            Variant { name: "Matcha", c: [0x4f7d43, 0x8fb35f, 0xf4f3d9, 0xe79a2d, 0x2c5236], ui: Ui { bg: 0x8fb35f, panel: 0xf4f3d9, ink: 0x1f3d29, accent: 0x2c5236, on_accent: 0xffffff, bare: 0xfffce0 } },
        ],
        look: &[look(Kind::Clock, 0.5, 0.42, Some(Material::Solid), 1.25, Face::Poster), look(Kind::Sound, 0.5, 0.93, Some(Material::Solid), 1.0, Face::Poster)],
    },
    Scene {
        id: "papercut", name: "Papercut", about: "Stacked paper, cut into slow islands.",
        params: [("Speed", 0.35), ("Layers", 0.5), ("Depth", 0.6)],
        variants: [
            Variant { name: "Lagoon", c: [0x0b4f6c, 0x1a8f9c, 0x7fd1b9, 0xf6e8b1, 0xf28f5b], ui: Ui { bg: 0x7fd1b9, panel: 0xf6edc6, ink: 0x083a50, accent: 0xe5703a, on_accent: 0xffffff, bare: 0x083a50 } },
            Variant { name: "Plum", c: [0x3b1445, 0x7a2a68, 0xc94f7c, 0xf59a86, 0xfde2b8], ui: Ui { bg: 0xf3a48f, panel: 0xfde6cf, ink: 0x3b1445, accent: 0xc13e6e, on_accent: 0xffffff, bare: 0x3b1445 } },
            Variant { name: "Snow", c: [0xc3cfdd, 0xd6dfe9, 0xe6ecf2, 0xf3f6f9, 0xffffff], ui: Ui { bg: 0xd6dfe9, panel: 0xffffff, ink: 0x24344c, accent: 0x2a5bd7, on_accent: 0xffffff, bare: 0x24344c } },
        ],
        look: &[look(Kind::Clock, 0.09, 0.92, None, 1.0, Face::Words), look(Kind::Calendar, 0.97, 0.06, None, 1.0, Face::Poster), look(Kind::Focus, 0.97, 0.9, None, 1.0, Face::Poster)],
    },
    Scene {
        id: "koi", name: "Koi", about: "A pond that ripples when you click the desktop.",
        params: [("Speed", 0.45), ("Fish", 0.5), ("Lily pads", 0.5)],
        variants: [
            Variant { name: "Deep pool", c: [0x0e5a5e, 0x1d8078, 0xf6f1e6, 0xee5a2c, 0x5fa861], ui: Ui { bg: 0x8cc9bb, panel: 0xf1f3e6, ink: 0x0b3b40, accent: 0xe04c1e, on_accent: 0xffffff, bare: 0xf6f1e6 } },
            Variant { name: "Lilac", c: [0x8d86c9, 0xb5addf, 0xfffaf3, 0xf0688a, 0x5f9e8f], ui: Ui { bg: 0xbdb6e6, panel: 0xfbf7ff, ink: 0x2f2a63, accent: 0xd2416a, on_accent: 0xffffff, bare: 0x2f2a63 } },
            Variant { name: "Ink", c: [0xd8dcd6, 0xeceee8, 0x22262b, 0xd3352b, 0x7d8a80], ui: Ui { bg: 0xd8dcd6, panel: 0xf7f8f4, ink: 0x1d2126, accent: 0xc92d24, on_accent: 0xffffff, bare: 0x1d2126 } },
        ],
        look: &[look(Kind::Note, 0.09, 0.08, None, 1.0, Face::Poster), look(Kind::Clock, 0.96, 0.9, None, 1.0, Face::Dial)],
    },
    Scene {
        id: "rain", name: "Night bus", about: "Rain on the window, city lights behind it.",
        params: [("Speed", 0.5), ("Rain", 0.6), ("Lights", 0.6)],
        variants: [
            Variant { name: "Downtown", c: [0x101b3d, 0x2b3f7e, 0xff9d4d, 0xff4f6d, 0x6fd3ff], ui: Ui { bg: 0x1a2751, panel: 0x26366a, ink: 0xf4efe6, accent: 0xffa257, on_accent: 0x101b3d, bare: 0xf4efe6 } },
            Variant { name: "Garden", c: [0x0d3331, 0x23665a, 0xffd97a, 0x8ee09b, 0xf27f63], ui: Ui { bg: 0x15443f, panel: 0x1f5a51, ink: 0xf6f1db, accent: 0xffd06a, on_accent: 0x0d3331, bare: 0xf6f1db } },
            Variant { name: "Neon", c: [0x2a0f4a, 0x5b1f86, 0xff5fc8, 0x5ce1ff, 0xffd23f], ui: Ui { bg: 0x381560, panel: 0x4d2180, ink: 0xfbeaff, accent: 0xff74cf, on_accent: 0x2a0f4a, bare: 0xfbeaff } },
        ],
        look: &[look(Kind::Clock, 0.5, 0.4, None, 1.2, Face::Pixel), look(Kind::Media, 0.5, 0.92, Some(Material::Bare), 1.0, Face::Poster)],
    },
    Scene {
        id: "valley", name: "Valley", about: "Ridge after ridge, with weather between them.",
        params: [("Speed", 0.35), ("Sun height", 0.55), ("Mist", 0.55)],
        variants: [
            Variant { name: "First light", c: [0x6fa3c7, 0xf9c9a4, 0x8fa6c4, 0x23405f, 0xfff0c9], ui: Ui { bg: 0xf4c6a8, panel: 0xfdeadb, ink: 0x1f3a57, accent: 0xc7492f, on_accent: 0xffffff, bare: 0x1f3a57 } },
            Variant { name: "Ember", c: [0x5c2a6b, 0xff8a4c, 0xa5456b, 0x2c1440, 0xffe07a], ui: Ui { bg: 0xf79a6c, panel: 0xffdfbd, ink: 0x331646, accent: 0x5c2a6b, on_accent: 0xffffff, bare: 0xffeac4 } },
            Variant { name: "Moonrise", c: [0x10244d, 0x4d7aa8, 0x38598a, 0x0a1833, 0xf4f1dd], ui: Ui { bg: 0x1c386b, panel: 0x2a4c85, ink: 0xeef2e6, accent: 0xf0dc92, on_accent: 0x10244d, bare: 0xeef2e6 } },
        ],
        look: &[look(Kind::Clock, 0.5, 0.16, None, 1.0, Face::Poster), look(Kind::Weather, 0.09, 0.92, None, 1.0, Face::Poster), look(Kind::Calendar, 0.97, 0.9, None, 1.0, Face::Poster)],
    },
    Scene {
        id: "silk", name: "Silk", about: "Heavy cloth, folding in no hurry.",
        params: [("Speed", 0.35), ("Folds", 0.5), ("Sheen", 0.6)],
        variants: [
            Variant { name: "Cinnabar", c: [0x7d0f1f, 0xd92f2f, 0xff8a66, 0xffd9c2, 0x4a0716], ui: Ui { bg: 0xf59a83, panel: 0xffe6da, ink: 0x4a0716, accent: 0xa8182a, on_accent: 0xffffff, bare: 0xffe6d8 } },
            Variant { name: "Oyster", c: [0xa79fae, 0xd9d0d4, 0xf3e9e4, 0xffffff, 0x857b91], ui: Ui { bg: 0xd9d0d4, panel: 0xfaf5f3, ink: 0x39304a, accent: 0x7a4fb0, on_accent: 0xffffff, bare: 0x39304a } },
            Variant { name: "Peacock", c: [0x053f56, 0x087f8c, 0x3bceac, 0xd8fff0, 0x042a40], ui: Ui { bg: 0x6fd2bb, panel: 0xd8fff0, ink: 0x043144, accent: 0x066b78, on_accent: 0xffffff, bare: 0xd8fff0 } },
        ],
        look: &[look(Kind::Clock, 0.5, 0.5, None, 1.4, Face::Poster)],
    },
    Scene {
        id: "mercury", name: "Mercury", about: "Liquid metal that reaches for the pointer.",
        params: [("Speed", 0.4), ("Pull", 0.6), ("Colour", 0.5)],
        variants: [
            Variant { name: "Studio", c: [0xc9ccd4, 0xf2f3f6, 0x3a4356, 0xff6a3d, 0x5a8cff], ui: Ui { bg: 0xd3d6de, panel: 0xf6f7f9, ink: 0x262d3d, accent: 0xd9481c, on_accent: 0xffffff, bare: 0x262d3d } },
            Variant { name: "Candy", c: [0xffb3c7, 0xffe3ea, 0x8a2f6b, 0xffcf3f, 0x4fd0e0], ui: Ui { bg: 0xffb3c7, panel: 0xfff0f4, ink: 0x5c1a47, accent: 0xb3246f, on_accent: 0xffffff, bare: 0x5c1a47 } },
            Variant { name: "Eclipse", c: [0x241a52, 0x5a45b8, 0x0d0828, 0xff7ac0, 0x66e0ff], ui: Ui { bg: 0x33266d, panel: 0x453593, ink: 0xf2edff, accent: 0xff92cc, on_accent: 0x241a52, bare: 0xf2edff } },
        ],
        look: &[look(Kind::Clock, 0.09, 0.08, None, 1.0, Face::Poster), look(Kind::System, 0.96, 0.92, Some(Material::Solid), 1.0, Face::Poster)],
    },
    Scene {
        id: "train", name: "Last train", about: "A city across the water, still awake.",
        params: [("Speed", 0.4), ("Lit windows", 0.5), ("Moon size", 0.5)],
        variants: [
            Variant { name: "Blue hour", c: [0x24407f, 0xf29b8b, 0x1c2c5c, 0xffd98a, 0xfff3d6], ui: Ui { bg: 0x334d8c, panel: 0x46619f, ink: 0xfff1dd, accent: 0xffc56e, on_accent: 0x1c2c5c, bare: 0xfff1dd } },
            Variant { name: "Teal", c: [0x0f4d58, 0x8fd0b8, 0x0b3340, 0xffcf70, 0xf8f5dc], ui: Ui { bg: 0x1b626b, panel: 0x2b7980, ink: 0xf5f6e2, accent: 0xffcf70, on_accent: 0x0b3340, bare: 0xf5f6e2 } },
            Variant { name: "Rose", c: [0xa8406a, 0xffc08f, 0x4a1c4e, 0xfff0a8, 0xfff6dc], ui: Ui { bg: 0xf2a08f, panel: 0xffe2cc, ink: 0x4a1c4e, accent: 0xa03163, on_accent: 0xffffff, bare: 0xfff3d6 } },
        ],
        look: &[look(Kind::Clock, 0.5, 0.08, None, 1.0, Face::Poster), look(Kind::Sound, 0.5, 0.96, None, 1.0, Face::Poster), look(Kind::System, 0.09, 0.94, None, 1.0, Face::Poster)],
    },
];
