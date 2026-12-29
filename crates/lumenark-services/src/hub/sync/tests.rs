//! Several catalogs with a simulated Hub, which has the rule for conflicts of the real one.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;

use chrono::Utc;
use lumenark_catalog::{HistorySave, LibraryChange, SharedCounts, SharedSettings};
use lumenark_core::{
    ColorLabel, CustomFieldDefinition, CustomFieldValueUpdate, DescriptionText, EditGraph, Flag,
    FolderId, ImageFormat, ImageId, ImageRef, PhotoComment, SharedChange, SharedKind, SharedValue,
};
use rusqlite::Connection;

use super::*;

const SERVER: &str = "https://hub.example.com";

#[derive(Default)]
struct SimulatedHub {
    log: Vec<SharedChange>,
    /// What people may do who cannot change everything.
    rights: BTreeMap<&'static str, MemberRights>,
    deletes_files: bool,
}

const OWNER: SharedSettings = SharedSettings {
    rights: MemberRights::Owner,
    has_originals: true,
    deletes_files: false,
};

/// What goes wrong with the next request.
#[derive(Clone, Copy, PartialEq)]
enum Failure {
    None,
    Offline,
    /// The Hub does what it was asked for, but its answer is lost.
    LostAnswer,
}

/// The connection of one computer.
struct Link<'a> {
    hub: &'a mut SimulatedHub,
    author: &'a str,
    page: usize,
    failure: &'a mut dyn FnMut() -> Failure,
    /// Another computer sends this right before the next changes of this one.
    interruption: Option<SharedChange>,
}

fn offline() -> SyncError {
    SyncError::Hub(HubError::Connection {
        problem: lumenark_hub::ConnectionProblem::Raw("Offline".into()),
        may_have_arrived: true,
    })
}

impl Exchange for Link<'_> {
    fn receive(&mut self, _: Uuid, since: i64) -> Result<ChangePage, SyncError> {
        if (self.failure)() != Failure::None {
            return Err(offline());
        }
        let new = self.hub.log.iter().filter(|change| change.seq > since);
        let changes: Vec<_> = new.take(self.page).cloned().collect();
        Ok(ChangePage {
            cursor: changes.last().map_or(since, |change| change.seq),
            has_more: changes.len() == self.page,
            changes,
        })
    }

    fn send(
        &mut self,
        _: Uuid,
        cursor: i64,
        changes: &[NewSharedChange],
    ) -> Result<Vec<(Uuid, SharedOutcome)>, SyncError> {
        let failure = (self.failure)();
        if failure == Failure::Offline {
            return Err(offline());
        }
        self.hub.log.extend(self.interruption.take());
        // The real Hub compares with what it had before this request, too.
        let before = self.hub.log.clone();
        let mut outcomes = Vec::new();
        for change in changes {
            let same = |other: &&SharedChange| {
                (other.record, &other.field) == (change.record, &change.field)
            };
            let rights = self.hub.rights.get(self.author);
            let outcome = if rights.is_some_and(|rights| !rights.may_change(change.kind)) {
                SharedOutcome::Refused("Forbidden".into())
            } else if before.iter().any(|other| other.id == change.id) {
                SharedOutcome::Accepted(None)
            } else if before.iter().filter(same).any(|other| other.seq > cursor) {
                SharedOutcome::Conflict
            } else {
                let seq = self.hub.next_seq();
                self.hub.log.push(SharedChange {
                    id: change.id,
                    seq,
                    record: change.record,
                    kind: Some(change.kind),
                    field: change.field.clone(),
                    value: change.value.clone(),
                    author: self.author.into(),
                    time: change.time,
                    deletes_files: self.hub.deletes_files
                        && change.value.is_none()
                        && change.kind == SharedKind::Photo
                        && change.field.is_empty(),
                });
                SharedOutcome::Accepted(Some(seq))
            };
            outcomes.push((change.id, outcome));
        }
        match failure {
            Failure::LostAnswer => Err(offline()),
            _ => Ok(outcomes),
        }
    }
}

impl SimulatedHub {
    /// Other projects use numbers as well.
    fn next_seq(&self) -> i64 {
        self.log.last().map_or(0, |change| change.seq) + 3
    }

    /// Whether the user can find a value on the Hub.
    fn has(&self, record: Uuid, field: &str, value: &serde_json::Value) -> bool {
        self.log.iter().any(|change| {
            let known = change.value.as_ref().map(|value| &value.value);
            let known = known.map(|value| match field {
                "edits" => value["base"]["light"]["exposure"].clone(),
                _ => value.clone(),
            });
            change.record == record && change.field == field && known.as_ref() == Some(value)
        })
    }
}

struct Computer {
    name: &'static str,
    dir: tempfile::TempDir,
    catalog: Catalog,
    project: Uuid,
    /// Photos that can come back with undo.
    removed: Vec<ImageId>,
}

impl Computer {
    fn new(name: &'static str, project: Uuid) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();
        Self {
            name,
            dir,
            catalog,
            project,
            removed: Vec::new(),
        }
    }

    /// One that shares a project.
    fn sharing(name: &'static str) -> Self {
        let computer = Self::new(name, Uuid::new_v4());
        let folder = computer.catalog.create_project("Trip").unwrap();
        let share = computer
            .catalog
            .share_project(folder, computer.project, SERVER, true);
        share.unwrap();
        computer
    }

    /// Another one that joins it.
    fn joining(name: &'static str, project: Uuid) -> Self {
        let computer = Self::new(name, project);
        let join = computer
            .catalog
            .join_project("Trip", project, SERVER, OWNER);
        join.unwrap();
        computer
    }

    fn restart(&mut self) {
        self.catalog = Catalog::open(&self.dir.path().join("test.lumcat")).unwrap();
        self.removed.clear();
    }

    fn sync_with(&self, link: &mut Link) -> Result<ReceivedChanges, SyncError> {
        self.sync_like(link, false)
    }

    fn sync_like(&self, link: &mut Link, is_thorough: bool) -> Result<ReceivedChanges, SyncError> {
        let mut report = ReceivedChanges::default();
        let options = ReceiveOptions {
            files: &self.dir.path().join("shared"),
            editing: None,
        };
        let project = self.project;
        sync_project(
            &self.catalog,
            project,
            link,
            options,
            is_thorough,
            &mut report,
        )?;
        Ok(report)
    }

    fn sync(&self, hub: &mut SimulatedHub) -> ReceivedChanges {
        let mut link = Link {
            hub,
            author: self.name,
            page: 100,
            failure: &mut || Failure::None,
            interruption: None,
        };
        self.sync_with(&mut link).unwrap()
    }

    fn root(&self) -> FolderId {
        let project = self.catalog.shared_project(self.project).unwrap();
        project.unwrap().folder
    }

    /// Add a photo with its own content to a folder.
    fn add_photo(&self, folder: FolderId, hash: &str) -> ImageId {
        let path = PathBuf::from(format!("/{}/{hash}.jpg", self.name));
        let image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, hash.into());
        self.catalog.insert_image(&image).unwrap();
        self.catalog.add_to_folder(folder, &[image.id]).unwrap();
        image.id
    }

    /// The photos of the project that everybody has, with their records.
    fn photos(&self) -> BTreeMap<Uuid, ImageId> {
        let sql = "SELECT record_id, image_id FROM hub_items JOIN images ON id = image_id
                   WHERE NOT is_removed";
        let connection = Connection::open(self.catalog.path()).unwrap();
        let mut statement = connection.prepare(sql).unwrap();
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
        let id = |text: String| Uuid::parse_str(&text).unwrap();
        let rows = rows.unwrap().map(Result::unwrap);
        rows.map(|(record, image)| (id(record), ImageId(id(image))))
            .collect()
    }

    /// The photo of the project with this content.
    fn only(&self, hash: &str) -> ImageId {
        let mut photos = self.photos().into_values();
        let found = photos.find(|id| self.catalog.image(*id).unwrap().file_hash == hash);
        found.unwrap()
    }

    fn only_photo(&self) -> ImageId {
        let photos = self.photos();
        assert_eq!(photos.len(), 1);
        *photos.values().next().unwrap()
    }

    /// The virtual folders in the project.
    fn folders(&self) -> Vec<FolderId> {
        let all = self.catalog.folders().unwrap();
        let mut found = vec![self.root()];
        let mut next = 0;
        while let Some(parent) = found.get(next).copied() {
            let children = all.iter().filter(|folder| folder.parent == Some(parent));
            found.extend(children.map(|folder| folder.id));
            next += 1;
        }
        found
    }

    fn path_of(&self, folder: FolderId) -> String {
        let all = self.catalog.folders().unwrap();
        let mut names = Vec::new();
        let mut next = Some(folder);
        while let Some(id) = next {
            let folder = all.iter().find(|folder| folder.id == id).unwrap();
            names.push(folder.name.clone());
            next = folder.parent;
        }
        names.reverse();
        names.join("/")
    }

    /// Files are not tested here, so they are treated as if they had arrived.
    fn receive_files(&self) -> usize {
        let connection = Connection::open(self.catalog.path()).unwrap();
        let sql = "UPDATE hub_items SET file = 'received' WHERE file = 'missing'";
        connection.execute(sql, []).unwrap()
    }

    fn set_exposure(&self, id: ImageId, exposure: f32) {
        self.receive_files();
        let (_, mut graph) = self.catalog.get_image(id).unwrap();
        graph.base.light.exposure = exposure;
        let position = self.catalog.history_state(id).unwrap().newest + 1;
        let save = HistorySave {
            based_on: None,
            graph: &graph,
            position,
            new_entries: &[(position, None, graph.clone())],
            renamed: &[],
        };
        self.catalog.save_history(id, &save).unwrap();
    }

    fn exposure(&self, id: ImageId) -> f32 {
        let (_, graph) = self.catalog.get_image(id).unwrap();
        assert_eq!(graph.image_id, id);
        graph.base.light.exposure
    }

    fn set_title(&self, id: ImageId, title: &str) {
        let change = |_: &ImageRef, description: &mut lumenark_core::Description| {
            description.set_text(DescriptionText::Title, title);
        };
        self.catalog.change_descriptions(&[id], change).unwrap();
    }

    fn title(&self, id: ImageId) -> Option<String> {
        self.catalog.image(id).unwrap().description.title
    }

    fn counts(&self) -> SharedCounts {
        let counts = self.catalog.shared_counts().unwrap();
        SharedCounts {
            files: 0,
            ..counts.get(&self.project).copied().unwrap_or_default()
        }
    }

    /// Everything that all computers should agree on.
    fn state(&self) -> BTreeMap<String, String> {
        let mut state = BTreeMap::new();
        for folder in self.folders() {
            state.insert(self.path_of(folder), "folder".into());
        }
        let contents = self.catalog.folder_contents().unwrap();
        for (record, id) in self.photos() {
            let (image, mut graph) = self.catalog.get_image(id).unwrap();
            graph.image_id = ImageId(Uuid::nil());
            let folders = contents.iter().filter(|(_, images)| images.contains(&id));
            let folders: BTreeSet<_> = folders.map(|(folder, _)| self.path_of(*folder)).collect();
            let mut keywords = self.catalog.keyword_names(id).unwrap();
            // Each computer keeps the letters of a keyword that it knows.
            for name in keywords.iter_mut().flatten() {
                *name = name.to_lowercase();
            }
            keywords.sort();
            let values = format!(
                "{} {:?} {:?} {} {:?} {:?} {:?} {:?} {:?} {}",
                image.file_hash,
                folders,
                image.rating,
                image.flag.as_number(),
                image.label,
                image.description,
                image.captured_at,
                keywords,
                self.catalog.comment_projection(id).unwrap(),
                graph.to_json().unwrap(),
            );
            state.insert(record.to_string(), values);
        }
        state
    }
}

/// Two computers with one photo that both have.
fn pair() -> (SimulatedHub, Computer, Computer) {
    let mut hub = SimulatedHub::default();
    let a = Computer::sharing("Anna");
    a.add_photo(a.root(), "photo");
    a.sync(&mut hub);
    let b = Computer::joining("Ben", a.project);
    b.sync(&mut hub);
    (hub, a, b)
}

#[test]
fn test_everything_about_a_photo_arrives() {
    let mut hub = SimulatedHub::default();
    let a = Computer::sharing("Anna");
    let folder = a.catalog.create_folder(Some(a.root()), "Best").unwrap();
    let id = a.add_photo(folder, "photo");
    a.set_exposure(id, 1.5);
    a.set_title(id, "Sea");
    a.catalog.set_rating(&[id], 4).unwrap();
    a.catalog.set_label(&[id], Some(ColorLabel::Green)).unwrap();
    let keyword = a.catalog.create_keyword(None, "Places/Rome").unwrap();
    a.catalog.add_keyword(keyword, &[id]).unwrap();
    let comment = PhotoComment::new("Anna", "Nice", Utc::now()).unwrap();
    a.catalog.merge_comments(id, &[comment]).unwrap();
    let field = CustomFieldDefinition::new("Client", "test");
    a.catalog.create_custom_field(&field).unwrap();
    let value = CustomFieldValueUpdate {
        image_id: id,
        field_id: field.id,
        value: Some("Acme".into()),
    };
    a.catalog.set_custom_field_values(&[value]).unwrap();

    a.sync(&mut hub);
    let b = Computer::joining("Ben", a.project);
    let report = b.sync(&mut hub);
    assert_eq!(a.state(), b.state());
    assert!(report.has_folders && report.images.len() == 1);
    let copy = b.only_photo();
    assert_eq!(b.exposure(copy), 1.5);
    let values = b.catalog.custom_field_values(copy).unwrap();
    assert_eq!(values.len(), 1);
    let history = b.catalog.list_history(copy).unwrap();
    assert_eq!(history.last().unwrap().author.as_deref(), Some("Anna"));

    // Nothing comes back for what was received.
    let sent = hub.log.len();
    b.sync(&mut hub);
    a.sync(&mut hub);
    assert_eq!(hub.log.len(), sent);
    assert_eq!([a.counts(), b.counts()], [SharedCounts::default(); 2]);
    // The file is in the folder for those of others, until it is there.
    let path = b.catalog.image(copy).unwrap().path;
    assert!(path.starts_with(b.dir.path().join("shared")));
}

#[test]
fn test_known_photos_stay_as_they_are() {
    let mut hub = SimulatedHub::default();
    let a = Computer::sharing("Anna");
    let id = a.add_photo(a.root(), "photo");
    a.set_exposure(id, 1.0);
    a.sync(&mut hub);

    let b = Computer::joining("Ben", a.project);
    let other = b.catalog.create_project("Mine").unwrap();
    let own = b.add_photo(other, "photo");
    b.set_exposure(own, -1.0);
    b.sync(&mut hub);
    let copy = b.only_photo();
    assert_ne!(copy, own);
    let [copy_file, own_file] = [copy, own].map(|id| b.catalog.image(id).unwrap());
    assert_eq!(copy_file.path, own_file.path);
    assert_eq!([b.exposure(copy), b.exposure(own)], [1.0, -1.0]);
}

#[test]
fn test_different_values_and_a_conflict() {
    let (mut hub, a, b) = pair();
    let (photo_a, photo_b) = (a.only_photo(), b.only_photo());
    a.catalog.set_rating(&[photo_a], 5).unwrap();
    b.set_title(photo_b, "Sea");
    a.sync(&mut hub);
    b.sync(&mut hub);
    a.sync(&mut hub);
    assert_eq!(a.state(), b.state());
    assert_eq!(a.title(photo_a).as_deref(), Some("Sea"));

    a.set_exposure(photo_a, 1.0);
    b.set_exposure(photo_b, 2.0);
    a.sync(&mut hub);
    b.sync(&mut hub);
    assert_eq!([a.exposure(photo_a), b.exposure(photo_b)], [1.0, 2.0]);
    let conflicts = b.catalog.shared_conflicts().unwrap();
    let [conflict] = &conflicts[..] else {
        panic!("{conflicts:?}");
    };
    assert_eq!(
        (conflict.image, &conflict.field),
        (photo_b, &SharedField::Edits)
    );
    assert_eq!(conflict.theirs.author, "Anna");

    // Further edits wait as well.
    b.set_exposure(photo_b, 3.0);
    let sent = hub.log.len();
    b.sync(&mut hub);
    assert_eq!(hub.log.len(), sent);

    let resolve = |takes_theirs| {
        let (record, field) = (conflict.record, &conflict.field);
        b.catalog
            .resolve_conflict(b.project, record, field, takes_theirs)
            .unwrap();
    };
    resolve(false);
    b.sync(&mut hub);
    a.sync(&mut hub);
    assert_eq!([a.exposure(photo_a), b.exposure(photo_b)], [3.0, 3.0]);
    assert_eq!(b.counts(), SharedCounts::default());

    a.set_exposure(photo_a, 4.0);
    b.set_exposure(photo_b, 5.0);
    a.sync(&mut hub);
    b.sync(&mut hub);
    resolve(true);
    b.sync(&mut hub);
    assert_eq!(b.exposure(photo_b), 4.0);
    let history = b.catalog.list_history(photo_b).unwrap();
    let own = history.iter().find(|e| e.graph.base.light.exposure == 5.0);
    assert!(own.is_some_and(|entry| entry.author.is_none()));
}

/// Somebody else changes a value between receiving and sending.
#[test]
fn test_change_at_the_same_moment_is_a_conflict() {
    let (mut hub, a, b) = pair();
    let (record, photo_b) = b.photos().pop_first().unwrap();
    b.set_title(photo_b, "Ben's");
    let interruption = SharedChange {
        id: Uuid::new_v4(),
        seq: hub.next_seq(),
        record,
        kind: Some(SharedField::Title.kind()),
        field: SharedField::Title.name(),
        value: Some(SharedValue::new("Anna's")),
        author: "Anna".into(),
        time: Utc::now(),
        deletes_files: false,
    };
    let mut link = Link {
        hub: &mut hub,
        author: "Ben",
        page: 100,
        failure: &mut || Failure::None,
        interruption: Some(interruption),
    };
    b.sync_with(&mut link).unwrap();
    assert_eq!(b.counts().conflicts, 1);
    assert_eq!(b.title(photo_b).as_deref(), Some("Ben's"));
    // The same change by the user ends it.
    b.set_title(photo_b, "Anna's");
    b.sync(&mut hub);
    a.sync(&mut hub);
    assert_eq!(b.counts(), SharedCounts::default());
    assert_eq!(a.state(), b.state());
}

#[test]
fn test_lost_answer_is_no_conflict() {
    let (mut hub, a, b) = pair();
    let photo = a.only_photo();
    a.set_exposure(photo, 1.0);
    let mut requests = 0;
    let mut link = Link {
        hub: &mut hub,
        author: "Anna",
        page: 100,
        failure: &mut || {
            requests += 1;
            if requests == 2 {
                Failure::LostAnswer
            } else {
                Failure::None
            }
        },
        interruption: None,
    };
    assert!(a.sync_with(&mut link).is_err());
    // Changed again before the app knows that the first one has arrived.
    a.set_exposure(photo, 2.0);
    let sent = hub.log.len();
    a.sync(&mut hub);
    assert_eq!(hub.log.len(), sent + 1);
    assert_eq!(a.counts(), SharedCounts::default());
    b.sync(&mut hub);
    assert_eq!(b.exposure(b.only_photo()), 2.0);
}

/// The Hub can store a change after another one with a higher number.
#[test]
fn test_late_change_with_a_lower_number_is_found() {
    let (mut hub, a, b) = pair();
    let photo = a.only_photo();
    a.set_title(photo, "Late");
    a.sync(&mut hub);
    let late = hub.log.pop().unwrap();
    let mut later = hub.log.last().unwrap().clone();
    later.id = Uuid::new_v4();
    later.seq = late.seq + 1;
    hub.log.push(later);
    b.sync(&mut hub);

    let end = hub.log.len() - 1;
    hub.log.insert(end, late);
    b.sync(&mut hub);
    assert_eq!(b.title(b.only_photo()), None);
    let mut link = Link {
        hub: &mut hub,
        author: "Ben",
        page: 100,
        failure: &mut || Failure::None,
        interruption: None,
    };
    b.sync_like(&mut link, true).unwrap();
    assert_eq!(b.title(b.only_photo()).as_deref(), Some("Late"));
}

#[test]
fn test_open_photo_is_not_replaced() {
    let (mut hub, a, b) = pair();
    a.set_exposure(a.only_photo(), 1.0);
    a.sync(&mut hub);
    let page = ChangePage {
        changes: hub.log.clone(),
        cursor: hub.log.last().unwrap().seq,
        has_more: false,
    };
    let photo = b.only_photo();
    let options = ReceiveOptions {
        files: b.dir.path(),
        editing: Some(photo),
    };
    let received = Received {
        changes: &page.changes,
        cursor: page.cursor,
    };
    b.catalog
        .receive_changes(b.project, &received, options)
        .unwrap();
    assert_eq!((b.exposure(photo), b.counts().conflicts), (0.0, 1));
}

#[test]
fn test_edits_of_a_newer_version_are_kept() {
    let (mut hub, a, b) = pair();
    a.set_exposure(a.only_photo(), 1.0);
    a.sync(&mut hub);
    let newer = hub.log.last_mut().unwrap();
    assert_eq!(newer.field, "edits");
    let value = newer.value.as_mut().unwrap();
    value.version = EditGraph::CURRENT_VERSION + 1;
    b.sync(&mut hub);
    let photo = b.only_photo();
    assert_eq!((b.exposure(photo), b.counts().too_new), (0.0, 1));
    assert!(
        b.catalog
            .photos_with_newer_edits()
            .unwrap()
            .contains(&photo)
    );

    // Not even an edit by another program replaces them.
    b.set_exposure(photo, 2.0);
    let sent = hub.log.len();
    b.sync(&mut hub);
    assert_eq!(hub.log.len(), sent);
}

#[test]
fn test_removed_photo_stays_on_other_computers() {
    let (mut hub, a, b) = pair();
    // Its file is here, so there is something to keep.
    assert_eq!(b.receive_files(), 1);
    let (photo_a, photo_b) = (a.only_photo(), b.only_photo());
    a.set_exposure(photo_a, 1.0);
    a.catalog.set_rating(&[photo_a], 3).unwrap();
    a.sync(&mut hub);
    b.sync(&mut hub);

    a.catalog.remove_images(&[photo_a]).unwrap();
    a.sync(&mut hub);
    b.sync(&mut hub);
    assert!(a.photos().is_empty() && b.photos().is_empty());
    let removed = b.catalog.removed_by_others().unwrap();
    assert_eq!(
        removed.get(&photo_b).map(|removed| removed.by.as_str()),
        Some("Anna")
    );
    assert_eq!(b.exposure(photo_b), 0.0);
    assert_eq!(b.catalog.image(photo_b).unwrap().rating, 0);
    let contents = b.catalog.folder_contents().unwrap();
    assert!(contents[&b.root()].contains(&photo_b));

    b.catalog.restore_values(photo_b).unwrap();
    assert_eq!(b.exposure(photo_b), 1.0);
    assert_eq!(b.catalog.image(photo_b).unwrap().rating, 3);
    let sent = hub.log.len();
    b.sync(&mut hub);
    assert_eq!(hub.log.len(), sent, "nobody else has the photo");

    // Undo brings it back for everybody.
    a.catalog
        .undo(&[LibraryChange::Removed(vec![photo_a])])
        .unwrap();
    a.catalog.add_to_folder(a.root(), &[photo_a]).unwrap();
    a.sync(&mut hub);
    b.sync(&mut hub);
    a.sync(&mut hub);
    assert!(b.catalog.removed_by_others().unwrap().is_empty());
    assert_eq!(b.only_photo(), photo_b);
    assert_eq!(a.state(), b.state());
}

#[test]
fn test_deleting_a_project_here_removes_nothing_from_others() {
    let (mut hub, a, b) = pair();
    b.catalog.delete_folder(b.root()).unwrap();
    assert!(b.catalog.shared_projects().unwrap().is_empty());
    let sent = hub.log.len();
    b.sync(&mut hub);
    assert_eq!(hub.log.len(), sent);
    a.sync(&mut hub);
    assert_eq!(a.photos().len(), 1);

    // It can be joined again.
    b.catalog
        .join_project("Trip", b.project, SERVER, OWNER)
        .unwrap();
    b.sync(&mut hub);
    assert_eq!(b.photos().len(), 1);
}

#[test]
fn test_taken_project_name_gets_one_number() {
    let mut hub = SimulatedHub::default();
    let a = Computer::sharing("a");
    a.sync(&mut hub);
    let b = Computer::new("b", a.project);
    b.catalog.create_project("Trip").unwrap();
    b.catalog
        .join_project("Trip", b.project, SERVER, OWNER)
        .unwrap();
    let name = |computer: &Computer| {
        let folders = computer.catalog.folders().unwrap();
        let root = folders.into_iter().find(|f| f.id == computer.root());
        root.unwrap().name
    };
    assert_eq!(name(&b), "Trip 2");
    b.sync(&mut hub);
    assert_eq!(name(&b), "Trip 2");
    a.sync(&mut hub);
    assert_eq!(name(&a), "Trip");
}

/// Numbers that look random, but are the same each time.
/// Give somebody other rights, as the Hub and their computer know it.
fn set_rights(hub: &mut SimulatedHub, computer: &Computer, rights: MemberRights) {
    hub.rights.insert(computer.name, rights);
    let settings = SharedSettings { rights, ..OWNER };
    let update = computer
        .catalog
        .update_shared_project(computer.project, settings);
    update.unwrap();
}

#[track_caller]
fn assert_refused<T: std::fmt::Debug>(result: Result<T, CatalogError>) {
    assert!(
        matches!(result, Err(CatalogError::NotAllowed)),
        "{result:?}"
    );
}

#[test]
fn test_members_change_only_what_they_may() {
    let (mut hub, a, b) = pair();
    let id = b.only_photo();
    b.receive_files();
    let keyword = b.catalog.create_keyword(None, "Rome").unwrap();
    let folder = a.catalog.create_folder(Some(a.root()), "Best").unwrap();
    a.add_photo(folder, "second");
    let known = a.catalog.create_keyword(None, "Sea").unwrap();
    a.catalog.add_keyword(known, &[a.only("photo")]).unwrap();
    a.sync(&mut hub);
    b.sync(&mut hub);
    set_rights(&mut hub, &b, MemberRights::CommentAndRate);
    assert_eq!(b.catalog.limited_photos().unwrap().len(), 2);

    let catalog = &b.catalog;
    catalog.set_rating(&[id], 4).unwrap();
    catalog.set_label(&[id], Some(ColorLabel::Red)).unwrap();
    let comment = PhotoComment::new("Ben", "Nice", Utc::now()).unwrap();
    catalog.merge_comments(id, &[comment]).unwrap();

    assert_refused(catalog.set_flag(&[id], Flag::Pick));
    assert_refused(catalog.add_keyword(keyword, &[id]));
    let change = |_: &ImageRef, description: &mut lumenark_core::Description| {
        description.set_text(DescriptionText::Title, "Sea");
    };
    assert_refused(catalog.change_descriptions(&[id], change));
    let (_, graph) = catalog.get_image(id).unwrap();
    let save = HistorySave {
        based_on: None,
        graph: &graph,
        position: 1,
        new_entries: &[],
        renamed: &[],
    };
    assert_refused(catalog.save_history(id, &save));
    let own = b.catalog.create_project("Mine").unwrap();
    let mine = b.add_photo(own, "mine");
    assert_refused(catalog.add_to_folder(b.root(), &[mine]));
    assert_refused(catalog.remove_from_folders(&[b.root()], &[id]));
    assert_refused(catalog.create_folder(Some(b.root()), "New"));
    let inside = b.folders()[1];
    assert_refused(catalog.rename_folder(inside, "Other"));
    assert_refused(catalog.delete_folder(inside));
    let undo = LibraryChange::Folder {
        folder: b.root(),
        images: vec![id],
        is_added: true,
    };
    assert_refused(catalog.undo(&[undo]));

    // A virtual copy is their own.
    let copy = catalog.create_variant(id).unwrap().id;
    catalog.set_flag(&[copy], Flag::Pick).unwrap();
    let contents = catalog.folder_contents().unwrap();
    assert!(contents.values().all(|images| !images.contains(&copy)));

    // Things that are only different here are no problem, and not sent.
    let keywords = catalog.keywords().unwrap();
    let sea = keywords.iter().find(|keyword| keyword.name == "Sea");
    catalog.rename_keyword(sea.unwrap().id, "Meer").unwrap();
    catalog.rename_folder(b.root(), "Annas trip").unwrap();
    let second = b.only("second");
    catalog.remove_images(&[second]).unwrap();
    let sent = hub.log.len();
    b.sync(&mut hub);
    assert_eq!(hub.log.len(), sent + 3);
    assert_eq!(b.counts(), SharedCounts::default());
    a.sync(&mut hub);
    assert_eq!(a.photos().len(), 2);
    assert_eq!(a.catalog.image(a.only("photo")).unwrap().rating, 4);

    // Neither are they when the member can do more.
    set_rights(&mut hub, &b, MemberRights::Edit);
    assert!(b.catalog.limited_photos().unwrap().is_empty());
    b.set_title(id, "Sea");
    b.sync(&mut hub);
    a.sync(&mut hub);
    assert_eq!(a.title(a.only("photo")).as_deref(), Some("Sea"));
    assert_eq!(a.photos().len(), 2);
}

#[test]
fn test_changes_before_losing_rights_are_not_lost_silently() {
    let (mut hub, a, b) = pair();
    let (photo_a, photo_b) = (a.only_photo(), b.only_photo());
    b.set_title(photo_b, "Offline");
    set_rights(&mut hub, &b, MemberRights::View);
    b.sync(&mut hub);
    assert_eq!(b.counts().refused, 1);
    assert_eq!(b.title(photo_b).as_deref(), Some("Offline"));

    // The user can end that, and gets what others do from then on.
    b.catalog.keep_refused_here(b.project).unwrap();
    b.sync(&mut hub);
    assert_eq!(b.counts(), SharedCounts::default());
    a.set_title(photo_a, "New");
    a.sync(&mut hub);
    b.sync(&mut hub);
    assert_eq!(b.title(photo_b).as_deref(), Some("New"));
    assert_eq!(b.counts(), SharedCounts::default());

    // Or it is sent after all with the rights for it.
    set_rights(&mut hub, &b, MemberRights::Edit);
    b.set_title(photo_b, "Again");
    set_rights(&mut hub, &b, MemberRights::View);
    b.sync(&mut hub);
    assert_eq!(b.counts().refused, 1);
    set_rights(&mut hub, &b, MemberRights::Edit);
    b.sync(&mut hub);
    a.sync(&mut hub);
    assert_eq!(a.title(photo_a).as_deref(), Some("Again"));
}

#[test]
fn test_only_received_files_without_changes_are_deleted() {
    let mut hub = SimulatedHub::default();
    let a = Computer::sharing("Anna");
    let names = ["plain", "own", "rated", "restored", "later"];
    for name in names {
        let id = a.add_photo(a.root(), name);
        a.catalog.set_rating(&[id], 2).unwrap();
    }
    a.sync(&mut hub);
    let b = Computer::joining("Ben", a.project);
    let other = b.catalog.create_project("Mine").unwrap();
    b.add_photo(other, "own");
    b.sync(&mut hub);
    b.receive_files();
    let received = b.catalog.received_photos(b.project).unwrap();
    assert_eq!(received.len(), 4, "not the one that was here before");

    let remove = |hub: &mut SimulatedHub, name: &str| {
        a.catalog.remove_images(&[a.only(name)]).unwrap();
        a.sync(hub);
    };
    // The setting has to be on at this moment.
    remove(&mut hub, "later");
    b.sync(&mut hub);
    hub.deletes_files = true;
    assert_eq!(b.catalog.photos_to_delete(b.project).unwrap(), []);

    b.catalog.set_rating(&[b.only("rated")], 5).unwrap();
    let restored = b.only("restored");
    for name in ["plain", "own", "rated", "restored"] {
        remove(&mut hub, name);
    }
    let plain = b.only("plain");
    b.sync(&mut hub);
    let images = |photos: Vec<lumenark_catalog::ReceivedPhoto>| {
        let images: HashSet<_> = photos.iter().map(|photo| photo.image).collect();
        images
    };
    let marked = images(b.catalog.photos_to_delete(b.project).unwrap());
    assert_eq!(marked, HashSet::from([plain, restored]));

    // The user can still decide something else, until the file is gone.
    b.catalog.restore_values(restored).unwrap();
    let marked = images(b.catalog.photos_to_delete(b.project).unwrap());
    assert_eq!(marked, HashSet::from([plain]));
    b.catalog.set_flag(&[plain], Flag::Pick).unwrap();
    assert_eq!(b.catalog.photos_to_delete(b.project).unwrap(), []);
    b.catalog.set_flag(&[plain], Flag::None).unwrap();
    assert_eq!(b.catalog.photos_to_delete(b.project).unwrap(), []);
}

struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % end
    }

    fn pick<T: Copy>(&mut self, values: &[T]) -> Option<T> {
        (!values.is_empty()).then(|| values[self.below(values.len())])
    }
}

/// What a user did last with a value, as long as only this computer has it.
type Unsent = BTreeMap<(Uuid, &'static str), serde_json::Value>;

/// Something that a user could do.
fn act(computer: &mut Computer, random: &mut Random, number: usize, unsent: &mut Unsent) {
    let photos: Vec<_> = computer.photos().into_iter().collect();
    let folders = computer.folders();
    let folder = random.pick(&folders).unwrap();
    let catalog = &computer.catalog;
    if number.is_multiple_of(9) || photos.is_empty() {
        computer.add_photo(folder, &format!("{}{number}", computer.name));
        return;
    }
    let (record, photo) = random.pick(&photos).unwrap();
    match random.below(18) {
        0..=3 => {
            let exposure = number as f32 / 64.0;
            computer.set_exposure(photo, exposure);
            unsent.insert((record, "edits"), exposure.into());
        }
        4 | 5 => {
            let title = format!("{} {number}", computer.name);
            computer.set_title(photo, &title);
            unsent.insert((record, "title"), title.into());
        }
        6 => catalog.set_rating(&[photo], random.below(6) as u8).unwrap(),
        7 => {
            let label = [None, Some(ColorLabel::Red), Some(ColorLabel::Blue)];
            catalog.set_label(&[photo], label[random.below(3)]).unwrap();
        }
        8 => {
            let name = ["Sea", "sea", "Places/Rome", "Places/Rome/Old"][random.below(4)];
            let keyword = catalog.create_keyword(None, name).unwrap();
            catalog.add_keyword(keyword, &[photo]).unwrap();
        }
        9 => {
            let keywords = catalog.keywords().unwrap();
            if let Some(keyword) = random.pick(&keywords.iter().map(|k| k.id).collect::<Vec<_>>()) {
                catalog.remove_keywords(&[keyword], &[photo]).unwrap();
            }
        }
        10 => {
            let mut comments = catalog.comments(photo).unwrap();
            let comment = match comments.pop() {
                Some(mut comment) if random.below(2) == 0 => {
                    comment.revision += 1;
                    comment.body = format!("Changed {number}");
                    comment.deleted = random.below(3) == 0;
                    comment
                }
                _ => PhotoComment::new(computer.name, "Text", Utc::now()).unwrap(),
            };
            catalog.merge_comments(photo, &[comment]).unwrap();
        }
        11 => {
            let name = ["Best", "Rest", "Old"][random.below(3)];
            catalog.create_folder(Some(folder), name).unwrap();
        }
        12 => catalog.add_to_folder(folder, &[photo]).unwrap(),
        13 => {
            let _ = catalog.add_to_folder(folder, &[photo]);
            let others: Vec<_> = folders.into_iter().filter(|f| *f != folder).collect();
            catalog.remove_from_folders(&others, &[photo]).unwrap();
        }
        14 if folder != computer.root() => {
            // Some are not possible, for example into itself.
            let _ = catalog.move_folder(folder, random.pick(&folders));
            let _ = catalog.rename_folder(folder, ["Best", "New"][random.below(2)]);
        }
        15 if folder != computer.root() && random.below(3) == 0 => {
            catalog.delete_folder(folder).unwrap();
        }
        16 if random.below(3) == 0 => {
            if random.below(2) == 0 {
                catalog.remove_from_folders(&folders, &[photo]).unwrap();
            } else {
                catalog.remove_images(&[photo]).unwrap();
                computer.removed.push(photo);
            }
        }
        17 => {
            if let Some(photo) = computer.removed.pop() {
                let removed = LibraryChange::Removed(vec![photo]);
                computer.catalog.undo(&[removed]).unwrap();
            }
        }
        _ => computer.restart(),
    }
}

/// Values of the user can only be replaced if the Hub has them.
fn check_unsent(computer: &Computer, hub: &SimulatedHub, unsent: &mut Unsent) {
    let photos = computer.photos();
    unsent.retain(|(record, field), value| {
        let Some(photo) = photos.get(record) else {
            return false;
        };
        if hub.has(*record, field, value) {
            return false;
        }
        let current: serde_json::Value = match *field {
            "edits" => computer.exposure(*photo).into(),
            _ => computer.title(*photo).into(),
        };
        assert_eq!(&current, value, "{} lost its {field}", computer.name);
        true
    });
}

fn resolve_all(computer: &Computer, random: &mut Random, unsent: &mut Unsent) {
    for conflict in computer.catalog.shared_conflicts().unwrap() {
        let (record, field) = (conflict.record, &conflict.field);
        let takes_theirs = random.below(2) == 0;
        if takes_theirs {
            unsent.retain(|(other, name), _| *other != record || *name != field.name());
        }
        computer
            .catalog
            .resolve_conflict(computer.project, record, field, takes_theirs)
            .unwrap();
    }
}

fn random_edits(seed: u64) {
    let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut hub = SimulatedHub::default();
    let first = Computer::sharing("Anna");
    let project = first.project;
    first.add_photo(first.root(), "first");
    first.sync(&mut hub);
    let mut computers = [
        first,
        Computer::joining("Ben", project),
        Computer::joining("Cleo", project),
    ];
    let mut unsent = [Unsent::new(), Unsent::new(), Unsent::new()];
    for number in 1..=90 {
        let index = random.below(computers.len());
        let computer = &mut computers[index];
        act(computer, &mut random, number, &mut unsent[index]);
        if random.below(3) == 0 {
            let page = 1 + random.below(40);
            let mut failures = Random(random.0 | 1);
            let mut link = Link {
                hub: &mut hub,
                author: computer.name,
                page,
                failure: &mut || match failures.below(6) {
                    0 => Failure::Offline,
                    1 => Failure::LostAnswer,
                    _ => Failure::None,
                },
                interruption: None,
            };
            let _ = computer.sync_with(&mut link);
            check_unsent(computer, &hub, &mut unsent[index]);
            if random.below(4) == 0 {
                resolve_all(computer, &mut random, &mut unsent[index]);
            }
        }
    }

    // Everybody is online, and decides about everything.
    let mut rounds = 0;
    loop {
        let before = hub.log.len();
        let mut has_conflicts = false;
        for (computer, unsent) in computers.iter().zip(&mut unsent) {
            computer.sync(&mut hub);
            check_unsent(computer, &hub, unsent);
            has_conflicts |= computer.counts().conflicts > 0;
            resolve_all(computer, &mut random, unsent);
        }
        if hub.log.len() == before && !has_conflicts {
            break;
        }
        rounds += 1;
        assert!(rounds < 30, "it never ends");
    }
    let state = computers[0].state();
    for other in &computers[1..] {
        similar(&state, &other.state(), other.name);
        assert_eq!(other.counts(), SharedCounts::default());
    }
    // Somebody who joins later sees the same.
    let late = Computer::joining("Dora", project);
    late.sync(&mut hub);
    similar(&state, &late.state(), "Dora");
}

fn similar(expected: &BTreeMap<String, String>, found: &BTreeMap<String, String>, name: &str) {
    let keys: BTreeSet<_> = expected.keys().chain(found.keys()).collect();
    for key in keys {
        assert_eq!(expected.get(key), found.get(key), "{name}: {key}");
    }
}

#[test]
fn test_random_edits_end_the_same_everywhere() {
    // More of them for changes of the sync itself. IDs are different each time.
    let number = |name, default| {
        std::env::var(name).map_or(default, |number: String| number.parse::<u64>().unwrap())
    };
    let first = number("FIRST_SEED", 1);
    for seed in first..first + number("SEEDS", 8) {
        println!("Seed {seed}");
        random_edits(seed);
    }
}
