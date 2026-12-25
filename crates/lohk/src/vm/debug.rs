//! What the debugger sees of a script paused at a statement's start (D202 to D205): the frames running, their
//! registers, the script's shared names and its memory, in a script compiled for the debugger.

use super::heap::Heap;
use super::machine::Frame;
use crate::compile::bytecode::Compiled;

/// A script stopped at a `DebugLine`, for the debugger to look at and, for a `mut` name, change (D204).
pub struct DebugView<'a> {
    /// The `DebugLine`'s site, in `Compiled::debug`.
    pub site: u32,
    /// The task's whole stack: every frame's registers.
    pub stack: &'a mut [u64],
    /// Where the running procedure's registers start in `stack`.
    pub base: usize,
    /// The calls still running under it, outermost first.
    pub frames: &'a [Frame],
    /// The top-level names shared with procedures (D51).
    pub globals: &'a mut [u64],
    pub heap: &'a mut Heap,
    pub compiled: &'a Compiled,
}

/// What the script does after a `DebugLine`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugAction {
    /// Carries on.
    Continue,
    /// Stops the run, so the debugger can run the script again from its start, quietly, up to an earlier line
    /// (D205).
    Rewind,
    /// trace: D203. Pauses the task here and hands control back to the host, as a door that pauses does (D49).
    Pause,
}
