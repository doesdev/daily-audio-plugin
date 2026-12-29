//! The half of a held plugin that plays, whatever format it is in.
//! Everything a block needs is made when it is started, so that a
//! block allocates nothing here.

use crate::Song;

/// The most a block can be told, and can tell of.
pub(crate) const MOST: usize = 1024;

/// How many channels each port has, the main one first where there is
/// one.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Shape {
    pub ins: Vec<usize>,
    pub outs: Vec<usize>,
    pub midi: bool,
    /// Whether it may play notes of its own.
    pub notes: bool,
    /// Whether every one of `ins` is a sidechain, which is how an
    /// instrument that listens has it.
    pub no_main: bool,
}

impl Shape {
    /// How many of `ins` come before the first sidechain.
    pub fn before_keys(&self) -> usize {
        usize::from(!self.no_main && !self.ins.is_empty())
    }
}

/// A setting that was moved in the plugin's own editor, or by itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moved {
    pub id: u32,
    pub what: What,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum What {
    /// A person took hold of it.
    Begin,
    /// Where it is now.
    To(f64),
    /// And let go.
    End,
}

/// A message a plugin made of its own, as a keyboard would send it, and
/// the frame of the block it made it at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub at: u32,
    pub data: [u8; 3],
}

/// The notes a plugin makes in a block, in the order they happen. It
/// takes no more than it has room for and never grows.
#[derive(Default)]
pub(crate) struct Notes(Vec<Note>);

impl Notes {
    pub fn new() -> Self {
        Self(Vec::with_capacity(MOST))
    }

    /// Whether there was room for it. What is no message to a channel
    /// is let go, and that is no fault of whoever made it.
    pub fn add(&mut self, at: u32, data: [u8; 3]) -> bool {
        if !(0x80..0xF0).contains(&data[0]) {
            return true;
        }
        if self.0.len() == self.0.capacity() {
            return false;
        }
        let after = self.0.partition_point(|note| note.at <= at);
        self.0.insert(after, Note { at, data });
        true
    }

    /// None is past the end of a block of `frames`.
    pub fn within(&mut self, frames: usize) {
        let last = frames.saturating_sub(1) as u32;
        self.0
            .iter_mut()
            .for_each(|note| note.at = note.at.min(last));
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn all(&self) -> &[Note] {
        &self.0
    }
}

// How hard, from nought to one, as a keyboard says it.
fn hard(level: f64) -> u8 {
    (level.clamp(0.0, 1.0) * 127.0).round() as u8
}

/// The message for a note struck this hard, from nought to one. One
/// struck with no force at all is struck all the same: a keyboard means
/// something else by none.
pub(crate) fn struck(channel: i16, key: i16, level: f64) -> [u8; 3] {
    [
        0x90 | (channel & 15) as u8,
        (key & 127) as u8,
        hard(level).max(1),
    ]
}

/// And for one let go of. With no key it is every one on the channel.
pub(crate) fn let_go(channel: i16, key: i16, level: f64) -> [u8; 3] {
    let channel = (channel.max(0) & 15) as u8;
    match key {
        0.. => [0x80 | channel, (key & 127) as u8, hard(level)],
        _ => [0xB0 | channel, 123, 0],
    }
}

/// One channel of sound for a block, with room to spare on both sides.
/// A plugin that writes past the end of its block, as some do that cut
/// a block where a note falls, then spoils nothing of anybody's.
pub(crate) struct Channel {
    all: Vec<f32>,
    from: usize,
    block: usize,
}

// What the widest instructions there are would have a sound begin at.
const ALIGNED: usize = 64;

impl Channel {
    fn new(block: usize) -> Self {
        let spare = block.max(1024);
        let all = vec![0.0f32; block + 2 * spare + ALIGNED];
        let from = spare + all[spare..].as_ptr().align_offset(ALIGNED);
        Self { all, from, block }
    }

    // Of all there is of it, and not of the block alone.
    fn at(&mut self) -> *mut f32 {
        self.all[self.from..].as_mut_ptr()
    }
}

impl std::ops::Deref for Channel {
    type Target = [f32];
    fn deref(&self) -> &[f32] {
        &self.all[self.from..self.from + self.block]
    }
}

impl std::ops::DerefMut for Channel {
    fn deref_mut(&mut self) -> &mut [f32] {
        &mut self.all[self.from..self.from + self.block]
    }
}

/// The ports of one side: each channel's sound, and where the plugin
/// finds it.
pub(crate) struct Ports {
    pub sound: Vec<Vec<Channel>>,
    pub at: Vec<Vec<*mut f32>>,
}

impl Ports {
    fn of(channels: &[usize], block: usize) -> Self {
        let some = |n: usize| (0..n).map(|_| Channel::new(block)).collect::<Vec<_>>();
        let each = |n: &usize| (some(*n), vec![std::ptr::null_mut(); *n]);
        let (sound, at) = channels.iter().map(each).unzip();
        Self { sound, at }
    }

    /// Points at every channel afresh: they are lent out between
    /// blocks.
    pub fn point(&mut self) {
        let all = self.sound.iter_mut().flatten();
        let at = self.at.iter_mut().flatten();
        all.zip(at).for_each(|(sound, at)| *at = sound.at());
    }

    fn silence(&mut self) {
        self.sound
            .iter_mut()
            .flatten()
            .for_each(|channel| channel.fill(0.0));
    }
}

/// What a format does for the half that plays. Dropped, it stops.
pub(crate) trait Plays {
    fn set(&mut self, id: u32, value: f64, at: u32) -> bool;
    fn midi(&mut self, data: [u8; 3], at: u32) -> bool;
    fn moved(&self) -> &[Moved];
    fn notes(&self) -> &[Note];
    /// Plays `frames` of what is in `ins`, no more than it was started
    /// for, into `outs`, which is silent.
    fn block(
        &mut self,
        frames: usize,
        ins: &mut Ports,
        outs: &mut Ports,
        song: Option<&Song>,
    ) -> bool;
    fn reset(&mut self);
}

/// A plugin that plays. It goes to the audio thread and is let go
/// anywhere else, which is what stops it.
pub struct Runs {
    plays: Box<dyn Plays>,
    ins: Ports,
    outs: Ports,
    midi: bool,
    before_keys: usize,
    block: usize,
}

// One thread at a time has it, and it is all that thread uses.
unsafe impl Send for Runs {}

impl Runs {
    pub(crate) fn new(plays: Box<dyn Plays>, shape: &Shape, block: usize) -> Self {
        Self {
            plays,
            ins: Ports::of(&shape.ins, block),
            outs: Ports::of(&shape.outs, block),
            midi: shape.midi,
            before_keys: shape.before_keys(),
            block,
        }
    }

    /// Whether it has a sound put in at all, which most instruments
    /// have not.
    pub fn takes_sound(&self) -> bool {
        self.before_keys > 0
    }

    /// Channel `ch` of the sound for the next block, for one that
    /// `takes_sound`.
    pub fn input(&mut self, ch: usize) -> &mut [f32] {
        &mut self.ins.sound[0][ch]
    }

    /// Channel `ch` of sidechain `key`, the first being nought.
    pub fn key(&mut self, key: usize, ch: usize) -> &mut [f32] {
        &mut self.ins.sound[self.before_keys + key][ch]
    }

    /// Channel `ch` of what came out of the last block.
    pub fn output(&self, ch: usize) -> &[f32] {
        &self.outs.sound[0][ch]
    }

    /// The same of any of its outputs, in the order `Held::outputs` has
    /// them.
    pub fn output_of(&self, port: usize, ch: usize) -> &[f32] {
        &self.outs.sound[port][ch]
    }

    /// Moves a setting `at` a frame of the next block, to a value as
    /// `Held::to_play` has it. False when there is no more room in the block.
    pub fn set(&mut self, id: u32, value: f64, at: u32) -> bool {
        self.plays.set(id, value, at)
    }

    /// A message from a keyboard or a controller, `at` a frame of the
    /// next block. False when it is not told: it takes none, has no use
    /// for that one, or has no more room in the block.
    pub fn midi(&mut self, data: [u8; 3], at: u32) -> bool {
        self.midi && self.plays.midi(data, at)
    }

    /// Settings the plugin moved by itself in the last block, as its
    /// editor does: `Held::from_play` says where to.
    pub fn moved(&self) -> &[Moved] {
        self.plays.moved()
    }

    /// What the plugin played of its own in the last block, in the order
    /// it did: notes, and whatever else a keyboard sends.
    pub fn notes(&self) -> &[Note] {
        self.plays.notes()
    }

    /// Plays `frames`, with where the song is if that is known.
    /// Whether it did: what comes out is silence when it did not.
    pub fn block(&mut self, frames: usize, song: Option<&Song>) -> bool {
        self.outs.silence();
        if frames == 0 || frames > self.block {
            return false;
        }
        let done = self
            .plays
            .block(frames, &mut self.ins, &mut self.outs, song);
        if !done {
            self.outs.silence();
        }
        done
    }

    /// Has it forget what it has heard.
    pub fn reset(&mut self) {
        self.plays.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_that_writes_past_its_block_spoils_no_other_channel() {
        for block in [1, 17, 64, 512, 4096] {
            let mut ports = Ports::of(&[2, 2], block);
            ports.point();
            let at: Vec<_> = ports.at.iter().flatten().copied().collect();
            for (k, at) in at.iter().enumerate() {
                assert_eq!(*at as usize % ALIGNED, 0, "{block}: channel {k}");
                // The block, and as much again.
                let written = unsafe { std::slice::from_raw_parts_mut(*at, 2 * block) };
                written.fill(1.0 + k as f32);
            }
            for (k, channel) in ports.sound.iter().flatten().enumerate() {
                assert_eq!(channel.len(), block);
                let own = |x: &f32| *x == 1.0 + k as f32;
                assert!(channel.iter().all(own), "{block}: channel {k}");
            }
        }
    }
}
