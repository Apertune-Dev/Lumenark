use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;

use chrono::SubsecRound;
use image::{Rgb, RgbImage};
use keyring_core::CredentialStore;
use lumenark_core::{
    ApiKey, CaptureTimeDetails, CaptureTimeProvenance, Description, FeedbackChoice, ImageId,
    WatermarkConfig,
};
use lumenark_hub::HubAddress;
use lumenark_image::photo_info;
use serde_json::{Value, json};

use super::*;
use crate::ApiKeyStore;
use crate::open_photo::open_image;

const KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const TITLE: &str = "Secret title";

/// The part of a Hub that galleries need.
#[derive(Default)]
struct FakeHub {
    /// All requests except for pictures, with their content.
    requests: Vec<(String, Value)>,
    /// Photo and picture.
    pictures: Vec<(Uuid, Vec<u8>)>,
    photos: Vec<Uuid>,
    /// Links that work: ID and collection.
    shares: Vec<(Uuid, Uuid)>,
    /// Statuses for the next requests. 200 does what is asked, and 0 as well, but without an answer.
    failures: Vec<u16>,
    /// How long to wait after a failure. At least a second.
    busy_seconds: u32,
    /// The answer about the feedback of any link.
    feedback: Value,
    /// Refuse larger pictures.
    max_bytes: Option<usize>,
}

impl FakeHub {
    fn answer(&mut self, line: &str, body: &[u8]) -> Option<(u16, Value)> {
        let error = |status, code: &str| Some((status, json!({"error": {"code": code}})));
        let failure = (!self.failures.is_empty()).then(|| self.failures.remove(0));
        match failure {
            Some(429) => return error(429, "rate_limited"),
            None | Some(0 | 200) => {}
            Some(404) => return error(404, "not_found"),
            Some(status) => return error(status, "failed"),
        }
        let (method, path) = line.split_once(" /api/v1/").unwrap();
        let path: Vec<_> = path.split(['/', '?']).collect();
        let id = |text: &str| text.parse::<Uuid>().unwrap();
        let new = Uuid::new_v4();
        let json_body: Value = serde_json::from_slice(body).unwrap_or_default();
        self.requests.push((line.to_string(), json_body.clone()));
        let answer = match (method, &path[..]) {
            ("POST", ["collections"]) => (201, json!({"id": new})),
            ("POST", ["collections", _, "photos"]) => {
                self.photos.push(new);
                (201, json!({"id": new}))
            }
            ("PUT", ["photos", photo, "rendition", _]) => {
                if !self.photos.contains(&id(photo)) {
                    return error(404, "not_found");
                }
                if self.max_bytes.is_some_and(|max| body.len() > max) {
                    return error(413, "too_large");
                }
                self.pictures.push((id(photo), body.to_vec()));
                (200, json!({}))
            }
            ("GET", ["shares"]) => {
                let shares = self.shares.iter().map(|(share, collection)| {
                    let time = "2027-01-01T10:00:00Z";
                    json!({"id": share, "collection_id": collection, "expires_at": time,
                           "created_at": time, "revoked": false})
                });
                (200, shares.collect())
            }
            ("POST", ["shares"]) => {
                let collection = id(json_body["collection_id"].as_str().unwrap());
                self.shares.push((new, collection));
                (201, json!({"id": new, "url": "/s/T0KEN"}))
            }
            ("DELETE", ["shares", share]) => {
                self.shares.retain(|(other, _)| *other != id(share));
                (204, Value::Null)
            }
            ("GET", ["shares", _, "contributions"]) => (200, self.feedback.clone()),
            _ => return error(400, "unknown"),
        };
        (failure != Some(0)).then_some(answer)
    }
}

fn handle(hub: &Mutex<FakeHub>, mut stream: TcpStream) {
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return;
    }
    let mut length = 0;
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        let header = header.trim().to_lowercase();
        if header.is_empty() {
            break;
        }
        if let Some(value) = header.strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let line = line.trim().trim_end_matches(" HTTP/1.1");
    let mut hub = hub.lock().unwrap();
    let (answer, seconds) = (hub.answer(line, &body), hub.busy_seconds.max(1));
    drop(hub);
    if let Some((status, body)) = answer {
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let length = body.len();
        let head =
            format!("HTTP/1.1 {status} X\r\nContent-Length: {length}\r\nRetry-After: {seconds}");
        // A cancelled request has hung up.
        let _ = write!(stream, "{head}\r\nConnection: close\r\n\r\n{body}");
    }
}

struct Setup {
    dir: tempfile::TempDir,
    catalog: Catalog,
    renderer: Renderer,
    runtime: tokio::runtime::Runtime,
    hub: Arc<Mutex<FakeHub>>,
    connection: HubConnection,
    photos: Vec<(ImageId, String)>,
}

impl Setup {
    /// Photos with a title and a location.
    fn new(count: usize) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let hub = Arc::new(Mutex::new(FakeHub::default()));
        let shared = Arc::clone(&hub);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                handle(&shared, stream.unwrap());
            }
        });
        let address = HubAddress::parse("127.0.0.1", Some(port)).unwrap();
        let open = || -> keyring_core::Result<Arc<CredentialStore>> {
            Ok(keyring_core::mock::Store::new()?)
        };
        let keys = Arc::new(ApiKeyStore::with_keychain(open));
        let connection = HubConnection::new(address, Arc::clone(&keys), Vec::new());
        keys.save_permanently(&connection.key_name(), &ApiKey::new(KEY).unwrap())
            .unwrap();

        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();
        let renderer = Renderer::cpu();
        let photos = (0..count).map(|index| {
            let label = format!("{index}.png");
            let path = dir.path().join(&label);
            let gray = RgbImage::from_pixel(400, 200, Rgb([100; 3]));
            gray.save(&path).unwrap();
            let session = open_image(Some(&catalog), &renderer, &path).unwrap();
            let id = session.image_ref().id;
            let description = Description {
                title: Some(TITLE.into()),
                location: Some([52.51627, 13.37772]),
                ..Description::default()
            };
            catalog
                .change_descriptions(&[id], |_, current| *current = description.clone())
                .unwrap();
            (id, label)
        });
        let photos = photos.collect();
        Self {
            dir,
            catalog,
            renderer,
            runtime: tokio::runtime::Runtime::new().unwrap(),
            hub,
            connection,
            photos,
        }
    }

    fn gallery(&self) -> Gallery {
        // Whole seconds, because tests look for the digits of a location in what is sent.
        let now = Utc::now().trunc_subsecs(0);
        Gallery {
            id: Uuid::new_v4(),
            server: self.connection.server().into(),
            name: "Wedding".into(),
            rights: VisitorRights::Comment,
            brings_back: FeedbackChoice::default(),
            expires_at: now + TimeDelta::days(30),
            metadata: GalleryMetadata::default(),
            pictures: GalleryPictures::default(),
            state: GalleryState::Publishing,
            problem: None,
            created_at: now,
            collection: None,
            share: None,
            link: None,
            has_all_feedback: false,
        }
    }

    fn publish(&self) {
        let progress = PublishProgress::default();
        self.publish_with(&progress);
    }

    fn publish_with(&self, progress: &PublishProgress) {
        let runtime = self.runtime.handle();
        (self.connection)
            .publish(&self.catalog, &self.renderer, runtime, progress)
            .unwrap();
    }

    fn start(&self, gallery: &Gallery) {
        self.catalog
            .publish_photos(gallery, &self.photos, None)
            .unwrap();
    }

    fn stored(&self, gallery: &Gallery) -> Gallery {
        self.catalog.gallery(gallery.id).unwrap().unwrap()
    }

    fn states(&self, gallery: &Gallery) -> Vec<GalleryPhotoState> {
        let photos = self.catalog.gallery_photos(gallery.id).unwrap();
        photos.iter().map(|photo| photo.state).collect()
    }

    fn hub(&self) -> std::sync::MutexGuard<'_, FakeHub> {
        self.hub.lock().unwrap()
    }

    /// A picture that the Hub got, as a file.
    fn received(&self, index: usize) -> PathBuf {
        let path = self.dir.path().join("received.jpg");
        std::fs::write(&path, &self.hub().pictures[index].1).unwrap();
        path
    }
}

#[test]
fn test_publish_photos_and_then_the_link() {
    let setup = Setup::new(2);
    let mut gallery = setup.gallery();
    gallery.pictures.long_edge = 100;
    setup.start(&gallery);
    let progress = PublishProgress::default();
    setup.publish_with(&progress);

    let stored = setup.stored(&gallery);
    assert_eq!(stored.state, GalleryState::Ready);
    let link = format!("{}/s/T0KEN", setup.connection.server());
    assert_eq!(stored.link, Some(link));
    assert_eq!(setup.states(&gallery), [GalleryPhotoState::Sent; 2]);
    let status = progress.status();
    assert_eq!((status.done, status.total), (2, 2));
    {
        let hub = setup.hub();
        assert_eq!(hub.pictures.len(), 2);
        let last = hub.requests.last().unwrap();
        assert_eq!(last.0, "POST /api/v1/shares");
        assert_eq!(last.1["tier"], "comment");
        assert_eq!(last.1["allow_location"], false);
    }
    assert_eq!(
        image::image_dimensions(setup.received(0)).unwrap(),
        (100, 50)
    );
}

#[test]
fn test_only_chosen_metadata_is_sent() {
    let setup = Setup::new(1);
    let mut gallery = setup.gallery();
    gallery.metadata = GalleryMetadata {
        title: false,
        caption: false,
        capture_time: false,
        camera: false,
        copyright: false,
        location: false,
    };
    setup.start(&gallery);
    setup.publish();
    let has_secrets = |bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes);
        ["Secret", "52.5", "52,30", "GPS"].map(|secret| text.contains(secret))
    };
    {
        let hub = setup.hub();
        for (_, body) in &hub.requests {
            assert_eq!(has_secrets(body.to_string().as_bytes()), [false; 4]);
        }
        assert_eq!(has_secrets(&hub.pictures[0].1), [false; 4]);
    }
    let info = photo_info(&setup.received(0)).unwrap();
    assert_eq!((info.exif.location, info.exif.title), (None, None));

    // The same with everything, so that this test would find it.
    let mut open = setup.gallery();
    open.metadata.location = true;
    setup.start(&open);
    setup.publish();
    let hub = setup.hub();
    let request = hub.requests.iter().rev();
    let mut request = request.filter(|(line, _)| line.ends_with("/photos"));
    let body = &request.next().unwrap().1;
    assert_eq!(body["title"], TITLE);
    assert_eq!(body["metadata"]["Location"], "52.51627, 13.37772");
    assert_eq!(hub.requests.last().unwrap().1["allow_location"], true);
    assert!(has_secrets(&hub.pictures[1].1)[..2].contains(&true));
}

#[test]
fn test_location_stays_out_if_only_the_rest_is_chosen() {
    let setup = Setup::new(1);
    let gallery = setup.gallery();
    assert!(!gallery.metadata.location);
    setup.start(&gallery);
    setup.publish();
    let info = photo_info(&setup.received(0)).unwrap();
    assert_eq!(info.exif.location, None);
    let hub = setup.hub();
    let xmp = info.xmp.unwrap_or_default();
    assert!(xmp.contains(TITLE) && !xmp.contains("GPS"), "{xmp}");
    for (_, body) in &hub.requests {
        let body = body.to_string();
        assert!(!body.contains("52.5") && !body.contains("Location"));
    }
}

#[test]
fn test_watermark_is_in_the_picture() {
    let setup = Setup::new(1);
    let gallery = setup.gallery();
    let watermark = WatermarkConfig {
        text: "PROOF".into(),
        scale: 0.2,
        opacity: 1.0,
        ..WatermarkConfig::default()
    };
    (setup.catalog)
        .publish_photos(&gallery, &setup.photos, Some(&watermark))
        .unwrap();
    // Added from another project while the first one waits.
    (setup.catalog).publish_photos(&gallery, &[], None).unwrap();
    setup.publish();
    let picture = image::open(setup.received(0)).unwrap().to_luma8();
    assert!(picture.pixels().any(|pixel| pixel.0[0] > 200));
}

#[test]
fn test_busy_hub_and_lost_answers_do_not_fail_photos() {
    let setup = Setup::new(1);
    let gallery = setup.gallery();
    setup.start(&gallery);
    // Gallery, photo without an answer, photo again, picture, links, and a new link without an
    // answer.
    setup.hub().failures = vec![429, 200, 0, 200, 500, 200, 200, 0];
    let progress = PublishProgress::default();
    setup.publish_with(&progress);
    assert_eq!(setup.states(&gallery), [GalleryPhotoState::Sent]);
    assert_eq!(setup.stored(&gallery).state, GalleryState::Ready);
    assert_eq!(progress.status().waiting, None);
    let hub = setup.hub();
    assert!(hub.failures.is_empty());
    // One entry has no picture. The link that nobody knows does not work any more.
    assert_eq!((hub.photos.len(), hub.pictures.len()), (2, 1));
    assert_eq!(hub.shares.len(), 1);
    assert_eq!(setup.stored(&gallery).share, Some(hub.shares[0].0));
}

#[test]
fn test_publishing_goes_on_after_a_restart() {
    let setup = Setup::new(2);
    let gallery = setup.gallery();
    setup.start(&gallery);
    // The first photo is sent, and then the Hub is busy. This ends when it is noticed.
    setup.hub().busy_seconds = 60;
    setup.hub().failures = vec![200, 200, 200, 429];
    let progress = PublishProgress::default();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while progress.status().waiting.is_none() {
                std::thread::sleep(Duration::from_millis(5));
            }
            progress.cancel();
        });
        setup.publish_with(&progress);
    });
    let states = [GalleryPhotoState::Sent, GalleryPhotoState::Waiting];
    assert_eq!(setup.states(&gallery), states);
    assert_eq!(setup.stored(&gallery).state, GalleryState::Publishing);
    assert!(setup.hub().shares.is_empty());

    setup.publish();
    assert_eq!(setup.states(&gallery), [GalleryPhotoState::Sent; 2]);
    assert!(setup.stored(&gallery).link.is_some());
    assert_eq!(setup.hub().pictures.len(), 2);
}

#[test]
fn test_publishing_again_replaces_the_picture() {
    let setup = Setup::new(1);
    let gallery = setup.gallery();
    setup.start(&gallery);
    setup.publish();
    let link = setup.stored(&gallery).link;
    setup.start(&gallery);
    setup.publish();
    {
        let hub = setup.hub();
        assert_eq!(hub.pictures[0].0, hub.pictures[1].0);
        assert_eq!((hub.photos.len(), hub.shares.len()), (1, 1));
    }
    assert_eq!(setup.stored(&gallery).link, link);

    // Somebody deleted it on the Hub.
    setup.hub().photos.clear();
    setup.start(&gallery);
    setup.publish();
    assert_eq!(setup.states(&gallery), [GalleryPhotoState::Sent]);
    assert_eq!(setup.hub().pictures.len(), 3);
}

#[test]
fn test_photo_that_fails_does_not_stop_the_others() {
    let setup = Setup::new(2);
    let gallery = setup.gallery();
    setup.start(&gallery);
    std::fs::remove_file(setup.dir.path().join("0.png")).unwrap();
    setup.publish();
    let states = [GalleryPhotoState::Failed, GalleryPhotoState::Sent];
    assert_eq!(setup.states(&gallery), states);
    assert!(setup.stored(&gallery).link.is_some());

    // Without any photo, there is no link.
    let empty = setup.gallery();
    setup.start(&empty);
    setup.hub().max_bytes = Some(10);
    setup.publish();
    let stored = setup.stored(&empty);
    assert_eq!((stored.state, stored.link), (GalleryState::Paused, None));
    let photos = setup.catalog.gallery_photos(empty.id).unwrap();
    let problem = photos[1].problem.as_deref().unwrap();
    assert!(problem.contains("smaller size"), "{problem}");
}

#[test]
fn test_gallery_is_paused_without_access() {
    let setup = Setup::new(1);
    let gallery = setup.gallery();
    setup.start(&gallery);
    setup.hub().failures = vec![200, 401];
    setup.publish();
    let stored = setup.stored(&gallery);
    assert_eq!(stored.state, GalleryState::Paused);
    assert!(stored.problem.unwrap().contains("Connect it again"));
    assert_eq!(setup.states(&gallery), [GalleryPhotoState::Waiting]);
}

#[test]
fn test_time_is_sent_with_its_zone_or_as_text() {
    let mut known = PhotoMetadata {
        captured_at: "2026-05-01T14:03:00".parse().ok(),
        ..PhotoMetadata::default()
    };
    let chosen = GalleryMetadata::default();
    let details = |known: &PhotoMetadata, chosen| {
        let details = details_for_visitors(known, &Shot::default(), chosen);
        (details.capture_time, details.metadata.get(TAKEN).cloned())
    };
    let text = Some("2026-05-01 14:03".to_string());
    assert_eq!(details(&known, chosen), (None, text));
    let mut zone = CaptureTimeDetails::new(CaptureTimeProvenance::User);
    zone.offset_seconds = Some(7200);
    known.capture_time_details = Some(zone);
    let time = "2026-05-01T12:03:00Z".parse().ok();
    assert_eq!(details(&known, chosen), (time, None));
    known.capture_time_is_estimated = true;
    assert_eq!(details(&known, chosen), (None, None));
}

#[test]
fn test_feedback_is_kept_apart_from_the_users_own_values() {
    let setup = Setup::new(1);
    let gallery = Gallery {
        rights: VisitorRights::CommentAndRate,
        ..setup.gallery()
    };
    setup.start(&gallery);
    setup.publish();
    let photo = setup.hub().photos[0];
    let entry = |name: &str, value: Value, time: &str, hidden: &str| {
        json!({"id": Uuid::new_v4(), "photo_id": photo, "author_name": "Anna",
               name: value, time: "2026-12-27T10:00:00Z", hidden: false})
    };
    setup.hub().feedback = json!({
        "comments": [entry("body", json!("Words of a visitor"), "created_at", "tombstone")],
        "ratings": [entry("value", json!(2), "updated_at", "hidden")],
        "color_tags": [entry("color", json!("red"), "updated_at", "hidden")],
    });
    let (id, _) = setup.photos[0];
    let catalog = &setup.catalog;
    catalog.set_rating(&[id], 4).unwrap();
    let ask = || {
        let galleries = catalog.galleries().unwrap();
        let received = setup.runtime.block_on(setup.connection.feedback(galleries));
        assert_eq!(received.problem, None);
        assert_eq!(received.asked, [gallery.id]);
        received.store(catalog).unwrap()
    };
    assert_eq!(ask(), 3);
    assert_eq!(ask(), 0);
    assert_eq!(catalog.feedback(id).unwrap().len(), 3);
    assert!(!setup.stored(&gallery).has_all_feedback);

    let image = catalog.image(id).unwrap();
    assert_eq!((image.rating, image.label), (4, None));
    assert!(catalog.comments(id).unwrap().is_empty());
    let naming = crate::SidecarNaming::default();
    crate::save_sidecars(catalog, &[id], naming).unwrap();
    // Published pictures have the same metadata as exports.
    setup.start(&gallery);
    setup.publish();
    let mut files: Vec<_> = std::fs::read_dir(setup.dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|name| name == "xmp"))
        .collect();
    assert_eq!(files.len(), 1);
    files.push(setup.received(1));
    for path in files {
        let content = std::fs::read(&path).unwrap();
        let content = String::from_utf8_lossy(&content);
        assert!(!content.contains("visitor") && !content.contains("Anna"));
    }

    // Asked once more after the end, and not again.
    let end = |gallery: &mut Gallery| gallery.state = GalleryState::Ended;
    catalog.change_gallery(gallery.id, end).unwrap();
    assert!(setup.stored(&gallery).can_have_feedback(Utc::now()));
    ask();
    assert!(!setup.stored(&gallery).can_have_feedback(Utc::now()));
}

#[test]
fn test_problems_with_feedback_keep_what_is_here() {
    let setup = Setup::new(1);
    let (first, second) = (setup.gallery(), setup.gallery());
    for gallery in [&first, &second] {
        setup.start(gallery);
    }
    setup.publish();
    setup.hub().feedback = json!({"comments": [], "ratings": [], "color_tags": []});
    let ask = |failures: Vec<u16>| {
        setup.hub().failures = failures;
        let galleries = setup.catalog.galleries().unwrap();
        setup.runtime.block_on(setup.connection.feedback(galleries))
    };
    let received = ask(vec![200, 429]);
    assert_eq!(received.asked.len(), 1);
    assert!(matches!(received.problem, Some(HubError::Busy(_))));
    assert_eq!(ask(vec![]).asked.len(), 2);

    // The Hub was set up again after the end of one of them.
    let end = |gallery: &mut Gallery| gallery.state = GalleryState::Ended;
    setup.catalog.change_gallery(first.id, end).unwrap();
    let received = ask(vec![404, 404]);
    assert_eq!((received.asked.len(), received.problem.as_ref()), (2, None));
    assert_eq!(received.store(&setup.catalog).unwrap(), 0);
    assert!(setup.stored(&first).has_all_feedback);
    assert!(!setup.stored(&second).has_all_feedback);
}

#[test]
fn test_estimate() {
    let minutes = |photos| publish_estimate(photos).as_secs() / 60;
    assert_eq!([minutes(1), minutes(100), minutes(1000)], [0, 0, 3]);
}
