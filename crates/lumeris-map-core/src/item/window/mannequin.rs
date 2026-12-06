//! Mannequin window: every request is answered with success, nothing is stored.

use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::item_window as P;
use crate::world::World;

/// Opens the mannequin window with the given look.
pub fn open_mannequin(w: &mut World, sid: SessionId, sex_race: u8, sub: u8, appearance: &[u8]) {
    w.send(sid, P::mannequin_open(sex_race, sub, appearance));
    w.send(sid, P::mannequin_byte(0x1C44, sub));
}

/// The answer to SELECT, SEND, SAVE and SETUP: the mannequin result (0x1C47) with 0 = success.
fn result(w: &mut World, sid: SessionId) -> HResult {
    w.session_pc(sid)?;
    w.send(sid, P::mannequin_byte(0x1C47, 0));
    Ok(())
}

/// Handles c-mannequin-select (0x1C43).
pub fn on_mannequin_select(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    result(w, sid)
}

/// Handles c-mannequin-send (0x1C45).
pub fn on_mannequin_send(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    result(w, sid)
}

/// Handles c-mannequin-save (0x1C46). Nothing is read, so a packet shorter than 22 bytes is still answered.
pub fn on_mannequin_save(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    result(w, sid)
}

/// Handles c-mannequin-setup (0x1C48).
pub fn on_mannequin_setup(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    result(w, sid)
}

/// Handles c-mannequinex-save1..4 (0x1C4A/4C/4E/50): the result opcode is the request's + 1.
pub fn on_mannequin_ex_save(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    w.session_pc(sid)?;
    w.send(sid, P::mannequin_result2(p.id().wrapping_add(1), 0, 0));
    Ok(())
}

/// Handles c-mannequinmng-save (0x1C52); answered with result opcode 0x1C49.
pub fn on_mannequin_mng_save(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.session_pc(sid)?;
    w.send(sid, P::mannequin_result2(0x1C49, 0, 0));
    Ok(())
}
