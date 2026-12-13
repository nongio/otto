# File Browser

**Status:** draft — nothing implemented
**Wire contract:** `org.freedesktop.FileManager1` and `org.otto.Files1`, defined inline below
**Related specs:** [file-picker.md](./file-picker.md), [peek.md](./peek.md),
[launcher.md](./launcher.md), [context-menus.md](./context-menus.md),
[settings-app.md](./settings-app.md), [stash.md](./stash.md)

## Summary

`otto-files`, the standalone application for browsing and managing the
filesystem — Otto's Finder. It is the second shell over the view layer defined
in [file-picker.md](./file-picker.md): the same directory model, async I/O,
watching, sorting, thumbnails and list/icon/column presentations, wrapped in a
document window that can act on files instead of merely returning their names.
It also carries the **Trash window** — a third shell over the same layer, one
window and one desktop entry of its own, out of the same binary. See *The Trash
window*.

This spec also owns the **shared foundations** that other components depend on:
the thumbnail cache, file-type detection, and the Peek invocation
contract. Those are defined here once, and consumed — not redefined — elsewhere.

## Goals

- Navigate the local filesystem, see what is there, and open a file in its
  default application.
- Perform the file operations a desktop is expected to have: rename, new
  folder, copy, move, move to trash, delete permanently — each on a background
  worker, with progress, cancellation that leaves nothing half-written, and
  undo.
- Open a directory of 10,000 files responsively, with the same guarantees the
  picker makes: first rows within a frame of the first batch, full frame rate
  while scrolling, and no filesystem call on the UI thread.
- Other applications can ask Otto to show a file or folder through the standard
  `org.freedesktop.FileManager1` interface, so "Open Containing Folder" in a
  browser or editor lands here.
- Every part of the window is reachable from the keyboard, with the same
  navigation, type-ahead and multi-select semantics as the picker — a user who
  learns one has learned the other.
- Share the picker's code, not merely its behaviour. A fix to sorting or
  thumbnailing lands in both at once.

## Non-Goals

- Being a picker. The browser never returns a selection to another process, and
  has no accept/cancel action.
- Decoding previews. Pressing space draws a panel, but the bytes are parsed by
  Peek's sandboxed worker ([peek.md](./peek.md)); the browser
  draws a validated payload and never interprets a file itself.
- Network and virtual filesystems: `smb://`, `sftp://`, MTP, GVfs backends of any
  kind. The browser deals in local paths.
- Mounting, unmounting, formatting or ejecting devices. Already-mounted volumes
  appear; udisks2 integration is not in v1.
- *Building* an index of any kind. Otto stores nothing about the user's files
  between runs. See Non-Goals in [launcher.md](./launcher.md); the same
  reasoning applies. Consulting an index the desktop already keeps is a
  different thing and is in scope, contents included (`text:`); see *Recent
  and Find*. The one exception is text recognised in pictures the person has
  looked at, kept in Otto's cache under the bounded terms of
  [peek-ocr.md](./peek-ocr.md).
- A scripting or plugin interface.
- Being configurable by theme file. It follows the desktop's colour scheme and
  icon theme.

## Behavior

### Relationship to the picker

One crate, `components/otto-files`, produces a library and two binaries:
`otto-files` (this spec) and `otto-file-picker`
([file-picker.md](./file-picker.md)). The library holds the directory model,
the worker pool, the watcher, the thumbnail cache, file-type detection, the
sort comparators, the glob matcher, and the three view presentations. The two
binaries hold their chrome and their meaning of "done".

Everything in [file-picker.md](./file-picker.md) under *The view model*, *Async
I/O*, *Thumbnails*, *Filesystem watching* and *Sorting* applies here unchanged
and is not restated. Where this spec and that one disagree, that one wins for
the shared layer.

### The window

A client-decorated toplevel. Layout:

- **Titlebar** — the current directory's name.
- **Toolbar** — back/forward, parent, the view switcher (list / icon), a sort
  control, a new-folder action, an action menu, and a search field.
  Its glyphs (the back/forward arrows, the view switcher's segments, New
  Folder) are Otto's own from the Solar set, never the theme's; the browser
  and the file picker draw the same toolbar. Back/forward is one capsule on
  the segmented control's track, split down the middle, its arrows in the primary text tone while
  there is somewhere to go and the tertiary tone when there isn't. The view switcher is the kit's
  segmented control: the current view raised on a light pill with a soft
  shadow under it.
- **Path bar** — a breadcrumb strip along the **bottom** edge, spelling out
  where the selection is. See [The path bar](#the-path-bar).
  Its icons are Otto's own glyphs (the Solar set) in the text tone, falling
  back to the theme's for a place the set lacks. The sidebar uses the same
  glyphs in the secondary text colour, with an accent icon and a neutral
  highlight on the selected place. Sidebar labels use emphasized body weight for everyday readability.
  Entries in the listing keep the theme's type icons, folders included.
- **Sidebar** — places: Recent, home, the XDG user directories that exist,
  and whatever the user has added (see [The sidebar's
  places](#the-sidebars-places)). A place takes a drop, which files into that
  place's directory; a drop *between* places adds the folders to the sidebar
  instead (see [Editing the sidebar](#editing-the-sidebar)). Mounted volumes
  are not listed yet.
- **File view** — the shared list / icon / column presentation. List and icon
  ship in v1. Every scrolling pane draws **only the rows its scroll view is
  asking for**: the visible band, taken from the scroll view's own content
  rect, and inclusive at both ends so a row resting on an edge keeps its
  stripe and hairline. A rubber-banded pane draws the rows the pull brings
  into view, and a Miller column panned off the window draws none. Row
  geometry comes from one walk shared by drawing, hit-testing and the Quick
  View anchor, so what is painted and what is clickable cannot disagree. This
  is what the 10,000-file goal above rests on — measuring and shaping the text
  of a row nobody can see is most of the cost of a frame.
- **Thumbnails in place of icons** — an entry whose thumbnail is available is
  drawn as itself rather than as its type's icon, in all three presentations:
  list rows, grid cells, and the column view's rows. The three take different
  routes to the screen — the first two draw immediately, while a Miller column
  records its rows into a cached picture — so a thumbnail reaching one of them
  says nothing about the others, and column view is what the browser opens in. The picture is **fitted, never cropped**: it keeps its own proportions
  inside the box the icon would have had and sits on the same baseline, so a
  panorama and a portrait line up with the icons around them, and it is never
  enlarged past its own pixels. A hairline closes its edge, without which a
  photograph with a pale sky has no boundary against the window. Everything
  with no thumbnail — every folder, and every file where none was found —
  keeps its icon, so the two are always mixed and must agree on geometry.
- **Only what is on screen is fetched, a few at a time** — the visible range of
  the pane the user is looking at, capped at four outstanding fetches. A folder
  of ten thousand pictures therefore costs what a folder of thirty costs. A
  fetch that finds nothing is remembered for the window's lifetime so it is not
  retried every frame, and a thumbnail landing invalidates only the panes that
  could show it, through the pane content key.
- **Row density** — rows are compact and **abut with no gap between them**, in
  list and column views alike: a listing is scanned rather than read, and the
  fewer pixels between one name and the next, the more of the directory the
  eye takes in at once. Because rows touch, a selection highlight fills its
  row's full height, and a **contiguous run of selected rows is drawn as one
  shape**: rounded on top only at the run's first row, rounded on the bottom
  only at its last, square where one selected row meets the next.
- **Icon-view selection is icon-sized** — cells do not touch, so the rule above
  is inverted: a cell-wide wash would read as a block of colour rather than as
  one picked-out file. The highlight is a rounded square standing a few points
  off the icon on every side, and the caption wears a pill of its own beneath
  it. The two meet edge to edge and read as one highlight.
The sidebar and the header band are translucent materials over the
compositor's backdrop blur, the sidebar heavily tinted and the header only
slightly, so the frost runs across the whole top of the window. The file area
below the header is opaque: a wall of small text needs one flat ground.

The **traffic lights** sit at whichever end of the window the desktop's
`window_controls_side` setting names — see
[window-decorations](window-decorations.md). At the leading end they sit in
the window's top-left corner, over the sidebar, where the toolkit places every
sidebar window's lights, so they sit exactly where Settings' do. The back/forward pair sits just below that,
on the title's optical centre; the size slider, the Photos grouping button and
the view switcher at the trailing end sit a little lower again. At the
trailing end they share the header band with the view switcher, so they take
the switcher's centre line and the switcher steps left to clear them. Under a
minimal tile the lights centre in the compact strip instead, so they line up
with the compositor's bar. Only a tile in a tiled workspace is compact; a
window half-snapped on a floating workspace keeps its full header.

**When the header is too narrow**, the trailing controls give way rather than
run into the title: the size slider goes first, then the Photos grouping
button. Each is hidden once it would come within a title's width of the
title's leading edge.

**The window uses three text sizes**: 22 points for the title, 13 for names
and section headings (file names semibold in every view),
and 11 for everything secondary — the item count, the sidebar's "Places",
the column names, the list's detail columns, the path bar, captions and the
info panel. Only the count badges are smaller. The item count starts under
the Back button's left edge, as the toolkit's header sets it, and "Places" wears the count's tone.

**Edges are drawn, not implied.** A hairline runs down the sidebar's edge
from the titlebar to the bottom, and a darker one, a full point wide, divides
the Photos info panel from the wall. The header casts a light shadow down onto
the file area and the path bar a matching one up onto it; in the list view the
header's shadow moves to the bottom of the column-name strip, whose names are
11pt semibold in the secondary tone, the sorted one bold. A short hairline
before each column marks the divider a drag resizes it by. Inside the table
the size, kind and date are the names' 13pt, in medium. The path bar shows a
selected file with its preview when one is cached, and otherwise its own
full-colour icon; folders keep the outline glyph. The header's shadow is
painted over the icons and pictures scrolling under it, so they never hide it.

An **unfocused window steps back**: the title and subtitle drop a step down
the text scale, the traffic lights go gray, the accent is muted almost to
gray, the blur behind the window is dropped, and the sidebar, header and
action row are filled in to full opacity since there is no longer anything
blurred for them to be translucent over. Muting the accent covers everything
drawn in it — the selected rows and grid captions, the selected place in the
sidebar, the cursor ring, the drop outline, the rubber band and the picker's
accept button — so only the focused window carries the user's colour, and a
desktop of open browsers has one place for the eye to go. It stops short of a
flat gray: a trace of the hue keeps the window looking like the same desktop.
This is the toolkit's behaviour rather than the browser's — see
[otto-kit-window-focus](otto-kit-window-focus.md) — and applies to the
picker's window as well, minus the traffic lights it does not have.

- **Status bar** — the entry count, the selection count and its total size, and
  the free space on the filesystem holding the current directory. It is the
  progress and cancel surface for a running operation.

Multiple windows are supported and are independent. Tabs are not in v1.

### The sidebar's places

The defaults stand on their own and need no configuration: Recent, home, and
whichever XDG user directories actually exist. A directory that is not there is
not listed — a row leading nowhere is worse than its absence.

`~/.config/otto/files.toml` holds the browser's settings. Its `[sidebar]`
section adds the two things defaults cannot know: the folders this person
works in, and which built-in rows they never touch. Its `[peek]` section
is text recognition's, and belongs to
[peek-ocr.md](./peek-ocr.md).

```toml
[sidebar]
hide = ["music", "videos"]

[[sidebar.places]]
path = "~/dev/otto"
label = "Otto"          # optional: the folder's own name otherwise
icon = "folder-code"    # optional: a plain folder otherwise
```

- **`hide` names rows by a stable id**, not by label — the label is translated,
  and a config written on an English desktop must keep working when the
  language changes. Matched case-insensitively: a config is prose, not code.
- **Added folders go after the built-in ones, until the user sorts the rows.**
  A sidebar that reordered itself unasked would make every screenshot, every
  instruction and every piece of muscle memory wrong for a preference nobody
  expressed. A sort *is* that preference, so it is written down as `order`:
  every row by key, a built-in by its id and a folder by its path. Rows named
  there come in its sequence. A row it does not name, such as a hidden row
  shown again or a folder added by hand, goes back to its standard position.
- **`~` and `$HOME` expand**, because neither has been through a shell by the
  time it reaches a config file. A path that is not a directory is dropped, so
  a moved disk costs that row and nothing else.
- **A file that cannot be read or parsed is a warning in the log**, and the
  defaults stand. The sidebar is how you get anywhere in this window, and
  losing it to a stray bracket would be a bad trade for strictness nobody
  asked for.
- **Followed while a window is open.** Every browser window watches the
  file's folder and reads the sidebar again when it changes, so an edit from
  another window, from Settings or from an editor shows everywhere at once.

### Editing the sidebar

The sidebar is edited where it is, by direct manipulation, not on a settings
page. The file stays the one record: every edit is written to it through
`toml_edit`, which keeps comments and the other sections as they were, and the
rows are then read back from it. No window keeps a list of its own.

- **A folder dropped between two places, or below the last, is added there.**
  The top and bottom 6 points of a row count as the gap and the rest as the
  row, which still takes a drop *into* its folder. An accent insertion line
  marks the gap, and the folder goes exactly there, among the built-in rows
  too. The drop writes the whole `order`.
- **Such a drop is negotiated as a copy, never a move.** Nothing on disk
  changes, and a source told its files were moved may delete the originals.
- **A folder already in the sidebar moves to the gap it was dropped in.**
  That is how the user's folders are reordered. Files, and folders that are
  already built-in rows, add nothing. For our own drag the gap does not light
  up for them, and the row's edge stays part of the row.
- **Every row is sorted by dragging it**, built-in ones included: a sidebar
  with one folder of the user's own would otherwise have nothing to sort. A
  press still opens the place. Past the drag threshold, the row lifts into a
  ghost under the pointer, and the other rows make room for it: they close up
  behind it and ease apart where it would land (about 60 ms to get most of the
  way). There is no insertion line, because the space the rows open is the
  answer. Letting go writes the new `order`. The rows are already where it
  puts them, so they do not move again. A folder dragged in from the listing
  has no ghost of ours, so it keeps the insertion line. Rows the order names
  but the window does not show, such as hidden ones or folders on an
  unmounted disk, keep their place in it. This happens
  inside the window, not through drag and drop: nothing leaves it. Leaving the
  window, or a reload mid-drag, cancels it.
- **Right-clicking a place offers Remove from Sidebar.** One of the user's
  folders leaves `[[sidebar.places]]`. A built-in row joins `hide` instead.
- **Right-clicking anywhere in the sidebar offers each hidden built-in row
  back** (Show "Music"), for those whose folder exists. This is the one edit
  with no row left to click, and the reason no settings page is needed.
- **Add to Sidebar** is in the context menu when every selected entry is a
  folder that would add something.
- A file that does not parse is not rewritten: the edit fails with a status
  message, and the person's half-typed change survives.

**Which row is lit** is the row that was clicked, while the window is still
showing what it led to. It cannot be worked out from the path alone: two rows
may name one folder — a shortcut pointing at Downloads, or two pointing at the
same place — and matching on the path lights whichever comes first, leaving the
row that was actually pressed dark, which reads as a click that did not work.
Arriving anywhere by other means falls back to the first row whose path
matches, which is what lights Documents when you walk into it from home.

### The path bar

A strip along the bottom edge of the browser window, beside the sidebar, on
the same material as the header. It reads out **the full path of what is
selected**, one crumb per component, root first, each crumb an icon and a
name with a chevron between them.

The header says where the *window* is, and in column view — where the thing
selected can be three columns back — that is not the same answer. The bar is
the answer to "what am I actually looking at", without a trip to Get Info.

- **What it spells out** — the one thing selected in the active column. With
  nothing selected, or with several things selected, there is no single path
  to give and it falls back to that column's own directory.
- **The count** — while anything is selected, the strip's trailing end says
  how much: "3 of 61 selected". One item counts too, unlike the header, which
  only speaks up past one — the bar is where the selection is read at a
  glance. The trail stops short of the caption rather than running under it.
- **Naming** — every crumb is what the thing is called on disk. The root is
  `/`, wearing the volume icon: naming it in words would mean inventing a
  name — a hostname, "Computer" — where every other crumb is a fact. The home
  directory keeps the name the login gives it, and takes the sidebar's house
  icon; the header titles it the same way, and a trail reading
  `/ › home › Home` would spend a crumb saying one word twice. The leaf wears
  the selected file's preview when one is cached, or else its own icon, and is the one crumb drawn in the emphasised
  weight.
- **Overflow** — a trail longer than the window slides left, so it is the
  *root* that runs off the edge and the leaf that stays. The end of a path is
  what identifies it; the beginning is what every path in the window has in
  common.
- **Clicking a crumb navigates to it**, replacing the stack the way a place in
  the sidebar does. Only directories lead anywhere: the leaf of a file's path
  is a handle on the file instead: pressing it and moving away drags the
  file out, the way its row and its preview picture do. A crumb lights under the pointer, and the window's bottom resize
  edge still wins where the two overlap.
- **Where it is not** — the picker, whose bottom edge belongs to the action
  row, and the Trash window, where every path would spell out the same stretch
  of `.local/share/Trash` and the Original-location column already answers the
  question a user of that window is asking.
- **In Recent and in search results** it earns its line twice over: those rows
  are files from all over the disk, and the title says what you asked for
  rather than where the answer came from, so where the selected one lives is
  the one thing the window otherwise cannot tell you. With nothing selected it
  has nothing truthful to say — there is no folder behind the listing to fall
  back to, and the sentinel standing in for one is not a path — so it draws
  empty. It keeps its line while it does: the band coming and going with the
  selection would shift every tile in the grid as the selection moved.
  Clicking a crumb from one of those listings leaves it, rather than restoring
  the folder the search began in: going to a result's folder is a navigation
  and not an abandoned query.

The file area stops above the strip, the same way it stops above the picker's
action row, so no listing geometry has to know it exists.

### Column view scrolling

The column (Miller) view scrolls on two axes, and they are two independent
scroll views, not one nested inside the other:

- **Each column scrolls vertically on its own**, with its own overlay bar on
  its right edge — a column can be scrolled to its end while its neighbour
  rests at the top.
- **The stack pans horizontally as a whole**, on a horizontal scroll view
  whose bar runs along the bottom of the file area. The stack is one
  continuous strip that happens to be divided into panes, so panning it is a
  scroll: it flings with momentum, stretches with rising resistance past
  either end, and springs back — the same physics, from the same widget, as
  the vertical panes.

The two never fight over one gesture. **A touchpad gesture picks its axis from
its first delta and keeps it until the fingers lift**, so a diagonal swipe
pans or scrolls, never both by turns.

**A gesture places the stack freely; navigation aligns it.** A fling rests
wherever it lands, with a partly visible column at each edge — that is a
normal resting state and nothing snaps it straight. Moving into a column by
click or keyboard is what aligns: the stack pans the shortest distance that
brings that column fully into view, landing on its exact edge, and drops any
fling still in flight first so the two are never both moving it.

**The window's own border outranks a column divider.** Both are grabbable
edges and their bands overlap: the last pane's right edge sits exactly on the
window's right border whenever the stack is panned fully over, which is the
ordinary resting state once a preview column is up, and the divider's grab band
is the narrower of the two. A press resolves the window border first, so the
cursor must too — otherwise it promises a column resize while the click
underneath it resizes the window.

### Column widths

**Each column keeps its own width.** Dragging the divider on a column's right
edge resizes that column alone: the divider stays under the pointer, and the
columns to its right shift along without changing width. Double-clicking a
divider fits only that column to its longest name. Either way the width is
clamped to a fixed minimum and maximum.

A column opens at the default width. The width belongs to the column, so it
goes when the column closes: a folder opened later at the same depth starts at
the default again rather than inheriting a closed column's width. Widths are
not persisted between windows.

### Column surfaces

Painting every column into the window's one buffer makes a scroll in a single
column a repaint of the whole window, and tells the compositor that
everything changed. So the stack is a horizontal scroll container (otto-kit's
`ScrollSurfaces::container`) clipped to the file area, and each column is a
vertical scroll pane inside it: a clip surface the column's size, placed once
in the stack's own coordinates, and inside it a *band* of rows taller than the
column, on a transparent ground. The file area's paper is the window's and does
not move. All columns share the same paper, with no active-column tint.
Everything that moves with the stack is in it: the hairline down each column's
edge, the line an empty, loading or failed column shows and the docked preview
are surfaces of their own beside the columns.
A vertical scroll moves the band with `otto_surface_style_v1` and paints
nothing. The rows are painted again only when a glide nears the edge of the
band, or when what the column shows changes (a selection, the cursor, a
listing or a thumbnail landing, the focus or the theme). The window is not
repainted for a vertical scroll at all, and the compositor recomposites only
the column.

Four things follow from the columns no longer being in the window's buffer:

- **Input still belongs to the toplevel.** Every column's surfaces pass the
  pointer through, so events fall through and hit-testing stays in window
  coordinates exactly as it was. A scroll over a column wakes the update loop,
  which steps the scroll and moves the band; it does not ask the window for a
  frame.
- **The stack clips the columns, and a pan moves only the stack.** The
  container's clip is the file area, so a column panned past the sidebar is cut
  off there, whole, with no crop of its own to repaint. Panning moves the
  container's band — one surface, whose buffer is a single transparent pixel
  stretched to the stack's width — and every column and the preview's player
  ride along inside it. A column panned wholly out of the file area is hidden.
- **Scrolling chrome has to move with the content it describes.** A column's
  vertical bar is a small surface of its own above the band, moved and faded by
  the compositor. While an overscroll squashes it, its painted buffer is
  stretched rather than repainted. The stack's horizontal bar is the
  container's own, above everything in the stack. A column created later starts
  out on top of its siblings, so the stack restacks its children whenever it
  grows.
- **A column steps once per presented frame.** Each band move asks to hear
  when it reaches the screen, and the next step waits for that answer, so a
  glide advances at the display's rate however often the loop happens to wake.
- **A thumbnail landing repaints its column's band, not the window.** The
  thumbnail store's epoch is part of what a band is painted from.

The file area's paper is opaque whether or not the window is frosted, and the
window says so: it declares that area — from the sidebar's edge to the right,
from the header down to the path bar, less the rounded corner at the bottom —
as its opaque region, so the compositor does not blur behind it. The sidebar,
the header and the picker's action row stay translucent and frosted.

Neither a vertical scroll nor a sideways pan repaints the window: nothing the
window draws moves with either. Each hairline is a single pixel,
stretched by the compositor. Only transient overlays that point at a row — a
drop target's outline, the open pulse, a rename field — are the window's, and
the window repaints for as long as one is up.

### The preview column

Column view ends in a preview of the single selected entry, when there is room
for one. It is laid out from the bottom up — the facts, then the name above
them, and whatever is left over is the preview's — so the name and the facts sit
on the same line whatever the file is, instead of riding up and down with the
size of the thing above them.

**The facts are the listing's, plus the picture's own.** Kind, size and date
are the same three the list view's columns show, in the same words: a preview
that described the file differently from the row it grew out of would be
describing a different file as far as the reader is concerned. A picture adds
one line the listing cannot give it — how large the image actually is, and for
an animation how long one loop runs. It is the *source's* size, not the
decode's, and it appears when the decode lands, because the decoder is the only
thing that has read the picture.

**Everything is cropped to fit.** The name and each fact are truncated with an
ellipsis to the column's width, and the stage above them is clipped, so no
preview can draw over the caption or out of the column. This is not left to the
decoders being well behaved: the content belongs to a *file* — an archive with
hundreds of long entry names, a text file with no line breaks — and the crop is
what makes the column's size a property of the column rather than of whatever
was selected. In a listing (an archive's contents) the size column is reserved
on every row whether or not that row has a size, so the names crop to a common
edge and the listing reads as a column instead of a ragged one.

**A card falls back to a picture.** A metadata card is a title, a subtitle and a
table of facts, and this column already carries every one of those in the
caption below — drawn as a card it says the same things twice, in the space
meant for the thing itself. What the card has that the caption does not is its
artwork: cover art, an embedded thumbnail, an mp4's poster frame. That is shown
as the picture it is, and a card with none falls back to the file's own icon,
drawn large.

**A picture is framed at its own edges.** An image rarely shares the column's
aspect ratio, so it lands centred in a band of empty column, and one with pale
corners — a photograph on a white ground, a screenshot of a light window —
dissolves into that emptiness with nothing to say where the file stops. A
hairline is drawn on the fitted rect, not on the stage, so the frame traces the
picture's aspect ratio. Only pictures get one: text and listings fill the stage
they are given and have no edges of their own to trace.

**A decoder that gave up is not a blank panel**, and neither is one still
running: the file's own icon is still true, and drawn large it is a preview of a
kind rather than a placeholder apologising for itself.

**Selecting does not pan to it.** The preview opens where it is; the stack is
aligned by navigation, not by a selection changing what the last column holds.

### Places

The sidebar's places come from three sources. By default they sit under a row
for **Recent**, which leads the list and is not a directory at all (see
*Recent and Find*):

1. The XDG user directories — Desktop, Documents, Downloads, Music, Pictures,
   Videos — read from `user-dirs.dirs`, and shown only when the directory
   exists. Home comes first among them.
2. The user's own folders, `[[sidebar.places]]` in `files.toml` — see [The
   sidebar's places](#the-sidebars-places) and [Editing the
   sidebar](#editing-the-sidebar). Seeding them once from
   `$XDG_CONFIG_HOME/gtk-3.0/bookmarks` is not built yet.
3. Mounted volumes, from `/proc/self/mounts`, filtered to mounts under
   `/run/media`, `/media` and `/mnt` and to filesystems that are not virtual.
   Not built yet.

Every row can be reordered, and removed or hidden; see [Editing the
sidebar](#editing-the-sidebar). One of the user's folders whose path no longer
exists is left out for now. Showing it dimmed and offering removal, since a
disconnected drive is not a deleted folder, is not built yet.

Trash is **not** a place in this sidebar. It is a window of its own — see
*The Trash window* below — so a row here pointing at it would be a shortcut to
another application rather than a directory this window can show.

### Recent and Find

Two features, one mechanism, because they are the same question asked twice:
**Recent is a search with no query.** Same roots, same traversal, same cap —
what differs is only what decides which results survive the cap.

**Recent** leads the sidebar, above the folders: it is the answer to "where did
that go", and the whole point is not having to pick a folder first. It is a
*mode*, not a place — the column stack is replaced by one pane with no
directory behind it, the location controls (path bar, Ctrl+L, Back, Forward)
are left out entirely, and clicking any other place is the way out. It is a
grid, sorted newest first, and neither is a preference: the view is a wall of
thumbnails scanned by eye, so the sort control is disabled rather than merely
defaulted. Tiles are grouped under a heading per day — Today, Yesterday,
Earlier This Week, Earlier This Month, Earlier — cut at **local midnight**
rather than on a rolling twenty-four hours, or a file saved at nine last night
would sit under "Today" at eight this morning.

Recent's roots are the XDG user directories that exist, not the whole of home.
A home directory's most recently written files are overwhelmingly caches, dot
directories and build output: true, useless, and numerous enough to bury the
document being looked for. Folders are left out for the same reason — a
folder's modification time changes every time anything inside it does. In
the query language, Recent is `-kind:folder sort:modified` over those roots.

**Find** is Ctrl+F: a filter strip under the toolbar with two scope pills.

- *This folder* — the default: the folder Ctrl+F was pressed in, and
  everything under it.
- *Everywhere* — the whole of the user's home directory.

Results are a listing with no directory behind them, like Recent: grid or list,
never Miller columns, since a result set has no hierarchy. Switching the pill
re-runs the same query against the other haystack; Escape puts the field away
and the *original folder* back, because an abandoned search is not a
navigation.

**The strip keeps the keyboard only while it is being typed in.** Clicking a
result, or arrowing down into one, hands the keyboard back to the listing: the
strip and its results stay on screen, but Space then previews the selected file
rather than putting a space in a query nobody is writing. The accent ring
follows the keyboard rather than the strip, so an unlit field is one that
ignores keys. Ctrl+F on a blurred strip puts the caret back rather than closing
it; a second press closes it.

**Results arrive off the UI thread.** A search cannot block the window while
it runs, and it must not make the person wait on a spinner with nothing said.
The query runs on a worker and hands back one ranked, capped result set, which
replaces whatever the pane held rather than appending to it. It is drained by
`Browser::poll` on the UI thread, the same place finished directory reads land,
and a superseded search is abandoned through a generation counter rather than
interrupted — the same contract `Directory` already has. A search runs when
Return is pressed, not on every keystroke, so refining a query while the first
is still out costs the second answer alone. Until the
answer lands the pane says it is working; it never invents rows to fill the
gap. Navigating away before the answer lands — to a place, Home, a typed path,
by any route — discards it: the results pane and its search die together, the
window shows the folder it was sent to, and the search or Recent listing is
left behind Back, not still standing over the folder.

**The query is the search language.** What is typed in the strip is read as
described in [search-language.md](./search-language.md): plain words find
names with their letters in order (`otfl` finds `otto-files.rs`), and filters
such as `kind:pdf`, `in:~/Documents`, `modified:<7d`, `size:>100M` and
`text:invoice` narrow it. A `sort:` in the query sets the listing's order; the
scope pills are the default scope, which an `in:` replaces.

**One source: the desktop's index.** Both scopes, and Recent, are answered by
**LocalSearch (TinySPARQL)** over D-Bus. There is no second implementation to
fall back to. A search of our own that reads every directory under home takes
seconds where the index takes a fraction of one. One source is slower to be
unavailable and never quietly disagrees with itself.

The index is asked for **paths** (and, for `text:`, the passage that
matched). Size, modification time, kind and whether a thing is a folder are
read from the filesystem here, by the same code that builds an ordinary
directory listing. That is not duplicated work: an index is always a little
behind the disk, so a listing built from what it remembers would name files
that have been deleted and give the sizes they used to have. Statting every
row is what makes a result an ordinary entry that the grid, the thumbnailer
and Peek can treat like any other, and a row's time and size are checked
against the query again from what the stat says.

An index can remember thousands of files the disk no longer has, such as a
folder deleted while the indexer was not watching. Those rows are dropped, and
when a page of answers was mostly such ghosts a larger page is asked for, a
bounded number of times, so they cannot starve the listing. The results found
so far are shown while the next page is read.

The scope pills differ only in how much of the disk the index may answer from:
*This folder* narrows the query to the current directory and everything under
it, *Everywhere* to the whole of home. This-folder deliberately does **not**
filter the rows already on screen. That would be instant and wrong — nearly
everything "in this folder" is in a subfolder of it, and a scope that quietly
meant "the names you can already see" is the one search people would trust
least.

**The selection is keyed by path, not by name.** In an ordinary directory
listing the two are interchangeable, because one folder cannot hold two files
with the same name. Recent and search results merge entries from all over the
disk, where three `Cargo.toml`s in one listing are ordinary rather than
exceptional — and keyed by name, clicking one of them selects all three, and
every command that acts on the selection then acts on all three. A key rather
than an index for the older reason: the listing is re-read, re-sorted and
re-filtered under a live selection, and indices survive none of that.

**Results and Recent act on files like anything else.** Peek works in
both — they are where you go when you cannot quite name the file, and looking
at it is how you tell which one it is — and so does opening one. Opening a
*folder* found this way goes to it rather than descending inside it: there is
no hierarchy under a result to descend, so it leaves the listing, with the
listing left behind Back.

What is still refused in a synthetic listing is what acts on a *place* rather
than on a file — rename, paste, new folder, the location bar — because there is
no folder behind the pane to act in.

**The indexer being off is a state the window shows.** It is not an internal
detail to paper over: with no index there is no answer at all, and an empty
listing would read as "no such file" when the truth is "nothing was able to
look" — which sends someone hunting for a file that is sitting on the disk. The
batch carries whether the index answered, and the pane and the status line say
*File indexing is off* rather than *Nothing found*. Recent is empty for the
same reason and says the same thing.

**So is the indexer being behind.** A running indexer that has not reached
every file yet answers, but not completely. Each search asks LocalSearch for
its state on a worker, alongside the query (`otto_search::index::status`, which
never starts the indexer). While it is indexing or paused, the status line says
*Still indexing (62%), results may be incomplete* or *Indexing is paused,
results may be incomplete* in place of the result count. The state is asked
again every three seconds while the strip is open and the indexer is behind,
so the line goes once it has caught up; the worker ends as soon as the indexer
is idle, missing or stopped, or when the strip closes or the query is emptied.
Nothing is asked outside a search. A missing or stopped indexer is left to the
*File indexing is off* path, which the search's own failure already reports.

Either notice in the status line takes a click, which starts `otto-settings
--pane search` detached, where the indexer is looked after. The pointer turns
to a hand over the line while it shows a notice; over a count or anything else
the line is plain text.

Results are capped at 500, which is more tiles than anyone reads and is what
keeps the re-sort of a replaced listing off the frame budget.

**Session prerequisite.** LocalSearch's systemd unit carries
`ConditionEnvironment=XDG_SESSION_CLASS=user` and silently refuses to start
without it. Otto exports that assignment alongside `WAYLAND_DISPLAY` when it
owns the session (`src/state/mod.rs`); a process-local `set_var` does not
reach the systemd user manager, which is where the condition is evaluated.

**Packaging.** The indexer is an **optional** dependency (`localsearch`, which
brings `tinysparql`), not a required one. It reads the user's whole home
directory, which is a thing to be chosen rather than installed on their behalf
— and Otto ships on installs that will never open a file manager at all. The
cost of that choice is that search and Recent are dead until it is installed,
which is why the window says *File indexing is off* out loud rather than
showing an empty listing: the missing piece has to be discoverable from the
window it is missing from. See `docs/user/files.md` for what the user is told.

**Where it looks.** Which folders are indexed, and whether code repositories
and removable drives are, is the `[search]` section of Otto's configuration,
which the compositor pushes to LocalSearch and Settings ▸ Search edits (see
[settings-app.md](./settings-app.md#search)). Files itself never writes the
indexer's settings.

### One process, many windows

Every browser and Trash window in a session lives in one `otto-files`
process. The first start owns the session-bus name `org.otto.FilesWindows1`;
a later start calls it and exits:

- `Open(args: aay, cwd: ay, token: s)` — a browser window for `args`, a
  command line as `otto-files` takes it, resolved against `cwd`, the folder
  it was given in.
- `OpenTrash(empty: b, token: s)` — the Trash window, or, when one is open,
  that window brought forward through xdg-activation. With `empty` its Empty
  Trash question is put up.

`token` is the launcher's `XDG_ACTIVATION_TOKEN`, empty when there is none.
Ctrl+N and Ctrl+double-click open their window in the same process without
going over the bus. Closing a window (its close control, or the compositor's
close) closes only that window, with its Get Info and Open With panels and
Peek; the last one closed ends the process, and the name with it. Without a
session bus every start stands alone.

The desk and the file picker stay processes of their own: the desk is a layer
surface that lasts the session, and the picker is a dialog the bus starts and
stops. A new window asked for from either starts `otto-files`, which hands it
to the running Files.

What the windows share: the directory watcher (each pane is told of a change
to its folder on its own, so two windows on one folder both refresh), the
caches, the undo history and `org.otto.Files1`, which answers from the window
holding the keyboard. The view layer's per-window settings (the shell, the
decoration, the filter strip, the icon size) are put back for each window
before it is measured, drawn or given input.

### Starting on a file or a search

The command line can open a window already showing something, which is how
the agents and scripts hand an answer to the person rather than printing
paths. Each of these opens a new window in the Files already running, when
there is one (see *One process, many windows* above).

| Command | Opens |
|---|---|
| `otto-files` | Home. |
| `otto-files DIR` | That folder. |
| `otto-files FILE` or `otto-files --select PATH...` | The first path's folder, with it and every other given path in that folder selected and scrolled into view. Paths in other folders are left out with a warning. |
| `otto-files --search QUERY` | The results of `QUERY`, *Everywhere*, as if Ctrl+F had been pressed at home, the query typed and Return pressed. |
| `otto-files --search QUERY --in DIR` | The same, *This folder* at `DIR`; a plain `DIR` argument does the same. |
| `otto-files --search QUERY --select PATH` | The results, with `PATH` selected once it arrives in them. |

The window is exactly what the same steps by hand would give: the strip is
open with the query in it, Escape and Back return to the folder the search was
started from, and the query can be edited and run again. A selection in the
results, once it lands, takes the keyboard from the query, so the arrow keys
and Space act on it.

A path that does not exist is left out with a warning on stderr; with nothing
left to open, the window opens at home. It never refuses to start.

### The Trash window

The third shell over this view layer, beside the browser and the picker: the
same binary, launched as `otto-files --trash`, with its own desktop entry
(`otto-trash.desktop`) and its own `app_id`, so the dock and the applications
list carry it as an application of its own with the wastebasket icon.

**`trash:///` opens it too.** The rest of the desktop names the trash with
that URI — it is what every other file manager is asked for, and what
`xdg-open` hands a scheme handler — so `otto-files trash:///` (in any of the
spellings a handler receives: `trash:`, `trash://`, `trash:///`, a path under
it) opens the same window `--trash` does, and the desktop entry registers
`x-scheme-handler/trash`. It is accepted as a way in, never as a location: it
does not become a path in the location bar, and there is no navigating to it,
for the reason below.

**It is a shell, not a place.** The browser reaching
`$XDG_DATA_HOME/Trash/files` by typing a path is still the browser, with all
of its commands; the Trash window is chosen at startup and never changes.
Which one a window is decides its chrome, so the choice is process-wide rather
than threaded through the geometry — a window does not become the other one.

What it drops, and why each would be a control that does nothing:

- **No sidebar.** There is one directory to show and no others to go to.
- **No back/forward.** Nowhere to go back to.
- **No view switcher.** The list is the only view with a column wide enough
  for an original location; a grid of icons cannot say where anything came
  from, and there is no hierarchy for a Miller stack to descend.
- **No New Folder, no paste, no rename, no cut or copy.** Every one of them
  either puts an item in the can with no `.trashinfo` beside it — a row that
  can never be put back — or rewrites the name a sidecar is keyed on.

With no sidebar and no nav pair, nothing stands between the window controls
and the title, so **the header's top row is one line**: the traffic lights,
the title beside them and the two actions in the far corner all share a centre
line, and the item count sits under the title. When the
desktop puts its controls at the trailing edge there is nothing beside the
title, and the header keeps the browser's geometry.

What it adds:

- **An Original Location column**, in the slot the browser gives to Kind, read
  from each row's `.trashinfo` sidecar and written the way a person says it:
  `~/Documents`, not `/home/someone/Documents`. Sidecars are read once per
  listing, on the worker thread with the listing itself, never once per row on
  the UI thread. A row whose sidecar is missing or carries no `Path=` shows an
  empty cell — it is still an item in the trash, and one unreadable sidecar
  must not cost the whole listing.
- **Put Back**, in the header, on the selection. Each item goes to the path
  its sidecar records and the sidecar is dropped. This is the same operation,
  and the same code, as undoing a delete with Ctrl+Z — the two cannot drift.
  A missing parent directory is recreated; a name that something else has
  taken since — a dangling symlink included — is refused, with the item left
  in the trash rather than overwriting what is there now. **A topdir can's
  sidecar may only send an item back onto its own filesystem**: a relative
  `Path=` of plain names. An absolute path or one with `..` is shown as no
  origin, and Put Back refuses it with a message rather than making
  directories wherever the stick's author chose.
- **Empty Trash**, in the header, on everything. Asked about first, with the
  count in the question. It wears the accent, not a warning colour: emptying
  is what the window is for, and the warning belongs on the question that
  follows rather than on a button sitting in the header of every Trash
  window.
- **Delete**, on the selection, meaning permanently — asked about every time,
  because nothing can put it back. Nothing is recorded on the undo stack.
- **A drop onto the window trashes what was dropped**, rather than moving it
  into the directory. It is the one thing the window accepts a drop of, and it
  is what a bin is for. Moving files in directly would leave them with no
  sidecar.

**Opening is refused for files**, with a message saying to put it back first:
handing a thrown-away file to an application would let it be launched, and
edited in place, inside the can. A trashed *folder* still opens — looking
inside one is how you decide whether you want it back — and its contents are
ordinary rows with no sidecars and no Put Back of their own.

**An empty Trash says so.** It is the state every user is trying to reach, and
"This folder is empty" is not what it means. A trash can that has never been
used has no directory on disk at all; that is an empty Trash, not a folder
that has gone missing, and it must not read as an error.

### Opening

Double-click, or Ctrl+O. Return is not the key here — it is spelled for rename,
the way it is on macOS. Double-click opens in every view: in column view a
directory is already open by the time the second click lands, since that view
shows a child eagerly on the first, but a file there needs the double-click like
anywhere else.

**Opening is acknowledged before it happens.** A ghost of the whole selection —
its highlight, its icon and its name, drawn by the same code that drew it in the
listing — grows out of itself and fades over 280ms. Handing a file to another
process or re-reading a directory can take long enough that a double-click with
no answer reads as one that did not land. The ghost echoes the selection rather
than the icon alone, so it reads as *that file* opening: in the grid the caption
pill goes with it, in the row views the highlight band does.

- A directory is navigated into, in this window. **Ctrl+double-click opens it
  in a new window instead**, in this same process. The Ctrl+click
  that starts the pair still toggles the row into the selection the way a
  single Ctrl+click does; the second click opens rather than toggling back out.
  In the picker, which answers one request in one window, Ctrl+click only ever
  toggles.
- A file is handed to `xdg-open`, started detached — stdio closed, reaped on a
  thread of its own — so the application outlives the browser. The desktop's own
  answer to "what opens this", rather than one resolved here: it already knows
  about `mimeapps.list`, the portal and the fallbacks, and a file manager that
  disagreed with the rest of the session about what opens a `.pdf` would be the
  thing that was wrong.
- An executable file is *not* run. It is opened in its default application like
  any other file, or reported as having none. Running a program by
  double-clicking it in a file manager is a well-known way to be tricked into
  running one.
- A broken symlink reports that its target is missing, naming the target.

The context menu offers **Open** for any single item, and **Open With…** when
everything selected is a file. Open With brings up a chooser window listing
the applications that can open the selection, the default first, with every
other installed application folded under a heading; the choice is used once,
or remembered as the type's default. See [open-with.md](open-with.md).

### Navigation history

Back and Forward are the two halves of one **split button** in the header: a
single rounded capsule divided by a hairline seam, matching the view switcher
at the other end of the header. Each half dims when there is nowhere for it to
go, and neither half is a window-drag area.

Every navigation that moves the window somewhere else — descending into a
directory, going up, clicking a place — first records where it was; navigating
anew drops any Forward history, the rule a web browser follows.

From the keyboard, history and hierarchy are on the chords every file manager
binds them to: **Alt+Left** and **Alt+Right** for back and forward, **Alt+Up**
for the parent, **Alt+Home** for the home directory. They are the same calls
the split button makes, so a dimmed half means the chord does nothing too.

A recorded location is the **whole column stack**, not just the deepest path,
and for each pane both its selection and its cursor. Going back therefore
restores every pane that was open *and* the entry that was selected in each,
scrolled back into view. The selection is remembered by **path**, so it
survives the re-read of the directory; the cursor is re-derived from that
selection once
the listing lands, so a file added or removed while the user was away cannot
leave the keyboard one row off from the highlight.

The "Loading" placeholder belongs to a *first* read only. An in-place re-read —
after a delete, a paste, or a watcher notification — leaves the listing that is
already on screen up until the new one lands, because the alternative is the
whole pane blinking through an empty placeholder and back for every operation.

### The path entry

**Ctrl+L turns the title into a field.** Not a dialog and not a sheet: the
header's title line is replaced in place by a text field holding the path of
the folder on screen, with the whole value selected and a trailing separator
already typed. This is the Linux convention — Nautilus and Dolphin both swap
their breadcrumb for an editable field on the same chord — and it is what
makes the gesture read as *editing where you are* rather than as answering a
question about it. The subtitle stays put underneath: it says what is in the
folder, which is still true while a new one is being typed, and dropping it
would make the header jump.

The field owns the keyboard whole, the way an inline rename does. Its own keys:

| Key | Effect |
| --- | --- |
| Return | go where the field says |
| Tab | complete against the directory being typed |
| Escape, or a second Ctrl+L | put the title back, leaving the location alone — an abandoned path is not a navigation |
| a click outside the field | the same as Escape, the way clicking away from a location bar dismisses it |

What a typed path may say:

- `~` is the home directory, and `~/` a path under it.
- A path starting with `/` is taken as given.
- Anything else is **relative to the folder on screen**, so a bare child name
  is enough.

Where Return lands:

- A **directory** is opened, replacing the column stack the way clicking a
  place does, and the field goes away with it.
- A **file** opens the folder holding it, with the file selected. This is what
  a path pasted out of a terminal usually means, and the alternative — an
  error on a path that exists — would be a poor answer. The listing is read
  off-thread, so the row is handed to the pending-selection machinery rather
  than looked up in a snapshot that does not exist yet.
- A path that is **not there** leaves the field up with the reason in the
  subtitle. Retyping one character is cheaper than typing the whole path
  again, and dismissing the field would throw the typing away to say "no".

**Tab completes** as far as the directory allows: to the one match, or to the
longest prefix every match shares — the shell's behaviour, and the reason
completion is worth having at all. A completed directory gains its separator,
so Tab walks down a tree without the user reaching for `/` between levels. A
dotfile is only a candidate once the dot has been typed, or completion in a
home directory would offer a hundred configuration folders first. The read is
synchronous, unlike a listing's: it is one directory, on a keystroke the user
is waiting on, and its result is thrown away.

The picker does not have it. Its header is a toolbar with a location control
rather than a title, so there is nothing to turn into a field.

### The icon view's width

The grid fills the window with as many whole columns as fit. When the room
left over past the last whole column is at least 40% of a cell, the grid takes
one more column instead, cut off at the window's right edge, and scrolls
sideways to show the rest: a two-finger swipe or a horizontal wheel pans it,
following the fingers and stopping at either end with no fling or bounce,
a horizontal scroll bar shows when it does, and moving the keyboard cursor
into the cut-off column pans it fully into view. Under 40% the room stays as
margin and the grid does not pan. Switching to the icon view starts it at
its left edge. The desk never pans.

### The icon view's size

The icon view has the Photos view's size slider in its header, beside the view
switcher (there is no grouping button). It sets the icon size from 32 to 256
points; 64 is the default and is exactly the grid as it always was. Ctrl+= and
Ctrl+- step it by 16 points and a two-finger pinch scales it, as in Photos.

- A cell is the icon with the same margin and caption room a 64-point one
  has, so everything drawn in a cell — the selection behind the icon, the
  caption pill, the rename field, the Peek anchor, the drop ring — scales
  with it. The caption's type stays its size; a wider cell fits more of the
  name on each line, a narrower one less.
- Thumbnails are asked for at the icon size.
- The icon at the top of the view stays where it is while the size changes.
- Recent's grid is the same grid and takes the same size.
- Remembered in the state file under `[icons]`, apart from the Photos size.
- The desk has no slider and no zoom: its icons are the size its
  `[desk] icon_size` says, and the browser's remembered size never reaches it.
- Window views give icons and thumbnails a faint, tight contact shadow
  beneath the selected icon theme's artwork. Grid shadows use a 1.5-point
  downward offset, 1.3-point blur and 80/255 opacity. List and column
  icons use 20-point boxes in lists and 18-point boxes in columns, beside
  emphasized body-weight filenames. In column view,
  list and column icons share a sharp shadow directly below (1.5-point offset,
  0.9-point blur, 120/255 opacity) and columns keep a 6-point gap before the
  name.
  Ancestor selections use a visible neutral fill; active selections retain
  the accent highlight. The desk retains
  its wallpaper contrast shadows (see the desk spec).

### The Photos view

The fourth view, after list, icons and columns: pictures at their own
proportions, packed into rows that each fill the width. The switcher has a
fourth segment for it, the palette a Photos command, and Ctrl+4 selects it. It
opens newest first; Recent stays a grid and refuses it.

From the top: the folders, then the pictures, then everything else.

- **Folders** come first, under a "Folders" heading with their count, as
  240×150 cards in rows that wrap: the three newest pictures directly inside
  the folder — one large, two small stacked beside it — over the icon
  theme's folder at 16 points, the folder's name and its date. The pictures
  are found off the UI thread by reading only that folder, and only its first
  few thousand entries, and are kept until the folder's modification time
  moves. A folder with no pictures shows the icon theme's folder, large, on
  its card. Click selects, double-click goes in.
- **Pictures** follow in rows aiming at a height the header's slider sets
  (120 to 300 points, 190 to start), with a 6-point gap. Pictures are added
  to a row until the height that makes them span the width exactly drops to
  the target or below, and that height is the row's. A group's last row, if
  it runs out of pictures first, keeps the target height and stays
  left-aligned. Proportions are clamped to between 0.4 and 3, so a panorama
  or a long screenshot is cropped rather than shown as a sliver.
- **Grouping** is the header's "Group by" button: by **day** (the default —
  "Friday, 25 September", with the year outside the current one), by
  **month** ("September 2026"), or **none** (one run, no headings). Days and
  months are local, of the modification time, and each heading carries its
  count. The listing is ordered so each group is one run: newest group first
  unless sorted by date ascending, the chosen sort within a group.
- **Everything else** — files that are not pictures — follows in a last
  "Other Files" section, as square tiles with their icon and name.
- **Size**: the slider sits left of the grouping button, between a small and
  a large picture glyph, and gives its room up when the header is too narrow
  for it (see the header above).
  Ctrl+= and Ctrl+- step it by 20 points, and a two-finger pinch over the
  wall scales it (a pinch with Peek open still zooms Peek). The size and the
  grouping are remembered (see below).
- **Sizes of pictures** come from the image header, read off the UI thread a
  batch at a time from the first 64 KiB of each file (more only while a JPEG's
  frame header is still further in). The header is parsed by a small reader
  of its own — JPEG with its EXIF orientation, PNG, GIF, WebP and BMP —
  rather than by an image codec, since the bytes are untrusted and this is
  the file manager's own process, not Peek's sandbox. Anything else is laid
  out square. Until a picture's size is known it is laid out at 3:2, and the
  rows are packed again as each batch lands. Nothing is written to the shared
  thumbnail cache.
- **Tiles** show the thumbnail cropped to fill, with 6-point corners and the
  same hairline edge every thumbnail wears (folder cards and the info panel's
  picture have it too); hovering
  shows the name on a shade along the foot; a selected tile wears an accent
  ring with a white line inside it. Thumbnails are asked for
  at the row height (at most 512 pixels); a thumbnail fetched smaller for
  another view is kept on screen while the larger one is fetched.
- The header's subtitle counts what the view is for: "36 images, 2 folders".
  With one thing selected the path bar's note says what it can do next:
  "1 selected · Space to preview · ↵ to open".
- **Info panel**: a 320-point panel is docked along the right of the file
  area for as long as the view is Photos, and the wall is packed into what it
  leaves — it does not come and go with the selection, so selecting nothing
  moves. Folder cards are not left with a wide empty margin: when the room
  left over is more than half a card column, the wall takes one more column
  and the view pans sideways to bring the info panel in. It takes the preview column's decode rather than one of its own.
  - Nothing selected: the folder's name and the header's count ("36 images,
    2 folders").
  - One file: the picture fitted into a rounded stage, the name, the kind and
    size ("JPEG image · 77 KB"), up to five swatches of the picture's main
    colours in a row from the left, then Dimensions (from the size cache),
    Modified and Where. Clicking a swatch copies its colour as `#F2845C` and
    says "Copied" under it for a moment. A file that is not a picture has no
    swatches.
  - One folder: its name, how many items it holds, Modified and Where — a
    folder has no picture of its own.
  - Several: how many, and their total size.
- **Remembered**: the size and the grouping, in the state file under
  `[photos]`. An `info` key left there by an earlier build is ignored.
- **Changing the size**, or the window's width, keeps the selected tile (or,
  if it is off screen, the top one) where it is: the wall is packed again and
  scrolled so that tile has not moved.
- **The grouping menu** takes the keyboard while it is up: the arrows move
  through it, a letter jumps, Return picks and Escape closes.
- Clicks, the rubber band, drag and drop, the context menu, rename and Peek
  work as in the icon view, over cards and tiles alike. The arrows move to
  the neighbouring tile: Left and Right in order, Up and Down to the tile in
  the next row whose centre is nearest, across headings and between the
  folder cards and the pictures.

### Selection, keyboard and type-ahead

Identical to the picker, including the type-ahead-is-not-search distinction, the
anchor-based multi-select rules and rubber-band selection. See
[file-picker.md](./file-picker.md) under *Keyboard*.

A plain click on empty space inside a pane — past the last row, between grid
cells, on the background — selects nothing, in every view. The pane still takes
the keyboard, since the click was in it, and in column view the panes to its
right close with the selection: they are there because something in that pane
was selected, and now nothing is. Clicks on the header, the sidebar and the
status strip are not clicks on nothing and change no selection.

**The rubber band.** In icon view that click is the corner of a rubber band: a
press on empty space and a drag sweeps a rectangle out over the grid, and
everything it touches is selected. A cell counts as caught the moment the band
touches its rect at all, so a band flicked through a row of icons takes the
row; enclosing each one is not required. The selection is recomputed from the
band on every motion rather than accumulated, so pulling the band back off an
entry gives it up again. A band with no extent at all — a click that never
travels — catches nothing, which is exactly the "selects nothing" rule above:
the two are one behaviour, not two.

Held with Ctrl or Shift the band *adds* to what was already selected, the way
Ctrl+click does, and the press does not clear first. The band is anchored in
the pane's content coordinates, not on the screen, so scrolling the wheel
mid-drag keeps it around the same files and lets it reach past the bottom of
the window. Releasing puts the band away and leaves the selection it made.

There is no band in list or column view. Rows there span their pane's whole
width, so a rectangle could only ever say what dragging down the rows already
says; the plain click-clears rule is the whole of the empty-space behaviour in
those two.

The browser adds:

| Key | Effect |
| --- | --- |
| Space | Peek of the selection (see below) |
| Return / F2 | rename the entry at the cursor, inline, with the extension unselected — in every view mode, icon view included |
| Delete / Ctrl+Delete / Ctrl+Backspace | move the selection to trash — the modified forms because the chord people reach for is Cmd+Delete, and on a keyboard whose big key is Backspace that arrives as Ctrl+Backspace. Plain Backspace goes up a directory instead, and always has |
| Shift+Delete | delete the selection permanently, after confirmation — **not built** in the browser; the chord is deliberately inert rather than trashing, which is the wrong answer to a keystroke that means "and I mean it". In the Trash window plain Delete already means this, and asks |
| Ctrl+C / Ctrl+X / Ctrl+V | copy / cut / paste. These are file management, so the picker does not have them — and while an inline rename holds the keyboard they act on the *name being edited* rather than on the selection, as every other key in the field does |
| Ctrl+Z | undo the last operation |
| Ctrl+N | new window, at the **default location** (the home directory for now, a preference later) rather than at this window's directory — a new window is a fresh start, and inheriting wherever the focused window was pointed makes it read as a copy of that window. Ctrl+double-click is the gesture for "that directory, in another window". Nothing in the picker, which answers one request in one window |
| Ctrl+O | open the entry at the cursor — exactly what a double-click does: descend into a directory, or activate a file (in the picker, accept it). Return is not free for this, since it renames |
| Ctrl+I | show info for the selection |
| Ctrl+L | open the **path entry** (see below) |
| Ctrl+1 / Ctrl+2 / Ctrl+3 / Ctrl+4 | list / icon / column / photos view |
| Escape | cancel an inline rename, else clear the search field, else clear the selection |

Return renames, in every view mode; F2 is an alias for it, for the Linux
convention. Opening is a double-click or Right arrow, never a key that is one
mistake away from launching everything in a selection. The picker is the
exception: it does no file management, so there Return means "this one" —
descend into a directory, or accept the selection.

### File operations

Every operation runs on the worker pool. The UI thread starts it, watches its
progress, and can cancel it.

- **Rename** — inline in the view. A name containing `/`, or empty, or `.`
  or `..`, is rejected while typing. A name that collides with an existing
  entry is refused — the status line says it is already there — and nothing
  is replaced: the rename asks the kernel for `RENAME_NOREPLACE`, falling back
  to a check before a plain rename where the filesystem lacks it.

  That is the one move every operation that puts a file under a name goes
  through (`otto_kit::fs::rename_no_replace`): the inline rename, the pattern
  rename, a paste that moves, an undo putting a file back, and the Trash
  choosing a name in its can. A name taken between the check and the move is
  an error — or, for the Trash, the next free name — never a file replaced.
  Only a paste the user explicitly told to **Replace** may land on a taken
  name.
- **New folder** — creates `untitled folder`, disambiguating with a numeric
  suffix, and immediately enters inline rename on it, scrolling the view to it
  first: the sort can put the new folder anywhere, and a rename field off
  screen would take the user's next keystroke unseen. Because the listing is
  re-read off the main thread, all of this happens when that read lands, not
  when the directory is created.
- **Copy and move** — the clipboard holds paths and a copy/cut intent. Paste
  into a directory starts the operation, and so does a drop on one: a drag is
  the same operation reached with the pointer, and both run through the same
  code with the same conflict rules. A move within one filesystem is a
  rename syscall and is instantaneous; a move across filesystems is copy,
  verify, then unlink the source, and the source is unlinked only after the
  destination is fully written and fsynced.
- **Where a paste lands** — in column view, the folder that is selected if
  exactly one is, and otherwise the directory on screen. Column view only: a
  selected folder there is somewhere the window is already showing, with its
  contents open in the pane beside it, so putting the files next to it instead
  reads as a paste that went somewhere else. List and icon view show one
  directory at a time, that directory is where the window is, and a selection
  in them is often incidental — the row a type-ahead landed on — so it never
  redirects the files. A file selected, several entries selected, or nothing
  selected all mean the directory itself. A folder on the clipboard is the
  exception: it cannot be put inside itself, and copying a folder leaves it
  selected, so that duplicates it beside itself as it always did. A drop names
  its own destination and does not consult the selection at all.
- **Conflicts** — when a destination entry exists, a sheet offers Replace,
  Skip, Keep Both (numeric suffix), each with an "apply to all remaining"
  option. Directories merge rather than replace; the conflict question is asked
  per file inside them.
- **Cancellation must be clean.** Every copied file is written to a temporary
  name in the destination directory and renamed into place on completion, so a
  cancelled or crashed operation leaves no truncated file wearing the real
  name. Temporary files left by a crash are named recognisably and cleaned on
  the next operation into that directory.
- **Move to trash** — the freedesktop trash specification: the file is moved to
  `$XDG_DATA_HOME/Trash/files/`, with a `.trashinfo` recording its original
  path and the deletion time, both under a name disambiguated against what is
  already there. The `.trashinfo` is created first, with `O_EXCL`, so two
  trashes of one name at once each get their own. **A file on another
  filesystem goes to that filesystem's own can**, `$topdir/.Trash/$uid` when an
  administrator made a sticky `$topdir/.Trash`, `$topdir/.Trash-$uid`
  otherwise, with the path recorded relative to `$topdir` — a rename, not a
  copy. Only when neither can could be made does it fall back to the home
  trash, which is a copy across filesystems. A trashed folder gets a line in
  the can's `directorysizes`. The topdir is the mount point above the file in
  `/proc/self/mountinfo` — the same table the cans are listed from — so a
  btrfs subvolume that is not mounted anywhere is not mistaken for one.
- **Topdir cans are checked before they are used.** A can on a stick, or on
  `/tmp`, is on a filesystem somebody else may have written, and a
  `.Trash-$uid/files` planted as a symlink would point Empty Trash at someone's
  home. So a topdir can is trashed into, listed, counted, emptied or restored
  from only when `.Trash-$uid` (or `.Trash/$uid`, under a sticky, real
  `.Trash` owned by root or the user) is a real directory owned by the user
  and not writable by group or others, and `files/`, `info/` and
  `directorysizes`, where present, are real and the user's too. One that
  fails is left out of the Trash and, when trashing, the next can — finally
  the home trash — is used instead. Filesystems that may hang a stat — NFS,
  CIFS, sshfs and other FUSE daemons, 9p, Ceph and the like — are not searched
  for cans at all.

  **What goes by descriptor** (directories opened without following
  symlinks, from the check on): trashing (the sidecar created `O_EXCL` in the
  checked `info/`, the item renamed into the checked `files/`); Delete
  permanently and Empty Trash (a walk down from the checked `files/` that
  never follows a symlink, never enters another device, and stops 512 levels
  down); Put Back from a topdir can (each folder from the topdir down to the
  origin opened, or made, without following a symlink, and the item renamed —
  never copied — with nothing replaced); reading sidecars and
  `directorysizes` (`O_NOFOLLOW | O_NONBLOCK`, regular files only, capped at
  64 KiB and 4 MiB); rewriting `directorysizes` (a temporary created
  `O_EXCL | O_NOFOLLOW`, mode `0600`, renamed in place). **What goes by
  path**, after the check and read-only: listing a can's `files/`, watching it
  with inotify, and sizing a freshly trashed folder (`lstat` only). The home
  trash is the user's own and is trashed into and put back from by path.

  Known limits: a topdir can's absolute `Path=` is refused rather than
  honoured when it points onto the same filesystem; a FAT stick mounted with a
  loose `umask` makes every can group- or other-writable, and so unused (its
  items go to the home trash).
- **Delete permanently** — always confirmed, always says it cannot be undone,
  and is not undoable. Reachable only from the Trash window, where Delete
  means this because there is nowhere further to send a file.
- **The selection survives a delete.** It moves to the entry that takes the
  deleted one's place: the first survivor below the deleted run, and failing
  that the nearest one above it, so holding Delete clears a run of files
  without reaching for the mouse between each. Which entry that is is decided
  against the listing on screen, before the re-read replaces it. A pane left
  with nothing in it hands the keyboard back to its parent, where the folder
  itself is selected; in column view the empty pane stays on screen, since it
  is what the parent's selection points at.
- **Undo** — a stack, within the session, 32 operations deep. A move is undone
  by moving back; a trash by restoring from trash; a copy by taking away what
  was created; a rename by renaming back; a new folder by removing it if still
  empty. A permanent delete is not undoable and the undo action says so rather
  than being silently absent.

  There is one stack for the whole session, shared by every browser window and
  the Trash window. Ctrl+Z in any of them takes back the newest operation,
  wherever it happened. A drag from one window into another is a single
  operation, so nobody has to remember which window "has" it. The stack lives
  in `$XDG_RUNTIME_DIR/otto/files-undo.json` under an exclusive `flock`, so it
  ends with the session. Without a runtime directory each window keeps its own.

  Undoable means *changed a file*. Selecting, navigating, sorting and switching
  view are not on the stack: a Ctrl+Z that could spend itself taking back a
  click would make the ones that take back a delete unreliable, because the
  user would never know which of the two the next press was going to reach.

  What goes on the stack is the list of changes an operation actually made, not
  the operation as asked for. A paste of ten files that moves eight, skips one
  and fails on one records the eight, and undoing puts back exactly those. A
  copy that replaced an existing file records nothing for that file — removing
  the copy would not bring the original back, so it is honestly not undoable.

  **Nothing undo does is itself unrecoverable.** Taking back a copy trashes it
  rather than deleting it; only a directory this browser created, and that is
  still empty, is removed outright. An undo that put a file back where the name
  is now taken says so and leaves both files alone rather than choosing for the
  user. There is no redo: undoing a delete is a *restore*, and re-deleting it
  would be a second trip to the trash rather than the inverse of anything.
- **Progress** — an operation shorter than 500 ms shows nothing. Beyond that it
  is reported in three places, each good at something different:
  - the **status bar** of the window it was started from: the current file, the
    count, and a cancel action. Per-byte progress appears for files above 32 MB.
  - the **dock icon**, which fills for as long as the work lasts and is
    visible from anywhere;
  - the **island**, but only while the window is not the one in front of the
    user. A job started in the window being looked at has already said so
    there, and a bubble would be a second copy of it to deal with; leave the
    window and the island comes up, come back and it goes quiet again. Both go
    through `org.otto.Island1`, which publishes the dock bar from the same
    activity — see [dynamic-island.md](./dynamic-island.md).

  Cancelling stops the operation between items, never inside one: whole files
  are left behind, never half of one, and everything done up to that point
  stands and stays undoable.
- **Errors** — a failure part-way through a multi-file operation stops and
  reports which files were done, which failed and why, and offers to continue
  with the rest or to stop. It does not abort silently and it does not retry
  in a loop.

### Sounds

File operations are audible, from the desktop's XDG sound theme — the same
player the compositor uses for its volume clicks and its lock chime, so the
browser sounds like part of the desktop rather than like an application with
opinions about audio. Otto publishes the theme name over the settings portal
(`org.gnome.desktop.sound theme-name`) and otto-kit plays through it.

The sound follows the **effect**, not the command, and the outcomes a user
tells apart by ear get sounds of their own:

| Outcome | Sound |
| --- | --- |
| files were destroyed — the Trash emptied, or a Delete Forever | `trash-empty`, else `item-deleted`, else `device-removed` |
| files went to the Trash, or an undo took a copy back | `file-trash`, else `item-deleted`, else `device-removed` |
| files came back out of the Trash — a put-back | `complete`, else `device-added` |
| files arrived — a paste, a drop | `drag-accept`, else `device-added`, else `complete` |
| nothing happened | silence |

The rows are tried in that order, so a mixed outcome is named by the part that
cannot be undone.

Destroying is heard apart from deleting because one can be taken back and the
other cannot, and a put-back is heard apart from a paste because it is the
answer to a delete rather than one more arrival. `trash-empty` is reserved for
the bin actually being emptied, which is what the naming spec means by it.

`file-trash` and `item-deleted` lead their rows as the spec's own names for
those effects even though the common themes ship neither — a theme that has
them should win, and the fallbacks are what cover the ones that do not. The
spec has no name at all for a put-back, so that row is borrowed throughout.

Choosing from the outcome is what makes undo sound right with no special case:
undoing a delete is a restore, so it gets the put-back sound; undoing a copy
takes files away, so it gets the removal one. It is also what makes a command
from the palette sound like the rest of the browser: a provider reports the
changes it made, and a script that creates a file is heard as that file
arriving, exactly as a paste of it would be.

The preference order exists because the sound naming spec is thinner than a
desktop needs — there is no "paste" event — and theme coverage of the drag
events is patchy. The first name the installed theme actually has is the one
that plays. A theme with none of them is silent, which is a normal outcome and
not an error.

### Drag and drop

Files are dragged out of the browser and dropped onto it, including onto itself.
Both directions speak `wl_data_device`, so a drag to another application is the
same gesture as one within the window.

**Starting a drag.** A press on a row arms; travelling `6pt` with the button
still down starts. Below that the press stays an ordinary click, so an unsteady
hand still selects and a double-click still opens. The whole selection travels,
not the row under the pointer: dragging one of several selected files takes all
of them. The payload is the same three types a copy puts on the clipboard —
`x-special/gnome-copied-files`, `text/uri-list`, `text/plain` — which is what
makes the drag legible to other file managers and to text editors.

**The preview column is a handle too.** In Miller view the trailing preview
pane is a picture of one file, drawn large, and pressing it picks that file up
exactly as pressing its row does — the same `6pt` arm, the same payload. The
picture is what lifts off: the drag image is the preview at the size it is on
screen, so the file travels looking like the thing the eye was actually
resting on rather than like a row it is nowhere near. Only the picture is a
handle; the caption of name and facts along the foot of the column is a label,
and stays one.

**Nothing expensive may happen between the press and `start_drag`.** The
compositor honours the request only while the pointer grab that authorised it
is still held, and it refuses a stale one *silently* — no error, no drag, and
nothing on screen to say why. Building the drag icon's EGL and Skia surfaces
before sending the request cost enough to lose a quick drag outright: the
button was back up before the request arrived. So the icon surface is created
bare, the drag is started, and only then is the previous drag's icon torn down
and this one given something to draw with. A drag that a user makes briskly —
which is most of them — depends on that order.

**The drag image is shaped like the view it came from.** Every dragged file is
drawn, each where it sits on screen right now and with the alignment its view
gives it, so the picture under the cursor reads as the files being carried
rather than as a new object invented for the drag. Icons are drawn plain and
only the *name* is highlighted: the accent pill behind a name says "this one is
coming" without the picture turning into a second selection rectangle over the
one still showing in the window. The thumbnail travels with it where there is
one. Up to fifty are drawn — the fifty nearest the entry grabbed, put back in
listing order so the pile stacks the way the eye saw it — and a count badge at
the cursor's bottom right says how many are coming in total. The cap bounds the
drag surface as much as the clutter: the picture is one surface the size of the
bounding box of what it holds, so drawing the whole of a select-all would ask
for one as tall as the listing.

The badge is the palette's **red**, not the accent. The names travelling under
it are already highlighted in the accent, and a badge in that same colour reads
as one more of them instead of as the count of them.

**Taking a drop.** Every target resolves to a *directory*: a directory row or
cell, a pane's background, or a sidebar place. Dropping on a file is not a
thing, so a hit on one lands in the directory that file is in. The target is
outlined while the drag is over it — an accent ring, drawn over the rows, whose
corners take the shape of what it outlines: rounded around a grid cell or a
sidebar place, which have rounded highlights of their own, and square around a
Miller column, a pane or a row band, where a rounded ring would read as a
separate object floating over the target rather than as the target being picked
out — and resolved again at the drop's own position rather than trusting the
last motion, since a release may land somewhere no motion reported.

**The conversation is per-position.** The browser answers every enter and every
motion, even to say no: a target that accepts once and goes quiet has told the
source it stopped accepting. Over anything that is not a directory, or under a
drag carrying no files, it answers `None`, and the cursor says the drop will be
refused.

**A drop is a paste.** It runs `paste` with the same `KeepBoth` conflict rule,
so a drop cannot destroy an existing file, and a directory dropped into itself
is refused with a message by the same check the clipboard path uses. Files
dropped back into the directory they already live in are skipped when the action
is a move — there is nothing to do — but kept when it is a copy, which is how a
duplicate is made.

**The action is chosen with modifiers.** A drop moves by default; Ctrl held
during the drag copies, Shift moves, and Ctrl+Shift makes a link — the chord
every Linux file manager shares. The compositor reads the modifiers from the
keyboard when it settles the action, which it does on every motion. A
modifier pressed or released mid-drag re-sends the pointer's motion to the
target, so pressing Ctrl and then Shift with the pointer still updates the
action and the cursor at once; the cursor says which action it settled on. A chord never turns into a move: Ctrl+Shift over a
target that takes no link copies, and any other chord the target cannot take
settles on nothing. Without a chord the target's preference stands, and when
it has none the least destructive action left is taken — a copy before a move,
a link only when nothing else is offered.

`wl_data_device` has no link action, so a link travels as `Ask`: Files offers
and accepts it, and a drop whose negotiated action is `Ask` makes a symbolic
link in the target to each file's absolute path, leaving the files where they
are. Because `ask` is never final, Files answers once more with a copy before
finishing the drop, which no source reads as leave to delete anything. A
taken name gets a numbered one, as `KeepBoth` would give it; a folder is never
linked into itself. Undo takes the link away — the link itself, even when what
it points at is a folder or is gone — never its target.

**A copy or a link back home is still a request.** Over the folder the dragged
files already live in, Files accepts only a copy or a link, and states no
preference. The compositor reads a target with no preference as one that takes
the drop only when asked, so a plain drag there settles on nothing and the
icon flies home, while Ctrl or Ctrl+Shift settles on a copy or a link and is
taken. Nothing is wrong with the plain drag, so the cursor stays the plain
pointer rather than saying the drop is refused; the refusal cursor is kept for
a place that takes nothing. Files learns which action was settled from the
negotiated action, not from its own keyboard, which a drag from a window
without focus does not have. A desk slot is never "home": moving an icon to
another spot on its own desk is a plain drag under free placement, taken like
any other.

**A link wears a badge.** Every symbolic link, whoever made it, is drawn with
the icon theme's `emblem-symbolic-link` in its icon's bottom-left corner, so a
link is marked the way the rest of the desktop marks one; a theme without that
emblem gets a curved arrow on a small white card instead. The badge is sized
off the icon, in every view that draws file icons: list, columns, grid, Photos, the
desk, and the drag image. The icon under it is the target's, so a link to a
folder still reads as a folder.

**A move is performed by the receiver.** The source deletes nothing when the
drop finishes. A foreign target that accepted `text/uri-list` has not
necessarily written those files anywhere, and deleting on its say-so would lose
them; the receiving file manager has the paths and can do the move itself.

**A drop from this window is served from memory.** Source and target are one
thread, so asking for the payload over the pipe would block that thread waiting
for a write only it could make. The drag's own payload is read directly instead,
and the source is still told the transfer finished.

**A refused drop flies home.** The compositor animates the icon back to the
point it was grabbed by — `initial position + grab offset`, not the cursor's
start, or it lands short by however far into the file the user happened to
press, which is a different distance every time. An accepted drop is not
animated: the files are where they were asked to go and the listing says so, and
an icon flying away as well is a flourish over an answer already given.

The picture is taken down **when the flight lands**, not when the next drag
sweeps it up. An icon has to outlive its own drag — that is what the flight is
— but tying its teardown to the next drag leaves it, and the buffer behind it,
in the scene for the rest of a session in which the user drags once. The
teardown rides an animation of its own rather than the flight's `on_finish`: a
later `set_position` on that layer replaces the transaction and drops its
handlers without a word. The next drag still sweeps, as a safety net for a
flight that never lands and for an icon whose client exited mid-air.

**A drop does not move the view.** The reload a drop causes keeps every pane
scrolled exactly where it was, and the entry that landed is not scrolled to.

In column view the rows are the columns' own surfaces, over the window's
canvas, while the drop outline is drawn on that canvas. Their bands are
transparent between rows, so the outline shows everywhere a row's own pixels
do not cover it.

### Get Info

A panel for the selection: name, full path, type, size (recursive for a
directory, computed on a worker and updating as it counts), created, modified
and accessed times, permissions, owner and group, the default application, and
a preview thumbnail. Permissions and the default application are editable;
everything else is read-only.

**It is a window of its own, not a sheet.** Ctrl+I opens a second toplevel and
Ctrl+I again closes it; it is dragged by its top strip, dismissed by its close
dot or by a close asked for from outside, and the compositor gives it the same
shadow and stacking as any other window. It carries the browser's own `app_id`,
so it groups under the file manager's dock icon rather than adding one of its
own.

- **The browser is not dimmed and not blocked.** The panel is not modal: the
  file list goes on scrolling, selecting and opening behind it while it is up.
  Escape closes it, taking its turn in the same unwinding order as everything
  else that is up rather than owning the key outright.
- **The panel opens on the selection and is not re-targeted.** Arrow-keying in
  the browser moves the cursor without changing what the open panel is about;
  a panel for another file is another Ctrl+I.
- **A close request for the panel closes the panel.** A secondary window's
  close is not the application's, and must not end the process.
- **Its text is selectable.** See *Selectable text in the info panels*.

### The view a folder was left in

Choosing a view — the switcher, Ctrl+1 to Ctrl+4, the palette's view commands
— is remembered for the folder the window is at, and put back the next time
the window goes there.

- **Only a choice is remembered.** The grid Recent forces, a search, and
  anything else the window does on its own are not. The Trash, the picker, the
  desk and listings with no folder behind them neither remember nor apply.
- **Only arriving applies it.** Opening the window on a folder, a sidebar
  place, a path-bar crumb, Go To and the typed path, Back and Forward, and
  opening a folder from List, Icons or Photos (a double-click, Return, the
  right arrow) all go somewhere, and a folder with a remembered view is shown
  in it. A folder with none keeps the view the window is in — there is no
  global default to fall back to.
- **"The folder the window is at" depends on the view.** List, Icons and
  Photos show one folder, the deepest in the stack. The column view shows a
  hierarchy from its root, and its root is the location: selecting, clicking
  and arrowing into folders only adds columns below it, and never changes the
  view, even into a folder remembered as Photos. Only a real navigation
  replaces the root — a place, a crumb, Go To, Back or Forward to a different
  root, a launch — and only that applies a remembered view. Back and Forward
  between locations with the same root stay in the columns, and so does Up
  out of a column.
- Kept in the state file under `[[views]]` (path and view), least recently
  chosen first, the oldest forgotten past 500; written only by a window that
  keeps state at all. A file without the key reads as nothing remembered.

### Selectable text in the info panels

The facts in Get Info, in the column view's preview caption and in the Photos
view's info panel — names, paths, kinds, sizes, dates, dimensions, and the
labels beside them — are text to select and copy, not pictures of text.

- A drag selects, from one line down through the next the way a web page
  does; a double-click takes a word, a triple-click the whole line or value.
  The selection is highlighted in the accent behind the text.
- **Ctrl+C** copies it: lines are joined with newlines, a label and its value
  with a space, and a value shortened with an ellipsis to fit copies whole.
  With panel text selected in the main window, Ctrl+C copies that rather than
  the selected files; in Get Info it copies Get Info's.
- The pointer is an I-beam over the text. A press anywhere else lets the
  selection go and does what it would have done. A selection belongs to what
  the panel was describing: selecting another file drops it.
- The rest of each panel is untouched: the Photos swatches still copy their
  colour, the preview's picture still drags the file, and Get Info's close
  dot, permission boxes and title strip still work.
- The panels lay their text out once as runs that are both drawn and
  hit-tested — otto-kit's `selectable_text` — so what is selected is exactly
  what is on screen.

### Peek

Pressing space with a selection previews it. Peek
([peek.md](./peek.md)) is a **library the browser embeds**, not a
service it calls: the panel is drawn on an overlay surface the browser owns,
above every window, and the decoding happens in a sandboxed worker process.
The session behind the panel (zoom, pan, pages, selection, playback) lives in
`otto-peek` with the decoder, and Preview ([preview-app.md](./preview-app.md))
embeds the same one; the browser owns the panel's chrome, keys and place.

**This replaces an earlier `org.otto.Peek1` D-Bus contract**, which is
deleted. It is recorded here so nobody reconstructs it: a separate process
cannot know where the row is on screen, and every key would have to be handed
back to the browser. Embedded, the row's rect is already in the browser's
coordinates and every key arrives in the browser, whichever of its surfaces
holds the keyboard.

What the browser does:

- **`run_worker_if_requested()` is the first statement in `main`**, before the
  async runtime starts a thread and before anything connects to Wayland. The
  sandboxed decoder is this binary re-executed, so without it a preview starts a
  second file browser instead of decoding a file.
- **Decoding runs off the UI thread.** The call blocks until the worker answers
  or its deadline expires; inline it would stall the frame loop for as long as
  the file takes.
- **Every decode carries a generation, and a stale result is dropped.**
  Arrow-keying is much faster than decoding, so a slow PDF must not land on top
  of a file the user moved off three keys ago. Dismissing also bumps the
  generation, so an in-flight decode cannot re-open a panel the user closed.
- **The browser never interprets file bytes.** It receives a validated payload —
  UTF-8 lines, bounded rows, or a pixel buffer whose dimensions were checked
  against its length — and draws it with `otto_kit::preview`, which is
  canvas-pure and shared with every other file view.
- **The anchor is the selected row's rect in the browser's own surface
  coordinates**, and the panel grows out of it. **An empty rect when there is
  nothing to grow from** — no cursor, or a row scrolled out of view or in a
  panned-away Miller column — is a documented answer meaning "open in place",
  not a missing value.
- **The browser keeps the keys.** The panel's overlay holds the keyboard
  exclusively while it is up, and being the browser's own surface, every key
  still arrives in the browser. Space toggles the panel, Escape dismisses it
  before it clears the selection, and the arrow keys move the cursor and
  re-decode in place rather than dismissing. Closing destroys the overlay, and
  the compositor hands the keyboard back to the window (or the desk) it took
  it from.
- **The panel follows a cursor that moves on its own**, not only one an arrow
  key moved. Deleting the previewed file moves the selection to the row that
  takes its place, and the panel re-decodes onto that row; deleting the last
  file in the pane leaves nothing to stand on, and the panel is dismissed.
  Neither can be decided when the delete is issued — the survivor is only known
  once the re-read lands — so the delete records that the panel owes a decode
  and the frame loop settles it.
- **The panel owns the pointer while it is up**: a click outside dismisses, the
  wheel scrolls a listing or text preview, a pinch zooms an image and a
  two-finger scroll pans a zoomed one, and nothing reaches the file list
  underneath. The panel's surface takes its own input, and the overlay under
  it takes everything else, so a press anywhere off the panel dismisses it.
  The window's own handler makes the same decisions for a pointer that reaches
  the window, so both routes feed one decision about what the gesture means.
- Enter still opens the selection in its default application. The previewer
  never launches anything.
- **Losing the keyboard closes the panel.** A preview is a preview of what
  *this* window has selected; once focus is somewhere else there is nothing
  for it to be a preview of, and a card left floating over a background window
  is just litter. The signal is `wl_keyboard.leave` on the panel's overlay. The
  toplevel's own leave does not count: opening the panel is what takes the
  keyboard from it.
- **This is also how expose reaches it.** The overlay is not a popup, so the
  compositor's popup dismissal on the way into Show All cannot take it down. Otto drops keyboard focus when expose opens (see
  `Otto::enter_expose_focus`), and the browser closes on that leave like any
  other. Restoring the panel on the way back is deliberately not done: expose
  ends by focusing a window, which is a fresh start.

Peek **consumes** the thumbnail cache and the file-type detection defined
below, and may **produce** into the thumbnail cache under the same rules. It
must not define a second cache, a second cache location, or a second
type-detection path.

Get Info shows the cached thumbnail and nothing decoded. The preview panel is
the one place decoded payloads are drawn.

### Wire contract: `org.freedesktop.FileManager1`

The browser owns the standard interface other applications already call — bus
name `org.freedesktop.FileManager1`, object path `/org/freedesktop/FileManager1`,
interface `org.freedesktop.FileManager1`, D-Bus activated:

```
ShowFolders(uris: as, startup_id: s) → ()
ShowItems(uris: as, startup_id: s) → ()
ShowItemProperties(uris: as, startup_id: s) → ()
```

- `ShowFolders` opens a window at each URI that is a directory.
- `ShowItems` opens a window at each URI's *parent* directory with that entry
  selected and scrolled into view. This is what "Open Containing Folder" and
  "Show in Folder" call.
- `ShowItemProperties` opens the Get Info panel for each URI.
- URIs that are not `file://`, or that do not exist, are skipped with a log
  line; the remaining ones are still shown. A call naming only bad URIs opens
  nothing and returns successfully — it is not the caller's business that the
  file vanished.
- Several URIs in one directory are coalesced into one window with a multiple
  selection, not one window each.
- If a window is already showing the target directory, it is reused, its
  selection set, and it is raised.
- `startup_id` is used for startup notification where the compositor supports
  it, and ignored otherwise.

This is the standard interoperability contract rather than an invented
`org.otto.Files1`, so applications that already know how to reveal a file get it
for free. `org.otto.Files1` below carries only what the standard has no
call for.

### Wire contract: `org.otto.Files1`

The process hosting the browser windows, and the desk, serve this interface on
the session bus, at object path `/org/otto/Files1`. Each queues for the bus
name `org.otto.Files1` without replacing the owner, so the name's queued owners
are the list of Files processes, and a caller asks each by its unique name; a
process answers from its window holding the keyboard. Picker windows do not
serve it: their selection belongs to the application they serve.

```
FocusedSelection() → as
```

- The window that holds the keyboard answers with the absolute paths of its
  selected items, in the order it shows them. Its Get Info panel or menus
  holding the keyboard count as the window holding it.
- With nothing selected, that window answers with an empty list. The folder it
  shows is not a selection. An empty answer is final: the caller knows Files
  is in front with nothing selected, and must not look elsewhere for a
  selection.
- Every other window fails the call with `org.freedesktop.DBus.Error.Failed`,
  so a caller can tell "Files is in front" from "another app is". At most one
  window answers.
- Paths that are not valid UTF-8 are left out, since `s` cannot carry them
  faithfully.

The stash service uses it for `otto-stash add` (see
[stash.md](./stash.md)): the shortcut is a compositor binding, so Files
never sees the key press and is asked instead.

**Add to Stash.** While `otto-stash` is running, the window offers
**Add to Stash** on its selection: in the context menu of selected items,
in the command palette, and on Ctrl+G. It adds the selected files to the
stash, in the order shown. Ctrl+G does nothing in a picker or in the
Trash window, and with nothing selected none of them does anything. When `otto-stash` is not
running, the menu and palette entries are not shown.

## Shared foundations

These three are defined here and consumed by the picker, by Peek, and by
anything else that grows a need for them.

### 1. The thumbnail cache

**Implemented: the reading half.** `otto_files::thumbcache` resolves, validates
and reads shared-cache entries, and `otto_files::thumbnails` is the per-window
store and scheduler over it. The browser consumes what every other file manager
has already written — verified against the real cache on a developer machine,
where all 4,686 checkable entries agreed on the key and every live source file
resolved. **Otto does not yet write into the cache**: generation happens in
process and is kept in memory only, so the *Writing*, *Eviction* and *Other
Otto components may write into it* rules below describe the intended end state,
not current behaviour. Publishing into a cache the whole desktop reads is a
promise about the bytes and their size, and it is deliberately a separate step
from consuming it.

**It is the freedesktop shared thumbnail cache, not an Otto-private one.**
Location, keying and validity follow the freedesktop thumbnail managing
standard exactly, so Otto reads thumbnails other applications wrote and they
read Otto's:

- **Location** — `$XDG_CACHE_HOME/thumbnails/<size>/`, with `<size>` one of
  `normal` (128 px), `large` (256 px), `x-large` (512 px), `xx-large`
  (1024 px). Failures go in `$XDG_CACHE_HOME/thumbnails/fail/otto-files/`,
  keyed identically, holding a zero-content PNG.
- **Key** — the lowercase hex MD5 of the file's absolute, percent-encoded
  `file://` URI, plus `.png`. The URI is the key, not the path: it must be
  byte-identical to what another implementation would produce, or the caches do
  not interoperate. Neither size nor mtime is part of the key.
- **Validity** — the stored PNG carries `Thumb::URI` and `Thumb::MTime` `tEXt`
  chunks. A thumbnail is valid when `Thumb::MTime` equals the source file's
  current modification time in seconds. Anything else — missing chunk, differing
  time — is stale and regenerated. Size is not compared; the standard says
  mtime, and a second implementation checking something else means two
  processes each believing the other's thumbnail is wrong.
- **Writing** — write to a temporary file in the same directory, `fsync`, then
  `rename` into place, with mode `0600` and the cache directory `0700`. Two
  processes generating the same thumbnail concurrently is safe and expected;
  neither locks, and last writer wins because both wrote the same thing.
- **Eviction** — none by Otto for valid thumbnails. The cache is shared and
  contains other applications' data; unilaterally trimming it is not ours to do.
  Otto does prune its own `fail/otto-files/` entries older than 30 days, on
  idle.
- **The API is a library, not a bus interface.** `otto-files`' thumbnail module
  exposes pure functions over the filesystem — resolve a URI to a cache path,
  look up and validate, generate, store — and any process that wants a
  thumbnail links it and calls it. There is no thumbnail daemon and no D-Bus
  request/ready round trip. The filesystem *is* the cross-process contract, and
  it already is one: correctness across processes comes from atomic rename and
  from the mtime check, not from a coordinator. A second process may generate a
  thumbnail the browser is also generating; the cost is one duplicated decode
  and the benefit is no protocol.
- **In-memory decoded images are per process** and never shared. Each process
  keeps its own LRU bounded by count and bytes.
- **Other Otto components may write into it**, and Peek does: its decode
  worker already produces a scaled image of the file the user is looking at, so
  it stores the thumbnail rather than making the browser decode the same file
  again in a less isolated process. Any writer obeys the rules above exactly —
  the standard key, the `Thumb::` chunks, atomic rename, and **only the four
  standard size buckets**. An entry at a non-standard size is invisible to every
  other implementation and is not a thumbnail.
- **The cache holds small images only.** It is never asked for a
  full-resolution decode, and there is no "decode this at an arbitrary size for
  someone else" call. A consumer needing a large image decodes it itself.
- **What Otto generates** — images Skia decodes natively and SVG. It never runs
  an external `/usr/share/thumbnailers/*.thumbnailer` program, but reads
  whatever such programs left in the cache. Full reasoning in
  [file-picker.md](./file-picker.md).

### 2. File-type detection

One implementation, **in otto-kit as `otto_kit::filetype`**, not in
`otto-files`. It sits beside the icon lookup that already lives there, and every
component needs it: the picker for portal filters, the browser for icons and
the Kind column, Peek to choose a renderer. Putting it in the file
manager's crate would make the previewer depend on the file manager.

It answers two different questions, with two calls, and the distinction is
load-bearing:

**`mime_for_name(name) -> Option<&str>` — the type of record.** Decided by the
file's name, against the shared MIME database's `globs2`
(`weight:mimetype:glob`), highest weight first, a literal match beating a glob
and a longer glob beating a shorter one — the standard's own precedence.
`subclasses` supplies the hierarchy, so asking "is this `text/plain`" is true
for `text/x-rust`. Both files are line-oriented plain text; **no XML parser and
no `mime.cache` binary format is involved**, which is why the full database is
affordable rather than a hardcoded table. It has to be the full database: a
portal request may name any MIME type at all, and the browser's Kind column has
to name types nobody enumerated in advance.

This is the answer used for the icon, the Kind column, portal filters, and
default-application association. It is stable, cheap, and needs no I/O beyond
the database load.

**`sniff(bytes) -> Option<&str>` — what the content looks like.** A bounded
magic-byte check over at most the first 4 KB, covering the signatures that
matter for safety and for decoder dispatch. It performs no I/O itself; the
caller supplies the bytes it already read.

**They do not compete, because they are not asked the same thing.** Display
follows the name: an empty `.rs` file is Rust source, and an icon that flips
because a sniff was inconclusive is a bug the user sees. Decoding follows the
content: **a consumer that is about to parse a file must dispatch its decoder on
`sniff`, never on the name**, so a `.png` that is really something else is never
handed to the PNG decoder. Peek and the thumbnailer both do this. Where a
consumer wants to report the disagreement — "this file is named `.png` but is
not one" — it has both answers and can.

- Directories are `inode/directory`. Symlinks resolve to their target's type for
  display, and report brokenness separately. Devices, sockets and FIFOs get
  `inode/*` types.
- A small **kind** classification over MIME types — image, video, audio, text,
  document, archive, application, folder, other — is what the Kind column
  shows, what the icon lookup falls back to, what decides whether a thumbnail is
  attempted, and what Peek dispatches its renderer on. It is a lossy
  convenience over the MIME type, not a replacement; consumers needing precision
  use the MIME type.
- The glob matcher is shared with the picker's portal filters. A portal MIME
  filter is resolved through exactly this path.
- `filetype` must be callable from a bare canvas context: no `AppContext`, no
  `wayland-client`, no runtime — the same constraint every otto-kit draw
  function is under.

### 3. Icon resolution

The type icon for an entry comes from the icon theme: the MIME type with `/`
replaced by `-`, then the generic type (`text-x-generic` and friends), then the
kind's fallback, then a final unknown-file icon. Resolution goes through
otto-kit's `cached_icon_chain_at`, which tries each name exactly rather than
letting the first one succeed against a substitute, and never through
`named_icon_sized`, which reaches into `AppContext` and is unavailable off the
client runtime.

## Constraints & Edge Cases

- **A file operation must never lose data.** The two rules that guarantee it:
  a cross-filesystem move unlinks the source only after the destination is
  written and fsynced, and every write goes to a temporary name and is renamed
  into place. Everything else is recoverable; violating either is not.
- **Deleting the directory being viewed** navigates to the nearest surviving
  ancestor, and a pending operation targeting it fails with that reason.
- **An operation whose source or destination changes underneath it** (the user
  moves a file being copied) fails that file and continues, reporting it in the
  summary.
- **Free space** in the status bar is the filesystem holding the current
  directory, and a paste that obviously will not fit is refused up front with
  the numbers, rather than filling the disk and failing part-way.
- **Trash restore into a directory that no longer exists** recreates the
  directory path if it can, and otherwise asks where to put the file.
- **Non-UTF-8 names** survive every operation. Names are bytes throughout;
  display is lossy, the model is not. A rename dialog on a non-UTF-8 name is
  editing a lossy rendering and must say so rather than silently rewriting the
  bytes.
- **Permissions.** An operation needing privileges the user does not have fails
  with the reason. The browser never escalates, never invokes `pkexec`, and has
  no "run as administrator".
- **The clipboard holds paths, not contents.** A cut whose source disappears
  before the paste fails cleanly. A cut is not applied until pasted, so the
  source is never removed on Ctrl+X.
- **Two windows on the same directory** share the model and the watch; an
  operation in one is reflected in the other through the ordinary watch path,
  not through a special case.
- **The trash can be enormous.** Listing it must be as lazy as any other
  directory, and Empty Trash is an ordinary cancellable background operation
  with progress.
- **Must run under the windowed development backend**, and must not require the
  compositor to be built with development features.

## Rationale

**Three shells over one view layer, and the browser is where the shared layer
lives.** The picker is the harder deadline (applications are broken without it)
but the browser is the fuller consumer of the model — it needs everything the
picker needs plus mutation. Putting the library with the browser and having the
picker link it, rather than the reverse, means the shared code is exercised by
the more demanding caller. The Trash is the third, and the cheapest: it is a
listing of one directory, and a listing is what this layer is. Building it as
its own binary would have forked the listing, the sorting, the selection, the
thumbnails, the drag handling and Peek so that one window could hide a
sidebar.

**`org.freedesktop.FileManager1` rather than an Otto interface.** Firefox,
Thunderbird, editors and chat clients already call it. Implementing the standard
gets "Show in Folder" working across the desktop with no per-application work,
and costs three methods.

**The thumbnail cache is the freedesktop one, and its API is a library.** A
private cache would be a second copy of every thumbnail on the system and would
interoperate with nothing. A thumbnail *daemon* with a D-Bus request/ready
protocol would add a process, a protocol, a lifecycle and a failure mode, to
solve a coordination problem the filesystem already solves: atomic rename makes
concurrent generation safe, and the mtime check makes it idempotent. Two
processes occasionally decoding the same JPEG is a cheaper bug than a daemon.

**File-type detection is one implementation in otto-kit, with two calls that
answer two questions.** A single "what type is this file" call has to pick
between name and content, and either choice is wrong somewhere: content-wins
makes an empty source file's icon flip, name-wins hands a mislabelled file to
the wrong decoder. Splitting it means display is stable and decoding is safe,
and the two can never *disagree* because they were never asked the same thing.
It lives in otto-kit rather than in the file manager so that the previewer, the
picker and the compositor's own icon lookup can all call it without depending on
a file manager.

**The full shared MIME database, not a table of common types.** `globs2` and
`subclasses` are line-oriented text — no XML parser, no `mime.cache` — so the
complete database costs a file read and a hash map. A hardcoded table cannot
serve a portal filter naming
`application/vnd.oasis.opendocument.text`, and cannot fill a Kind column with
types nobody enumerated in advance.

**Return renames and never opens.** Otto follows macOS here rather than the
Linux Enter-opens convention, for the same reason the browser refuses to run
executables on double-click: a key that opens whatever is selected is one
mistake away from launching a screenful of files. Renaming is recoverable —
Escape cancels, and the field starts with the extension unselected — while
opening is not. F2 is accepted as an alias so the Linux habit still lands on
the same action, and Right arrow (or a double-click) opens.

**Executables are not run on double-click.** "Double-click ran the file" is a
malware delivery mechanism, and the convenience it buys is a keystroke in a
terminal.

**Each filesystem's trash is its own.** Copying a file to the home trash moves
gigabytes across a bus to "delete" something. The can at the top of the file's
own filesystem makes trashing a rename there too; the Trash window, Empty Trash
and the dock's icon list the home can together with the cans of every mounted
filesystem, so where an item went is not something the user has to know. A can
on a drive that is not plugged in is not listed until it is.

**Drag and drop moves by default and copies when asked.** A drag between two
directories on one filesystem is a move — what every other file manager does —
and the browser says so by asking the compositor for `move`, preferring it out
of `copy | move`. It is a *preference*, not a decision: the compositor picks
the action from what both sides offer, and a source that only offers a copy
gets a copy. The negotiated action is read at the drop, never assumed from what
was asked for, because assuming it is how files get moved that were meant to be
copied.

## Out of scope for v1, explicitly

Tabs. Split views. Network and virtual filesystems. Mounting and ejecting.
Any index of Otto's own. Batch rename. Archive browsing or
extraction.
File comparison. Tags, labels, colours, or any metadata Otto would have to store
itself. Custom per-directory view settings beyond the view mode. Templates. Running
external thumbnailers. Persisted column widths.

## Resolved decisions

### Negotiated with Peek

With [peek.md](./peek.md), recorded so they are not reopened:

- The thumbnail cache is a **filesystem layout, not a service**. No daemon, no
  D-Bus request/ready protocol, no coordinator. Cross-process correctness comes
  from the standard key, atomic rename, and the `Thumb::MTime` check.
- Peek is a **producer as well as a consumer** of the cache. It stores the
  scaled decode it was making anyway, at the standard buckets only.
- The cache is **small images only**. Full-resolution decoding is each
  consumer's own business; the cache never serves it and never brokers it.
- The browser's in-memory thumbnail store is bounded **by bytes as well as by
  count**. The count assumes a grid cell's worth of pixels each; the byte
  budget is what actually holds when a thumbnail comes back larger than
  asked, so a screenshots folder cannot fill memory with resident frames.
- File-type detection lives in **otto-kit**, not otto-files, and splits into
  name-based (display, filters, associations) and content-based (decoder
  dispatch). Content never overrides the name for display.
- The MIME source is the **full shared database via `globs2`/`subclasses`**, not
  a hardcoded table. They are plain text; no XML parser is needed.
- Peek is **embedded as a library**, and the browser keeps the keys, the
  pointer, and the panel's place. The earlier decision — that Peek owned a
  D-Bus invocation interface and held the keyboard — was reversed when it
  became clear that a separate process cannot know where the file is. The
  panel is on an overlay the browser owns rather than a subsurface of its
  window, which a window above it, or every window above the desk, would
  cover.
- The **decode worker stays a separate process**, and is the host binary
  re-executed. The sandbox is about untrusted bytes, not about where the UI
  lives; embedding the panel does not put a parser in the browser.

### Settled defaults

Questions this spec left open in an earlier draft, resolved with the obvious
answer rather than carried:

- **Per-directory view state lives in one central bounded file**: the
  window's state file, `$XDG_STATE_HOME/otto/files.toml`, keyed by absolute
  path, least recently chosen forgotten past 500 folders. Today it holds the
  view mode (see *The view a folder was left in*); sort order is not kept per
  folder yet. **Otto never writes a dotfile into a user's directory** to record
  its own view state: it pollutes directories the user did not ask us to write
  to, it travels with the files into archives and version control, and it is
  visible in every other file manager. A bounded central file is forgettable
  in the way this state deserves to be — losing an old entry costs a view.
- **`mimeapps.list` is written by the browser directly**, not routed through the
  settings service. It is a freedesktop file with a defined format and other
  writers on the system; the settings schema is for Otto's own configuration
  keys, and putting a shared standard file behind `Set(id, value)` would give it
  an owner it cannot actually have. This is the same single-writer reasoning as
  [settings-app.md](./settings-app.md), applied honestly: the owner of
  `mimeapps.list` is the standard, not Otto.
- **Recursive directory size streams a running total and is not cached.** A
  cache would need invalidating on any change anywhere beneath the directory,
  which is the genuinely hard problem, in exchange for a number the user asks
  for rarely and watches converge in seconds. The count is cancelled when the
  panel closes.
- **`ShowItems` on a directory URI selects it in its parent**, and does not open
  it. The method's contract is to show items; `ShowFolders` is the one that
  opens. A caller that wanted the directory opened had a method for that.

## Open Questions

None outstanding.
