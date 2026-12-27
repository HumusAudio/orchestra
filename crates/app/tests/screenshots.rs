// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the screenshot catalogue (ADR-0041 S5). They run on Linux, Windows and macOS, in
//! memory, with no display: every scene must render on every platform, even though the guides'
//! files are generated on Linux only.
//!
//! No pixel is compared with a reference image: the scenes show an interface that still changes at
//! every step (ADR-0041 S5), and `tiny-skia` may round anti-aliased edges differently on x86 and ARM.
//! What is checked is what every screenshot must satisfy whatever it shows.

use std::collections::HashSet;

use orchestra_app::{SCALE, SCENES, Scene, ScreenshotError, render, theme};
use orchestra_ui::{Appearance, BuiltInTheme, ColorToken, CpuRenderer, Rect, ScorePaper};

/// Names are unique (one file each) and in kebab case (lower-case ASCII letters, digits and
/// single hyphens), so they are valid file names on every platform and case-insensitive file
/// systems cannot merge two of them.
#[test]
fn scene_names_are_unique_kebab_case_file_names() {
    let mut seen = HashSet::new();
    for scene in SCENES {
        let name = scene.name;
        assert!(seen.insert(name), "duplicate scene name `{name}`");
        assert!(!name.is_empty(), "empty scene name");
        assert!(
            name.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "`{name}` is not kebab case"
        );
        assert!(
            !name.starts_with('-') && !name.ends_with('-') && !name.contains("--"),
            "`{name}` has a stray hyphen"
        );
    }
}

/// Every scene renders at its logical size times the scale, is fully opaque (the guides' pages
/// must not show through), encodes as PNG, and renders identically twice in a row (nothing in a
/// scene depends on the clock, the system or a previous scene).
#[test]
fn every_scene_renders_opaque_and_deterministic() {
    let mut renderer = CpuRenderer::new(orchestra_text::Faces::bundled().unwrap());
    for scene in SCENES {
        let image = render(scene, &mut renderer).unwrap();
        let (width, height) = scene.device_size().unwrap();
        assert_eq!(
            (image.width(), image.height()),
            (width, height),
            "{}",
            scene.name
        );
        assert!(
            image
                .data()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel[3] == 255),
            "scene `{}` has translucent pixels",
            scene.name
        );
        // The PNG signature: the encoder really produced a PNG file.
        assert_eq!(
            image.encode_png().unwrap().get(..8),
            Some(&b"\x89PNG\r\n\x1a\n"[..])
        );
        // A fresh renderer, so leftover scratch state from the first render cannot hide a
        // difference.
        let again = render(
            scene,
            &mut CpuRenderer::new(orchestra_text::Faces::bundled().unwrap()),
        )
        .unwrap();
        assert!(
            image == again,
            "scene `{}` is not deterministic",
            scene.name
        );
    }
}

/// The screenshots use Studio's dark half, whatever the system says (ADR-0041 S3): a pixel near
/// the corner of every scene is one of the dark half's two window backgrounds. Not the corner
/// itself: the title bar's strip (F2.11b3) has the window's frame line there; 3 logical pixels in,
/// inside its resize band, is a background in every scene. Which background: `surface` where the
/// menu bar is drawn (Linux and Windows), `surface-sunken` on macOS, whose menus are the system's,
/// so the main window's score area (F2.21a1) reaches the window's top. The score is on the default
/// light paper (ADR-0062 SP2): the theme is the dark half with the light half's paper and ink, and
/// nothing else of it changed.
#[test]
fn screenshots_use_studio_dark() {
    let pair = *BuiltInTheme::Studio.pair();
    let dark = pair.dark;
    assert_eq!(theme(), pair.drawn(Appearance::Dark, ScorePaper::Light));
    assert_eq!(
        theme().color(ColorToken::Paper),
        pair.light.color(ColorToken::Paper)
    );
    let backgrounds = [ColorToken::Surface, ColorToken::SurfaceSunken].map(|token| {
        let color = dark.color(token);
        [color.r, color.g, color.b, 255]
    });
    for scene in SCENES {
        let image = render(
            scene,
            &mut CpuRenderer::new(orchestra_text::Faces::bundled().unwrap()),
        )
        .unwrap();
        let pixel = image.pixel(6, 6).unwrap();
        assert!(
            backgrounds.contains(&pixel),
            "scene `{}`: {pixel:?}",
            scene.name
        );
    }
}

/// A bad catalogue entry is a typed error, not a panic or a giant allocation.
#[test]
fn bad_sizes_are_rejected() {
    /// Records nothing.
    fn nothing(_: Rect, _: &mut orchestra_ui::DisplayList, _: &orchestra_app::SceneContext) {}
    for (width, height) in [(0.0, 10.0), (10.0, -1.0), (f32::NAN, 10.0), (1e9, 10.0)] {
        let scene = Scene {
            name: "bad",
            width,
            height,
            record: orchestra_app::Record::Plain(nothing),
        };
        let error = render(
            &scene,
            &mut CpuRenderer::new(orchestra_text::Faces::bundled().unwrap()),
        )
        .unwrap_err();
        assert!(matches!(error, ScreenshotError::Size { scene: "bad", .. }));
        assert!(error.to_string().contains("bad"));
    }
    // The scale the module documents.
    assert!((SCALE - 2.0).abs() < f32::EPSILON);
}

/// The main window's scene shows the score area (F2.21a1) with the notation view in it (F2.21a2,
/// ADR-0061): the new project's blank page, at 100 % wider than the narrow scene, so the paper is
/// at the area's centre, and the sunken backdrop just inside the area's top left corner (the gap
/// around the pages, NV5).
#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "pixel coordinates of a small, positive rectangle"
)]
fn the_main_window_shows_the_score_area() {
    let scene = SCENES
        .iter()
        .find(|scene| scene.name == "main-window")
        .unwrap();
    let image = render(
        scene,
        &mut CpuRenderer::new(orchestra_text::Faces::bundled().unwrap()),
    )
    .unwrap();
    // Where the area is: built the same way as the scene, at the same size.
    let context = orchestra_app::SceneContext::new().unwrap();
    let mut window = orchestra_app::MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    let mut list = orchestra_ui::DisplayList::new();
    orchestra_ui::WindowApp::layout(
        &mut window,
        Rect::from_origin_size(0.0, 0.0, scene.width, scene.height),
        &mut list,
    );
    let area = window.ui().rect(window.score_area()).unwrap();
    let paper = theme().color(ColorToken::Paper);
    let column = (f32::midpoint(area.x0, area.x1) * SCALE) as u32;
    // A quarter of the way down: the empty score's notice is over the middle (F2.22e2).
    let row = ((area.y0 + (area.y1 - area.y0) / 4.0) * SCALE) as u32;
    let [red, green, blue, _] = image.pixel(column, row).unwrap();
    assert_eq!((red, green, blue), (paper.r, paper.g, paper.b));
    let sunken = theme().color(ColorToken::SurfaceSunken);
    let [red, green, blue, _] = image
        .pixel(
            ((area.x0 + 2.0) * SCALE) as u32,
            ((area.y0 + 2.0) * SCALE) as u32,
        )
        .unwrap();
    assert_eq!((red, green, blue), (sunken.r, sunken.g, sunken.b));
}
