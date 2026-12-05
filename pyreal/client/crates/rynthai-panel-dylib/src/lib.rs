//! The RynthAi panel built as a library of its own, which a client built with hot-reload loads in
//! place of the panel it was built with.
//!
//! **Depends on** `pyreal-rynthai-panel` (the panel it wraps), `pyreal-ui-kit` (the painter and
//! context handed over) and `tracing` (the host's logging, passed in). **Used by** the hot-reload
//! loader (`pyreal-rynthai-hot`), which loads the built library and names its entry points from
//! here.
//!
//! **Must never** be loaded by a client whose stamp differs from [`pyreal_rynthai_stamp`]'s: what
//! crosses is Rust types laid out by one compiler from one set of sources, with no stable ABI.
//! The loader checks the stamp first. Nothing here keeps state; the panel's state is the host's.
//!
//! Two names are exported unmangled: [`pyreal_rynthai_stamp`], with the C calling convention, so
//! that it can be called before anything else is trusted, and [`pyreal_rynthai_frame`], the
//! panel's frame with the Rust calling convention, of type [`FrameFn`].

#![deny(unsafe_code)]

use pyreal_rynthai_panel::{Output, State, View};
use pyreal_ui_kit::draw::Rect;
use pyreal_ui_kit::paint::Painter;
use pyreal_ui_kit::widgets::Ctx;

/// The library's file stem, before the platform's prefix and suffix
/// (`std::env::consts::DLL_PREFIX`, `DLL_SUFFIX`).
pub const LIB_STEM: &str = "pyreal_rynthai_panel_dylib";
/// The exported name of [`pyreal_rynthai_stamp`], nul-terminated.
pub const STAMP_SYMBOL: &[u8] = b"pyreal_rynthai_stamp\0";
/// The exported name of [`pyreal_rynthai_frame`], nul-terminated.
pub const FRAME_SYMBOL: &[u8] = b"pyreal_rynthai_frame\0";

/// The stamp entry point's type.
pub type StampFn = extern "C" fn() -> u64;
/// The frame entry point's type: [`pyreal_rynthai_panel::frame`] with the host's logging.
pub type FrameFn =
    fn(&mut Painter<'_>, &mut Ctx<'_>, Rect, &View, &mut State, &tracing::Dispatch) -> Output;

// The exported functions have the types the loader reads them as.
const _: StampFn = pyreal_rynthai_stamp;
const _: FrameFn = pyreal_rynthai_frame;

/// The stamp of the panel in this library: [`pyreal_rynthai_panel::stamp`].
#[allow(unsafe_code)]
// SAFETY: the name is this crate's alone, and nothing else in a process exports it: the client
// links the rlib, whose unmangled names an executable does not export.
#[unsafe(no_mangle)]
pub extern "C" fn pyreal_rynthai_stamp() -> u64 {
    pyreal_rynthai_panel::stamp()
}

/// One frame of the panel, drawn to the host's list with the host's logging in force.
///
/// This copy of the kit keeps its own clip for the list being built, so it takes the list's clip
/// first. The host takes it back after.
#[allow(unsafe_code)]
// SAFETY: as for `pyreal_rynthai_stamp`.
#[unsafe(no_mangle)]
pub fn pyreal_rynthai_frame(
    p: &mut Painter<'_>,
    ctx: &mut Ctx<'_>,
    body: Rect,
    view: &View,
    state: &mut State,
    log: &tracing::Dispatch,
) -> Output {
    tracing::dispatcher::with_default(log, || {
        p.list.resync_clip();
        let mut out = pyreal_rynthai_panel::frame(p, ctx, body, view, state);
        // Only the reload test builds with a mark: a tooltip it can tell one build from another by.
        if let Some(mark) = option_env!("PYREAL_RYNTHAI_HOT_TEST_MARK") {
            out.tip = Some((mark.to_owned(), Vec::new()));
        }
        out
    })
}
