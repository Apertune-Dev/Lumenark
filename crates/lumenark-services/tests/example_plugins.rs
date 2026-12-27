//! Runs the plugins in `plugins/` in the whole pipeline. They must be compiled before:
//!
//! ```bash
//! cd plugins && cargo build --release --target wasm32-unknown-unknown && cd ..
//! cargo test -p lumenark-services --test example_plugins -- --ignored
//! ```

use std::path::PathBuf;

use lumenark_core::{ColorSpace, Layer, LayerType};
use lumenark_services::{
    BitDepth, EncodeOptions, OutputColor, OverwritePolicy, Plugins, Renderer, Thumbnails,
    add_layer, export_image_with_policy, new_effect, open_image, set_effect_value,
};

const OPTIONS: EncodeOptions = EncodeOptions {
    jpeg_quality: 90,
    color: OutputColor::Standard(ColorSpace::Srgb),
    bit_depth: BitDepth::Eight,
    is_lossless: false,
    is_hdr: false,
};

fn plugin(name: &str) -> PathBuf {
    let target = std::env::var_os("LUMENARK_PLUGINS").map_or_else(
        || {
            let plugins = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugins");
            plugins.join("target/wasm32-unknown-unknown/release")
        },
        PathBuf::from,
    );
    target.join(format!("{name}.wasm"))
}

#[test]
#[ignore = "needs the compiled plugins"]
fn test_example_plugins() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("photo.png");
    let image = image::RgbImage::from_fn(300, 200, |x, _| {
        image::Rgb(if x < 150 { [0; 3] } else { [255; 3] })
    });
    image.save(&source).unwrap();

    let mut plugins = Plugins::load(dir.path().join("plugins"));
    for name in ["glow", "duotone"] {
        let checked = Plugins::check_file(&plugin(name)).unwrap();
        plugins.install(checked).unwrap();
    }
    let renderer = Renderer::cpu();
    let mut session = open_image(None, &renderer, &source).unwrap();
    for id in ["dev.lumenark.glow", "dev.lumenark.duotone"] {
        let manifest = plugins.find(id).unwrap().manifest();
        add_layer(&mut session, Layer::effect(new_effect(manifest)));
    }
    let glow = session
        .graph()
        .layers
        .iter()
        .find(|layer| layer.name == "Glow")
        .unwrap()
        .id;
    let render = |session: &lumenark_services::ImageSession| {
        session.render_full(&renderer).unwrap().to_rgba8()
    };
    // Navy and cream far from the edge, and light from the right side near it.
    let result = render(&session);
    let shadows = result.get_pixel(10, 100).0;
    assert_eq!(shadows, [13, 26, 71, 255]);
    assert_eq!(result.get_pixel(290, 100).0, [252, 242, 214, 255]);
    assert!(result.get_pixel(140, 100)[0] > shadows[0] + 20);

    set_effect_value(&mut session, glow, "amount", Some(0.0)).unwrap();
    assert_eq!(render(&session).get_pixel(140, 100).0, shadows);

    // Thumbnails are made again when a plugin changes.
    let thumbnails = Thumbnails::new(dir.path().join("thumbnails"));
    let thumbnail = || {
        let (image, graph) = (session.image_ref(), session.graph());
        thumbnails.load(&renderer, image, graph).unwrap()
    };
    let with_effects = thumbnail();
    plugins.set_enabled("dev.lumenark.duotone", false).unwrap();
    assert!(thumbnail().get_pixel(10, 100).0 < with_effects.get_pixel(10, 100).0);
    plugins.set_enabled("dev.lumenark.duotone", true).unwrap();
    assert_eq!(thumbnail(), with_effects);

    // Exports must not leave out an effect without a word.
    plugins.set_enabled("dev.lumenark.glow", false).unwrap();
    let output = dir.path().join("export.png");
    let export = || {
        let options = OPTIONS;
        let policy = OverwritePolicy::Overwrite;
        export_image_with_policy(None, &renderer, &session, &output, options, policy)
    };
    assert!(export().unwrap_err().to_string().contains("Glow"));
    assert!(!output.exists());
    let is_effect = |layer: &&Layer| matches!(layer.layer_type, LayerType::Effect(_));
    assert_eq!(session.graph().layers.iter().filter(is_effect).count(), 2);
    plugins.set_enabled("dev.lumenark.glow", true).unwrap();
    export().unwrap();
}
