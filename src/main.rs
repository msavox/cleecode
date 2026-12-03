mod app;
mod app_install;
mod assets;
mod clipboard;
mod complete;
mod dap;
mod dnd;
mod drawer;
mod editor;
mod extras;
mod file_tree;
mod find;
mod font_install;
mod git;
mod git_graph;
mod git_status;
mod graphics_profile;
mod highlight;
mod i18n;
mod keymap;
mod locate;
mod lsp;
mod manual;
mod mcp;
mod menu;
mod pane_graphics;
mod pane_kitty;
mod picker;
mod preview;
mod recovery;
mod search;
mod session;
mod settings;
mod terminal_panel;
mod theme;
mod tools;
mod ui;
mod update;
mod workspace;
mod wsnap;
mod wsview;

use anyhow::Result;
use app::App;
use crossterm::event::{
    self, DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
    EnableFocusChange, EnableMouseCapture, Event,
};
use ratatui::layout::Rect;
use settings::Settings;
use std::io::{Write, stdout};
use std::panic::AssertUnwindSafe;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Where the panic hook leaves what it caught, for the loop to pick up and show. The hook
/// itself can't print: stderr goes straight onto the alternate screen, scribbling over the UI.
static LAST_PANIC: Mutex<Option<String>> = Mutex::new(None);

/// Runs one step of the loop without letting it take the process down. A panic anywhere in
/// here — a terminal's parser, a layout arithmetic slip, a widget — used to close CleeCode
/// outright, killing every shell running inside it: an editing session and a long-running
/// `claude` in a pane, gone, with no way to get them back. Whatever went wrong, the blast
/// radius has to stay smaller than the whole application.
///
/// Returns the panic's description when it caught one, so the caller can decide what to
/// sacrifice (usually the terminal being drawn) and tell the user.
fn shielded<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    match std::panic::catch_unwind(AssertUnwindSafe(f)) {
        Ok(value) => Ok(value),
        Err(_) => Err(LAST_PANIC
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
            .unwrap_or_else(|| "unknown error".to_string())),
    }
}

/// How many panics one session will write down. A bug that fires on every frame would otherwise
/// append to the log thirty times a second for as long as the editor is left open; past the first
/// few the lines are all the same anyway, and the point is to diagnose, not to fill a disk.
const PANIC_LOG_LIMIT: usize = 40;

/// Silences the default handler (which would print over the UI) and records what happened,
/// both for the status line and in a log file, since the on-screen message is one line and
/// disappears with the next action.
fn install_panic_hook() {
    let logged = std::sync::atomic::AtomicUsize::new(0);
    std::panic::set_hook(Box::new(move |info| {
        let payload = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panic".to_string());
        let where_ =
            info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let text = if where_.is_empty() { payload } else { format!("{payload} ({where_})") };

        let n = logged.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n < PANIC_LOG_LIMIT {
            if let Some(dir) = settings::config_dir() {
                let _ = std::fs::create_dir_all(&dir);
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.join("panic.log"))
                {
                    let _ = writeln!(f, "clee {}: {}", env!("CARGO_PKG_VERSION"), text);
                    if n + 1 == PANIC_LOG_LIMIT {
                        let _ = writeln!(
                            f,
                            "clee {}: (further panics this session not logged)",
                            env!("CARGO_PKG_VERSION")
                        );
                    }
                }
            }
        }
        // Recorded regardless of the log cap: the status line should keep telling the truth even
        // once the file has stopped growing.
        *LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()) = Some(text);
    }));
}

/// One-line usage text, printed for `--help` and by `--version`'s sibling flags. Kept
/// hand-rolled (rather than pulling in an argument parser) because the whole surface is one
/// optional path plus two flags.
const USAGE: &str = "\
clee — CleeCode, a terminal IDE: an editor, a file tree and real terminals in one window.

USAGE:
    clee [FILE|DIRECTORY]   a directory becomes the project root, wherever it sits on the
                            line; a file opens in the current one. With no argument, the
                            project is the directory you are standing in, and the files
                            you had open there come back with it.
    clee -w NAME            open a saved workspace, in the folder it was saved in
    clee -w NAME .          the same set-up, in the folder you are standing in
    clee -e FILE            open just that file, with everything else hidden

OPTIONS:
    -e, --edit FILE       Editor only: no sidebar, no terminals, no menu bar. Your saved
                          layout and session are left alone, so a quick edit does not
                          become the state you come back to. A FILE that does not exist
                          yet opens as an empty buffer and is created by the first save;
                          the folder it goes in has to be there already.
    -w, --workspace NAME  Open a workspace: its root, files, frame sizes and terminals,
                          each shell running the command it was given. With no NAME,
                          lists the ones you have. A directory on the same line — in
                          either position — opens that set-up there instead, keeping the
                          frames and the shells and leaving the saved root behind.
    --install-font        Install the bundled Nerd Font, so the file tree icons render.
    --install-app         macOS: put a CleeCode launcher in /Applications, so it can live
                          in the Dock and be the app that opens a file or a folder.
    --mcp                 Run as an MCP server on stdin/stdout, so an agent started in a
                          CleeCode terminal can ask what is open, where the cursor is and
                          what the language server said. Not typed by hand: it goes in the
                          agent's own config — `claude mcp add clee -- clee --mcp`.
    --reuse FILE...       Hand the files to a CleeCode already running and exit, without
                          drawing anything; exits 3 when none is. What the macOS launcher
                          tries first, so a double-clicked file opens in the window you
                          are already working in.
    --resume              Start in the project last worked in, wherever this was run from.
                          What the Dock launcher uses; a bare `clee` still uses the
                          directory you are standing in.
    -h, --help            Print this help.
    -V, --version         Print the version.

KEYS TO START WITH:
    Ctrl+P                every action in the app, fuzzy-searched — nothing to memorise
    Ctrl+Shift+M          the built-in manual, in English or Italian
    Ctrl+Alt+arrows       go to the frame in that direction
    Ctrl+Shift+B          open the menu bar

    A focused terminal keeps every other Ctrl chord for the shell running in it.

More in the manual (Ctrl+Shift+M) and in man clee.
";

/// One frame, drawn while the terminal holds its screen still.
///
/// The vertical retrace a TUI never had. Without it the terminal paints as the bytes land, so a
/// frame that replaces a picture is shown half-replaced — the cells blanked, then filled again —
/// and at ten frames a second that is not a repaint, it is a flicker. Synchronised update
/// (DEC private mode 2026) tells the terminal to keep showing the last complete frame until this
/// one has arrived whole. Ghostty, kitty, WezTerm, iTerm2, foot and tmux implement it; anything
/// else ignores a private mode it does not know, which is why it is safe to send unasked.
///
/// The two escapes go out on their own handle rather than through the backend's buffer, which
/// ratatui does not expose. That is only safe because each step here is flushed before the next
/// one writes: begin, then the frame (`draw` flushes it), then end.
fn draw_synchronised(terminal: &mut BufferedTerminal, app: &mut App) -> std::io::Result<()> {
    use crossterm::terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate};
    let _ = crossterm::execute!(stdout(), BeginSynchronizedUpdate);
    // Taken across the draw so that the frame can be charged with the pictures that went into
    // it: a frame that drew one is a frame whose stdout bytes carry a whole picture, and the
    // difference between those and the frames that drew none is the picture's cost on the wire.
    let before = graphics_profile::renders();
    let drawn = terminal.draw(|f| ui::draw(f, app)).map(|_| ());
    graphics_profile::frame_drawn((graphics_profile::renders() - before) as u32);
    // Ended whether or not the frame went well: a terminal left holding its screen would show
    // nothing at all from here on.
    let _ = crossterm::execute!(stdout(), EndSynchronizedUpdate);
    drawn
}

/// Applies one input event to the app.
///
/// Handling an event is where user input meets every subsystem, so it is the most likely place
/// to hit a bug. Shielded, that costs a status line instead of the session — the shells in the
/// panes keep running, untouched. The description of a caught panic comes back for the caller
/// to put on the status line.
///
/// `size` is the window as it is right now rather than as it was when the batch started: a
/// resize can arrive in the middle of one, and mouse coordinates are read against the layout.
fn apply_event(app: &mut App, event: Event, size: ratatui::layout::Size) -> Result<(), String> {
    shielded(AssertUnwindSafe(|| {
        match event {
            Event::Key(key) => {
                if key.kind == event::KeyEventKind::Press {
                    app.handle_key(key);
                }
            }
            Event::Mouse(mouse) => {
                let full = Rect::new(0, 0, size.width, size.height);
                let params = ui::LayoutParams::from_app(app);
                let areas = ui::compute_layout(full, &params);
                app.handle_mouse(mouse, &areas, full);
            }
            Event::Paste(text) => app.handle_paste(text),
            // The file is written at once rather than at the next tick, so switching away from
            // the editor leaves the disk in the state the screen was in.
            Event::FocusLost => app.autosave_on_focus_lost(),
            // Nothing to do: the next frame is drawn against the new size, and one is always
            // drawn after an event.
            Event::Resize(_, _) => {}
            _ => {}
        }
        // Where the focus ended up is only knowable once the event has been handled, and an
        // autocollapsing drawer is on screen exactly while it holds the keyboard. Here, after
        // every event, rather than at each of the many places the focus moves: the arrows, the
        // frame cycle, `Esc`, a click on the editor and a menu item are not one code path.
        app.settle_drawer();
    }))
}

/// A terminal whose writes go through a large buffer. See where it is built for why.
///
/// The handle underneath the buffer is a counted one rather than `Stdout` itself. It is the
/// same handle either way — the counting is a relaxed load and a branch when nothing is being
/// measured, which is every session but a profiled one — and having it here is what lets the
/// graphics profile say how many bytes a frame with a picture in it costs the host against one
/// without. That number cannot be recovered anywhere else: by the time a picture has become an
/// escape sequence it is indistinguishable from the rest of the frame.
type BufferedTerminal = ratatui::Terminal<
    ratatui::backend::CrosstermBackend<std::io::BufWriter<graphics_profile::CountingStdout>>,
>;

fn main() -> Result<()> {
    // Flags are checked before the terminal is taken over, so their output stays visible.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return Ok(());
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("clee {} (cleecode)", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|a| a == "--install-font") {
        font_install::install();
        return Ok(());
    }
    if args.iter().any(|a| a == "--install-app") {
        app_install::install();
        return Ok(());
    }
    // The workspace viewer, which CleeCode's own presets start in a terminal window. Not
    // documented as something to type: it is the other end of `clee -w octave`, and it needs a
    // directory only CleeCode knows. Handled here, before the editor is built, because it is a
    // different program that happens to live in the same binary — no alternate screen, no raw
    // mode, no editor.
    if let Some(i) = args.iter().position(|a| a == "--watch-workspace") {
        let dir = match args.get(i + 1) {
            Some(dir) => std::path::PathBuf::from(dir),
            None => wsnap::snapshot_dir(),
        };
        // Ends with Ctrl+C like any other program printing to a terminal, and a broken pipe —
        // the pane closed — is an ending rather than an error.
        if let Err(e) = wsview::watch(&dir)
            && e.kind() != std::io::ErrorKind::BrokenPipe
        {
            eprintln!("clee --watch-workspace: {e}");
        }
        return Ok(());
    }
    // CleeCode as an MCP server, spoken to on stdin and stdout by an agent that spawned it.
    // Handled here for the same reason as the workspace viewer: it is a different program in
    // the same binary — no alternate screen, no raw mode, no editor — and anything printed to
    // stdout by the TUI would be a protocol violation the client could never recover from.
    if args.iter().any(|a| a == "--mcp") {
        mcp::serve_stdio();
        return Ok(());
    }
    // Give the files to the CleeCode already running and say nothing. The third program in this
    // binary, and the one that draws least: it writes a request into a live session's directory
    // and exits before anything has been taken over. The macOS launcher runs it on every double
    // click, so a file opened from Finder goes to the window the user is already in; exit 3 is
    // "nobody is home", and the launcher answers that by starting a real editor instead.
    if let Some(i) = args.iter().position(|a| a == "--reuse") {
        // Everything after it, because Finder hands over a whole selection at once. Arguments
        // that look like flags are left out rather than opened: a file whose name begins with a
        // dash is vanishingly rare next to a flag typed after `--reuse`, and opening a buffer
        // called `--resume` is the worse of the two mistakes.
        let files: Vec<std::path::PathBuf> = args[i + 1..]
            .iter()
            .filter(|a| !a.starts_with('-'))
            .map(std::path::PathBuf::from)
            .collect();
        if files.is_empty() {
            eprintln!("clee --reuse needs at least one file to hand over");
            std::process::exit(2);
        }
        if !mcp::hand_to_running(&files) {
            eprintln!("clee --reuse: no CleeCode is running to take these files");
            std::process::exit(3);
        }
        return Ok(());
    }
    let resume = args.iter().any(|a| a == "--resume");
    let mut open_workspace: Option<String> = None;
    // `-edit` is accepted alongside the usual spellings: it is what the request asked for, and
    // refusing a flag over a missing dash helps nobody.
    let mut edit_file: Option<std::path::PathBuf> = None;
    if let Some(i) = args.iter().position(|a| a == "-e" || a == "--edit" || a == "-edit") {
        match args.get(i + 1) {
            Some(path) => edit_file = Some(std::path::PathBuf::from(path)),
            None => {
                eprintln!("clee -e needs a file to edit");
                return Ok(());
            }
        }
        // A file that is not there yet opens as a buffer to write into — that is the point of
        // naming one. A *folder* that is not there is a refusal, and it is said here, before the
        // screen is taken over: minimal mode would otherwise answer a mistyped path with one
        // line in a status bar, under an empty editor that looked like it had opened the file.
        if let Some(file) = &edit_file
            && !file.exists()
            && let Some(dir) = editor::Editor::missing_dir(file)
        {
            eprintln!("clee -e: no folder {} — create it first", dir.display());
            std::process::exit(2);
        }
    }
    // `clee -w` with no name is a question, not a mistake: list what there is and stop, while
    // the output can still be seen.
    if let Some(i) = args.iter().position(|a| a == "-w" || a == "--workspace") {
        match args.get(i + 1) {
            Some(name) => open_workspace = Some(name.clone()),
            None => {
                let saved = workspace::list();
                if saved.is_empty() {
                    println!(
                        "No saved workspaces of your own yet — save one from the Workspace menu."
                    );
                } else {
                    println!("Saved workspaces:");
                    for ws in &saved {
                        println!("    {:<24} {}", ws.name, ws.root.display());
                    }
                }
                println!("Built in:");
                for name in workspace::BUILT_INS {
                    // A name the user has already saved under is theirs, and saying it is built
                    // in here would be the same silent shadowing this listing exists to expose.
                    let shadowed =
                        saved.iter().any(|w| workspace::slug(&w.name) == workspace::slug(name));
                    let note = if shadowed { "(shadowed by yours, above)" } else { "" };
                    println!("    {name:<24} {note}");
                }
                return Ok(());
            }
        }
    }
    // Read here, next to the flags, rather than from `env::args` down in `run`: the flag values
    // are known here, and a path is only a path once `-w`'s name and `-e`'s file are out of the
    // way.
    let path_arg = positional_path(&args);
    install_panic_hook();
    // Not `ratatui::init()`, which writes to a bare `Stdout` — and Rust's `Stdout` is line
    // buffered, so a payload with no newlines in it leaves in 8 KB pieces. That is exactly
    // right for a TUI's usual traffic of a few changed cells, and exactly wrong for a picture:
    // one image is megabytes of escape sequence, which became thousands of small writes onto a
    // pty and seconds of waiting to see it. A big buffer sends it in a handful of them instead.
    const FRAME_BUFFER: usize = 4 * 1024 * 1024;

    crossterm::terminal::enable_raw_mode()?;
    crossterm::execute!(stdout(), crossterm::terminal::EnterAlternateScreen)?;
    // Before the backend, because the writer it is built over is counted and the counters have
    // to exist before the first byte goes through them. Off unless `CLEE_GRAPHICS_PROFILE` names
    // a file; see `graphics_profile`.
    graphics_profile::init();
    let backend = ratatui::backend::CrosstermBackend::new(std::io::BufWriter::with_capacity(
        FRAME_BUFFER,
        graphics_profile::CountingStdout::new(),
    ));
    let mut terminal = ratatui::Terminal::new(backend)?;
    // Both capability questions go out *before* the mouse is captured, and the order is the
    // whole point. Each writes a query to stdout and then reads stdin for the terminal's reply.
    // With mouse reporting already on, every twitch of the pointer over the window puts an
    // `ESC [ < 35 ; col ; row M` into that same stdin — so a hand resting on the trackpad while
    // CleeCode starts can bury the answer, and the query gives up and reports the terminal
    // cannot do the thing it can do.
    //
    // What that costs is silent and looks like a bug in something else: no graphics protocol
    // means pictures fall back to half-blocks, and a figure drawn in half-blocks keeps its
    // curve and loses every label on it — the title, the axes, the tick numbers — because a
    // pane twenty rows tall is forty pixels of vertical resolution. Reported as "my plots have
    // no titles", which is a fair description of what you see and no help at all in finding
    // this. Asking first costs nothing: neither query needs the mouse.
    //
    // The keyboard one matters for its own reason. Without it Ctrl+Tab arrives as a plain Tab —
    // the two are the same byte, 0x09, in the encoding terminals have used since VT100 — so
    // cycling frames from the keyboard would be impossible to tell from indenting. Ghostty,
    // kitty, WezTerm and foot support this; Terminal.app does not, which is why Ctrl+Alt with
    // the arrows reaches the frames directly and works everywhere.
    //
    // Both have their own timeout, so a silent terminal costs a coarser picture rather than a
    // stall, and neither can happen once frames are being drawn.
    preview::detect_terminal();
    // And, of a host that turned out to draw real pixels, one more: can it be handed a picture
    // by *name* — a shared-memory segment, a file — rather than by value? Asked here and not
    // later for the same reason as the two above, and for one of its own: the answer is only
    // sound while stdin is still ours, before the mouse is reporting into it and before any pane
    // can interleave its output with the reply. It costs one round trip, and on a terminal that
    // cannot do any of it the reply to the device-attributes request that rides along ends the
    // wait — so a "no" is as cheap as a "yes". See `preview::detect_host_abilities`.
    preview::detect_host_abilities();
    // A third question, asked only by those who need the answer: what colour is the terminal's
    // background? It settles `theme = "auto"`, and for anyone who chose a theme by name it would
    // be a hundred and fifty milliseconds spent on a fact nothing reads — so the setting is read
    // first, here, rather than the query being made unconditionally.
    //
    // Reading the settings a second time (`run` loads them again, as does `App::new`) is the
    // least invasive way to know this early: it is a few hundred bytes of TOML parsed once at
    // startup, against threading a loaded copy through `run`, `App::new` and everything that
    // builds an `App` in a test.
    if Settings::load().theme == theme::ThemeChoice::Auto {
        preview::detect_background();
    }
    let enhanced = matches!(crossterm::terminal::supports_keyboard_enhancement(), Ok(true));
    // Focus tracking, so leaving the window can bring the automatic save forward. Terminals that
    // do not implement it simply never send the event; the three-second tick is still there.
    crossterm::execute!(stdout(), EnableMouseCapture, EnableBracketedPaste, EnableFocusChange)?;
    if enhanced {
        let _ = crossterm::execute!(
            stdout(),
            crossterm::event::PushKeyboardEnhancementFlags(
                crossterm::event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
            )
        );
    }
    // Push (save) the terminal's current title, then set our own; tmux/the shell would
    // otherwise leave their own title showing in the window chrome for the whole session.
    let _ = write!(stdout(), "\x1b[22;2t\x1b]0;CleeCode\x07");
    let _ = stdout().flush();
    // Even a panic the loop couldn't shield must not skip the teardown below: leaving the
    // terminal in raw mode on the alternate screen hands the user an unusable shell.
    let result = shielded(|| run(&mut terminal, open_workspace, edit_file, path_arg, resume));
    // Written here rather than at the end of `run`: a session that ended in a panic the shield
    // caught is exactly the one whose numbers are worth having, and the teardown below has not
    // yet begun to write to the terminal on its own account.
    graphics_profile::finish();
    // The segments a pane's video handed the host by name. A terminal that read one has already
    // unlinked it — that is the protocol's own division of labour — so on an ordinary exit this
    // finds nothing to remove; what it is here for is the host that read nothing, which would
    // otherwise leave a few megabytes in the kernel for as long as the machine is up. See
    // `pane_kitty::release_frames`.
    pane_kitty::release_frames();
    let _ = write!(stdout(), "\x1b[23;2t");
    // Popped before anything else is undone: leaving the flags pushed would hand the shell back
    // a terminal that reports keys in a mode it never asked for.
    if enhanced {
        let _ = crossterm::execute!(stdout(), crossterm::event::PopKeyboardEnhancementFlags);
    }
    let _ = crossterm::execute!(
        stdout(),
        DisableBracketedPaste,
        DisableMouseCapture,
        DisableFocusChange
    );
    let _ = crossterm::execute!(stdout(), crossterm::terminal::LeaveAlternateScreen);
    let _ = crossterm::terminal::disable_raw_mode();
    match result {
        Ok(r) => r,
        Err(text) => {
            eprintln!("clee closed after an internal error: {text}");
            Ok(())
        }
    }
}

/// The path typed on the command line, wherever it sits among the flags.
///
/// Not `args[0]`: `clee -w work .` and `clee . -w work` are the same request, and the first
/// spelling is the one that reads naturally — the flag, then where to apply it. Only the values
/// of the two flags that take one are stepped over, so `-e notes.md` is not also read as a
/// project directory; everything beginning with a dash is a flag and none of our business here.
fn positional_path(args: &[String]) -> Option<std::path::PathBuf> {
    let mut is_value = false;
    for a in args {
        if std::mem::take(&mut is_value) {
            continue;
        }
        if matches!(a.as_str(), "-e" | "--edit" | "-edit" | "-w" | "--workspace") {
            is_value = true;
            continue;
        }
        if !a.starts_with('-') {
            return Some(std::path::PathBuf::from(a));
        }
    }
    None
}

/// A saved workspace as it applies in `root`.
///
/// A workspace file pins the project it was saved in, and that is usually the point: `clee -w
/// work` from anywhere is how you get back to it. A directory typed alongside says otherwise —
/// open this set-up *here* — and then the files the workspace remembers belong to a project you
/// are not in. They stay behind, along with the root; the shape comes over: frames, shells and
/// their startup commands, the drawer.
///
/// Paths are compared after resolving symlinks, since the saved root was written that way and the
/// one you typed may not be — `.` least of all.
fn rerooted(mut ws: workspace::Workspace, root: &std::path::Path) -> workspace::Workspace {
    let real = |p: &std::path::Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.into());
    let here = real(root);
    if real(&ws.root) == here {
        return ws;
    }
    ws.root = root.to_path_buf();
    ws.open_files.retain(|p| real(p).starts_with(&here));
    ws.active_file = ws.active_file.filter(|p| real(p).starts_with(&here));
    // The same question the files answer: a debuggee is a path in the old project.
    ws.debuggee = ws.debuggee.filter(|p| real(p).starts_with(&here));
    ws
}

fn run(
    terminal: &mut BufferedTerminal,
    open_workspace: Option<String>,
    edit_file: Option<std::path::PathBuf>,
    path_arg: Option<std::path::PathBuf>,
    resume: bool,
) -> Result<()> {
    let size = terminal.size()?;
    let cwd = std::env::current_dir()?;
    let arg = path_arg;
    let arg_is_dir = arg.as_ref().map(|p| p.is_dir()).unwrap_or(false);

    // Resume the last workspace (project folder + open tabs) when launched with no
    // explicit argument; an argument always takes precedence and starts fresh. A directory
    // argument becomes the project root; a file argument is opened within the current dir.
    let saved = Settings::load();
    // `-w name` is an explicit request, so it beats the resume. A directory typed alongside it
    // is more explicit still and wins over the root the workspace file pins — see `rerooted`.
    // Falling back to the resume when the name is unknown would silently open the wrong thing,
    // so a bad name simply opens nothing and says so once the UI is up.
    // Looked up on disk whatever the name is, built-ins included: a file of the user's own wins,
    // and the built-in answers only when there is no file. A built-in is documented and can be
    // had again; a workspace somebody saved cannot. Built-ins are not files anyway, so the one
    // that answers here is put together further down, once the app knows the window it is
    // opening in — a preset shapes itself around that.
    let named = open_workspace.as_deref().map(|n| (n.to_string(), workspace::load(n)));
    let resumed = match &named {
        Some((_, found)) => found.clone(),
        // A bare `clee` never reopens a named workspace. Opening one is a decision — `-w`, or
        // picking it from the menu — and having yesterday's `claude` shell start itself because
        // it happened to be the last one used is a surprise, not a convenience. What does carry
        // over is the layout, which lives in the settings and is restored either way, so you get
        // the default workspace with at most the shape you left the window in.
        None => None,
    };
    let root = match &arg {
        _ if edit_file.is_some() => edit_file
            .as_ref()
            .and_then(|f| f.parent().map(|p| p.to_path_buf()))
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| cwd.clone()),
        // A directory you typed is the project, whatever else is on the line. It comes before the
        // workspace arm on purpose: `clee -w work .` says open that set-up *here*, and a
        // workspace that dragged its saved root along would land you in yesterday's project with
        // the directory you were standing in ignored. `.` is how you say it, and it works in any
        // position — `clee . -w work` too.
        Some(p) if p.is_dir() => p.clone(),
        _ if resumed.is_some() && named.is_some() => resumed
            .as_ref()
            .map(|w| w.root.clone())
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| cwd.clone()),
        Some(_) => cwd.clone(),
        // Started from the Dock, where there is no directory you were standing in: the last
        // project is the only sensible answer, and it makes the restore below match.
        None if resume => {
            saved.last_root.clone().filter(|p| p.is_dir()).unwrap_or_else(|| cwd.clone())
        }
        // Where you are. A shell command that ignores the directory it was typed in is a
        // surprise every time it happens in a folder that is not the one you left — and the
        // session you *did* leave is still restored, below, whenever you come back to it.
        None => cwd.clone(),
    };

    // Resolved once, here, before anything is built on it. A root typed as `.` or `./` — or as any
    // relative name, `clee src` — is the right folder with a spelling that cannot name what is
    // above it: `Path::new(".").parent()` is the empty path, so the drawer showed its ".." row,
    // walked into nothing and left the tree blank, the project apparently sealed inside the folder
    // it was opened in. Everything downstream reads this one value — the tree's parent, git, the
    // project settings, the root a workspace writes down — so the fix belongs where the answer is
    // settled and not at each of them. `canonicalize` rather than `absolute`: every arm above
    // yields a directory that exists, and the saved roots this is later compared against were
    // written resolved the same way.
    let root = std::fs::canonicalize(&root).unwrap_or(root);

    let mut app = App::new(root, size.height, size.width)?;

    // Launched with an explicit file/folder: skip the splash and go straight to work. A named
    // workspace keeps it, since the splash is where its name is announced.
    if arg.is_some() && named.is_none() {
        app.show_splash = false;
    }

    // Minimal mode: the editor on one file and nothing else. Frames are hidden rather than
    // removed — the rest of the app assumes a terminal exists, and one that is never drawn costs
    // nothing to keep. The splash goes too: this is meant to feel like `micro`, and a title card
    // is not what you want when you opened a file to change one line.
    if let Some(path) = &edit_file {
        // Set before the three below, and that order is the point: hiding the frames *is* writing
        // to the settings, and from here on nothing in this session may reach the file. The exit
        // path already knew to skip it; the fifteen writes that happen mid-session — a theme
        // picked, a row changed in the settings modal, a run command typed — did not, and any one
        // of them saved the stripped layout over the real one. The next plain `clee`, or the
        // launcher in the Dock, then came up with no sidebar, no terminals and no menu bar.
        app.settings.ephemeral = true;
        app.settings.show_sidebar = false;
        app.settings.show_terminal = false;
        app.settings.show_menubar = false;
        app.show_splash = false;
        app.focus = app::Focus::Editor;
        app.open_file_in_tab(path.clone());
    }

    // A name given on the command line settles what to open, so the argument and resume paths
    // below are skipped entirely — `clee -w work` should not also try to open "-w" as a file.
    let opened_by_name = edit_file.is_some()
        || match named {
            Some((name, found)) => {
                match found {
                    Some(ws) => {
                        // `app.root` is already the answer the match above settled — the workspace's
                        // own root, or the directory typed next to `-w`. Handing the workspace over
                        // as it came would undo that: `apply_workspace` sets the root from the file.
                        let here = app.root.clone();
                        app.apply_workspace(rerooted(ws, &here));
                        if let Some(built_in) = workspace::built_in_named(&name) {
                            app.status_message =
                                i18n::msg_workspace_shadows(app.settings.lang, built_in);
                        }
                    }
                    None => match workspace::built_in(&name, &app.workspace_shape()) {
                        Some(ws) => app.apply_workspace(ws),
                        // Unknown, but not necessarily meaningless: the four agent presets used to
                        // live here, and `clee -w claude` was a published command before the drawer
                        // replaced it. Someone still typing it deserves the retirement said out loud
                        // rather than the generic "no such workspace" — every other unknown name gets
                        // that one.
                        None => {
                            app.status_message = match session::Agent::of_program(&name) {
                                Some(agent) => i18n::msg_agent_preset_retired(
                                    app.settings.lang,
                                    agent.workspace_name(),
                                ),
                                None => i18n::msg_workspace_unknown(app.settings.lang, &name),
                            }
                        }
                    },
                }
                true
            }
            None => false,
        };

    // A file typed next to `-w` is still a file to open: the workspace decided the shape and the
    // project, and the argument is what you want in front of you inside it. Not in minimal mode,
    // where `-e` has already opened the one file the session is about.
    if opened_by_name && edit_file.is_none() && !arg_is_dir {
        if let Some(path) = arg.clone() {
            app.open_file_in_tab(path);
        }
    }

    if !opened_by_name {
        match arg {
            Some(path) if !arg_is_dir => app.open_file_in_tab(path),
            Some(_) => {} // directory: already the root, nothing to open
            None => match resumed {
                Some(ws) => app.apply_workspace(ws),
                None => {
                    // The files come back only where they belong. Reopening the last session's
                    // buffers in a different project would put somebody else's files in front of
                    // you, named after a folder you are not in.
                    // Compared after resolving symlinks, since the remembered path was written
                    // that way and the one you typed may not be.
                    let real =
                        |p: &std::path::Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.into());
                    let same_project = saved
                        .last_root
                        .as_deref()
                        .is_some_and(|last| real(last) == real(&app.root));
                    for path in saved.last_open_files.iter().filter(|_| same_project) {
                        if path.exists() {
                            app.open_file_in_tab(path.clone());
                        }
                    }
                    if let Some(active_path) = &saved.last_active_file {
                        if let Some(idx) = app
                            .editors
                            .iter()
                            .position(|e| e.path.as_deref() == Some(active_path.as_path()))
                        {
                            app.active_editor = idx;
                        }
                    }
                }
            },
        }
    }

    // What the last session was in the middle of, offered back.
    //
    // Here, once, and after every route above has finished putting tabs on screen — because the
    // two routes bypass each other. A resume reopens `last_open_files` inside the `else` of the
    // `match`; a named workspace never reaches that code at all. Hooking either one would leave
    // the offer missing from exactly half of the ways CleeCode starts, and the half it was
    // missing from would be nobody's fault and nobody's bug report.
    //
    // Not in minimal mode. `clee -e` is one file with everything else switched off, and a chooser
    // opening over it unasked is everything else.
    if edit_file.is_none() {
        app.offer_recovery();
    }

    let mut last_external_check = Instant::now();
    // Consecutive frames that failed to draw. One is a hiccup worth reporting and carrying on
    // from; a run of them means the screen can't be painted at all, and something has to give.
    let mut failed_draws = 0u8;

    // When the last frame went up. A frame is owed at least this often whatever else happens:
    // several things on screen are drawn from the clock rather than from state — a scrollbar that
    // fades out after a couple of seconds, a pane revealed once its shell has been quiet for a
    // moment — and none of them can raise a flag when their moment arrives. A second late is
    // imperceptible on all of them; never is not.
    const REDRAW_AT_LEAST: Duration = Duration::from_secs(1);
    // Everything is still settling in the first moments: shells are starting, the splash is up,
    // the workspace is being applied. Cheaper to draw through it than to reason about it.
    const ALWAYS_DRAW_FOR: Duration = Duration::from_secs(3);
    // How many queued events are handled before the screen is brought up to date regardless. A
    // mouse drag arrives as hundreds of moves and each one used to buy a full layout and repaint,
    // which is how dragging a seam fell behind the mouse. Bounded so that a program flooding the
    // input can still not stop the frame from being drawn.
    const DRAIN_LIMIT: usize = 200;
    let started = Instant::now();
    let mut last_draw = Instant::now();

    /// How long a frame is worth waiting for a keystroke that may not come.
    ///
    /// Thirty frames a second, which is the pace an idle editor comes round at.
    const FRAME: Duration = Duration::from_millis(33);
    /// How long the wait is willing to go without looking at the panes.
    ///
    /// The whole frame used to be spent in one `poll`, and that is what made a film in a pane
    /// judder. A player hands over a frame at some arbitrary moment inside those thirty-three
    /// milliseconds and then the screen sits there until they are up, so a thirty-frame stream
    /// arrived on screen eighteen times a second and at uneven intervals — which is worse to
    /// watch than eighteen even ones. Looking every two milliseconds instead costs a handful of
    /// syscalls in a second of doing nothing and hands a frame on within two milliseconds of it
    /// existing.
    const GLANCE: Duration = Duration::from_millis(2);

    /// Waits out a frame, and answers whether there is input to read.
    ///
    /// Returns early — with nothing to read — the moment a pane has put something on its screen,
    /// because that is a frame owed just as much as a keystroke is.
    fn wait_for_something(app: &App) -> std::io::Result<bool> {
        let until = Instant::now() + FRAME;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(false);
            }
            if event::poll(left.min(GLANCE))? {
                return Ok(true);
            }
            if app.terminal_output_arrived() {
                return Ok(false);
            }
        }
    }

    loop {
        let owed = app.take_redraw()
            || started.elapsed() < ALWAYS_DRAW_FOR
            || last_draw.elapsed() >= REDRAW_AT_LEAST;
        match shielded(AssertUnwindSafe(|| {
            if !owed {
                return Ok(());
            }
            last_draw = Instant::now();
            draw_synchronised(terminal, &mut app)
        })) {
            Ok(drawn) => {
                drawn?;
                failed_draws = 0;
            }
            Err(text) => {
                failed_draws += 1;
                // The frame that was owed never went up, and the complaint about it has to. Both
                // are reasons to come straight back rather than to wait for the next second.
                app.mark_dirty();
                // Drawing is dominated by the terminal panes, so a pane is the likely culprit,
                // and a broken terminal should cost you that terminal and nothing else. Each
                // step here gives up strictly less than closing the editor did: the pane, then
                // the panel it lives in (`close_terminal` refuses to remove the last window, and
                // the editor is still worth having without it), and only then the session.
                if failed_draws >= 3 {
                    failed_draws = 0;
                    // The drawer goes first, before any of the editor's own panes. It is the
                    // cheapest thing on screen to lose: everything else here is work in
                    // progress, while the drawer is summonable again with one keystroke — and
                    // it is a whole extra frame with a pty behind it, so it is also a plausible
                    // culprit.
                    if app.drawer.is_some() {
                        app.drawer = None;
                    } else if app.terminals.len() > 1 {
                        let idx = app.active_terminal.min(app.terminals.len() - 1);
                        app.close_terminal(idx);
                    } else if app.settings.show_terminal {
                        app.settings.show_terminal = false;
                    } else {
                        // Nothing terminal-shaped left to blame. Breaking out still runs the
                        // teardown below, so the session is saved and the screen restored —
                        // which is exactly what dying on a panic never did.
                        app.status_message = format!("Internal error, closing: {text}");
                        break;
                    }
                }
                app.status_message = i18n::msg_internal_error(app.settings.lang, &text);
            }
        }

        if wait_for_something(&app)? {
            // Everything already queued is handled before the screen is touched. The events in a
            // burst nearly always describe one gesture — a drag, a wheel spun, a paste arriving
            // as keystrokes — and only where it ended is worth drawing.
            let mut handled = 0usize;
            loop {
                let event = event::read()?;
                if let Err(text) = apply_event(&mut app, event, terminal.size()?) {
                    app.status_message = i18n::msg_internal_error(app.settings.lang, &text);
                }
                // Anything the user did can change the screen, resizes included, and working out
                // what exactly would cost more than the frame it saves.
                app.mark_dirty();
                handled += 1;
                if handled >= DRAIN_LIMIT || !event::poll(Duration::ZERO)? {
                    break;
                }
            }
        }

        let polled = shielded(AssertUnwindSafe(|| {
            if last_external_check.elapsed() >= Duration::from_millis(700) {
                app.poll_external_changes();
                last_external_check = Instant::now();
            }
            app.poll_splash();
            app.poll_turtle();
            app.poll_background_messages();
            app.poll_update();
            app.poll_previews();
            app.refresh_rendered_previews();
            app.poll_terminal_exits();
            app.poll_graphics_notes();
            app.poll_git_status();
            app.poll_shell_cwd();
            app.poll_search();
            app.poll_git_panel();
            app.poll_lsp();
            app.poll_figures();
            app.poll_animations();
            // After the draw above, which is the only thing that knows how big a pane is now: a
            // picture whose pane changed under it is re-fitted to the one it is actually in.
            app.refit_previews();
            app.poll_run_watch();
            app.poll_inspector();
            app.poll_autosave();
            app.poll_file_autosave();
            app.poll_mcp();
            // Beside the other two clients that speak over a pipe, and after them for no reason
            // beyond the order they were written in: a debug adapter that said nothing this frame
            // costs one empty channel read.
            app.poll_debug();
            app.poll_terminal_output();
        }));
        if let Err(text) = polled {
            app.status_message = i18n::msg_internal_error(app.settings.lang, &text);
        }

        if app.should_quit {
            break;
        }
    }

    // This session's untitled buffers stop being anybody's business the moment it ends on
    // purpose. They are offered back on the strength of their pid no longer being alive, and
    // after a clean exit that is true of this one too — so without this, every ordinary quit
    // would leave an `[untitled]` row waiting at the next start. Named copies are left: a buffer
    // whose changes were discarded at the quit prompt still has a file to compare against, and
    // the offer for it costs one Esc against the alternative of throwing the work away twice.
    //
    // Before the minimal-mode return below, because `clee -e` exits cleanly too.
    recovery::sweep_own_unnamed();

    // Minimal mode leaves no trace: not the hidden frames, not the file, not the project. It is
    // a one-off edit, and coming back to a CleeCode with everything switched off — because of a
    // `clee -e` last Tuesday — would be the opposite of what it is for.
    if edit_file.is_some() {
        return Ok(());
    }

    // Canonicalize before saving: a path opened via a relative CLI argument would
    // otherwise be stored as typed, and re-resolve against whatever the *next* launch's
    // cwd happens to be rather than the file it actually pointed to.
    let canonical = |p: std::path::PathBuf| std::fs::canonicalize(&p).unwrap_or(p);
    app.settings.last_root = Some(canonical(app.root.clone()));
    app.settings.last_open_files =
        app.editors.iter().filter_map(|e| e.path.clone()).map(canonical).collect();
    app.settings.last_active_file =
        app.editors.get(app.active_editor).and_then(|e| e.path.clone()).map(canonical);
    // The workspace in use is written back as it stands, so a terminal renamed or a seam
    // nudged during the session is still there next time it is opened. The built-in is the
    // exception and is never written: it is the layout you go back to, so it has to stay put.
    if let Some(name) = app.active_workspace.clone() {
        if !workspace::is_built_in(&name) {
            let _ = workspace::save(&app.capture_workspace(name));
        }
    }
    app.settings.last_workspace = app.active_workspace.clone();
    app.settings.save();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The property the whole safety net rests on: a panic in one step is reported back rather
    /// than unwinding out of the process. Without it, any bug anywhere took the editor and every
    /// shell running in it down at once.
    ///
    /// The default hook prints the caught panic to stderr while this runs — that is the test
    /// working, not failing.
    #[test]
    fn a_panic_is_contained_and_the_caller_carries_on() {
        assert_eq!(shielded(|| 2 + 2), Ok(4));

        let caught = shielded(|| panic!("terminal fell over"));
        assert!(caught.is_err(), "a panic must come back as an error, not end the process");

        // The step after a caught panic still runs: this is what "the session survives" means.
        assert_eq!(shielded(|| "still here"), Ok("still here"));
    }

    fn argv(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_string).collect()
    }

    /// The whole point of reading the path separately from the flags: `clee -w work .` is a
    /// sentence, and the directory in it is the directory — not the workspace's name, and not
    /// something only `args[0]` is allowed to be.
    #[test]
    fn the_path_is_found_wherever_it_sits_among_the_flags() {
        assert_eq!(positional_path(&argv("-w work .")), Some(".".into()));
        assert_eq!(positional_path(&argv(". -w work")), Some(".".into()));
        assert_eq!(positional_path(&argv("src/main.rs")), Some("src/main.rs".into()));
        assert_eq!(positional_path(&argv("--resume")), None);
        // `-w`'s name and `-e`'s file are values, not paths: reading either as a project
        // directory is how `clee -w work` used to open a folder called "work".
        assert_eq!(positional_path(&argv("-w work")), None);
        assert_eq!(positional_path(&argv("-e notes.md")), None);
        assert_eq!(positional_path(&argv("-e notes.md .")), Some(".".into()));
    }

    /// A workspace applied somewhere else brings its shape and leaves the old project's files
    /// behind — they are not in the folder you asked for, and opening them would put somebody
    /// else's work in front of you under this project's name.
    #[test]
    fn a_workspace_opened_elsewhere_keeps_the_shape_and_drops_the_files() {
        let dir = std::env::temp_dir();
        let ws = workspace::Workspace {
            root: std::path::PathBuf::from("/nowhere/old-project"),
            open_files: vec!["/nowhere/old-project/a.rs".into()],
            active_file: Some("/nowhere/old-project/a.rs".into()),
            debuggee: Some("/nowhere/old-project/target/app".into()),
            ..workspace::built_in(
                "octave",
                &workspace::Shape {
                    root: std::path::PathBuf::from("/nowhere/old-project"),
                    cols: 120,
                    python: "python3".into(),
                    workspace_view: None,
                },
            )
            .expect("built-in")
        };
        let terminals = ws.terminals.clone();

        let moved = rerooted(ws.clone(), &dir);
        assert_eq!(moved.root, dir);
        assert!(moved.open_files.is_empty(), "the old project's files stay behind");
        assert_eq!(moved.active_file, None);
        assert_eq!(moved.debuggee, None);
        assert_eq!(moved.terminals, terminals, "the shells come over");
        assert_eq!(moved.layout, ws.layout);

        // Same root, nothing to move: the files are the ones that belong here.
        let home = rerooted(ws.clone(), &ws.root);
        assert_eq!(home.open_files, ws.open_files);
        assert_eq!(home.active_file, ws.active_file);
    }

    /// `shielded` reads what the hook recorded; with no hook installed there is nothing to read,
    /// and it must still describe the failure rather than panicking on an empty slot.
    #[test]
    fn a_panic_with_nothing_recorded_still_describes_itself() {
        *LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let caught: Result<u8, String> = shielded(|| panic!("boom"));
        let Err(text) = caught else { panic!("must be caught") };
        assert!(!text.is_empty());
    }
}
