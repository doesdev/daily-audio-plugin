//! What a host saves with a project: every setting by its id, so a
//! later build that adds, drops or reorders settings still loads it.
//!
//! `KIT1`, a count, then that many (id: u32, value: f64) pairs, all
//! little endian. Values are normalized.
//!
//! A setting that has learned a MIDI controller has a second pair: its
//! id with `LEARNT` set, and the controller's number as the value. A
//! build from before MIDI learn reads past those as ids it does not
//! know.
//!
//! A setting linked to other instances has a third: its id with
//! `LINKED` set, and its group as the value. Groups are kept under
//! 2^53 so a float carries them whole. One from 2^52 on keeps the
//! distance between its ends (`link::keeps_distance`), and its setting
//! has two pairs more: its id with `APART` set and how far it stands
//! from its group, and with `STANDS` set and where the group stands. A
//! build from before those links takes neither a group that large nor
//! an id it does not know, so there the setting opens where it was and
//! linked to nothing.
//!
//! A range or a list has one more: its id with `MEANT` set, and its
//! value in its own terms, a number of decibels or a choice's place. A
//! list has its id with `NAMED` set too, and a sum of the choice's name.
//! From 0 to 1 a value says where it was between the ends there were
//! then, so a release that widens the range or puts in a choice would
//! move it. Where they no longer agree it opens at what it was
//! (`Param::meant`). A build from before reads past those too.
//!
//! After the pairs come the parts a plugin keeps beyond its settings
//! (`Keep`), if it has any: `PART`, the length of what follows, then
//! for each part its name's length and name, its length, a sum of
//! its bytes, and its bytes. That is laid in rows of twelve bytes, a
//! pair's size, whose fourth byte is `ROW` and whose other eleven are
//! the next eleven bytes of it. A build from before parts reads on
//! past the pairs looking for controllers and links, by a bit in each
//! pair's id: `ROW` sits where the id's top byte would be and has none
//! of those bits, so nothing a plugin keeps can be taken for one.
//!
//! A state is read as far as it reads. A host may hand over less than
//! was saved, and a disk may spoil a byte: the settings that are whole
//! are taken, a part that is cut short or whose sum is wrong is left
//! out, and every other part still loads.

use crate::link::{self, Tied};
use crate::{Adopted, Keep, PRESSES, Parts, Shared, Spec};

const MAGIC: &[u8; 4] = b"KIT1";
const PAIR: usize = 12;

/// Set in the id of a pair that holds a setting's controller. No
/// setting's own id may have it.
pub const LEARNT: u32 = 0x4C00_0000;

/// Set in the id of a pair that holds a setting's link group. It
/// shares no bit with `LEARNT`, and no setting's own id may have it.
pub const LINKED: u32 = 0x3100_0000;

/// Set in the ids of the two pairs that hold how far a setting stands
/// from its group and where that group stands. Neither has a bit of
/// `LEARNT` or every bit of `LINKED`, by which older builds look, and
/// no setting's own id may have them.
pub const APART: u32 = 0x0200_0000;
pub const STANDS: u32 = 0x2200_0000;
const TOP: u32 = 0xFF00_0000;

/// Set in the ids of the pairs that hold a setting's value in its own
/// terms, and what its choice is called. Neither has a bit of `LEARNT`
/// or every bit of `LINKED`, and no setting's own id may have them.
pub const MEANT: u32 = 0x0100_0000;
pub const NAMED: u32 = 0x0300_0000;

/// The fourth byte of every row of parts: no bit of `LEARNT`, and not
/// every bit of `LINKED`.
const ROW: u8 = 0x80;
const PARTS: &[u8; 4] = b"PART";
// A row is a pair's size, with one byte of it spoken for.
const CARRIED: usize = PAIR - 1;

// The sum a part's bytes are held to: CRC-32, as zip and png have it.
fn sum(name: &str, bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in name.as_bytes().iter().chain(bytes) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

/// A whole state: the settings, what they have learned and how they
/// are linked, then `parts`.
pub fn encode_whole(
    spec: &Spec,
    values: &[f64],
    ccs: &[Option<u8>],
    ties: &[Tied],
    parts: &Parts,
) -> Vec<u8> {
    let mut out = encode_linked(spec, values, ccs, ties);
    let mut count = u32::from_le_bytes([out[4], out[5], out[6], out[7]]);
    let mut pair = |id: u32, value: f64| {
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&value.to_le_bytes());
        count += 1;
    };
    for (param, value) in spec.params.iter().zip(values) {
        if param.has_terms() {
            pair(param.id | MEANT, param.plain(*value));
        }
        if let Some(named) = param.choice_sum(*value) {
            pair(param.id | NAMED, named as f64);
        }
    }
    out[4..8].copy_from_slice(&count.to_le_bytes());
    put_parts(&mut out, parts);
    out
}

fn put_parts(out: &mut Vec<u8>, parts: &Parts) {
    if parts.is_empty() {
        // A plugin that keeps nothing saves what it always saved.
        return;
    }
    let mut body = Vec::new();
    for (name, bytes) in parts.iter() {
        body.push(name.len() as u8);
        body.extend_from_slice(name.as_bytes());
        body.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        body.extend_from_slice(&sum(name, bytes).to_le_bytes());
        body.extend_from_slice(bytes);
    }
    let mut plain = PARTS.to_vec();
    plain.extend_from_slice(&(body.len() as u32).to_le_bytes());
    plain.extend(body);
    for carried in plain.chunks(CARRIED) {
        let mut row = [0u8; PAIR];
        row[3] = ROW;
        let (head, tail) = carried.split_at(carried.len().min(3));
        row[..head.len()].copy_from_slice(head);
        row[4..4 + tail.len()].copy_from_slice(tail);
        out.extend_from_slice(&row);
    }
}

// Where the pairs end in a state, by its own count: the parts' rows
// begin there. `None` for bytes that are not a state.
fn past_the_pairs(bytes: &[u8]) -> Option<&[u8]> {
    let rest = bytes.strip_prefix(MAGIC)?;
    let (count, rest) = rest.split_at_checked(4)?;
    let count = u32::from_le_bytes(count.try_into().ok()?) as usize;
    rest.get(count.checked_mul(PAIR)?..)
}

/// The parts saved in `bytes`: every one that is whole and sums
/// right. None for a state without any, or bytes that are not one.
pub fn parts(bytes: &[u8]) -> Parts {
    let mut found = Parts::new();
    let rows = past_the_pairs(bytes).unwrap_or(&[]);
    // Every whole row, as far as rows go.
    let plain: Vec<u8> = rows
        .as_chunks::<PAIR>()
        .0
        .iter()
        .take_while(|row| row[3] == ROW)
        .flat_map(|row| row[..3].iter().chain(&row[4..]).copied())
        .collect();
    let Some(rest) = plain.strip_prefix(PARTS) else {
        return found;
    };
    let Some((length, rest)) = rest.split_at_checked(4) else {
        return found;
    };
    let length = u32::from_le_bytes([length[0], length[1], length[2], length[3]]) as usize;
    // A state cut short has less than it says: what is there is read.
    let mut rest = &rest[..length.min(rest.len())];
    loop {
        let Some((&name_len, after)) = rest.split_first() else {
            return found;
        };
        let Some((name, after)) = after.split_at_checked(name_len as usize) else {
            return found;
        };
        let Some((head, after)) = after.split_at_checked(8) else {
            return found;
        };
        let length = u32::from_le_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let said = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
        // A length that runs off the end is this part cut short, or a
        // spoiled length: either way nothing after it can be found.
        let Some((bytes, after)) = after.split_at_checked(length) else {
            return found;
        };
        // A part whose sum is wrong is left out, and the next is still
        // where this one's length says.
        if let Ok(name) = std::str::from_utf8(name)
            && sum(name, bytes) == said
        {
            found.put(name, bytes);
        }
        rest = after;
    }
}

/// What a plugin's older build saved, as the settings, controllers
/// and parts the kit would have: a setting it does not name is at its
/// default, and an id this build does not have is ignored.
pub fn adopted(spec: &Spec, old: &Adopted) -> (Vec<f64>, Vec<Option<u8>>) {
    let mut values = spec.unsaid();
    for &(id, value) in &old.settings {
        if let Some(index) = spec.setting_of(id).filter(|_| value.is_finite()) {
            values[index] = value.clamp(0.0, 1.0);
        }
    }
    let mut ccs = vec![None; spec.params.len()];
    for &(id, cc) in &old.learnt {
        if let Some(index) = spec.setting_of(id).filter(|_| cc < 128) {
            ccs[index] = Some(cc);
        }
    }
    (values, ccs)
}

/// `Plugin::adopt`, without the plugin's type.
pub type Adopt = fn(&[u8]) -> Option<Adopted>;

/// Everything a host's bytes hold.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub values: Vec<f64>,
    pub learnt: Vec<Option<u8>>,
    pub links: Vec<Tied>,
    pub parts: Parts,
    /// What the kit keeps of sending and taking (`send::Sends::save`).
    pub sends: Option<Vec<u8>>,
    /// Whose sounds its editor had beside its own (`beside::Beside`).
    pub beside: Option<Vec<u8>>,
    /// What its page could undo, and its A and B (`Steps`).
    pub steps: Option<String>,
}

// The kit's own part for what a page could undo.
const STEPS: &str = "kit.steps";

fn steps_of(parts: &mut Parts) -> Option<String> {
    let mine = parts.get(STEPS).map(<[u8]>::to_vec);
    parts.remove(STEPS);
    String::from_utf8(mine?).ok()
}

/// Reads what a host hands back, as far as it reads: a state of the
/// kit's, or failing that one the plugin's older build wrote. `None`
/// for bytes that are neither. Every format loads through here, so
/// that none of them can come to read a project differently. One of
/// the kit's own is brought up to this release on the way
/// (`Plugin::reopened`).
pub fn load(spec: &Spec, adopt: Adopt, bytes: &[u8]) -> Option<Loaded> {
    if let Some(mut values) = decode(spec, bytes) {
        let mut parts = parts(bytes);
        let sends = crate::send::part_of(&mut parts);
        let beside = crate::beside::part_of(&mut parts);
        let steps = steps_of(&mut parts);
        (spec.reopened)(&mut values, &parts);
        // Whatever the plugin made of them, they are settings.
        let shipped = spec.defaults();
        for (value, shipped) in values.iter_mut().zip(shipped) {
            *value = if value.is_finite() {
                value.clamp(0.0, 1.0)
            } else {
                shipped
            };
        }
        return Some(Loaded {
            values,
            learnt: learnt(spec, bytes),
            links: linked(spec, bytes),
            parts,
            sends,
            beside,
            steps,
        });
    }
    let old = adopt(bytes)?;
    let (values, learnt) = adopted(spec, &old);
    Some(Loaded {
        values,
        learnt,
        links: vec![Tied::default(); spec.params.len()],
        parts: old.parts,
        sends: None,
        beside: None,
        steps: None,
    })
}

/// What the plugin itself had kept in `bytes`, whichever plugin that
/// is: every part but the kit's own.
pub fn kept(bytes: &[u8]) -> Parts {
    let mut parts = parts(bytes);
    crate::send::part_of(&mut parts);
    crate::beside::part_of(&mut parts);
    steps_of(&mut parts);
    parts
}

/// Puts what was loaded where an instance keeps it, and tells the
/// plugin's side, if it has one, before it returns (`Side::opened`).
pub fn take(shared: &Shared, keep: &Keep, loaded: Loaded) {
    let put = || {
        shared.scope().unheard.forget();
        shared.set_all(&loaded.values);
        shared.set_learnt(&loaded.learnt);
        shared.set_links(&loaded.links);
        shared.scope().sends.load(loaded.sends.as_deref());
        shared.scope().beside.load(loaded.beside.as_deref());
        shared.scope().steps.load(loaded.steps);
        keep.load(loaded.parts);
    };
    match shared.scope().side() {
        Some(side) => side.open(put),
        None => put(),
    }
    // Now, and not when it is next tended to: a render may start at
    // once.
    shared.scope().sends.tend(shared);
}

/// Everything an instance has to save, as bytes for the host. Nothing
/// here asks the audio thread for anything, so a host that saves
/// while it plays, as some do at every change, costs no sound. A
/// plugin's side is asked first for what it has not put
/// (`Side::saving`).
pub fn save(spec: &Spec, shared: &Shared, keep: &Keep) -> Vec<u8> {
    if let Some(side) = shared.scope().side() {
        side.save();
    }
    let mut parts = keep.parts();
    if let Some(sends) = shared.scope().sends.save(shared) {
        parts.put(crate::send::PART, &sends);
    }
    let scope = shared.scope();
    crate::beside::put_in(&mut parts, scope.beside.save(&scope.links));
    if let Some(steps) = shared.scope().steps.saved() {
        parts.put(STEPS, steps.as_bytes());
    }
    // A setting moved with no sound running is still a setting moved.
    let mut values = shared.values();
    scope.unheard.over(&mut values);
    encode_whole(spec, &values, &shared.learnt(), &shared.links(), &parts)
}

/// A state with nothing in it of what its page could undo, nor the
/// other of its A and B, nor whose sound was beside its own: for a
/// preset, which is one set of settings and may be given to somebody.
pub fn without_steps(bytes: &[u8]) -> Vec<u8> {
    let Some(rows) = past_the_pairs(bytes) else {
        return bytes.to_vec();
    };
    let mut parts = parts(bytes);
    let beside = crate::beside::part_of(&mut parts);
    if steps_of(&mut parts).is_none() && beside.is_none() {
        return bytes.to_vec();
    }
    let mut out = bytes[..bytes.len() - rows.len()].to_vec();
    put_parts(&mut out, &parts);
    out
}

/// A state with nothing in it of what was sent or whose sound was
/// taken, nor of what its page could undo: for one that goes to another song, where neither is so. Of
/// any plugin of ours, known here or not.
pub fn without_sending(bytes: &[u8]) -> Vec<u8> {
    let Some(rows) = past_the_pairs(bytes) else {
        return bytes.to_vec();
    };
    let pairs = &bytes[MAGIC.len() + 4..bytes.len() - rows.len()];
    // What a setting has learned and is linked to is under its own id,
    // with only the top byte another.
    let sent = |pair: &&[u8; PAIR]| {
        let id = u32::from_le_bytes([pair[0], pair[1], pair[2], pair[3]]);
        id & !TOP & !0xff == crate::send::SEND_IDS
    };
    let kept: Vec<u8> = pairs
        .as_chunks::<PAIR>()
        .0
        .iter()
        .filter(|pair| !sent(pair))
        .flatten()
        .copied()
        .collect();
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&((kept.len() / PAIR) as u32).to_le_bytes());
    out.extend(kept);
    put_parts(&mut out, &self::kept(bytes));
    out
}

pub fn encode(spec: &Spec, values: &[f64]) -> Vec<u8> {
    encode_learnt(spec, values, &[])
}

/// As `encode_learnt`, with how each setting is linked.
pub fn encode_linked(spec: &Spec, values: &[f64], ccs: &[Option<u8>], ties: &[Tied]) -> Vec<u8> {
    let mut out = encode_learnt(spec, values, ccs);
    let mut count = u32::from_le_bytes([out[4], out[5], out[6], out[7]]);
    let mut pair = |id: u32, value: f64| {
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&value.to_le_bytes());
        count += 1;
    };
    let linked = spec.params.iter().zip(ties).filter(|(_, t)| t.group != 0);
    for (p, tie) in linked {
        pair(p.id | LINKED, tie.group as f64);
        if !link::keeps_distance(tie.group) {
            continue;
        }
        pair(p.id | APART, tie.apart);
        if let Some(stands) = tie.stands {
            pair(p.id | STANDS, stands);
        }
    }
    out[4..8].copy_from_slice(&count.to_le_bytes());
    out
}

/// How each setting was linked when `bytes` was saved: to nothing, for
/// a state that is not one or says nothing of it.
pub fn linked(spec: &Spec, bytes: &[u8]) -> Vec<Tied> {
    let mut ties = vec![Tied::default(); spec.params.len()];
    let pairs = bytes
        .strip_prefix(MAGIC)
        .and_then(|rest| rest.get(4..))
        .unwrap_or(&[]);
    for pair in pairs.as_chunks::<PAIR>().0 {
        let id = u32::from_le_bytes([pair[0], pair[1], pair[2], pair[3]]);
        let mut value = [0; 8];
        value.copy_from_slice(&pair[4..]);
        let value = f64::from_le_bytes(value);
        let what = match id {
            id if id & LINKED == LINKED && id & LEARNT == 0 => LINKED,
            id => [APART, STANDS]
                .into_iter()
                .find(|what| id & TOP == *what)
                .unwrap_or(0),
        };
        let Some(index) = spec.setting_of(id & !what).filter(|_| what != 0) else {
            continue;
        };
        let tie = &mut ties[index];
        match what {
            LINKED if (1.0..link::GROUPS as f64).contains(&value) && value.fract() == 0.0 => {
                tie.group = value as u64;
            }
            APART if value.is_finite() => tie.apart = value,
            STANDS if value.is_finite() => tie.stands = Some(value),
            _ => {}
        }
    }
    ties
}

/// As `encode`, with the controller each setting has learned.
pub fn encode_learnt(spec: &Spec, values: &[f64], ccs: &[Option<u8>]) -> Vec<u8> {
    let learnt = spec.params.iter().zip(ccs).filter_map(|(p, cc)| {
        let cc = (*cc)?;
        // A half on top says a press turns it over. A build from
        // before that drops the half and follows the controller.
        let press = if cc & PRESSES == 0 { 0.0 } else { 0.5 };
        Some((p.id | LEARNT, f64::from(cc & !PRESSES) + press))
    });
    let pairs: Vec<(u32, f64)> = spec
        .params
        .iter()
        .zip(values)
        .map(|(p, &value)| (p.id, value))
        .chain(learnt)
        .collect();

    let mut out = Vec::with_capacity(8 + pairs.len() * PAIR);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(pairs.len() as u32).to_le_bytes());
    for (id, value) in pairs {
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

/// The controller each setting had learned when `bytes` was saved,
/// with `PRESSES` for one a press turns over:
/// none, for a state that is not one or says nothing of it.
pub fn learnt(spec: &Spec, bytes: &[u8]) -> Vec<Option<u8>> {
    let mut ccs = vec![None; spec.params.len()];
    let pairs = bytes
        .strip_prefix(MAGIC)
        .and_then(|rest| rest.get(4..))
        .unwrap_or(&[]);
    for pair in pairs.as_chunks::<PAIR>().0 {
        let id = u32::from_le_bytes([pair[0], pair[1], pair[2], pair[3]]);
        let mut value = [0; 8];
        value.copy_from_slice(&pair[4..]);
        let cc = f64::from_le_bytes(value);
        let index = Some(id)
            .filter(|id| id & LEARNT != 0)
            .and_then(|id| spec.setting_of(id & !LEARNT));
        if let Some(index) = index.filter(|_| (0.0..128.0).contains(&cc)) {
            ccs[index] = Some(cc as u8 | if cc.fract() == 0.0 { 0 } else { PRESSES });
        }
    }
    ccs
}

/// Every setting as `bytes` has it: one the state does not mention is
/// at its default, or at what it was before there was such a setting
/// where it says so (`Param::before`), and one this build does not know is ignored. `None`
/// if the bytes are not a state at all.
pub fn decode(spec: &Spec, bytes: &[u8]) -> Option<Vec<f64>> {
    let rest = bytes.strip_prefix(MAGIC)?;
    let (count, rest) = rest.split_at_checked(4)?;
    let count = u32::from_le_bytes(count.try_into().ok()?) as usize;
    // A state cut short has fewer pairs than it says: the whole ones
    // are read, and the settings they do not reach stay as they ship.
    // Refusing it all would open the project as new.
    let pairs = &rest[..count.saturating_mul(PAIR).min(rest.len())];

    let mut values = spec.unsaid();
    let mut meant = vec![(None, None); values.len()];
    for pair in pairs.as_chunks::<PAIR>().0 {
        let id = u32::from_le_bytes(pair[..4].try_into().ok()?);
        let value = f64::from_le_bytes(pair[4..].try_into().ok()?);
        if let Some(index) = spec.setting_of(id).filter(|_| value.is_finite()) {
            values[index] = value.clamp(0.0, 1.0);
        } else if let Some(index) = spec.setting_of(id & !TOP) {
            match id & TOP {
                MEANT => meant[index].0 = Some(value),
                NAMED if value >= 0.0 => meant[index].1 = Some(value as u64),
                _ => {}
            }
        }
    }
    for ((value, param), (plain, named)) in values.iter_mut().zip(spec.params).zip(meant) {
        *value = param.meant(*value, plain, named);
    }
    Some(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Info, Param, Role, list, range};

    const INFO: Info = Info {
        name: "",
        vendor: "",
        url: "",
        description: "",
        version: "",
        clap_id: "a.b",
        vst3_processor: [0; 4],
        vst3_controller: [1; 4],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (1, 1),
        min_size: (1, 1),
    };
    const MIX: Param = range(0, "mix", "Mix", "", (0.0, 1.0, 0.5), "");
    const MODE: Param = list(7, "mode", "Mode", "", &["A", "B", "C"], 1);
    const TONE: Param = range(3, "tone", "Tone", "", (0.0, 1.0, 0.25), "");

    fn spec(params: &'static [Param]) -> Spec {
        Spec {
            info: &INFO,
            params,
            own: params.len(),
            sender: false,
            meters: &[],
            assets: &[],
            themes: &[],
            key_in: 0,
            keys: 0,
            category: crate::Category::Other,
            reopened: |_, _| {},
            try_out: |_, _| None,
            carries: None,
        }
    }

    #[test]
    fn round_trips() {
        let spec = spec(&[MIX, MODE]);
        let bytes = encode(&spec, &[0.8, 1.0]);

        assert_eq!(decode(&spec, &bytes), Some(vec![0.8, 1.0]));
    }

    #[test]
    fn a_project_from_before_a_setting_has_it_as_things_were_then() {
        const NEW: Param = list(9, "new", "New", "", &["Off", "On"], 1);
        const WAS: Param = NEW.before(0.0);
        let old = encode(&spec(&[MIX]), &[0.8]);
        let from = Adopted {
            settings: vec![(0, 0.8)],
            ..Adopted::default()
        };
        // The setting, and what an old project and an older build's have.
        for (new, want) in [(NEW, 1.0), (WAS, 0.0)] {
            let params: &'static [Param] = Vec::leak(vec![MIX, new]);
            let now = spec(params);
            assert_eq!(decode(&now, &old), Some(vec![0.8, want]));
            assert_eq!(adopted(&now, &from).0, vec![0.8, want]);
            // A new one starts at its default, and what this build
            // saves is read as it was set.
            assert_eq!(now.defaults(), vec![0.5, 1.0]);
            for set in [0.0, 1.0] {
                let saved = encode(&now, &[0.8, set]);
                assert_eq!(decode(&now, &saved), Some(vec![0.8, set]));
            }
        }
        const NOT: Param = range(1, "gain", "Gain", "", (0.0, 1.0, 0.5), "").before(2.0);
        let said = spec(&[NOT]).problems();
        assert!(said.iter().any(|p| p.contains("before 2")), "{said:?}");
    }

    #[test]
    fn a_setting_opens_at_what_it_was_when_its_range_has_grown_or_its_list_is_longer() {
        const GAIN: Param = range(1, "gain", "Gain", "dB", (-12.0, 12.0, 0.0), "");
        const WIDER: Param = range(1, "gain", "Gain", "dB", (-24.0, 36.0, 0.0), "");
        const LESS: Param = range(1, "gain", "Gain", "dB", (-3.0, 3.0, 0.0), "");
        const LONGER: Param = list(7, "mode", "Mode", "", &["A", "B", "C", "D", "E"], 1);
        let was = spec(&[GAIN, MODE]);
        let shown = |spec: &Spec, bytes: &[u8]| -> Vec<f64> {
            let values = load(spec, |_| None, bytes).unwrap().values;
            let plain = spec.params.iter().zip(values).map(|(p, v)| p.plain(v));
            plain.map(|v| (v * 1e9).round() / 1e9).collect()
        };
        // Six decibels and the last choice.
        let saved = encode_whole(&was, &[0.75, 1.0], &[], &[], &Parts::new());

        assert_eq!(shown(&was, &saved), [6.0, 2.0]);
        assert_eq!(shown(&spec(&[WIDER, LONGER]), &saved), [6.0, 2.0]);
        assert_eq!(
            shown(&spec(&[LESS, MODE]), &saved),
            [3.0, 2.0],
            "as near as it goes"
        );
        // A choice put in among the others moves none of them, and one
        // that is called something else now is the one in its place.
        for (choices, want) in [
            (&["A", "New", "B", "C"][..], 3.0),
            (&["C", "B", "A"], 0.0),
            (&["A", "B", "See"], 2.0),
            (&["A", "B", "See", "D"], 2.0),
        ] {
            let mode = list(7, "mode", "Mode", "", choices, 1);
            let now = spec(Box::leak(Box::new([GAIN, mode])));
            assert_eq!(shown(&now, &saved), [6.0, want], "{choices:?}");
        }
        // Saved before this was kept, it is where it was between the
        // ends, as it always has been.
        let older = encode(&was, &[0.75, 1.0]);
        assert_eq!(shown(&spec(&[WIDER, MODE]), &older), [21.0, 2.0]);
    }

    #[test]
    fn a_setting_whose_range_is_as_it_was_comes_back_to_the_bit() {
        const HZ: Param = range(1, "hz", "Hz", "Hz", (20.0, 20_000.0, 440.0), "Hz").skew(3.0);
        let spec = spec(&[HZ, MODE, MIX]);
        for step in 0..=1000 {
            let at = f64::from(step) / 1000.0;
            let values = vec![at, at, at];
            let saved = encode_whole(&spec, &values, &[], &[], &Parts::new());
            assert_eq!(decode(&spec, &saved), Some(values));
            // Spoiled where it says from 0 to 1, what it was still says.
            let mut spoiled = saved.clone();
            spoiled[12..20].copy_from_slice(&f64::NAN.to_le_bytes());
            let read = decode(&spec, &spoiled).unwrap();
            assert!((read[0] - at).abs() < 1e-9, "{at}: {}", read[0]);
        }
        // What an older build looks for by its bits, it does not find.
        for ours in [MEANT, NAMED] {
            assert_eq!(ours & LEARNT, 0);
            assert!(ours & LINKED != LINKED && ours != APART && ours != STANDS);
        }
    }

    #[test]
    fn a_setting_whose_id_or_choices_a_project_could_not_tell_apart_is_a_problem() {
        const FAR: Param = range(0x0100_0000, "far", "Far", "", (0.0, 1.0, 0.5), "");
        const TWICE: Param = list(4, "twice", "Twice", "", &["A", "B", "A"], 0);
        let found = |params| {
            let all = spec(params).problems();
            let of = |key: &str| all.iter().filter(|why| why.starts_with(key)).count();
            (of("far"), of("twice"), of("mode"))
        };
        assert_eq!(found(&[MODE, TWICE, FAR]), (1, 1, 0));
        assert_eq!(found(&[MODE]), (0, 0, 0));
    }

    #[test]
    fn a_later_build_reads_an_older_state() {
        let old = encode(&spec(&[MIX, MODE]), &[0.8, 1.0]);
        // Reordered, one added, one dropped.
        let cases: [(&'static [Param], Vec<f64>); 3] = [
            (&[MODE, MIX], vec![1.0, 0.8]),
            (&[MIX, MODE, TONE], vec![0.8, 1.0, 0.25]),
            (&[TONE, MIX], vec![0.25, 0.8]),
        ];

        for (params, want) in cases {
            assert_eq!(decode(&spec(params), &old), Some(want));
        }
    }

    #[test]
    fn refuses_what_is_not_a_state_and_bounds_what_is() {
        let spec = spec(&[MIX]);
        let mut wild = encode(&spec, &[7.0]);

        assert_eq!(decode(&spec, &wild), Some(vec![1.0]), "clamped");
        wild[8..12].copy_from_slice(&0u32.to_le_bytes());
        wild[12..].copy_from_slice(&f64::NAN.to_le_bytes());
        assert_eq!(decode(&spec, &wild), Some(vec![0.5]), "not a number");
        for bytes in [&b""[..], b"KIT", b"KIT1\0\0", b"NOPE\0\0\0\0"] {
            assert_eq!(decode(&spec, bytes), None, "{bytes:?}");
        }
    }

    #[test]
    fn what_a_setting_has_learned_is_saved_with_it_and_comes_back() {
        let spec = spec(&[MIX, MODE, TONE]);
        let bytes = encode_learnt(&spec, &[0.8, 1.0, 0.1], &[Some(74), None, Some(0)]);

        assert_eq!(learnt(&spec, &bytes), [Some(74), None, Some(0)]);
        // The settings themselves read as they always did.
        assert_eq!(decode(&spec, &bytes), Some(vec![0.8, 1.0, 0.1]));
    }

    #[test]
    fn a_state_from_before_learning_has_learned_nothing() {
        let spec = spec(&[MIX, MODE]);

        assert_eq!(learnt(&spec, &encode(&spec, &[0.8, 1.0])), [None, None]);
        assert_eq!(learnt(&spec, b"junk"), [None, None]);
        assert_eq!(learnt(&spec, b""), [None, None]);
    }

    #[test]
    fn a_controller_moves_the_setting_that_learned_it_as_a_gesture() {
        use crate::{BEGIN, END, SET, Shared};
        let spec = spec(&[MIX, MODE]);
        let shared = Shared::new(&spec);

        // Nothing has learned it: nothing moves.
        shared.controller(74, 127);
        assert_eq!(shared.value(0), Some(0.5));

        shared.scope().learn.listen(Some(0));
        shared.controller(74, 127);
        assert_eq!(shared.value(0), Some(1.0));
        assert_eq!(shared.take_edit(0), BEGIN | SET | END);
        shared.controller(74, 0);
        assert_eq!(shared.value(0), Some(0.0));

        // And it is what gets saved, and put back.
        assert_eq!(shared.learnt(), [Some(74), None]);
        let other = Shared::new(&spec);
        other.set_learnt(&shared.learnt());
        other.controller(74, 127);
        assert_eq!(other.value(0), Some(1.0));
    }

    #[test]
    fn a_press_of_a_controller_turns_a_choice_on_to_its_next() {
        use crate::{BEGIN, END, SET, Shared};
        const ON: Param = list(9, "on", "On", "", &["Off", "On"], 0);
        let spec = spec(&[MIX, MODE, ON]);
        let shared = Shared::new(&spec);
        let learn = &shared.scope().learn;
        learn.bind(1, Some(20));
        learn.bind(2, Some(21));
        learn.press(1, true);
        learn.press(2, true);
        shared.take_edit(2);

        // Held, let go and held again, as a button that sends its
        // number only while it is held does: one press, one turn.
        for (value, want) in [(127, 1.0), (0, 1.0), (127, 0.0), (90, 0.0), (0, 0.0)] {
            shared.controller(21, value);
            assert_eq!(shared.value(2), Some(want), "{value}");
        }
        assert_eq!(shared.take_edit(2), BEGIN | SET | END);
        // One of several goes on to the next, and round.
        for want in [1.0, 0.0, 0.5] {
            shared.controller(20, 127);
            shared.controller(20, 0);
            assert_eq!(shared.value(1), Some(want));
        }

        // It is kept with what was learned, and an older build, which
        // reads whole numbers, finds the controller it would follow.
        let saved = encode_learnt(&spec, &spec.defaults(), &shared.learnt());
        assert_eq!(learnt(&spec, &saved), shared.learnt());
        let older = saved[8..].as_chunks::<PAIR>().0.last().unwrap();
        let read = f64::from_le_bytes(older[4..].try_into().unwrap());
        assert_eq!((read as u8, read), (21, 21.5));
        let other = Shared::new(&spec);
        other.set_learnt(&learnt(&spec, &saved));
        other.controller(21, 127);
        other.controller(21, 0);
        assert_eq!(other.value(2), Some(1.0));
    }

    #[test]
    fn a_number_follows_its_controller_whatever_is_asked_of_a_press() {
        use crate::Shared;
        let spec = spec(&[MIX]);
        let shared = Shared::new(&spec);
        shared.scope().learn.bind(0, Some(7));
        shared.scope().learn.press(0, true);

        shared.controller(7, 127);
        shared.controller(7, 0);
        assert_eq!(shared.value(0), Some(0.0));
    }

    #[test]
    fn link_groups_are_saved_beside_the_settings_and_harm_nothing_else() {
        let spec = spec(&[MIX, MODE]);
        let values = spec.defaults();
        let mut groups = vec![Tied::default(); spec.params.len()];
        groups[0] = Tied::to(4_503_599_627_370_495);
        let ccs = vec![Some(7); spec.params.len()];
        let saved = encode_linked(&spec, &values, &ccs, &groups);

        assert_eq!(linked(&spec, &saved), groups);
        // The settings and the controllers read as they did.
        assert_eq!(decode(&spec, &saved), Some(values.clone()));
        assert_eq!(learnt(&spec, &saved), ccs);
        // A state from before linking says nothing of it.
        let old = encode_learnt(&spec, &values, &ccs);
        assert!(linked(&spec, &old).iter().all(|t| t.group == 0));
        assert!(linked(&spec, b"junk").iter().all(|t| t.group == 0));
    }

    #[test]
    fn a_link_that_keeps_its_distance_is_saved_and_an_older_build_opens_it_unlinked() {
        let spec = spec(&[MIX, MODE, TONE]);
        let values = [0.8, 1.0, 0.1];
        let apart = Tied {
            group: 9 | link::KEEPS,
            apart: -6.25,
            stands: Some(22.0),
        };
        let bare = Tied {
            stands: None,
            ..apart
        };
        for tie in [apart, bare] {
            let ties = [Tied::to(7), Tied::default(), tie];
            let saved = encode_whole(&spec, &values, &[Some(74)], &ties, &kept());
            assert_eq!(linked(&spec, &saved), ties);
            assert_eq!(decode(&spec, &saved), Some(values.to_vec()));
            assert_eq!(learnt(&spec, &saved), [Some(74), None, None]);
            assert_eq!(parts(&saved), kept());

            // What an older build looks for, by the bits it looks by: a
            // group under 2^52. It finds the plain link and no other.
            let older: Vec<(u32, f64)> = saved[8..]
                .as_chunks::<PAIR>()
                .0
                .iter()
                .map(|pair| {
                    let id = u32::from_le_bytes(pair[..4].try_into().unwrap());
                    (id, f64::from_le_bytes(pair[4..].try_into().unwrap()))
                })
                .filter(|(id, _)| id & LINKED == LINKED && id & LEARNT == 0)
                .filter(|(_, group)| (1.0..4_503_599_627_370_496.0).contains(group))
                .collect();
            assert_eq!(older, [(MIX.id | LINKED, 7.0)]);
            // And it takes neither of the others for a controller.
            assert!([APART, STANDS].iter().all(|bits| bits & LEARNT == 0));
        }
        // A link of the plain kind saves what it always did: one pair.
        let plain = encode_linked(&spec, &values, &[], &[Tied::to(7)]);
        assert_eq!(plain.len(), 8 + 4 * PAIR);
    }

    // Bytes that look like nothing in particular, the same each run.
    fn noise(seed: u32, len: usize) -> Vec<u8> {
        let mut x = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
        (0..len)
            .map(|_| {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (x >> 24) as u8
            })
            .collect()
    }

    fn kept() -> Parts {
        let mut parts = Parts::new();
        parts.put("pattern", b"x..x..x.");
        parts.put("plan.final", &noise(7, 1000));
        parts.put("empty", b"");
        parts.put("scale", b"0 2 3 5 7 8 10");
        parts
    }

    fn whole(spec: &Spec, parts: &Parts) -> Vec<u8> {
        encode_whole(
            spec,
            &[0.8, 1.0, 0.1],
            &[Some(74), None, Some(0)],
            &[Tied::default(), Tied::to(9), Tied::default()],
            parts,
        )
    }

    #[test]
    fn parts_are_saved_after_the_settings_and_come_back_with_them() {
        let spec = spec(&[MIX, TONE, MODE]);
        let bytes = whole(&spec, &kept());
        assert_eq!(parts(&bytes), kept());
        assert_eq!(decode(&spec, &bytes), Some(vec![0.8, 1.0, 0.1]));
        assert_eq!(learnt(&spec, &bytes), [Some(74), None, Some(0)]);
        assert_eq!(linked(&spec, &bytes)[1], Tied::to(9));
        // A plugin that keeps nothing saves the pairs and no more.
        let plain = whole(&spec, &Parts::new());
        assert_eq!(past_the_pairs(&plain), Some(&[][..]));
        assert!(parts(&plain).is_empty());
        assert!(parts(b"junk").is_empty() && parts(b"").is_empty());
    }

    // A build from before parts reads past the pairs for controllers
    // and links, which is what `learnt` and `linked` still do.
    #[test]
    fn what_a_page_could_undo_is_in_a_project_and_in_no_preset() {
        let spec = spec(&[MIX]);
        let keep = Keep::new(|_| None);
        keep.load(kept());
        let shared = Shared::new(&spec);
        let bare = save(&spec, &shared, &keep);
        let steps = &shared.scope().steps;
        steps.keep("all".into(), Some("{\"slot\":\"B\"}".into()));
        let beside = &shared.scope().beside;
        beside.load(Some(b"77\t\tKick\tUndertow\n8\t\tBass\tKit EQ"));
        let project = save(&spec, &shared, &keep);
        assert_ne!(project, bare);
        assert_eq!(without_steps(&project), bare);
        assert_eq!(without_steps(&bare), bare);
        assert_eq!(super::kept(&project), kept(), "no part of the plugin's");
        assert_eq!(super::kept(&without_sending(&project)), kept());

        let opened = |bytes: &[u8]| load(&spec, |_| None, bytes).unwrap();
        let other = Shared::new(&spec);
        let whose = || {
            let scope = other.scope();
            let whose = scope.beside.now(&scope.links);
            whose.first().map(|other| other.named.track.clone())
        };
        let said = || other.scope().steps.kept();
        take(&other, &keep, opened(&project));
        assert_eq!(said().as_deref(), Some("{\"slot\":\"B\"}"));
        assert_eq!(save(&spec, &other, &keep), project, "and saved again");
        take(&other, &keep, opened(&bare));
        assert!(said().is_some(), "a preset has none to put there");
        assert_eq!(whose().as_deref(), Some("Kick"), "nor of whose sound");
        assert!(opened(&without_steps(&project)).beside.is_none());
        assert!(opened(&without_sending(&project)).beside.is_none());

        // What a page has said since is newer than any project.
        other.scope().steps.keep("mine".into(), None);
        take(&other, &keep, opened(&project));
        assert_eq!(said().as_deref(), Some("mine"));
        other.scope().beside.choose(0);
        assert_eq!(save(&spec, &other, &keep), bare);

        let much = "x".repeat(crate::MOST_SAVED + 1);
        other.scope().steps.keep("mine".into(), Some(much));
        assert_eq!(save(&spec, &other, &keep), bare, "more than is saved");
    }

    #[test]
    fn nothing_a_plugin_keeps_is_taken_for_a_controller_or_a_link() {
        let spec = spec(&[MIX, TONE, MODE]);
        let before = encode(&spec, &[0.8, 1.0, 0.1]);
        // The worst a part could hold: pairs that say exactly that.
        let mut pairs = Vec::new();
        for p in spec.params {
            for bit in [LEARNT, LINKED, LEARNT | LINKED] {
                pairs.extend_from_slice(&(p.id | bit).to_le_bytes());
                pairs.extend_from_slice(&64f64.to_le_bytes());
            }
        }
        let sizes = [0usize, 1, 11, 12, 13, 100, 1000, 4097];
        let hostile = (0..12)
            .map(|shift| [vec![0u8; shift], pairs.clone()].concat())
            .chain([vec![0xff; 240], vec![0x4c; 240], vec![0x31; 240]])
            .chain(sizes.iter().map(|&len| noise(len as u32, len)));
        for held in hostile {
            let mut kept = Parts::new();
            kept.put("a", &held);
            kept.put("b", &held);
            let bytes = encode_whole(&spec, &[0.8, 1.0, 0.1], &[], &[], &kept);
            assert_eq!(learnt(&spec, &bytes), learnt(&spec, &before));
            assert_eq!(linked(&spec, &bytes), linked(&spec, &before));
            assert_eq!(decode(&spec, &bytes), decode(&spec, &before));
            assert_eq!(parts(&bytes), kept);
        }
    }

    #[test]
    fn a_state_cut_short_anywhere_loads_as_far_as_it_reads() {
        let spec = spec(&[MIX, TONE, MODE]);
        let kept = kept();
        let bytes = whole(&spec, &kept);
        let mut most = 0;
        for cut in 0..=bytes.len() {
            let short = &bytes[..cut];
            match decode(&spec, short) {
                // Not even the count: not a state.
                None => assert!(cut < 8, "refused at {cut}"),
                Some(values) => {
                    // Each setting is as saved or as it ships.
                    let reached = (cut - 8) / PAIR;
                    for (i, value) in values.iter().enumerate() {
                        let want = match i < reached {
                            true => [0.8, 1.0, 0.1][i],
                            false => spec.params[i].default_norm(),
                        };
                        assert_eq!(*value, want, "setting {i} cut at {cut}");
                    }
                }
            }
            // Every part that comes back is one that was saved, whole,
            // and cutting later never loses one that was there.
            let found = parts(short);
            for (name, held) in found.iter() {
                assert_eq!(kept.get(name), Some(held), "{name} cut at {cut}");
            }
            assert!(found.len() >= most, "a part went missing at {cut}");
            most = found.len();
        }
        assert_eq!(most, kept.len());
    }

    #[test]
    fn a_spoiled_byte_costs_at_most_what_it_was_in() {
        let spec = spec(&[MIX, TONE, MODE]);
        let kept = kept();
        let clean = whole(&spec, &kept);
        let rows = clean.len() - past_the_pairs(&clean).unwrap().len();
        let mut lost_one = 0;
        for at in rows..clean.len() {
            let mut bytes = clean.clone();
            bytes[at] ^= 0x5a;
            let found = parts(&bytes);
            // Never a part that says something it did not say.
            for (name, held) in found.iter() {
                assert_eq!(kept.get(name), Some(held), "{name} spoiled at {at}");
            }
            if found.len() == kept.len() - 1 {
                lost_one += 1;
            }
            // The settings are not in the rows and do not care.
            assert_eq!(decode(&spec, &bytes), Some(vec![0.8, 1.0, 0.1]));
        }
        // A byte spoiled inside one part's own bytes loses that part
        // and no other: so for most of the thousand in the plan.
        assert!(lost_one > 900, "{lost_one}");
    }

    #[test]
    fn an_older_build_s_state_becomes_settings_by_id_and_what_they_learned() {
        let spec = spec(&[MIX, TONE, MODE]);
        let old = Adopted {
            // Out of order, one out of range, one not a number, one
            // this build does not have.
            settings: vec![
                (TONE.id, 0.25),
                (MIX.id, 7.0),
                (MODE.id, f64::NAN),
                (999, 0.5),
            ],
            learnt: vec![(TONE.id, 74), (MIX.id, 200), (999, 1)],
            parts: Parts::new(),
        };
        let (values, ccs) = adopted(&spec, &old);
        assert_eq!(values, [1.0, 0.25, MODE.default_norm()]);
        assert_eq!(ccs, [None, Some(74), None]);
    }
}
