//! Builds the panel's library with cargo, as a person rebuilding it would, and reloads it in a
//! running panel: a rebuild with a visible change is used from the next frame, a broken library
//! leaves the panel in use, and a library built with other settings asks for a restart.
//!
//! The builds go to a target folder of their own under cargo's temporary folder for tests, in the
//! profile this test was built in, so the library's stamp is this test's. The first run builds the
//! kit there too and takes a few minutes; later runs rebuild only the library.
//!
//! Proven on Windows. Elsewhere it is ignored until it has been run on that platform (see the
//! crate's README).

use std::path::{Path, PathBuf};
use std::process::Command;

use pyreal_rynthai_hot::{library_name, HotPanel, Swap};
use pyreal_rynthai_panel::{State, View};
use pyreal_ui_kit::art::Art;
use pyreal_ui_kit::colours::Colours;
use pyreal_ui_kit::draw::{current_clip, DrawList, Rect};
use pyreal_ui_kit::input::InputFrame;
use pyreal_ui_kit::paint::Painter;
use pyreal_ui_kit::widgets::Ctx;

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("the crate sits four folders under the workspace")
        .to_path_buf()
}

/// The profile this test was built in, read from where its executable is: the folder holding
/// `deps` (`<target>/<profile>/deps/`) or `build` (`<target>/<profile>/build/<crate>/...`).
fn profile() -> String {
    let exe = std::env::current_exe().expect("the test's own path");
    let folder = exe
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == "deps" || n == "build"))
        .and_then(Path::parent)
        .and_then(Path::file_name)
        .expect("the test runs from under <target>/<profile>/deps or build")
        .to_string_lossy()
        .into_owned();
    if folder == "debug" {
        "dev".to_owned()
    } else {
        folder
    }
}

/// Build the library in `profile` into `target`, marked with `mark`, and give its path.
fn build(target: &Path, profile: &str, mark: &str) -> PathBuf {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(workspace())
        .args([
            "build",
            "--offline",
            "--locked",
            "--quiet",
            "-p",
            "pyreal-rynthai-panel-dylib",
            "--profile",
            profile,
            "--target-dir",
        ])
        .arg(target)
        .env("PYREAL_RYNTHAI_HOT_TEST_MARK", mark)
        .env_remove("CARGO_TARGET_DIR")
        .status()
        .expect("cargo runs");
    assert!(status.success(), "building the panel's library failed");
    let folder = if profile == "dev" { "debug" } else { profile };
    target.join(folder).join(library_name())
}

/// Put the build at `built` where the panel watches, as a newer file than the last.
fn put(built: &Path, watched: &Path) {
    // A file time a step newer than the last, whatever the file system's grain.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    std::fs::write(watched, std::fs::read(built).expect("the build is there"))
        .expect("the watched file can be written");
}

/// One frame of `hot` with the pointer nowhere, and the tooltip it asks for. The panel's own
/// tooltips need the pointer over a control, so only a marked library's shows here. This thread's
/// clip must be the list's after it.
fn tooltip(hot: &HotPanel) -> Option<String> {
    let art = Art::empty();
    let colours = Colours::default();
    let mut list = DrawList::default();
    let mut input = InputFrame {
        mouse: (-1000.0, -1000.0),
        ..InputFrame::default()
    };
    let outer = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    list.push_clip(outer);
    let mut p = Painter {
        list: &mut list,
        art: &art,
        scale: 1.0,
        screen: (1920.0, 1080.0),
        fade: 1.0,
    };
    let mut ctx = Ctx {
        time: 1.0,
        dt: 1.0 / 60.0,
        input: &mut input,
        colours: &colours,
        hot: false,
    };
    let mut state = State::default();
    let out = hot.frame(
        &mut p,
        &mut ctx,
        Rect::new(400.0, 300.0, 340.0, 230.0),
        &View::default(),
        &mut state,
    );
    assert_eq!(current_clip(), Some(outer), "the clip is the list's again");
    assert!(state.body.is_some(), "the panel drew");
    out.tip.map(|(head, _)| head)
}

#[test]
#[cfg_attr(
    not(windows),
    ignore = "proven on Windows only so far: see the crate's README for the steps elsewhere"
)]
fn a_rebuilt_panel_is_used_and_a_broken_or_mismatched_one_is_not() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("rynthai-hot");
    let target = root.join("target");
    let watch = root.join("watch");
    std::fs::create_dir_all(&watch).expect("a folder to watch");
    let watched = watch.join(library_name());
    let _ = std::fs::remove_file(&watched);
    let profile = profile();

    let mut hot = HotPanel::new(watched.clone(), root.join("stage"));
    assert_eq!(tooltip(&hot), None, "the panel built in, unmarked");

    put(&build(&target, &profile, "first build"), &watched);
    assert!(
        matches!(hot.check(), Some(Swap::Loaded(_))),
        "{:?}",
        hot.message()
    );
    assert_eq!(tooltip(&hot).as_deref(), Some("first build"));

    put(&build(&target, &profile, "second build"), &watched);
    assert!(
        matches!(hot.check(), Some(Swap::Loaded(_))),
        "{:?}",
        hot.message()
    );
    assert_eq!(tooltip(&hot).as_deref(), Some("second build"));
    let in_use = hot.loaded().map(Path::to_path_buf);

    // A rebuild that is not a library: the second build stays.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    std::fs::write(&watched, b"half a library").expect("the watched file can be written");
    assert!(matches!(hot.check(), Some(Swap::Kept(_))));
    assert_eq!(hot.loaded().map(Path::to_path_buf), in_use);
    assert_eq!(tooltip(&hot).as_deref(), Some("second build"));

    // A library built in another profile has another stamp: the second build stays, and the
    // message asks for a restart.
    let other = if profile == "dev" { "release" } else { "dev" };
    put(&build(&target, other, "other profile"), &watched);
    assert!(matches!(hot.check(), Some(Swap::Restart(_))));
    assert!(hot.message().is_some_and(|m| m.contains("Restart Pyreal")));
    assert_eq!(hot.loaded().map(Path::to_path_buf), in_use);
    assert_eq!(tooltip(&hot).as_deref(), Some("second build"));
}
