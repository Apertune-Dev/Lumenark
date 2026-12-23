use lumenark_core::LensCorrection;

use super::super::Warp;
use super::*;

fn shot(maker: &str, camera: &str, lens: &str, focal_length: f32, aperture: f32) -> Shot {
    Shot {
        camera_maker: Some(maker.into()),
        camera: Some(camera.into()),
        lens: Some(lens.into()),
        focal_length: Some(focal_length),
        aperture: Some(aperture),
        iso: None,
        shutter_speed: None,
        crop_factor: None,
    }
}

fn found(shot: &Shot) -> Option<&'static str> {
    LensDatabase::shared()
        .find(shot)
        .map(|lens| lens.name.as_str())
}

#[test]
fn test_find_lens_from_metadata() {
    for (maker, camera, lens, expected) in [
        (
            "Canon",
            "Canon EOS R5",
            "RF24-105mm F4 L IS USM",
            Some("Canon RF 24-105mm F4L IS USM"),
        ),
        // On an adapter.
        (
            "Canon",
            "Canon EOS R5",
            "EF24-70mm f/2.8L II USM",
            Some("Canon EF 24-70mm f/2.8L II USM"),
        ),
        // The first version of the lens has other optics.
        (
            "Canon",
            "Canon EOS 7D",
            "EF24-70mm f/2.8L USM",
            Some("Canon EF 24-70mm f/2.8L USM"),
        ),
        // Built in.
        (
            "SONY",
            "DSC-RX100",
            "",
            Some("Sony DSC-RX100 & compatibles (Standard)"),
        ),
        // Several lenses have these numbers.
        ("NIKON CORPORATION", "NIKON D4", "24.0-70.0 mm f/2.8", None),
        ("Canon", "Canon EOS 7D", "Homemade lens", None),
        ("Canon", "Canon EOS 7D", "", None),
        ("", "", "", None),
    ] {
        let shot = shot(maker, camera, lens, 24.0, 4.0);
        assert_eq!(found(&shot), expected, "{camera} with {lens}");
    }
    assert_eq!(found(&Shot::default()), None);
}

#[test]
fn test_names_in_the_database_are_found() {
    let database = LensDatabase::shared();
    assert!(database.lenses.len() > 1000 && database.cameras.len() > 1000);
    assert!(database.date.starts_with("20"), "{}", database.date);
    // Some lenses have equal names with different punctuation. Those are not found, but it
    // must never be another lens.
    let mut missing = 0;
    for lens in &database.lenses {
        let shot = Shot {
            lens: Some(lens.name.clone()),
            ..Shot::default()
        };
        match database.find(&shot) {
            None => missing += 1,
            Some(other) => assert_eq!(other.score(&lens.names[0]), Some(1.0), "{}", lens.name),
        }
    }
    assert!(missing < database.lenses.len() / 10, "{missing}");
}

/// Compares with what version 0.3.4 of the Lensfun library calculates from the same data,
/// for photos with 6000 x 4000 pixels.
#[test]
fn test_same_results_as_lensfun() {
    let database = LensDatabase::shared();
    // The second one was measured with a larger sensor than the camera has.
    let cases = [
        (
            shot("SONY", "DSC-RX100", "", 10.4, 1.8),
            1.05695,
            [[4515.648, 3010.409], [5681.822, 3787.403]],
            [[4516.178, 4516.202], [5683.613, 5681.808]],
            [1.16798, 2.32735],
        ),
        (
            shot(
                "Canon",
                "Canon EOS 7D",
                "EF24-70mm f/2.8L II USM",
                24.0,
                2.8,
            ),
            1.01946,
            [[4524.87, 3016.59], [5986.347, 3990.566]],
            [[4525.18, 4524.951], [5986.865, 5986.476]],
            [1.06115, 1.40711],
        ),
    ];
    for (shot, center, green, red_and_blue, light) in cases {
        let lens = database.find(&shot).unwrap();
        let correction = LensCorrection {
            profile: Some(database.profile(lens, &shot)),
            ..LensCorrection::default()
        };
        let mut warp = Warp::new(&correction, [6000, 4000]).unwrap();
        // Lensfun changes the size of the center.
        warp.scale = center;
        let mut only_light = warp;
        only_light.scale = 1.0;
        only_light.distortion = [0.0; 4];

        for (index, position) in [[4500.0, 3000.0], [5999.0, 3999.0]].into_iter().enumerate() {
            let is_close = |a: f32, b: f32| (a - b).abs() < 0.6;
            let ([red, middle, blue], _) = warp.source(position);
            let name = &lens.name;
            assert!(is_close(middle[0], green[index][0]), "{name}: {middle:?}");
            assert!(is_close(middle[1], green[index][1]), "{name}: {middle:?}");
            assert!(is_close(red[0], red_and_blue[index][0]), "{name}: {red:?}");
            assert!(
                is_close(blue[0], red_and_blue[index][1]),
                "{name}: {blue:?}"
            );
            let (_, gain) = only_light.source(position);
            // Lensfun measures from the center of the first pixel.
            assert!((gain / light[index] - 1.0).abs() < 0.005, "{name}: {gain}");
        }
    }
}

#[test]
fn test_values_between_measurements() {
    let at = |focal, value| Measured {
        focal,
        values: [value],
    };
    let measured = [at(20.0, 1.0), at(40.0, 3.0), at(50.0, 0.0)];
    let value = |focal| interpolate(&measured, focal).unwrap()[0];
    assert_eq!(
        [10.0, 20.0, 25.0, 40.0, 45.0, 99.0].map(value),
        [1.0, 1.0, 1.5, 3.0, 1.5, 0.0]
    );
    assert!(interpolate::<1>(&[], 20.0).is_none());

    let xml = r#"<lensdatabase><lens><maker>A</maker><model>B 20mm f/2</model><mount>M</mount>
        <cropfactor>1</cropfactor><calibration>
        <vignetting model="pa" focal="20" aperture="2" distance="1" k1="9" k2="0" k3="0"/>
        <vignetting model="pa" focal="20" aperture="2" distance="9" k1="-0.8" k2="0" k3="0"/>
        <vignetting model="pa" focal="20" aperture="4" distance="9" k1="-0.4" k2="0" k3="0"/>
        </calibration></lens></lensdatabase>"#;
    let database = LensDatabase::parse(xml).unwrap();
    let mut shot = shot("A", "C", "B 20mm f/2", 20.0, 8.0 / 3.0);
    let lens = database.find(&shot).unwrap();
    let vignetting = |shot: &Shot| database.profile(lens, shot).vignetting;
    assert!((vignetting(&shot).unwrap()[0] + 0.6).abs() < 1e-5);
    shot.aperture = Some(16.0);
    assert_eq!(vignetting(&shot), Some([-0.4, 0.0, 0.0]));
    shot.aperture = None;
    assert_eq!(vignetting(&shot), None);
}

#[test]
fn test_search() {
    let database = LensDatabase::shared();
    let shot = shot("Canon", "Canon EOS 7D", "", 24.0, 4.0);
    let names: Vec<_> = database
        .search("24-70 2.8", &shot)
        .iter()
        .map(|l| &l.name)
        .collect();
    assert!(names[0].starts_with("Canon EF 24-70mm") || names[0].contains("24-70"));
    assert!(
        names
            .iter()
            .any(|name| *name == "Canon EF 24-70mm f/2.8L II USM")
    );
    assert!(names.iter().all(|name| name.contains("2.8")));
    let mut unique = names.clone();
    unique.dedup();
    assert_eq!(unique, names);
    assert!(database.search("no such lens", &shot).is_empty());

    // Too small for this sensor.
    let full_frame = Shot {
        camera: Some("Canon EOS R5".into()),
        ..shot
    };
    assert!(
        database
            .named("Canon EF-S 18-55mm f/3.5-5.6 IS", &full_frame)
            .is_none()
    );
}

#[test]
fn test_damaged_database() {
    assert!(LensDatabase::parse("<lensdatabase>").is_err());
    let empty = LensDatabase::parse("<lensdatabase><lens/><camera/><mount/></lensdatabase>");
    assert!(empty.unwrap().lenses.is_empty());
}
