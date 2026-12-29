//! Groups of similar photos of the Library, and what the user decided about them.

use eframe::egui::Color32;
use lumenark_catalog::KeptGroup;
use lumenark_core::ImageId;

use super::choice_key;
use crate::import::duplicates::Choice;
use crate::localization::{Localizer, MessageArgs, MessageId};

/// A photo of a group.
#[derive(Clone)]
pub struct Member {
    pub id: ImageId,
    pub has_same_content: bool,
    /// Whether the user kept it next to another photo of the group before.
    pub was_kept: bool,
    /// What happens to it. `None` before the user decides, and always for the photo that stays.
    pub choice: Option<Choice>,
    /// Whether it is one of the sharpest photos, and others are clearly less sharp.
    pub is_sharpest: bool,
}

impl Member {
    /// Whether nobody decided about it so far.
    pub fn is_open(&self) -> bool {
        self.choice.is_none() && !self.was_kept
    }

    pub fn badge(&self, localization: &Localizer) -> (String, Color32) {
        match self.choice {
            Some(choice) => {
                let args = MessageArgs::new().with("choice", choice_key(choice));
                (
                    localization.format(MessageId::LibrarySimilarChoiceName, &args),
                    choice.color(),
                )
            }
            None if self.was_kept => (
                localization.text(MessageId::LibrarySimilarKeptBefore),
                Color32::from_gray(190),
            ),
            None => (
                localization.text(MessageId::LibrarySimilarUndecided),
                Color32::from_gray(190),
            ),
        }
    }
}

#[derive(Clone)]
pub struct Group {
    pub members: Vec<Member>,
    /// The photo that stays. The others are compared with it.
    pub kept: usize,
    /// Whether the sharpness of the photos was compared.
    pub is_measured: bool,
    /// Whether the user decided anything here.
    pub is_touched: bool,
}

impl Group {
    /// Mark the sharpest photos. One of them stays if `may_change` and the user decided nothing yet.
    pub fn set_sharpest(&mut self, are_sharpest: &[bool], may_change: bool) {
        self.is_measured = true;
        for (member, is_sharpest) in self.members.iter_mut().zip(are_sharpest) {
            member.is_sharpest = *is_sharpest;
        }
        let best = self.members.iter().position(|member| member.is_sharpest);
        if let Some(best) = best
            && may_change
            && !self.is_touched
            && !self.members[self.kept].is_sharpest
        {
            self.kept = best;
        }
    }

    /// Compare the sharpness again, because photos are gone.
    pub fn forget_sharpest(&mut self) {
        self.is_measured = false;
        for member in &mut self.members {
            member.is_sharpest = false;
        }
    }

    /// The member after or before another one, without the one that stays.
    pub fn neighbor(&self, member: usize, is_next: bool) -> Option<usize> {
        let is_other = |index: &usize| *index != self.kept;
        if is_next {
            (member + 1..self.members.len()).find(is_other)
        } else {
            (0..member).rev().find(is_other)
        }
    }

    /// The first photo to decide about, or the first one if there is none.
    pub fn first(&self) -> usize {
        let open = self.open().next();
        open.unwrap_or(usize::from(self.kept == 0))
    }

    pub fn last(&self) -> usize {
        self.members.len() - 1 - usize::from(self.kept + 1 == self.members.len())
    }

    /// Decide about a photo. The same choice again takes it back. Returns whether there is a decision
    /// now.
    pub fn choose(&mut self, member: usize, choice: Choice) -> bool {
        if self.members[member].choice == Some(choice) {
            self.members[member].choice = None;
            return false;
        }
        if choice == Choice::Replace {
            self.forget_file();
        }
        self.members[member].choice = Some(choice);
        true
    }

    /// Only one file can take the place of the photo that stays.
    fn forget_file(&mut self) {
        for member in &mut self.members {
            if member.choice == Some(Choice::Replace) {
                member.choice = None;
            }
        }
    }

    /// Photos that the user has to decide about.
    pub fn open(&self) -> impl Iterator<Item = usize> {
        let members = self.members.iter().enumerate();
        let open = members.filter(|(index, member)| *index != self.kept && member.is_open());
        open.map(|(index, _)| index)
    }

    /// Decide about all photos that the user did not decide about yet.
    pub fn choose_rest(&mut self, choice: Choice) {
        for member in self.open().collect::<Vec<_>>() {
            self.members[member].choice = Some(choice);
        }
    }

    /// A better photo stays instead. The user still has to decide about the previous one, and earlier
    /// decisions stay, except for a file that was meant for the previous one.
    pub fn replace_kept(&mut self, member: usize) {
        self.forget_file();
        self.members[member].choice = None;
        self.kept = member;
    }

    /// The photos that all stay. `None` if the user did not say so about any.
    pub fn kept_group(&self) -> Option<KeptGroup> {
        let chosen = |choice| {
            let members = self.members.iter().enumerate();
            let members = members.filter(move |(index, member)| {
                *index != self.kept
                    && member.choice == choice
                    && (choice.is_some() || member.was_kept)
            });
            members.map(|(_, member)| member.id).collect::<Vec<_>>()
        };
        let mut photos = chosen(Some(Choice::KeepBoth));
        if photos.is_empty() {
            return None;
        }
        photos.insert(0, self.members[self.kept].id);
        Some(KeptGroup {
            photos,
            earlier: chosen(None),
        })
    }

    /// Start again with another photo, because the previous one is gone.
    pub fn keep(&mut self, member: usize) {
        self.kept = member;
        for member in &mut self.members {
            member.choice = None;
        }
    }
}

/// What the user decided about all groups.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Decisions {
    /// Photos that stay, each with the one whose file it uses.
    pub replaced: Vec<(ImageId, ImageId)>,
    pub removed: Vec<ImageId>,
    /// Photos that are not suggested together again.
    pub kept: Vec<KeptGroup>,
}

impl Decisions {
    pub fn len(&self) -> usize {
        self.replaced.len() + self.removed.len() + self.kept_count()
    }

    /// How many photos the user decided to keep, without those that they were compared with.
    pub fn kept_count(&self) -> usize {
        self.kept.iter().map(|group| group.photos.len() - 1).sum()
    }

    /// Whether photos or their files change.
    pub fn has_changes(&self) -> bool {
        !self.replaced.is_empty() || !self.removed.is_empty()
    }
}
