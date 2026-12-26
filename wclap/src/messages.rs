//! What the plugin tells its editor in a web page, besides state and the user's files.

use wclap_nih::FIRST_PLUGIN_TYPE;
#[cfg(target_os = "emscripten")]
use wclap_nih::Reader;
#[cfg(target_os = "wasi")]
use wclap_nih::Writer;

/// To the page: the played notes, for the marker in the graph
pub(crate) const PLAYED: u8 = FIRST_PLUGIN_TYPE;

/// The user's presets
pub(crate) const FOLDER: &str = "/presets/midi-curves";

/// The number of notes, then the last one of each curve and the bits of its input
pub(crate) type Played = (u64, [(u8, u32); 2]);

#[cfg(target_os = "wasi")]
pub(crate) fn write_played((notes, last): &Played) -> Vec<u8> {
    let mut w = Writer::default();
    w.u32(*notes as u32).u32((*notes >> 32) as u32);
    for (note, x) in last {
        w.u8(*note).u32(*x);
    }
    w.0
}

#[cfg(target_os = "emscripten")]
pub(crate) fn read_played(payload: &[u8]) -> Option<Played> {
    let mut r = Reader(payload);
    let notes = r.u32()? as u64 | (r.u32()? as u64) << 32;
    Some((notes, [(r.u8()?, r.u32()?), (r.u8()?, r.u32()?)]))
}
