# pyreal-rynthai-hot

Hot reload for the RynthAi panel, for working on it. A client built with the `hot-reload` feature
draws the panel from `pyreal-rynthai-panel-dylib`'s library. Each time the library is rebuilt, the
running client loads it again, so a change shows without restarting the client or leaving the
world.

The feature is off by default. Without it nothing of this crate, of the library or of `libloading`
is built:

```
cargo tree -p pyreal-client -e normal -i libloading      # libloading only through the graphics stack
cargo tree -p pyreal-client -e normal | grep rynthai-hot   # nothing
cargo tree -p pyreal-client -e normal --features hot-reload | grep rynthai-hot   # the loader
```

## Using it (Windows, proven)

```
cargo build --release -p pyreal-client --features hot-reload
cargo build --release -p pyreal-rynthai-panel-dylib
target\release\pyreal.exe
```

The client watches `pyreal_rynthai_panel_dylib.dll` beside its executable, or the file (or the
folder) that `PYREAL_RYNTHAI_HOT` names. Edit the panel (`pyreal/client/crates/rynthai-panel/src`)
and run the second build again. A line in the chat says what happened:

- **Loaded the rebuilt RynthAi panel.** It is drawn from the next frame on, with its state (open
  drawers, popups, prefs) carried over, because the client holds that state.
- **didn't load** (a broken or half-written file): the panel in use stays.
- **Restart Pyreal to use it**: the library was built from other sources than the client, so its
  stamp differs. The panel in use stays. The stamp covers the compiler, the target, the profile's
  settings, the kit's, client contract's and primitives' sources, the panel's `interface.rs`, and
  `Cargo.lock`. Changing any of those needs the client rebuilt too. Build both in the same
  profile.

How it stays safe:

- The client never loads the file cargo writes. It copies it to a name of its own under the
  temporary folder (`pyreal-rynthai-hot`) and loads the copy, so the next build can always write.
- A library is never unloaded: the panel's state can point into it. Each reload costs the size of
  one library, until the client exits.
- A change is taken only after the file's time has held for one look (looks are half a second
  apart), so a library still being written is left alone.
- The library keeps its own copy of the kit, so the loader puts the kit's current clip back on
  each side, and the host's logging is passed in.

`tests/reload.rs` proves this on Windows. It builds the library, loads it, rebuilds it with a
visible change and sees the change, writes a broken file and keeps the panel, and builds in
another profile and gets "restart". Run it with:

```
cargo test -p pyreal-rynthai-hot --profile test-release
```

The first run builds the kit into its own target folder, which takes a few minutes.

## macOS: not proven yet

This compiles for `aarch64-apple-darwin` (Rust only; nothing was linked or run on a Mac). These
steps have not been run on a Mac:

1. Build and run as on Windows. The library is `libpyreal_rynthai_panel_dylib.dylib` beside
   `target/release/pyreal` (or inside the app bundle's `MacOS` folder when it runs from the bundle,
   where `PYREAL_RYNTHAI_HOT` should name `target/release` instead):

   ```
   cargo build --release -p pyreal-client --features hot-reload
   cargo build --release -p pyreal-rynthai-panel-dylib
   PYREAL_RYNTHAI_HOT=$PWD/target/release ./target/release/pyreal
   ```

2. Rebuild after an edit with `cargo build --release -p pyreal-rynthai-panel-dylib`, and check that
   the chat says the panel was loaded and the change shows.
3. Run `cargo test -p pyreal-rynthai-hot --profile test-release -- --include-ignored`. On macOS the
   test is ignored until this step passes; then drop its `cfg_attr` ignore.

Things that may differ on macOS:

- `dlopen` of a copy in the temporary folder. A Gatekeeper or quarantine flag should not be set
  on a file the process copied itself, but this is unchecked.
- Code signing. An ad-hoc signed or unsigned `.dylib` loads into an unsigned development build,
  but a hardened-runtime signed client refuses libraries not signed by the same team. Hot reload
  is for development builds only.
- Thread-locals in a `.dylib` (the kit's clip, `tracing`'s current dispatcher) are separate copies
  there, as on Windows. That is why the clip is resynced and the dispatch passed in.
