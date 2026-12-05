//! Hot reload for the RynthAi panel: it loads the panel's library again when it is rebuilt, and
//! keeps the one in use when the new one won't do.
//!
//! **Depends on** `pyreal-rynthai-panel` (the panel built in, used until a library loads, and its
//! stamp), `pyreal-rynthai-panel-dylib` (the library's entry points), `pyreal-ui-kit` (the
//! painter and context handed over), `tracing` (the host's logging) and `libloading` (opening the
//! library). **Used by** the Horizon interface (`pyreal-horizon`) when it is built with its
//! `hot-reload` feature, which is off by default.
//!
//! **Must never** unload a library: the panel's frame, its text and its tables left in the host's
//! state point into it. It never loads one whose stamp is not the host's, and it never loads the
//! file cargo writes, only a copy under a name of its own, so a rebuild can always write.
//!
//! [`HotPanel`] watches the library's file. When the file changes, the loader copies it to a name
//! of its own and opens the copy. A library that won't open leaves the one in use ([`Swap::Kept`]).
//! One whose stamp differs leaves it too, and asks for a restart ([`Swap::Restart`]). A library
//! that loads is used from the next frame on ([`Swap::Loaded`]).

#![deny(unsafe_code)]

/// The only module in this crate permitted unsafe code: opening a library and reading its entry
/// points.
#[allow(unsafe_code)]
mod load;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use pyreal_rynthai_panel::{Output, State, View};
use pyreal_rynthai_panel_dylib::{FrameFn, LIB_STEM};
use pyreal_ui_kit::draw::Rect;
use pyreal_ui_kit::paint::Painter;
use pyreal_ui_kit::widgets::Ctx;

/// The variable naming the library to watch, or the folder it is built into. Unset, it is the
/// library beside the client's executable.
pub const ENV: &str = "PYREAL_RYNTHAI_HOT";

/// How often [`HotPanel::poll`] looks at the file, in seconds.
pub const POLL_SECONDS: f64 = 0.5;

/// The library's file name on this platform: `pyreal_rynthai_panel_dylib.dll` on Windows,
/// `libpyreal_rynthai_panel_dylib.dylib` on macOS, `.so` on Linux.
#[must_use]
pub fn library_name() -> String {
    format!(
        "{}{LIB_STEM}{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    )
}

/// What a look at a changed library did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Swap {
    /// The library at this copy is used from the next frame on.
    Loaded(PathBuf),
    /// The library didn't load, for this reason. The one in use stays.
    Kept(String),
    /// The library was built from other sources, settings or a different compiler than this
    /// client. The one in use stays, and only a restart can use it.
    Restart(String),
}

/// The panel, built in or loaded from its library, and the watch on the library.
#[derive(Debug)]
pub struct HotPanel {
    /// The file cargo writes.
    source: PathBuf,
    /// Where the copies that are opened go.
    stage: PathBuf,
    /// The time on the file last looked at, and the one waited on to settle.
    seen: Option<SystemTime>,
    pending: Option<SystemTime>,
    next_poll: f64,
    /// Copies made so far, for their names.
    copies: u32,
    /// The frame of the library in use, with the copy it came from. With none, the panel built in.
    frame: Option<FrameFn>,
    loaded: Option<PathBuf>,
    /// Every library opened, never dropped.
    kept: Vec<libloading::Library>,
    message: Option<String>,
}

impl HotPanel {
    /// Watch `source`, copying what is opened into `stage`. Copies an earlier run left in
    /// `stage` are deleted where they can be (one still loaded elsewhere is left alone).
    #[must_use]
    pub fn new(source: PathBuf, stage: PathBuf) -> Self {
        if let Ok(entries) = std::fs::read_dir(&stage) {
            let prefix = format!("{}{LIB_STEM}-", std::env::consts::DLL_PREFIX);
            for e in entries.flatten() {
                if e.file_name().to_string_lossy().starts_with(&prefix) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        Self {
            source,
            stage,
            seen: None,
            pending: None,
            next_poll: 0.0,
            copies: 0,
            frame: None,
            loaded: None,
            kept: Vec::new(),
            message: None,
        }
    }

    /// The library named by [`ENV`] (a file, or the folder it is in), or else the one beside the
    /// executable, with copies going to a folder in the system's temporary folder.
    #[must_use]
    pub fn from_env() -> Option<Self> {
        let source = match std::env::var_os(ENV) {
            Some(p) => {
                let p = PathBuf::from(p);
                if p.is_dir() {
                    p.join(library_name())
                } else {
                    p
                }
            }
            None => std::env::current_exe().ok()?.parent()?.join(library_name()),
        };
        let stage = std::env::temp_dir().join("pyreal-rynthai-hot");
        Some(Self::new(source, stage))
    }

    /// The file watched.
    #[must_use]
    pub fn source(&self) -> &Path {
        &self.source
    }

    /// The copy in use, if a library is.
    #[must_use]
    pub fn loaded(&self) -> Option<&Path> {
        self.loaded.as_deref()
    }

    /// What the last change came to, in words for the player.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// Look at the file at most every [`POLL_SECONDS`] of `now`, and take a change once the
    /// file's time has held for one look, so a library still being written is left alone.
    pub fn poll(&mut self, now: f64) -> Option<Swap> {
        if now < self.next_poll {
            return None;
        }
        self.next_poll = now + POLL_SECONDS;
        let at = modified(&self.source)?;
        if self.seen == Some(at) {
            return None;
        }
        if self.pending != Some(at) {
            self.pending = Some(at);
            return None;
        }
        self.check()
    }

    /// Look at the file now, and take a change at once.
    pub fn check(&mut self) -> Option<Swap> {
        let at = modified(&self.source)?;
        if self.seen == Some(at) {
            return None;
        }
        self.seen = Some(at);
        self.pending = None;
        self.copies += 1;
        let copy = self.stage.join(format!(
            "{}{LIB_STEM}-{}-{}{}",
            std::env::consts::DLL_PREFIX,
            std::process::id(),
            self.copies,
            std::env::consts::DLL_SUFFIX
        ));
        let copied =
            std::fs::create_dir_all(&self.stage).and_then(|()| std::fs::copy(&self.source, &copy));
        let swap = match copied {
            Err(e) => Swap::Kept(format!(
                "The rebuilt RynthAi panel couldn't be copied to {}: {e}. The panel in use stays.",
                copy.display()
            )),
            Ok(_) => match load::open(&copy, pyreal_rynthai_panel::stamp()) {
                Err(e) => {
                    let _ = std::fs::remove_file(&copy);
                    Swap::Kept(format!(
                        "The rebuilt RynthAi panel didn't load: {e}. The panel in use stays."
                    ))
                }
                Ok(opened) => {
                    self.kept.push(opened.lib);
                    match opened.frame {
                        None => Swap::Restart(format!(
                            "The rebuilt RynthAi panel was built from other sources, settings or \
                             compiler than this Pyreal (stamp {:016x}, this one {:016x}). Restart \
                             Pyreal to use it. The panel in use stays.",
                            opened.stamp,
                            pyreal_rynthai_panel::stamp()
                        )),
                        Some(frame) => {
                            self.frame = Some(frame);
                            self.loaded = Some(copy.clone());
                            Swap::Loaded(copy)
                        }
                    }
                }
            },
        };
        match &swap {
            Swap::Loaded(p) => {
                tracing::info!(copy = %p.display(), "loaded the rebuilt RynthAi panel");
                self.message = Some("Loaded the rebuilt RynthAi panel.".to_owned());
            }
            Swap::Kept(why) | Swap::Restart(why) => {
                tracing::warn!("{why}");
                self.message = Some(why.clone());
            }
        }
        Some(swap)
    }

    /// One frame of the panel: the loaded library's, or the panel built in. The host's logging is
    /// passed in, and this thread's clip is put back to the list's after.
    pub fn frame(
        &self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        body: Rect,
        view: &View,
        state: &mut State,
    ) -> Output {
        let Some(frame) = self.frame else {
            return pyreal_rynthai_panel::frame(p, ctx, body, view, state);
        };
        let log = tracing::dispatcher::get_default(Clone::clone);
        let out = frame(p, ctx, body, view, state, &log);
        p.list.resync_clip();
        out
    }
}

/// The time the file at `path` was last written, if it is there.
fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join("pyreal-rynthai-hot-unit")
            .join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    /// The library's name is the platform's: its prefix, the stem and its suffix.
    #[test]
    fn the_library_is_named_as_the_platform_names_libraries() {
        let name = library_name();
        assert!(name.contains(LIB_STEM));
        assert!(name.starts_with(std::env::consts::DLL_PREFIX));
        assert!(name.ends_with(std::env::consts::DLL_SUFFIX));
    }

    /// With no library on disk nothing changes, and the panel built in is used.
    #[test]
    fn with_no_library_there_is_nothing_to_swap() {
        let dir = scratch("none");
        let mut hot = HotPanel::new(dir.join(library_name()), dir.join("stage"));
        assert_eq!(hot.check(), None);
        assert_eq!(hot.poll(10.0), None);
        assert!(hot.loaded().is_none());
    }

    /// A file that isn't a library is kept out, its copy deleted, the panel in use stays, and the
    /// same file isn't tried again.
    #[test]
    fn a_file_that_is_not_a_library_is_kept_out() {
        let dir = scratch("junk");
        let source = dir.join(library_name());
        std::fs::write(&source, b"not a library").unwrap();
        let mut hot = HotPanel::new(source, dir.join("stage"));
        assert!(matches!(hot.check(), Some(Swap::Kept(_))));
        assert!(hot.loaded().is_none());
        assert!(hot.message().is_some_and(|m| m.contains("didn't load")));
        assert_eq!(hot.check(), None, "the same file isn't tried twice");
        let left = std::fs::read_dir(dir.join("stage")).unwrap().count();
        assert_eq!(left, 0, "the failed copy is deleted");
    }

    /// A change is taken only once the file's time has held for a look, and looks are spaced.
    #[test]
    fn a_change_waits_for_the_file_to_settle() {
        let dir = scratch("settle");
        let source = dir.join(library_name());
        std::fs::write(&source, b"not a library").unwrap();
        let mut hot = HotPanel::new(source, dir.join("stage"));
        assert_eq!(hot.poll(1.0), None, "the first look notes the time");
        assert_eq!(hot.poll(1.1), None, "too soon to look again");
        assert!(matches!(hot.poll(1.6), Some(Swap::Kept(_))));
    }
}
