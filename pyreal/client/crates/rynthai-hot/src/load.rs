//! The crate's one unsafe hop: opening the panel's library and reading its two entry points.

use std::path::Path;

use pyreal_rynthai_panel_dylib::{FrameFn, StampFn, FRAME_SYMBOL, STAMP_SYMBOL};

/// A library opened, its stamp, and its frame when the stamp is the host's.
pub(crate) struct Opened {
    /// The library. Whoever holds it never drops it: the frame and whatever the panel left in
    /// the host's state (its text, its tables) point into it.
    pub lib: libloading::Library,
    pub stamp: u64,
    pub frame: Option<FrameFn>,
}

/// Open the library at `path` and read its stamp. Its frame is read only when the stamp is
/// `want`, the host's.
pub(crate) fn open(path: &Path, want: u64) -> Result<Opened, String> {
    // SAFETY: opening a library runs its initialisers. This is a build of
    // `pyreal-rynthai-panel-dylib`, Rust with no initialisers beyond the standard library's,
    // copied by the loader to a file of its own that nothing else writes. A file that isn't a
    // library fails here with an error, not a load.
    let lib = unsafe { libloading::Library::new(path) }.map_err(|e| e.to_string())?;
    // SAFETY: every build of the library exports this name as a `StampFn`
    // (`pyreal-rynthai-panel-dylib` checks the type at compile time). The C calling convention
    // and a `u64` result are the same whichever compiler built it, and it takes no arguments.
    let stamp: StampFn = unsafe { lib.get::<StampFn>(STAMP_SYMBOL) }
        .map(|f| *f)
        .map_err(|e| e.to_string())?;
    let stamp = stamp();
    if stamp != want {
        return Ok(Opened {
            lib,
            stamp,
            frame: None,
        });
    }
    // SAFETY: the stamps agree, so the library was built by this compiler, for this target, with
    // these settings, from the same kit, interface and `Cargo.lock` as the host. There the name is
    // a `FrameFn` (checked at compile time) and the types it takes lie out as here. The pointer
    // stays good because the library is never unloaded: the caller keeps `lib`.
    let frame: FrameFn = unsafe { lib.get::<FrameFn>(FRAME_SYMBOL) }
        .map(|f| *f)
        .map_err(|e| e.to_string())?;
    Ok(Opened {
        lib,
        stamp,
        frame: Some(frame),
    })
}
