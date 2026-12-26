//! Takes the place of the editor in the plugin's own program, which has no window: it is in the page.

use std::sync::{Arc, PoisonError};

use nih_plug::prelude::Editor;
use nih_plug_egui::create_page_editor;
use wclap_nih::module::{Page, PageExtension};

use crate::curve::notemap::NOTES;
use crate::curve::{CurveBank, CurveSet, Slot};
use crate::messages::{self, Played};
use crate::MidiCurvesParams;

pub(crate) fn create(params: Arc<MidiCurvesParams>, bank: Arc<CurveBank>) -> Option<Box<dyn Editor>> {
    let state = params.editor_state.clone();
    let extension = Extension { params: params.clone(), bank, applied: None, played: None };
    create_page_editor(state, params, Some(messages::FOLDER.into()), extension)
}

struct Extension {
    params: Arc<MidiCurvesParams>,
    bank: Arc<CurveBank>,
    /// The curves in the bank. None: unknown
    applied: Option<CurveSet>,
    /// What the page has
    played: Option<Played>,
}

impl Extension {
    /// The page edits the curves in the state, natively the editor also fills the bank.
    fn apply(&mut self) {
        let curves = self.params.curves.read().unwrap_or_else(PoisonError::into_inner);
        if self.applied.as_ref() == Some(&*curves) {
            return;
        }
        if let Some(applied) = &self.applied {
            for slot in Slot::ALL {
                let (old, new) = (applied.map(slot), curves.map(slot));
                let changed = |n: &u8| old.shape_at(*n) != new.shape_at(*n);
                let mut notes = 0..NOTES as u8;
                if let Some(lo) = notes.find(changed) {
                    self.bank.store_map(slot, new, lo, notes.rev().find(changed).unwrap_or(lo));
                }
            }
            self.bank.set_hi_res(curves.hi_res);
        } else {
            curves.apply(&self.bank);
        }
        self.applied = Some(curves.clone());
    }

    fn send_played(&mut self, page: &Page) {
        let played = self.bank.played();
        if self.played.as_ref() != Some(&played) {
            page.send(messages::PLAYED, &messages::write_played(&played));
            self.played = Some(played);
        }
    }
}

impl PageExtension for Extension {
    fn opened(&mut self, page: &Page) {
        self.applied = None;
        self.played = None;
        self.send_played(page);
    }

    fn state_loaded(&mut self, _page: &Page) {
        self.applied = None;
    }

    fn update(&mut self, page: &Page) {
        self.apply();
        self.send_played(page);
    }

    fn closed(&mut self) {
        self.apply();
    }
}
