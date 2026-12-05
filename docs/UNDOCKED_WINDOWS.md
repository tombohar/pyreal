# Panels in windows of their own

A panel of the interface can be popped out of the game's window into a window of the desktop's,
on this monitor or another, and docked back. This is a first prototype: two panels (Client
Monitor and Clients) pop out, take the mouse, and dock. It has been built for Windows 11, and
Pop Out is offered on Windows only until the other window systems have been tried
([Elsewhere than Windows](#elsewhere-than-windows)).

## How it stands

| Part | Where |
|---|---|
| The window host's half: opening, closing and listing popped-out windows, and their input | `core/client-contract/src/window.rs`, `core/client-runtime/src/platform/window.rs` (`WindowHost`), `pyreal/desktop/src/platform/popout.rs` and `window.rs` |
| A surface and a picture for each | `pyreal/client/crates/scene/src/popout.rs` |
| Which panels pop out, their buttons, their input and what they draw | `pyreal/client/crates/horizon/src/ui/panels/popout.rs`, `horizon/src/runtime/popouts.rs` |

The interface says each frame which windows it wants and what each shows
(`UiContext::set_popouts`). The presentation hears first, so a window left out has its surface
dropped before the window itself is closed; the host then opens and closes windows to match. A
host that offers no popped-out windows (the default, and the headless tests' window) gets no Pop
Out button, so nothing in it moves.

## A second surface on the same device

Each popped-out window has its own `wgpu::Surface` made from the adapter and device the game
already draws with (`Gpu::surface_for`), so the interface's textures, glyph atlas and pipelines
are shared and nothing is uploaded twice. A second picture is composed through the same upload
cache (`Overlay::compose_aside`, which does not count as a frame of its own).

It is drawn after the game window's frame is presented, with the engine's overlay pass into a
target kept for that window (`Overlay::swap_target`): the game window's interface picture, which
its compositor and the portal's presenting thread read, is not touched. Each surface call holds
the same `presenting` lock the game window's does.

A popped-out window is drawn when its picture changes and once a second besides, never more than
once in 15 ms, and presented without waiting for its display (Mailbox where offered). It cannot
hold the game's frame rate to a second monitor's refresh. While one is open, a hidden or minimized
game window still draws frames, so the panel stays live.

The blurred ground behind a panel and the 3D previews belong to the game window's picture and are
not drawn in a popped-out one. That is why only panels made of flat widgets are poppable.

## Input, per window

The game window's input path is as it was. Events for any other window are taken apart from it in
the desktop host and queued by popped-out window, not as host events: a popped-out window's close
button must never be read as the game's. Each has its own `InputFrame` and `DrawList`, so a click
or a wheel there reaches only its panel, and nothing in it moves the character.

The application counts as focused while any of its windows is. Leaving the game window still lets
go of held keys; moving to a popped-out window does not slow the game as an inactive one is.

Keys typed in a popped-out window are not passed on yet (see below).

## Size and DPI

A window opens at its panel's size at the game window's layout scale. The host reports each
window's size in pixels and `pixels_per_unit`: its monitor's scale over the game window's, so a
panel on a 200% monitor beside a 100% game window is drawn twice as many pixels wide and stands the
same size to the eye. Windows are not resizable.

## Closing and docking

The close button and the panel's own Dock button do the same: the panel goes back into the game's
window, still open, where it stood. Closing the panel by its key closes its window, and opening it
again opens the window again. Popped-out windows exist only in the world; at the character screen
they are closed, and logging out forgets which panels were out. A window the system will not make
docks its panel again.

## Not done yet

- A popped-out window shows the system's pointer, not the game's.
- Asking for a panel that is already out (its button on another panel) does not bring its window
  forward.
- In Low-Power Mode a popped-out panel is drawn with the card, once a second. Taking the focus,
  a click, the wheel or a close in it ends the mode, as in the game window.
- Typing in a popped-out window. Its keys need their own route into that window's `InputFrame`,
  with the game's own bindings kept out while a field there has the keyboard.
- Remembering a window's place and which panels were out, across runs. A window reopens where it
  was left within one run only.
- Tooltips, lists, menus and boxes that stand outside their panel, drag and drop between windows,
  and any panel with a 3D preview. Each needs its own answer before more panels can be poppable.
- Gamepad and Steam Deck.

## On Windows

Dragging any window's title bar runs the system's own loop, and frames stop until it lets go, as
they do for the game window. A borderless full-screen game window covers a popped-out one on the
same monitor once the game is clicked.

## Elsewhere than Windows

Pop Out is not offered there, and the client behaves as it did. Phones and the browser have no
windows to give.

### Taking it to another system

`OFFERED` in `desktop/src/platform/popout.rs` is the one switch. The rest of that module, the
surfaces in `scene` and the interface's half are written against winit and wgpu alone, and type-check
for `aarch64-apple-darwin`; none of it has run anywhere but Windows. Before turning it on:

- **macOS:** read from the code, not tried. A window's place is already kept in points, as the game
  window's is. Metal has no Mailbox, so these windows present without display sync. Look at what a
  new window does when the game window is full screen, and keep it from opening as a tab
  (`set_allows_automatic_window_tabbing`). Only the active window is told of pointer moves, so hover
  in the others will lag a click behind. With every window covered, the client goes on pacing itself
  as if one could be seen.
- **Linux, X11:** expected to work as written.
- **Linux, Wayland:** a client cannot place its windows or learn where they are. A surface is not
  shown until something is presented to it, so opening hidden and showing after the first frame does
  nothing there.
