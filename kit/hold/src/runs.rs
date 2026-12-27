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

/// The ports of one side: each channel's sound, and where the plugin
/// finds it.
pub(crate) struct Ports {
    pub sound: Vec<Vec<Vec<f32>>>,
    pub at: Vec<Vec<*mut f32>>,
}

impl Ports {
    fn of(channels: &[usize], block: usize) -> Self {
        let each = |n: &usize| (vec![vec![0.0; block]; *n], vec![std::ptr::null_mut(); *n]);
        let (sound, at) = channels.iter().map(each).unzip();
        Self { sound, at }
    }

    /// Points at every channel afresh: they are lent out between
    /// blocks.
    pub fn point(&mut self) {
        let all = self.sound.iter_mut().flatten();
        let at = self.at.iter_mut().flatten();
        all.zip(at).for_each(|(sound, at)| *at = sound.as_mut_ptr());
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
