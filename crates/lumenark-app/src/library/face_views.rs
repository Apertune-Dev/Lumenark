//! The faces of two similar photos next to each other, and what is known about them. The comparisons of
//! the Library and of the import view both use this.

use std::path::Path;
use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, Key, Modifiers, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use eframe::egui_wgpu::RenderState;
use lumenark_image::View;
use lumenark_services::{FaceHint, ImageSession, PhotoHint, Renderer, SharpPart, Shown};

use crate::develop::preview::PreviewTexture;
use crate::import::duplicates::{GAP, Side};
use crate::import::group_review::with_key;
use crate::library::view::paint_badge;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::theme;

/// For people who seem to have closed eyes.
pub(crate) const CLOSED_EYES: Color32 = Color32::from_rgb(240, 165, 70);
/// Of the row of faces below a photo, as a part of its height, and in points.
const ROW_PART: f32 = 0.26;
const ROW_HEIGHT: std::ops::RangeInclusive<f32> = 72.0..=180.0;
/// Each person is rendered on their own, so there is a limit.
const MOST_PEOPLE: usize = 12;
/// Space for the title of a photo whose faces are shown large.
const TITLE: f32 = 32.0;
/// How much is visible around a face, compared with its size.
const AROUND: f32 = 1.5;

/// A few words about a photo, and what they mean.
pub(crate) struct HintText {
    pub text: String,
    pub help: String,
    pub color: Color32,
}

/// Everything that helps to decide about a photo of a group.
pub(crate) fn hint_texts(hint: &PhotoHint, localization: &Localizer) -> Vec<HintText> {
    let mut texts = Vec::new();
    if let Some(part) = hint.sharper {
        let kind = MessageArgs::new().with("kind", "sharpest");
        let (text, help) = match part {
            SharpPart::Photo => (
                localization.format(MessageId::ImportBadge, &kind),
                MessageId::ImportSharpestHint,
            ),
            SharpPart::Faces => (
                localization.text(MessageId::FacesSharper),
                MessageId::FacesSharperHint,
            ),
        };
        texts.push(HintText {
            text,
            help: localization.text(help),
            color: Color32::WHITE,
        });
    }
    if hint.closed_eyes > 0 {
        let args = MessageArgs::new().with("count", hint.closed_eyes);
        texts.push(HintText {
            text: localization.format(MessageId::FacesClosedEyes, &args),
            help: localization.format(MessageId::FacesClosedEyesHint, &args),
            color: CLOSED_EYES,
        });
    }
    texts
}

/// The title of a photo with what is known about it.
pub(crate) fn title_with_hints(
    title: String,
    hint: &PhotoHint,
    localization: &Localizer,
) -> String {
    let mut texts = hint_texts(hint, localization).into_iter();
    let mut title = title;
    if hint.sharper == Some(SharpPart::Photo) {
        let args = MessageArgs::new().with("title", title.as_str());
        title = localization.format(MessageId::ImportGroupSharpest, &args);
        texts.next();
    }
    texts.fold(title, |title, hint| {
        let args = MessageArgs::new()
            .with("title", title.as_str())
            .with("hint", hint.text.as_str());
        localization.format(MessageId::FacesTitle, &args)
    })
}

/// Paint hints on a small photo, below each other from its top left corner.
pub(crate) fn paint_hints(painter: &egui::Painter, rect: Rect, hints: &[HintText]) {
    let mut corner = rect.left_top() + vec2(4.0, 4.0);
    for hint in hints {
        let badge = paint_badge(painter, corner, Align2::LEFT_TOP, &hint.text, hint.color);
        corner.y = badge.bottom() + 2.0;
    }
}

/// Where the faces of two compared photos are shown.
pub(crate) struct FaceViews {
    render_state: Option<RenderState>,
    /// The faces of the left and of the right photo.
    textures: [Vec<PreviewTexture>; 2],
    /// Whether the faces are shown instead of the photos.
    pub are_large: bool,
}

/// One of the two compared photos.
pub(crate) struct ComparedFaces<'a> {
    pub side: &'a Side,
    /// The hint is about this file, and the side can still have the previous one.
    pub path: &'a Path,
    pub hint: &'a PhotoHint,
    pub title: &'a str,
}

impl ComparedFaces<'_> {
    /// What to render faces of. `None` if there are none, or while the photo loads.
    pub fn session(&self) -> Option<&ImageSession> {
        let session = self.side.session()?;
        let is_ready = !self.hint.faces.is_empty() && session.image_ref().path == self.path;
        is_ready.then_some(session)
    }
}

impl FaceViews {
    pub fn new(render_state: Option<RenderState>) -> Self {
        Self {
            render_state,
            textures: [Vec::new(), Vec::new()],
            are_large: false,
        }
    }

    /// Render them again, because the edits of the photos can be different now.
    pub fn invalidate(&mut self) {
        for texture in self.textures.iter_mut().flatten() {
            texture.invalidate();
        }
    }

    /// Divide the place of a photo into one for the photo and one for its faces. Both photos have the same
    /// places, but one whose faces cannot be shown is always visible itself.
    pub fn divide(
        &self,
        area: Rect,
        hints: [&PhotoHint; 2],
        can_show_faces: bool,
    ) -> [Option<Rect>; 2] {
        if hints.iter().all(|hint| hint.faces.is_empty()) {
            return [Some(area), None];
        }
        if self.are_large {
            return if can_show_faces {
                [None, Some(area)]
            } else {
                [Some(area), None]
            };
        }
        let height = (ROW_PART * area.height()).clamp(*ROW_HEIGHT.start(), *ROW_HEIGHT.end());
        let top = area.bottom() - height;
        let photo = area.with_max_y(top - GAP);
        [Some(photo), Some(area.with_min_y(top))]
    }

    /// Render the faces of one photo. The same people have the same place for both photos, which are
    /// `hints`. `index` is 0 for the left one.
    pub fn ui(
        &mut self,
        ui: &egui::Ui,
        area: Rect,
        index: usize,
        photo: &ComparedFaces,
        hints: [&PhotoHint; 2],
        renderer: &Arc<Renderer>,
        localization: &Localizer,
    ) {
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
        let mut place = area;
        if self.are_large {
            let corner = area.left_top() + vec2(8.0, 8.0);
            paint_badge(
                &painter,
                corner,
                Align2::LEFT_TOP,
                photo.title,
                Color32::WHITE,
            );
            place.min.y += TITLE;
        }
        let people = people(hints, most_people(place.size(), self.are_large));
        let cells = cells(place, people.len());
        let textures = &mut self.textures[index];
        while textures.len() < people.len() {
            textures.push(PreviewTexture::new(self.render_state.clone()).without_details());
        }
        for ((person, cell), texture) in people.iter().zip(cells).zip(textures) {
            let mut faces = photo.hint.faces.iter();
            let Some(face) = faces.find(|face| face.person == *person) else {
                continue;
            };
            if let Some(session) = photo.session() {
                paint_face(ui, cell, face, session, texture, renderer);
            }
            if face.has_closed_eyes {
                let stroke = Stroke::new(2.0_f32, CLOSED_EYES);
                painter.rect_stroke(cell, 0.0, stroke, StrokeKind::Inside);
                let text = localization.text(MessageId::FacesClosed);
                let corner = cell.left_bottom() + vec2(4.0, -4.0);
                let painter = ui.painter_at(cell);
                paint_badge(&painter, corner, Align2::LEFT_BOTTOM, &text, CLOSED_EYES);
            }
        }
        let response = ui.interact(area, ui.scope_id().with(("faces", index)), Sense::click());
        let help = localization.text(MessageId::FacesLargeHint);
        response.widget_info(|| {
            let kind = egui::Role::Button;
            egui::WidgetInfo::labeled(kind, true, localization.text(MessageId::FacesLarge))
        });
        if response.on_hover_text_at_pointer(help).clicked() {
            self.are_large = !self.are_large;
        }
    }

    /// F shows the faces large, or the photos again.
    pub fn read_keys(&mut self, ctx: &egui::Context, hints: [&PhotoHint; 2]) {
        let has_faces = hints.iter().any(|hint| !hint.faces.is_empty());
        if has_faces && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F)) {
            self.are_large = !self.are_large;
        }
    }

    /// Render the button that shows the faces large. Nothing without faces.
    pub fn ui_button(
        &mut self,
        ui: &mut egui::Ui,
        hints: [&PhotoHint; 2],
        localization: &Localizer,
    ) {
        if hints.iter().all(|hint| hint.faces.is_empty()) {
            return;
        }
        let text = with_key(&localization.text(MessageId::FacesLarge), "F", localization);
        let button = ui.selectable_label(self.are_large, text);
        let help = localization.text(MessageId::FacesLargeHint);
        if button.on_hover_text(help).clicked() {
            self.are_large = !self.are_large;
        }
    }
}

/// How many people fit next to each other, or in several rows.
fn most_people(size: Vec2, are_large: bool) -> usize {
    if are_large {
        return MOST_PEOPLE;
    }
    let fitting = ((size.x + GAP) / (size.y + GAP)).floor() as usize;
    fitting.clamp(1, MOST_PEOPLE)
}

/// Who is shown, from left to right. The largest faces if there are too many, and those with closed eyes
/// before them.
fn people(hints: [&PhotoHint; 2], most: usize) -> Vec<usize> {
    let mut people: Vec<&FaceHint> = Vec::new();
    for face in hints.iter().flat_map(|hint| &hint.faces) {
        match people.iter_mut().find(|known| known.person == face.person) {
            Some(known) if face.has_closed_eyes && !known.has_closed_eyes => *known = face,
            Some(_) => {}
            None => people.push(face),
        }
    }
    people.sort_by(|a, b| {
        let closed = b.has_closed_eyes.cmp(&a.has_closed_eyes);
        closed.then(b.size.total_cmp(&a.size))
    });
    people.truncate(most);
    // They are numbered from left to right.
    let mut people: Vec<_> = people.into_iter().map(|face| face.person).collect();
    people.sort_unstable();
    people
}

/// Squares that are as large as possible, in rows from the top.
fn cells(area: Rect, count: usize) -> Vec<Rect> {
    let side = |columns: usize| {
        let rows = count.div_ceil(columns);
        let free = |length: f32, count: usize| (length - GAP * (count - 1) as f32) / count as f32;
        free(area.width(), columns).min(free(area.height(), rows))
    };
    let Some(columns) = (1..=count).max_by(|a, b| side(*a).total_cmp(&side(*b))) else {
        return Vec::new();
    };
    let side = side(columns).max(1.0);
    let length = |count: usize| count as f32 * (side + GAP) - GAP;
    let first = area.center() - vec2(length(columns), length(count.div_ceil(columns))) / 2.0;
    let cell = |index: usize| {
        let step = vec2((index % columns) as f32, (index / columns) as f32);
        Rect::from_min_size(first + step * (side + GAP), Vec2::splat(side))
    };
    (0..count).map(cell).collect()
}

/// The part of the edited photo that shows a face, as its first pixel and its side. `None` if the crop
/// leaves it out.
fn part_of(face: &FaceHint, session: &ImageSession) -> Option<([f32; 2], f32)> {
    let photo = session.photo_size();
    let geometry = session.graph().geometry;
    let center = [0, 1].map(|axis| face.center[axis] * photo[axis] as f32);
    let center = geometry.frame(photo).from_photo(center);
    let size = geometry.output_size(photo).map(|side| side as f32);
    if !(0..2).all(|axis| (0.0..size[axis]).contains(&center[axis])) {
        return None;
    }
    let side = AROUND * face.size * photo[0].max(photo[1]) as f32;
    let side = side.min(size[0]).min(size[1]).max(1.0);
    let first = [0, 1].map(|axis| (center[axis] - side / 2.0).clamp(0.0, size[axis] - side));
    Some((first, side))
}

fn paint_face(
    ui: &egui::Ui,
    cell: Rect,
    face: &FaceHint,
    session: &ImageSession,
    texture: &mut PreviewTexture,
    renderer: &Arc<Renderer>,
) {
    let Some((origin, side)) = part_of(face, session) else {
        return;
    };
    let pixels = (cell.width() * ui.ctx().pixels_per_point())
        .round()
        .max(1.0);
    let view = View {
        origin,
        size: [side; 2],
        output: [pixels as u32; 2],
        full_detail: false,
    };
    let shown = Shown {
        geometry: session.graph().geometry,
        mask: None,
        is_unedited: false,
    };
    let (frame, result) = texture.update(ui.ctx(), renderer, session, view, shown);
    if let Err(e) = result {
        tracing::warn!(error = %e, "Failed to show a face");
    }
    if let Some(frame) = frame {
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let place = frame.place(cell, view, session.size());
        ui.painter_at(cell)
            .image(frame.texture, place, whole, Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(person: usize, size: f32, has_closed_eyes: bool) -> FaceHint {
        FaceHint {
            person,
            center: [0.5; 2],
            size,
            has_closed_eyes,
        }
    }

    fn hint(faces: Vec<FaceHint>) -> PhotoHint {
        PhotoHint {
            closed_eyes: faces.iter().filter(|face| face.has_closed_eyes).count(),
            faces,
            ..PhotoHint::default()
        }
    }

    #[test]
    fn test_people_have_the_same_place_for_both_photos() {
        let left = hint(vec![face(0, 0.1, false), face(2, 0.3, false)]);
        let right = hint(vec![
            face(0, 0.1, true),
            face(1, 0.2, false),
            face(2, 0.3, false),
        ]);
        assert_eq!(people([&left, &right], 9), [0, 1, 2]);
        assert_eq!(
            people([&left, &right], 2),
            [0, 2],
            "closed eyes, and the largest"
        );
        assert!(people([&hint(Vec::new()), &hint(Vec::new())], 2).is_empty());
    }

    #[test]
    fn test_faces_are_as_large_as_possible() {
        let area = Rect::from_min_size(pos2(10.0, 20.0), vec2(620.0, 300.0));
        for count in 1..=MOST_PEOPLE {
            let cells = cells(area, count);
            assert_eq!(cells.len(), count);
            assert!(
                cells
                    .iter()
                    .all(|cell| area.expand(0.1).contains_rect(*cell))
            );
            let overlap = |a: &Rect, b: &Rect| a.intersect(*b).is_positive();
            assert!(!overlap(&cells[0], cells.last().unwrap()) || count == 1);
        }
        assert!((cells(area, 2)[0].width() - 300.0).abs() < GAP);
        assert!(cells(area, 0).is_empty());
    }

    #[test]
    fn test_photos_without_faces_are_as_large_as_before() {
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 500.0));
        let (nobody, somebody) = (hint(Vec::new()), hint(vec![face(0, 0.2, false)]));
        let mut views = FaceViews::new(None);
        assert_eq!(views.divide(area, [&nobody; 2], false), [Some(area), None]);
        let [Some(photo), Some(faces)] = views.divide(area, [&nobody, &somebody], true) else {
            panic!("both are visible");
        };
        assert!(photo.bottom() < faces.top() && faces.height() < photo.height());
        views.are_large = true;
        assert_eq!(
            views.divide(area, [&nobody, &somebody], true),
            [None, Some(area)]
        );
        assert_eq!(views.divide(area, [&nobody; 2], false), [Some(area), None]);
        // Somebody who was not found, or a file that cannot be read.
        let whole = views.divide(area, [&nobody, &somebody], false);
        assert_eq!(whole, [Some(area), None]);
    }

    #[test]
    fn test_the_part_of_a_cropped_photo() {
        let part = |face: &FaceHint, session: &ImageSession| {
            let ([x, y], side) = part_of(face, session)?;
            Some([x, y, side].map(|length| length.round() as u32))
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        image::RgbImage::new(400, 200).save(&path).unwrap();
        let mut session = lumenark_services::open_image(None, &Renderer::cpu(), &path).unwrap();
        let mut face = face(0, 0.2, false);
        face.center = [0.75, 0.5];
        assert_eq!(part(&face, &session), Some([240, 40, 120]));

        // Only the right half.
        let mut geometry = session.graph().geometry;
        (geometry.center, geometry.size) = ([0.75, 0.5], [0.5, 1.0]);
        session.set_geometry(geometry);
        assert_eq!(part(&face, &session), Some([40, 40, 120]));
        face.center[0] = 0.25;
        assert_eq!(part_of(&face, &session), None);
    }

    #[test]
    fn test_hint_texts() {
        let localization = Localizer::bootstrap();
        let mut hint = hint(vec![face(0, 0.1, true), face(1, 0.1, true)]);
        hint.sharper = Some(SharpPart::Faces);
        let title = title_with_hints("a.jpg".into(), &hint, &localization);
        assert_eq!(title, "a.jpg · Sharper faces · Closed eyes: 2");
        hint = PhotoHint::default();
        assert_eq!(
            title_with_hints("a.jpg".into(), &hint, &localization),
            "a.jpg"
        );
        hint.sharper = Some(SharpPart::Photo);
        assert_eq!(hint_texts(&hint, &localization)[0].text, "Sharper");
    }
}
