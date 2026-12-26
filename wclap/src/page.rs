//! The editor's side in the web page. The plugin runs here, too, but without MIDI: the played notes come from the module.

use std::sync::Arc;

use wclap_nih::page;

use crate::curve::CurveBank;
use crate::messages;

pub(crate) fn connect(bank: Arc<CurveBank>) {
    page::sync_folder(messages::FOLDER);
    page::on_receive(move |message_type, payload| {
        if message_type == messages::PLAYED {
            if let Some(played) = messages::read_played(payload) {
                bank.set_played(played);
            }
        }
    });
}
