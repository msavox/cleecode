use crate::i18n::{self, Key, Lang};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    ToggleSidebar,
    /// Show or hide the sidebar's shell half.
    ToggleShellPane,
    /// Ask GitHub, now, because somebody asked. See `update::spawn_check_now`.
    CheckForUpdates,
    /// Point the project's tree at the folder the shell half has selected, without moving the
    /// root. See `App::show_shell_selection_in_tree`.
    ShowInTree,
    /// Open that folder as the project instead, which is a different act with different
    /// consequences and so has a verb of its own.
    OpenAsProject,
    ToggleTerminal,
    ToggleDrawer,
    NewAgentTab,
    NewTerminalTab,
    CloseTerminalTab,
    RenameTerminal,
    ToggleMenuBar,
    OpenMenuBar,
    ColumnSelection,
    ConvertLineEndings,
    OpenSettings,
    EditKeybindings,
    SaveAll,
    /// Whether dirty named buffers go to disk on their own. The File menu's own switch, with an
    /// On/Off readout beside it like the other toggles here.
    ToggleAutoSave,
    NewTerminal,
    CloseTerminal,
    Save,
    SaveAs,
    RunTarget,
    Quit,
    ShowAbout,
    SupportKofi,
    Copy,
    Cut,
    Paste,
    SelectAll,
    Indent,
    Outdent,
    ToggleFold,
    CloseFile,
    NextTab,
    PrevTab,
    NextTerminal,
    PrevTerminal,
    LayoutClassic,
    LayoutWide,
    LayoutTriple,
    ToggleTerminalSide,
    ToggleResizeMode,
    RunFile,
    RunSelection,
    SendToAgent,
    ToggleBreakpoint,
    DebugStart,
    DebugStop,
    DebugPause,
    DebugContinue,
    DebugStepOver,
    DebugStepIn,
    DebugStepOut,
    DebugPanel,
    ShowWorkspacePanel,
    InspectVariable,
    ToggleSplitView,
    ToggleHiddenFiles,
    ToggleTransparentBackground,
    ShowThemes,
    TogglePlotsInTabs,
    Undo,
    Redo,
    ToggleComment,
    DuplicateLine,
    MoveLineUp,
    MoveLineDown,
    Find,
    GotoLine,
    SearchProject,
    ReplaceProject,
    ToggleGitPanel,
    GitStatus,
    GitChanges,
    GitHistory,
    GitBranches,
    GitStashes,
    GitFetch,
    GitPull,
    GitPush,
    GitStageFile,
    GitUnstageFile,
    GitDiscardFile,
    GitFileDiff,
    GitCommit,
    GoToDefinition,
    JumpBack,
    FindReferences,
    DocumentSymbols,
    RenameSymbol,
    FormatDocument,
    CodeActions,
    ExpandSelection,
    ShrinkSelection,
    ShowDiagnostics,
    NewFile,
    NewFolder,
    OpenOutside,
    CommandPalette,
    OpenFilePicker,
    Rename,
    Delete,
    NextTerminalTab,
    PrevTerminalTab,
    SaveWorkspace,
    OpenWorkspace,
    DeleteWorkspace,
    ShowManual,
    ShowExtras,
    FocusFileTree,
    FocusEditor,
    FocusTerminal,
    // The eleven markdown formatting actions, and the switch that hides the bar they also sit on.
    MdBold,
    MdItalic,
    MdStrike,
    MdCode,
    MdHeading,
    MdBullet,
    MdNumbered,
    MdTask,
    MdLink,
    MdQuote,
    MdFence,
    ToggleWordWrap,
    ToggleMdToolbar,
    ToggleFollowAgentEdits,
}

impl MenuAction {
    /// Every action the app can perform. The palette is built from the menus, and
    /// `every_action_is_reachable` checks this list against it — so an action that exists but
    /// sits in no menu (as `RenameTerminal` once did, reachable only by right-click) fails the
    /// test instead of quietly being mouse-only.
    #[allow(dead_code, reason = "the checklist the reachability tests are written against")]
    pub const ALL: &'static [MenuAction] = &[
        MenuAction::ToggleSidebar,
        MenuAction::ToggleShellPane,
        MenuAction::CheckForUpdates,
        MenuAction::ShowInTree,
        MenuAction::OpenAsProject,
        MenuAction::ToggleTerminal,
        MenuAction::ToggleDrawer,
        MenuAction::NewAgentTab,
        MenuAction::NewTerminalTab,
        MenuAction::CloseTerminalTab,
        MenuAction::RenameTerminal,
        MenuAction::ToggleMenuBar,
        MenuAction::OpenMenuBar,
        MenuAction::ColumnSelection,
        MenuAction::ConvertLineEndings,
        MenuAction::OpenSettings,
        MenuAction::EditKeybindings,
        MenuAction::SaveAll,
        MenuAction::ToggleAutoSave,
        MenuAction::NewTerminal,
        MenuAction::CloseTerminal,
        MenuAction::Save,
        MenuAction::SaveAs,
        MenuAction::RunTarget,
        MenuAction::Quit,
        MenuAction::ShowAbout,
        MenuAction::SupportKofi,
        MenuAction::Copy,
        MenuAction::Cut,
        MenuAction::Paste,
        MenuAction::SelectAll,
        MenuAction::Indent,
        MenuAction::Outdent,
        MenuAction::ToggleFold,
        MenuAction::CloseFile,
        MenuAction::NextTab,
        MenuAction::PrevTab,
        MenuAction::NextTerminal,
        MenuAction::PrevTerminal,
        MenuAction::LayoutClassic,
        MenuAction::LayoutWide,
        MenuAction::LayoutTriple,
        MenuAction::ToggleTerminalSide,
        MenuAction::ToggleResizeMode,
        MenuAction::RunFile,
        MenuAction::RunSelection,
        MenuAction::SendToAgent,
        MenuAction::ToggleBreakpoint,
        MenuAction::DebugStart,
        MenuAction::DebugStop,
        MenuAction::DebugPause,
        MenuAction::DebugContinue,
        MenuAction::DebugStepOver,
        MenuAction::DebugStepIn,
        MenuAction::DebugStepOut,
        MenuAction::DebugPanel,
        MenuAction::ShowWorkspacePanel,
        MenuAction::InspectVariable,
        MenuAction::ToggleSplitView,
        MenuAction::ToggleHiddenFiles,
        MenuAction::ToggleTransparentBackground,
        MenuAction::ShowThemes,
        MenuAction::TogglePlotsInTabs,
        MenuAction::Undo,
        MenuAction::Redo,
        MenuAction::ToggleComment,
        MenuAction::DuplicateLine,
        MenuAction::MoveLineUp,
        MenuAction::MoveLineDown,
        MenuAction::Find,
        MenuAction::GotoLine,
        MenuAction::SearchProject,
        MenuAction::ReplaceProject,
        MenuAction::ToggleGitPanel,
        MenuAction::GitStatus,
        MenuAction::GitChanges,
        MenuAction::GitHistory,
        MenuAction::GitBranches,
        MenuAction::GitStashes,
        MenuAction::GitFetch,
        MenuAction::GitPull,
        MenuAction::GitPush,
        MenuAction::GitStageFile,
        MenuAction::GitUnstageFile,
        MenuAction::GitDiscardFile,
        MenuAction::GitFileDiff,
        MenuAction::GitCommit,
        MenuAction::GoToDefinition,
        MenuAction::JumpBack,
        MenuAction::FindReferences,
        MenuAction::DocumentSymbols,
        MenuAction::RenameSymbol,
        MenuAction::FormatDocument,
        MenuAction::CodeActions,
        MenuAction::ExpandSelection,
        MenuAction::ShrinkSelection,
        MenuAction::ShowDiagnostics,
        MenuAction::NewFile,
        MenuAction::NewFolder,
        MenuAction::OpenOutside,
        MenuAction::CommandPalette,
        MenuAction::OpenFilePicker,
        MenuAction::Rename,
        MenuAction::Delete,
        MenuAction::NextTerminalTab,
        MenuAction::PrevTerminalTab,
        MenuAction::SaveWorkspace,
        MenuAction::OpenWorkspace,
        MenuAction::DeleteWorkspace,
        MenuAction::ShowManual,
        MenuAction::ShowExtras,
        MenuAction::FocusFileTree,
        MenuAction::FocusEditor,
        MenuAction::FocusTerminal,
        MenuAction::MdBold,
        MenuAction::MdItalic,
        MenuAction::MdStrike,
        MenuAction::MdCode,
        MenuAction::MdHeading,
        MenuAction::MdBullet,
        MenuAction::MdNumbered,
        MenuAction::MdTask,
        MenuAction::MdLink,
        MenuAction::MdQuote,
        MenuAction::MdFence,
        MenuAction::ToggleWordWrap,
        MenuAction::ToggleMdToolbar,
        MenuAction::ToggleFollowAgentEdits,
    ];
}

pub struct MenuItemDef {
    pub label_key: Key,
    pub action: MenuAction,
    /// Keyboard shortcut hint shown right-aligned in the dropdown, if any.
    /// Key names, not human language, so this is never translated.
    pub shortcut: Option<&'static str>,
    /// When true, a separator rule is drawn above this item, opening a new
    /// visual group. Purely cosmetic: the item stays selectable and keyboard
    /// navigation is unaffected.
    pub new_group: bool,
    /// A caption over the group below it rather than something to pick.
    ///
    /// A rule alone says "these are apart from those", which is enough when the reader can see
    /// what they have in common. Four items that run git and four that do not look alike — they
    /// are all short sentences about the file you right-clicked — so the group is named. Not
    /// selectable, has no shortcut, and never reaches the command palette: there is nothing for
    /// it to do.
    pub header: bool,
}

pub struct MenuDef {
    pub title_key: Key,
    pub items: Vec<MenuItemDef>,
}

/// The parts of the app's state that a menu item reads out on its own right-hand side.
///
/// A menu that only names what an item *does* is fine for "Save" and silent for a switch: "Plots:
/// tabs or windows" was reachable, said what it was about, and left the one question anybody
/// opens it with — which of the two is it right now — unanswered until they flipped it and read
/// the status line.
#[derive(Clone, Copy)]
pub struct MenuStates {
    /// Where a session started now would put its figures. The *effective* destination, not the
    /// setting: on a machine with no screen the setting may say windows while every plot still
    /// arrives as a tab, and the menu would then be reading out a preference nobody is honouring.
    pub plots_in_tabs: bool,
    /// Whether the markdown formatting bar is wanted. The setting, not whether one is on screen
    /// this instant: over a Rust file there is no bar either way, and the menu is answering "is
    /// it switched on", which is the question you turn it off with.
    pub md_toolbar: bool,
    /// Whether long lines are folded onto the next row of the screen.
    pub word_wrap: bool,
    /// Whether dirty named buffers are written every few seconds without being asked.
    pub auto_save: bool,
    /// Whether files touched from outside open themselves beside your work. The setting, again:
    /// outside a repository it is on and does nothing, and the status line is where that is
    /// said — a menu that read "off" there would be answering a different question.
    pub follow_agent_edits: bool,
    /// Whether the agent drawer has a column right now. Not whether an agent is running in it:
    /// the row switches the *column*, and a drawer whose agent has exited is still open, showing
    /// the list of four.
    pub drawer_open: bool,
}

/// What `action` says about its state, in the column the shortcuts live in. `None` for the
/// items that do something once rather than hold a setting, which is almost all of them.
pub fn item_value(lang: Lang, action: MenuAction, states: MenuStates) -> Option<&'static str> {
    match action {
        MenuAction::TogglePlotsInTabs => Some(i18n::t(
            lang,
            if states.plots_in_tabs { Key::MenuValuePlotsTabs } else { Key::MenuValuePlotsWindows },
        )),
        MenuAction::ToggleMdToolbar => {
            Some(i18n::t(lang, if states.md_toolbar { Key::On } else { Key::Off }))
        }
        MenuAction::ToggleWordWrap => {
            Some(i18n::t(lang, if states.word_wrap { Key::On } else { Key::Off }))
        }
        MenuAction::ToggleAutoSave => {
            Some(i18n::t(lang, if states.auto_save { Key::On } else { Key::Off }))
        }
        MenuAction::ToggleFollowAgentEdits => {
            Some(i18n::t(lang, if states.follow_agent_edits { Key::On } else { Key::Off }))
        }
        MenuAction::ToggleDrawer => {
            Some(i18n::t(lang, if states.drawer_open { Key::On } else { Key::Off }))
        }
        _ => None,
    }
}

/// How wide that column has to be for `action`, whatever the state happens to be.
///
/// The widest of the values it can take, so the dropdown is the same size before and after a
/// toggle: a menu that changed width under the cursor would move every other item's shortcut
/// sideways at the moment of pressing Enter.
///
/// Every combination of states is tried rather than one field at a time: an item reads out one
/// of them, but which one is `item_value`'s business, and a loop over a single field would stop
/// measuring the moment a second switch was added — as one was.
pub fn item_value_width(lang: Lang, action: MenuAction) -> usize {
    [true, false]
        .into_iter()
        .flat_map(|plots_in_tabs| {
            [true, false].into_iter().flat_map(move |md_toolbar| {
                [true, false].into_iter().flat_map(move |word_wrap| {
                    [true, false].into_iter().flat_map(move |follow_agent_edits| {
                        [true, false].into_iter().flat_map(move |drawer_open| {
                            [true, false].into_iter().map(move |auto_save| MenuStates {
                                plots_in_tabs,
                                md_toolbar,
                                word_wrap,
                                follow_agent_edits,
                                drawer_open,
                                auto_save,
                            })
                        })
                    })
                })
            })
        })
        .filter_map(|states| item_value(lang, action, states))
        .map(|value| value.chars().count())
        .max()
        .unwrap_or(0)
}

fn item(label_key: Key, action: MenuAction, shortcut: Option<&'static str>) -> MenuItemDef {
    MenuItemDef { label_key, action, shortcut, new_group: false, header: false }
}

/// A caption over the group it opens. Carries an action because every item does, and never runs
/// it: everything that can pick an item checks [`MenuItemDef::header`] first.
fn header(label_key: Key, action: MenuAction) -> MenuItemDef {
    MenuItemDef { label_key, action, shortcut: None, new_group: true, header: true }
}

/// Like `item`, but marks the start of a new group so a separator rule is drawn above it.
fn group(label_key: Key, action: MenuAction, shortcut: Option<&'static str>) -> MenuItemDef {
    MenuItemDef { label_key, action, shortcut, new_group: true, header: false }
}

pub fn menu_defs() -> Vec<MenuDef> {
    vec![
        MenuDef {
            title_key: Key::MenuCleeCode,
            items: vec![
                item(Key::ItemCommandPalette, MenuAction::CommandPalette, Some("Ctrl+P")),
                item(Key::ItemOpenSettings, MenuAction::OpenSettings, Some("Ctrl+Shift+O")),
                // Beside the settings panel because it is the other half of the same file, and
                // without a chord of its own on purpose: this is the entry you use once, to
                // find out that the chords are editable and what they are called.
                item(Key::ItemKeybindings, MenuAction::EditKeybindings, None),
                // The door to a check that otherwise only ever happens on its own: six seconds
                // after startup, once a day, once per version, never on a build from source. All
                // of that is there so a notice cannot nag — and it leaves nowhere to ask. This
                // is the asking, and unlike the quiet one it always answers.
                group(Key::ItemCheckForUpdates, MenuAction::CheckForUpdates, None),
                group(Key::ItemQuit, MenuAction::Quit, Some("Ctrl+Q")),
            ],
        },
        MenuDef {
            title_key: Key::MenuFile,
            items: vec![
                item(Key::ItemOpenFilePicker, MenuAction::OpenFilePicker, Some("Ctrl+O")),
                item(Key::ItemNewFile, MenuAction::NewFile, Some("n")),
                item(Key::ItemNewFolder, MenuAction::NewFolder, Some("N")),
                // Act on the file tree's selection, hence the tree-scoped key hints.
                item(Key::ItemRename, MenuAction::Rename, Some("e")),
                item(Key::ItemDelete, MenuAction::Delete, Some("Del")),
                group(Key::ItemSave, MenuAction::Save, Some("Ctrl+S")),
                item(Key::ItemSaveAs, MenuAction::SaveAs, None),
                item(Key::ItemSaveAll, MenuAction::SaveAll, Some("Ctrl+Shift+S")),
                // Next to the save commands rather than under View: this is a switch on *writing
                // the file*, and a person looking for it reaches for File. Its On/Off is read out
                // in the shortcut column like the other switches, so it can be checked at a glance.
                group(Key::ItemAutoSave, MenuAction::ToggleAutoSave, None),
                group(Key::ItemCloseFile, MenuAction::CloseFile, Some("Ctrl+W")),
                group(Key::ItemNextTab, MenuAction::NextTab, Some("Ctrl+Shift+→")),
                item(Key::ItemPrevTab, MenuAction::PrevTab, Some("Ctrl+Shift+←")),
            ],
        },
        MenuDef {
            title_key: Key::MenuEdit,
            items: vec![
                item(Key::ItemUndo, MenuAction::Undo, Some("Ctrl+Z")),
                item(Key::ItemRedo, MenuAction::Redo, Some("Ctrl+Y")),
                group(Key::ItemCopy, MenuAction::Copy, Some("Ctrl+C")),
                item(Key::ItemCut, MenuAction::Cut, Some("Ctrl+X")),
                item(Key::ItemPaste, MenuAction::Paste, Some("Ctrl+V")),
                item(Key::ItemSelectAll, MenuAction::SelectAll, Some("Ctrl+A")),
                // Beside Select all, because from where the reader is sitting these are the three
                // ways of selecting something without dragging — and the language server behind
                // two of them is an implementation detail, not a place to file them under.
                //
                // The chords are written with `Super`, which is not what a Mac shows: the hints in
                // this file are static strings compiled for every platform and that key has a
                // different name on each, so `Keymap::relabel` writes the reader's own word on the
                // way to the screen. That layer needs a terminal that reports the Command key with
                // the press — Ghostty, kitty, WezTerm, iTerm2, foot — and where it does not arrive
                // these two rows are still here, which is half of why they are rows at all.
                item(Key::ItemExpandSelection, MenuAction::ExpandSelection, Some("Ctrl+Super+↑")),
                item(Key::ItemShrinkSelection, MenuAction::ShrinkSelection, Some("Ctrl+Super+↓")),
                group(Key::ItemFind, MenuAction::Find, Some("Ctrl+F")),
                item(Key::ItemGotoLine, MenuAction::GotoLine, Some("Ctrl+G")),
                item(Key::ItemSearchProject, MenuAction::SearchProject, Some("Ctrl+Shift+H")),
                // The same box, opened on its second field. No chord of its own, deliberately:
                // searching and replacing are one question asked with one or two answers, and a
                // second key would be a second thing to learn for a box the first key already
                // opens. This row exists so the palette has a name for it — "replace" is not a
                // word anybody would think to look for under "search".
                item(Key::ItemReplaceProject, MenuAction::ReplaceProject, None),
                // The two the language server adds to moving around. Here rather than in a menu
                // of their own: from where you are sitting they are the same kind of thing as
                // Find and Go to line — ways of arriving somewhere — and which of the three
                // works depends on the file, not on which menu it was found in.
                group(Key::ItemGoToDefinition, MenuAction::GoToDefinition, Some("Ctrl+Shift+J")),
                item(Key::ItemJumpBack, MenuAction::JumpBack, Some("Ctrl+Shift+L")),
                // The three lists the same server can fill, beside the jump it already answers.
                // All of them arrive as a picker rather than as a pane: they are read once, on
                // the way to somewhere, and a panel that stayed open would be a second place to
                // look at the file from.
                item(Key::ItemFindReferences, MenuAction::FindReferences, Some("Ctrl+Shift+Y")),
                item(Key::ItemDocumentSymbols, MenuAction::DocumentSymbols, Some("Ctrl+Shift+V")),
                // Beside the three that read, because it is asked of the same name in the same
                // way — and the one of the four that writes, which is why it answers with a
                // preview rather than with a list.
                item(Key::ItemRenameSymbol, MenuAction::RenameSymbol, Some("Ctrl+Shift+C")),
                // The second one that writes, and beside the first because that is the pair: one
                // asks the server about a name and one asks it about the file, and both come
                // back as edits. It has no preview where the rename does — a format is the one
                // buffer you are looking at, and one Ctrl+Z is the whole of taking it back.
                //
                // Not in the Format menu, whose name promises it. That menu is Markdown styling —
                // bold, a heading, a fence — which is text this editor writes on its own account
                // for the file you are in. This is the language server's opinion about a source
                // file, and it belongs where the other four things the server answers are: the
                // menu tells you which of them work by which file you have open, and splitting
                // them across two menus would make that one honest rule two.
                item(Key::ItemFormatDocument, MenuAction::FormatDocument, Some("Ctrl+Shift+Q")),
                // The third that writes, and beside the other two because it is the same errand
                // asked a third way: the rename asks the server about a name, the format about
                // the file, and this about the place the cursor is standing — "what can be done
                // about *this*". It answers with a list rather than a preview or a silence,
                // because more than one thing usually can be.
                //
                // No chord, and not for want of looking: every Ctrl+Shift letter is spoken for,
                // and the ones this would want — the reflexes people bring from elsewhere — are
                // taken by keys that have been there for releases. Moving one to make room would
                // cost everybody a key they know to save a keystroke here, so this is a menu row,
                // a right-click and a palette entry, and `[keys]` in settings.toml cannot bind it
                // until the table can hold an action with no default.
                item(Key::ItemCodeActions, MenuAction::CodeActions, None),
                // No chord: the comfortable ones are spent, and this is the one of the three
                // nobody reaches for mid-keystroke — it is looked at after a build, not while
                // typing a name.
                item(Key::ItemShowDiagnostics, MenuAction::ShowDiagnostics, None),
                group(Key::ItemToggleComment, MenuAction::ToggleComment, Some("Ctrl+K")),
                item(Key::ItemDuplicateLine, MenuAction::DuplicateLine, Some("Alt+Shift+↓")),
                item(Key::ItemMoveLineUp, MenuAction::MoveLineUp, Some("Alt+↑")),
                item(Key::ItemMoveLineDown, MenuAction::MoveLineDown, Some("Alt+↓")),
                group(Key::ItemIndent, MenuAction::Indent, Some("Tab")),
                item(Key::ItemOutdent, MenuAction::Outdent, Some("Shift+Tab")),
                group(Key::ItemToggleFold, MenuAction::ToggleFold, Some("Ctrl+Shift+F")),
                // No key of its own: the comfortable chords are spent, and Alt+drag is the
                // gesture people already reach for. From here it is still keyboard-reachable,
                // and Shift+arrows then build the rectangle.
                item(Key::ItemColumnSelection, MenuAction::ColumnSelection, None),
                // A fact about the file rather than a way of moving through it, so it opens a
                // new group of its own. No chord: this is reached the way you'd reach for it —
                // after noticing the status line say the wrong one, not mid-edit. The status
                // line names the change; see `i18n::msg_line_endings_converted`.
                group(Key::ItemConvertLineEndings, MenuAction::ConvertLineEndings, None),
            ],
        },
        MenuDef {
            // Markdown formatting, and only markdown: everything here writes the syntax of one
            // language, which is why it is not in Edit beside the operations that work on any
            // file. The menu is offered whatever is open — an action that says which files it is
            // for is discoverable, and one that appears and disappears with the tab is not.
            //
            // Nothing here has a shortcut. Five comfortable chords are left in the whole
            // application and eleven actions would not fit in them; the bar and this menu are
            // the surface, and the palette reaches both.
            title_key: Key::MenuFormat,
            items: vec![
                item(Key::ItemMdBold, MenuAction::MdBold, None),
                item(Key::ItemMdItalic, MenuAction::MdItalic, None),
                item(Key::ItemMdStrike, MenuAction::MdStrike, None),
                item(Key::ItemMdCode, MenuAction::MdCode, None),
                group(Key::ItemMdHeading, MenuAction::MdHeading, None),
                group(Key::ItemMdBullet, MenuAction::MdBullet, None),
                item(Key::ItemMdNumbered, MenuAction::MdNumbered, None),
                item(Key::ItemMdTask, MenuAction::MdTask, None),
                group(Key::ItemMdLink, MenuAction::MdLink, None),
                item(Key::ItemMdQuote, MenuAction::MdQuote, None),
                item(Key::ItemMdFence, MenuAction::MdFence, None),
            ],
        },
        MenuDef {
            title_key: Key::MenuView,
            items: vec![
                item(Key::ItemToggleSidebar, MenuAction::ToggleSidebar, Some("Ctrl+E")),
                // Under the row that shows the column it lives in, because that is the order the
                // question is asked in: the sidebar first, and then what is in it.
                item(Key::ItemToggleShellPane, MenuAction::ToggleShellPane, None),
                item(Key::ItemToggleTerminal, MenuAction::ToggleTerminal, Some("Ctrl+J")),
                // No chord of its own, and not for want of looking: every Ctrl+Shift letter is
                // spoken for. `Ctrl+Shift+A` summons the drawer when there is no agent anywhere
                // to talk to, which covers opening it; putting it away is a decision, and a
                // decision is what a menu row is for.
                item(Key::ItemToggleDrawer, MenuAction::ToggleDrawer, None),
                // Beside the row that shows the column, because it is the same column and the
                // question "how do I get a second agent" is asked while looking at the first one.
                // The ellipsis is the honest part: this opens the launcher, and nothing starts
                // until a name is chosen there. `Ctrl+Shift+T` does it too when the keyboard is
                // already in the drawer — this row is how it is found, and the only way to it
                // when the keyboard is somewhere else.
                item(Key::ItemNewAgentTab, MenuAction::NewAgentTab, None),
                item(Key::ItemToggleMenuBar, MenuAction::ToggleMenuBar, Some("Ctrl+B")),
                // Reachable from the palette on purpose: Ctrl+Shift+B is the only key that
                // opens the menus, and a terminal without disambiguated key reporting sends
                // it as plain Ctrl+B — which hides the bar instead. Without this entry the
                // menus would be mouse-only there.
                item(Key::ItemOpenMenuBar, MenuAction::OpenMenuBar, Some("Ctrl+Shift+B")),
                group(Key::ItemToggleHiddenFiles, MenuAction::ToggleHiddenFiles, Some("H")),
                // Also a button on the menu bar itself, since the reason to reach for it is
                // that the screen has become hard to read — which is a bad moment to be asked
                // to find a menu in it.
                item(Key::ItemTransparentBackground, MenuAction::ToggleTransparentBackground, None),
                // Also a button on the menu bar, for the same reason as the one above it: the
                // moment you want a different theme is the moment the current one is hard to
                // read. Here as well, because a control reachable only by mouse is one the
                // keyboard cannot have.
                item(Key::ItemThemes, MenuAction::ShowThemes, None),
                // The bar teaches the syntax it writes, so it is meant to be switched off once
                // it has: this row reads out which way it is set, because "is it me or is it
                // this file" is the question somebody who cannot see it arrives with.
                // A switch for reading: prose wants it on, code mostly off, and the same person
                // goes from one to the other in an afternoon — so it is a row here, and reads out
                // which way it is set, rather than a line buried in the settings.
                item(Key::ItemToggleWordWrap, MenuAction::ToggleWordWrap, None),
                item(Key::ItemToggleMdToolbar, MenuAction::ToggleMdToolbar, None),
                // Reads out its own state for the same reason the bar above it does: it is a
                // switch whose effect is that something appears by itself, and "is this on"
                // is the first question anybody arrives with.
                item(Key::ItemFollowAgentEdits, MenuAction::ToggleFollowAgentEdits, None),
                group(Key::ItemFocusFileTree, MenuAction::FocusFileTree, Some("Ctrl+Alt+←")),
                item(Key::ItemFocusEditor, MenuAction::FocusEditor, Some("Ctrl+Tab")),
                item(Key::ItemFocusTerminal, MenuAction::FocusTerminal, Some("Ctrl+Alt+↓")),
            ],
        },
        MenuDef {
            title_key: Key::MenuLayout,
            items: vec![
                item(Key::ItemLayoutClassic, MenuAction::LayoutClassic, None),
                item(Key::ItemLayoutWide, MenuAction::LayoutWide, None),
                item(Key::ItemLayoutTriple, MenuAction::LayoutTriple, None),
                group(Key::ItemToggleTerminalSide, MenuAction::ToggleTerminalSide, None),
                item(Key::ItemToggleResizeMode, MenuAction::ToggleResizeMode, Some("Ctrl+Shift+U")),
                item(Key::ItemToggleSplitView, MenuAction::ToggleSplitView, Some("Ctrl+L")),
            ],
        },
        MenuDef {
            title_key: Key::MenuRun,
            items: vec![
                item(Key::ItemRunFile, MenuAction::RunFile, Some("Ctrl+Shift+R")),
                item(Key::ItemRunSelection, MenuAction::RunSelection, Some("Ctrl+Shift+X")),
                // Beside the two that run the file themselves, because from where you are sitting
                // it is the same kind of errand: you have a selection, or a cursor on a line, and
                // you are handing it to something that will act on it. The chord was the only way
                // to it, and a feature reachable only by a chord you were told about once is a
                // feature most people never learn they have — the palette is built from these
                // entries, so this row is also the row Ctrl+P finds.
                item(Key::ItemSendToAgent, MenuAction::SendToAgent, Some("Ctrl+Shift+A")),
                // Both belong to a running session rather than to a file, which is why they sit
                // below the separator: they were reachable only from the keyboard before, and a
                // feature nobody can find is a feature nobody has.
                group(
                    Key::ItemToggleBreakpoint,
                    MenuAction::ToggleBreakpoint,
                    Some("Ctrl+Shift+P"),
                ),
                item(Key::ItemInspectVariable, MenuAction::InspectVariable, Some("Ctrl+Shift+I")),
                // Where the next session's plots go. Here rather than in View because it is not
                // about how CleeCode looks: it changes what the interpreter is told to do.
                item(Key::ItemPlotsInTabs, MenuAction::TogglePlotsInTabs, None),
                group(Key::ItemRunTarget, MenuAction::RunTarget, None),
            ],
        },
        MenuDef {
            // A menu and no chords at all, which is the decision rather than an omission. The
            // chord table is full, and the layer that could still hold six of them — Super plus a
            // letter — only arrives from terminals that report the Command key with the press.
            // A debugger you cannot step over ssh in Terminal.app would break the promise this
            // editor is built on, so stepping is a row here, a palette entry, and single letters
            // inside the debug panel where your hands already are.
            //
            // Breakpoints are not in this menu: `Ctrl+Shift+P` stays where it has always been,
            // in Run, beside the interpreter debugger it was written for. They are one set of
            // breakpoints and both debuggers are told about all of them, so the row that sets one
            // should not move house depending on which of the two is going to stop there.
            title_key: Key::MenuDebug,
            items: vec![
                item(Key::ItemDebugStart, MenuAction::DebugStart, None),
                item(Key::ItemDebugStop, MenuAction::DebugStop, None),
                // Above the line with those two rather than below it with the four, and that is
                // the grouping stated: pause is the only row here that means something exactly
                // when the others do not, while the program is running. It belongs beside the
                // rows that are about the session's own state, not among the ones you press at a
                // stop.
                item(Key::ItemDebugPause, MenuAction::DebugPause, None),
                // Below the line because these four are the ones that only mean anything while a
                // program is stopped, where the three above are how a session begins, ends, and
                // is caught in the middle.
                group(Key::ItemDebugContinue, MenuAction::DebugContinue, None),
                item(Key::ItemDebugStepOver, MenuAction::DebugStepOver, None),
                item(Key::ItemDebugStepIn, MenuAction::DebugStepIn, None),
                item(Key::ItemDebugStepOut, MenuAction::DebugStepOut, None),
                // The panel opens with the session and closes with it, so this row is for the
                // one case that is nobody's default: it was put away mid-session, and the way
                // back has to be somewhere you can look rather than a letter you had to know.
                group(Key::ItemDebugPanel, MenuAction::DebugPanel, None),
            ],
        },
        MenuDef {
            // Git gets a menu because it grew one. It was a single line in Edit — "Git panel" —
            // which was honest while the panel only read: one thing, in the menu for the things
            // you do to the text in front of you. Now it stages, commits, branches, merges,
            // stashes and talks to a server, and a feature whose whole surface is one chord and
            // sixteen single letters inside a modal is a feature you have to be told about.
            title_key: Key::MenuGit,
            items: vec![
                item(Key::ItemGitPanel, MenuAction::ToggleGitPanel, Some("Ctrl+Shift+D")),
                // Each opens the panel already on the tab it names. Which tab you want is the
                // question you arrive with — "what have I changed", "where am I" — and answering
                // it from the menu means never landing on a list you did not come for.
                group(Key::ItemGitStatus, MenuAction::GitStatus, None),
                item(Key::ItemGitChanges, MenuAction::GitChanges, None),
                item(Key::ItemGitHistory, MenuAction::GitHistory, None),
                item(Key::ItemGitBranches, MenuAction::GitBranches, None),
                item(Key::ItemGitStashes, MenuAction::GitStashes, None),
                // Below the line because they are the only three that leave this machine, and
                // the only three that do not happen in the panel at all.
                group(Key::ItemGitFetch, MenuAction::GitFetch, None),
                item(Key::ItemGitPull, MenuAction::GitPull, None),
                item(Key::ItemGitPush, MenuAction::GitPush, None),
            ],
        },
        MenuDef {
            title_key: Key::MenuTerminal,
            items: vec![
                item(Key::ItemNewTerminal, MenuAction::NewTerminal, Some("Ctrl+Shift+N")),
                item(Key::ItemNewTerminalTab, MenuAction::NewTerminalTab, Some("Ctrl+Shift+T")),
                item(Key::ItemRenameTerminal, MenuAction::RenameTerminal, Some("Ctrl+Shift+E")),
                group(
                    Key::ItemCloseTerminalTab,
                    MenuAction::CloseTerminalTab,
                    Some("Ctrl+Shift+K"),
                ),
                item(Key::ItemCloseTerminal, MenuAction::CloseTerminal, None),
                group(Key::ItemNextTerminal, MenuAction::NextTerminal, Some("Ctrl+Shift+↓")),
                item(Key::ItemPrevTerminal, MenuAction::PrevTerminal, Some("Ctrl+Shift+↑")),
                item(Key::ItemNextTerminalTab, MenuAction::NextTerminalTab, Some("Ctrl+Shift+→")),
                item(Key::ItemPrevTerminalTab, MenuAction::PrevTerminalTab, Some("Ctrl+Shift+←")),
            ],
        },
        MenuDef {
            title_key: Key::MenuWorkspace,
            items: vec![
                item(Key::ItemOpenWorkspace, MenuAction::OpenWorkspace, None),
                // Opening the variables panel belongs here rather than to the two presets that
                // used to be the only way to get one: any layout can want it, and a window
                // nothing can open is a window most people never see.
                group(Key::ItemShowWorkspacePanel, MenuAction::ShowWorkspacePanel, None),
                item(Key::ItemSaveWorkspace, MenuAction::SaveWorkspace, Some("Ctrl+Shift+W")),
                group(Key::ItemDeleteWorkspace, MenuAction::DeleteWorkspace, None),
            ],
        },
        MenuDef {
            title_key: Key::MenuHelp,
            items: vec![
                item(Key::ItemShowManual, MenuAction::ShowManual, Some("Ctrl+Shift+M")),
                // The README's "Optional extras", one Enter away: what this machine has, what
                // it is missing, and the missing one's install command typed at a prompt —
                // never run — when a row is chosen.
                item(Key::ItemExtras, MenuAction::ShowExtras, None),
                // Below the line with About, the other row that is about the program rather
                // than about the file you are in. The ☕ on the menu bar is the same action
                // reached the short way; this is the one no width can take away.
                group(Key::ItemAbout, MenuAction::ShowAbout, None),
                item(Key::ItemSupportKofi, MenuAction::SupportKofi, None),
            ],
        },
    ]
}

/// Every action offered anywhere, as (owning menu title, item): the menu bar's entries first,
/// then any context-menu entry the menu bar doesn't already carry. The command palette is built
/// from this, so a context-only action stays reachable without a mouse.
pub fn command_entries() -> Vec<(Key, MenuItemDef)> {
    let mut seen: Vec<MenuAction> = Vec::new();
    let mut out = Vec::new();
    for def in menu_defs() {
        for it in def.items {
            seen.push(it.action);
            out.push((def.title_key, it));
        }
    }
    for target in [
        ContextTarget::Sidebar,
        ContextTarget::Shell,
        ContextTarget::Editor,
        ContextTarget::Terminal,
        ContextTarget::Drawer,
    ] {
        let group_key = match target {
            ContextTarget::Sidebar => Key::PanelFile,
            ContextTarget::Shell => Key::PanelShell,
            ContextTarget::Editor => Key::MenuEdit,
            ContextTarget::Terminal => Key::MenuTerminal,
            // The drawer has no menu of its own on the bar; its View item is the name people
            // know the column by, so the palette files anything drawer-only under that. Today
            // every one of its rows is already carried above and this contributes nothing —
            // it is here so a row added to that menu tomorrow cannot become mouse-only.
            ContextTarget::Drawer => Key::ItemToggleDrawer,
        };
        // Asked for with the git half included, because from the palette these act on the
        // tree's selection exactly as Rename and Delete do — and an action reachable only by
        // right-clicking is one somebody working from the keyboard does not have.
        for it in context_items(target, true) {
            // Headers are captions, not commands. One in the palette would be a row that looks
            // like an action and does whichever action it happens to carry.
            if !it.header && !seen.contains(&it.action) {
                seen.push(it.action);
                out.push((group_key, it));
            }
        }
    }
    out
}

/// Which frame a context menu was raised over, so the right item set is offered.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContextTarget {
    Sidebar,
    /// The sidebar's shell half.
    Shell,
    Editor,
    Terminal,
    Drawer,
}

/// A right-click / Ctrl+Space pop-up: a short, context-specific action list anchored where it was
/// opened. Reuses `MenuItemDef` (labels, shortcuts, group separators) and runs through the same
/// `run_menu_action` path as the menu bar.
pub struct ContextMenu {
    pub items: Vec<MenuItemDef>,
    pub selected: usize,
    /// Top-left cell the pop-up hangs from.
    pub anchor: (u16, u16),
}

impl ContextMenu {
    pub fn new(target: ContextTarget, anchor: (u16, u16), versioned: bool) -> Self {
        let items = context_items(target, versioned);
        // Never opens on a caption. Today the first item is always a real one, and a menu whose
        // first row became a heading would otherwise open with Enter doing nothing.
        let selected = items.iter().position(|i| !i.header).unwrap_or(0);
        ContextMenu { items, selected, anchor }
    }

    /// Moves the cursor, stepping over the captions.
    ///
    /// In the direction of travel, so walking down past a heading lands on the first item under
    /// it and walking up past one lands on the last item above it. A cursor that stopped on a
    /// caption would be a row you can highlight and not choose.
    pub fn move_selection(&mut self, delta: isize) {
        let len = self.items.len() as isize;
        if len == 0 || self.items.iter().all(|i| i.header) {
            return;
        }
        let step = if delta < 0 { -1 } else { 1 };
        let mut at = self.selected as isize;
        for _ in 0..delta.abs().max(1) {
            loop {
                at = ((at + step) % len + len) % len;
                if !self.items[at as usize].header {
                    break;
                }
            }
        }
        self.selected = at as usize;
    }

    /// The action of the row the cursor is on, and `None` if it is on a caption — which the
    /// cursor does not stop on, but Enter must not run one either way.
    pub fn selected_action(&self) -> Option<MenuAction> {
        self.items.get(self.selected).filter(|i| !i.header).map(|i| i.action)
    }
}

/// The action list for each frame's context menu. Groups (separator rules) follow the same
/// `group()` convention as the menu bar.
/// The pop-up's items.
///
/// `versioned` is whether the sidebar row git has something to say about — a file it has never
/// been told about counts, since staging is exactly what you would want to do to one. The git
/// half is left out entirely when it does not, rather than drawn greyed: a right-click on a file
/// in a folder that is not a repository at all would otherwise offer four things that cannot
/// happen, every time.
fn context_items(target: ContextTarget, versioned: bool) -> Vec<MenuItemDef> {
    match target {
        ContextTarget::Sidebar => {
            let mut items = vec![
                // First, and not among the git rows below: a PDF or a .md that CleeCode can only
                // show is exactly what you right-click to send somewhere that can do more with
                // it, and that is a different kind of errand from staging.
                item(Key::ItemOpenOutside, MenuAction::OpenOutside, None),
                group(Key::ItemNewFile, MenuAction::NewFile, Some("n")),
                item(Key::ItemNewFolder, MenuAction::NewFolder, Some("N")),
                // "e" is what the tree actually binds; the hint used to claim F2, which focuses
                // the editor instead.
                group(Key::ItemRename, MenuAction::Rename, Some("e")),
                item(Key::ItemDelete, MenuAction::Delete, Some("Del")),
            ];
            if versioned {
                // Named, because a rule alone would not say what these four have in common: they
                // are the same shape of sentence as Rename and Delete above them and they do a
                // quite different kind of thing.
                items.push(header(Key::HeaderGitFile, MenuAction::GitStageFile));
                // Staging and unstaging happen here and now: they are two commands that change
                // nothing you cannot change back, and walking to a panel to run one on the file
                // you are already pointing at is the long way round.
                items.push(item(Key::ItemGitStageFile, MenuAction::GitStageFile, None));
                items.push(item(Key::ItemGitUnstageFile, MenuAction::GitUnstageFile, None));
                items.push(item(Key::ItemGitFileDiff, MenuAction::GitFileDiff, None));
                // And this one does not: it opens the panel on the file with the question
                // already up. The question, the one letter that answers it and the refusal for a
                // file git has never seen are all tested where they are — a second copy of them
                // out here is a second copy to keep right.
                items.push(item(Key::ItemGitDiscardFile, MenuAction::GitDiscardFile, None));
                // And the ones that are about the repository rather than the file. They are here
                // under a heading of their own instead of only in the Git menu because this is
                // where the sentence ends: you staged a file, and the next thing you want is to
                // commit it — not to close a pop-up and go looking along the menu bar.
                items.push(header(Key::HeaderGitRepo, MenuAction::GitCommit));
                items.push(item(Key::ItemGitCommit, MenuAction::GitCommit, None));
                items.push(item(Key::ItemGitFetch, MenuAction::GitFetch, None));
                items.push(item(Key::ItemGitPull, MenuAction::GitPull, None));
                items.push(item(Key::ItemGitPush, MenuAction::GitPush, None));
            }
            items
        }
        // Two rows for going to the same folder, always both, and the difference between them
        // spelled out in words rather than decided for you. Revealing opens rows in the tree and
        // leaves the project where it is; opening as project reloads the settings, starts the git
        // history over and lets go of the workspace. They are not degrees of the same thing, and
        // a single row whose meaning changed with where you happened to be pointing would have
        // made the heavier of the two arrive unannounced.
        // Walking the shell into a folder is not among these. Enter does it, and so does a
        // double click, and a row that only repeats the gesture you already made to open the
        // menu is a row to read past every time.
        ContextTarget::Shell => vec![
            item(Key::ItemShowInTree, MenuAction::ShowInTree, None),
            item(Key::ItemOpenAsProject, MenuAction::OpenAsProject, None),
            group(Key::ItemOpenOutside, MenuAction::OpenOutside, None),
            item(Key::ItemToggleShellPane, MenuAction::ToggleShellPane, None),
        ],
        ContextTarget::Editor => vec![
            item(Key::ItemCut, MenuAction::Cut, Some("Ctrl+X")),
            item(Key::ItemCopy, MenuAction::Copy, Some("Ctrl+C")),
            item(Key::ItemPaste, MenuAction::Paste, Some("Ctrl+V")),
            item(Key::ItemSelectAll, MenuAction::SelectAll, Some("Ctrl+A")),
            group(Key::ItemToggleComment, MenuAction::ToggleComment, Some("Ctrl+K")),
            group(Key::ItemFind, MenuAction::Find, Some("Ctrl+F")),
            item(Key::ItemGotoLine, MenuAction::GotoLine, Some("Ctrl+G")),
            // The one language-server row that belongs on a right-click, because it is the one
            // that is *about the spot you are pointing at*: the others are asked of a name or of
            // the whole file and are reached by a chord, and this one has none. A pop-up over the
            // error you just noticed is the gesture people arrive with.
            group(Key::ItemCodeActions, MenuAction::CodeActions, None),
        ],
        ContextTarget::Terminal => vec![
            item(Key::ItemCopy, MenuAction::Copy, Some("Ctrl+C")),
            item(Key::ItemPaste, MenuAction::Paste, Some("Ctrl+V")),
            group(Key::ItemNewTerminal, MenuAction::NewTerminal, Some("Ctrl+Shift+N")),
            item(Key::ItemNewTerminalTab, MenuAction::NewTerminalTab, Some("Ctrl+Shift+T")),
            item(Key::ItemRenameTerminal, MenuAction::RenameTerminal, Some("Ctrl+Shift+E")),
            group(Key::ItemCloseTerminalTab, MenuAction::CloseTerminalTab, Some("Ctrl+Shift+K")),
            item(Key::ItemCloseTerminal, MenuAction::CloseTerminal, None),
        ],
        // Not the Terminal set, though the drawer holds terminals: half of that set is about
        // panes — new pane, rename, close pane — and none of it exists here. What the drawer
        // has is tabs of agents, so the rows below the copy pair are the tab ones: another
        // agent, close this one, and put the whole column away. The last is the View menu's own
        // toggle — the ptys go on running — and no Rename, because a drawer tab is named after
        // its agent and keeps that name. The chord hints are honest: with focus in the drawer,
        // Ctrl+Shift+T really does raise the agent picker rather than a shell tab.
        ContextTarget::Drawer => vec![
            item(Key::ItemCopy, MenuAction::Copy, Some("Ctrl+C")),
            item(Key::ItemPaste, MenuAction::Paste, Some("Ctrl+V")),
            group(Key::ItemNewAgentTab, MenuAction::NewAgentTab, Some("Ctrl+Shift+T")),
            // The panel's own close action behind an agent's wording: a row that said
            // "terminal" in this column would name the machinery, not the thing being closed.
            item(Key::ItemCloseAgentTab, MenuAction::CloseTerminalTab, Some("Ctrl+Shift+K")),
            group(Key::ItemToggleDrawer, MenuAction::ToggleDrawer, None),
        ],
    }
}

/// The item a dropdown's display row points at, `None` for a separator rule or a caption.
///
/// Separators occupy display rows of their own — each `new_group` opener adds one above
/// itself — so a screen row and an item index are two different countings, and this walk is
/// the one translation between them. It used to live twice, inline in the click handlers of
/// the menu bar and of the context menu, until the pointer learned to move the highlight
/// without clicking: three copies of the same arithmetic is where a hover and a click start
/// disagreeing about which row the pointer is on, so now there is one.
pub fn item_at_display_row(items: &[MenuItemDef], target: usize) -> Option<usize> {
    let mut display_row = 0;
    for (idx, item) in items.iter().enumerate() {
        if item.new_group {
            display_row += 1;
        }
        if display_row == target {
            // A caption is a row the pointer can rest on and nothing happens, which is what
            // it looks like: not selectable, so neither the highlight nor a click lands on it.
            return (!item.header).then_some(idx);
        }
        display_row += 1;
    }
    None
}

pub struct MenuBar {
    pub active: bool,
    pub menu_index: usize,
    pub item_index: usize,
    pub defs: Vec<MenuDef>,
}

impl MenuBar {
    pub fn new() -> Self {
        MenuBar { active: false, menu_index: 0, item_index: 0, defs: menu_defs() }
    }

    pub fn open(&mut self) {
        self.active = true;
        self.item_index = 0;
    }

    pub fn close(&mut self) {
        self.active = false;
    }

    pub fn move_menu(&mut self, delta: isize) {
        let len = self.defs.len() as isize;
        let mut idx = self.menu_index as isize + delta;
        idx = ((idx % len) + len) % len;
        self.menu_index = idx as usize;
        self.item_index = 0;
    }

    pub fn move_item(&mut self, delta: isize) {
        let len = self.defs[self.menu_index].items.len() as isize;
        if len == 0 {
            return;
        }
        let mut idx = self.item_index as isize + delta;
        idx = ((idx % len) + len) % len;
        self.item_index = idx as usize;
    }

    pub fn selected_action(&self) -> Option<MenuAction> {
        self.defs[self.menu_index].items.get(self.item_index).map(|i| i.action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one translation between screen rows and item indices, checked against every kind of
    /// row a dropdown can show: plain items, the separator a group opener adds above itself,
    /// and a caption. The click and the hover both lean on this, so a wrong answer here is a
    /// menu that highlights one row and runs another.
    #[test]
    fn display_rows_map_to_items_and_rules_and_captions_map_to_nothing() {
        let plain = |key, action| MenuItemDef {
            label_key: key,
            action,
            shortcut: None,
            new_group: false,
            header: false,
        };
        let items = vec![
            plain(Key::ItemCopy, MenuAction::Copy),
            plain(Key::ItemPaste, MenuAction::Paste),
            // A new group: one separator row above this item.
            MenuItemDef {
                label_key: Key::ItemNewAgentTab,
                action: MenuAction::NewAgentTab,
                shortcut: None,
                new_group: true,
                header: false,
            },
            // A caption: occupies its row, answers to nothing.
            MenuItemDef {
                label_key: Key::ItemToggleDrawer,
                action: MenuAction::ToggleDrawer,
                shortcut: None,
                new_group: false,
                header: true,
            },
            plain(Key::ItemCloseAgentTab, MenuAction::CloseTerminalTab),
        ];
        assert_eq!(item_at_display_row(&items, 0), Some(0));
        assert_eq!(item_at_display_row(&items, 1), Some(1));
        assert_eq!(item_at_display_row(&items, 2), None, "the separator rule is nobody's row");
        assert_eq!(item_at_display_row(&items, 3), Some(2));
        assert_eq!(item_at_display_row(&items, 4), None, "a caption is not selectable");
        assert_eq!(item_at_display_row(&items, 5), Some(4));
        assert_eq!(item_at_display_row(&items, 6), None, "past the end is past the end");
        assert_eq!(item_at_display_row(&[], 0), None);
    }

    /// The switch reads out which way it is set. Without this the Run menu offered "Plots: tabs
    /// or windows" and answered neither — the only way to learn the state was to change it and
    /// read the status line, which is a question you cannot ask without also answering it.
    #[test]
    fn the_plot_item_says_which_of_the_two_it_is() {
        for lang in [Lang::En, Lang::It] {
            let tabs = item_value(
                lang,
                MenuAction::TogglePlotsInTabs,
                MenuStates {
                    plots_in_tabs: true,
                    md_toolbar: true,
                    word_wrap: false,
                    follow_agent_edits: false,
                    drawer_open: false,
                    auto_save: true,
                },
            );
            let windows = item_value(
                lang,
                MenuAction::TogglePlotsInTabs,
                MenuStates {
                    plots_in_tabs: false,
                    md_toolbar: true,
                    word_wrap: false,
                    follow_agent_edits: false,
                    drawer_open: false,
                    auto_save: true,
                },
            );
            assert!(tabs.is_some() && windows.is_some(), "{lang:?}");
            assert_ne!(tabs, windows, "{lang:?}: both states read the same");
            // Wide enough for either, so the dropdown does not resize under the cursor at the
            // moment the item is picked.
            let width = item_value_width(lang, MenuAction::TogglePlotsInTabs);
            assert_eq!(width, tabs.unwrap().chars().count().max(windows.unwrap().chars().count()));
        }
    }

    /// The switch sits in File beside the other save commands and reads its state in the same
    /// column the shortcuts use, without carrying a chord of its own that would draw over the word.
    #[test]
    fn the_auto_save_item_is_in_file_and_reads_on_or_off() {
        for lang in [Lang::En, Lang::It] {
            let file = menu_defs()
                .into_iter()
                .find(|m| i18n::t(lang, m.title_key) == i18n::t(lang, Key::MenuFile))
                .unwrap();
            let row = file
                .items
                .iter()
                .find(|i| i.action == MenuAction::ToggleAutoSave)
                .expect("File menu has Auto Save");
            assert!(row.shortcut.is_none(), "the value column is its own to draw in");
            let states = |on| MenuStates {
                plots_in_tabs: true,
                md_toolbar: true,
                word_wrap: false,
                follow_agent_edits: false,
                drawer_open: false,
                auto_save: on,
            };
            assert_eq!(
                item_value(lang, MenuAction::ToggleAutoSave, states(true)),
                Some(i18n::t(lang, Key::On))
            );
            assert_eq!(
                item_value(lang, MenuAction::ToggleAutoSave, states(false)),
                Some(i18n::t(lang, Key::Off))
            );
            assert_eq!(
                item_value_width(lang, MenuAction::ToggleAutoSave),
                i18n::t(lang, Key::On).chars().count().max(i18n::t(lang, Key::Off).chars().count())
            );
        }
    }

    /// Everything else is something to do once, and a value beside it would be a value about
    /// nothing. Guarded because the column is shared with the shortcuts: an action that grew a
    /// value *and* has a key would draw one over the other.
    #[test]
    fn an_item_never_carries_both_a_shortcut_and_a_state() {
        for def in menu_defs() {
            for item in def.items {
                assert!(
                    item.shortcut.is_none()
                        || item_value(
                            Lang::En,
                            item.action,
                            MenuStates {
                                plots_in_tabs: true,
                                md_toolbar: true,
                                word_wrap: false,
                                follow_agent_edits: false,
                                drawer_open: false,
                                auto_save: true
                            }
                        )
                        .is_none(),
                    "\"{}\" has both a shortcut and a state to read out",
                    i18n::t(Lang::En, item.label_key)
                );
            }
        }
    }

    /// The rule this whole audit exists to enforce: nothing is mouse-only. Every action the app
    /// knows must appear in the command palette, which is built from `command_entries`.
    #[test]
    fn every_action_is_reachable_from_the_palette() {
        let entries = command_entries();
        for action in MenuAction::ALL {
            assert!(
                entries.iter().any(|(_, it)| it.action == *action),
                "an action is missing from every menu, so it can only be reached with a mouse"
            );
        }
    }

    /// And the other direction: an action offered somewhere but absent from `ALL` would slip
    /// past the check above.
    #[test]
    fn the_palette_offers_each_action_once_and_only_known_ones() {
        let entries = command_entries();
        for (_, it) in &entries {
            assert!(
                MenuAction::ALL.contains(&it.action),
                "menus offer an action missing from MenuAction::ALL"
            );
        }
        let mut actions: Vec<usize> = entries
            .iter()
            .map(|(_, it)| MenuAction::ALL.iter().position(|a| *a == it.action).unwrap())
            .collect();
        let before = actions.len();
        actions.sort_unstable();
        actions.dedup();
        assert_eq!(before, actions.len(), "the palette lists the same action twice");
    }

    /// No advertised shortcut may be Alt plus a letter or a digit. macOS sends Option as Meta
    /// only on US keyboard layouts, so on an Italian or German one those chords never reach the
    /// application — and a menu that promises a key which quietly does nothing is worse than a
    /// menu that promises none. Alt with an *arrow* is fine and deliberately still used: Option
    /// with an arrow produces no printable character, so it arrives as Meta on every layout.
    ///
    /// Function keys are barred for a different reason: on a laptop they sit behind Fn.
    /// Column selection has no key of its own, so the palette is the only way to it from the
    /// keyboard. If it ever falls out of the menus it becomes mouse-only in silence.
    #[test]
    fn column_selection_is_reachable_without_the_mouse() {
        let labels: Vec<String> = command_entries()
            .into_iter()
            .map(|(menu, it)| {
                format!(
                    "{}: {}",
                    crate::i18n::t(crate::i18n::Lang::En, menu),
                    crate::i18n::t(crate::i18n::Lang::En, it.label_key)
                )
            })
            .collect();
        assert!(
            labels.iter().any(|l| l.contains("Column selection")),
            "the palette should list it; it lists: {labels:?}"
        );
    }

    /// The drawer's right-click menu is about agent tabs, not about files or panes: it must
    /// offer a way to open another agent, and it must not borrow the sidebar's errands — no
    /// Rename, and no git rows even when the workspace is a repository, which is what the
    /// `true` passed here claims it is.
    #[test]
    fn the_drawer_menu_is_about_agent_tabs_and_nothing_else() {
        let items = context_items(ContextTarget::Drawer, true);
        assert!(items.iter().any(|i| i.action == MenuAction::NewAgentTab));
        assert!(items.iter().any(|i| i.action == MenuAction::ToggleDrawer));
        assert!(items.iter().all(|i| i.action != MenuAction::Rename));
        // The close row is the panel's own action wearing the agent's name: in a column where
        // every tab holds an agent, a row that said "terminal" would name the wrong thing.
        assert!(items.iter().any(|i| i.action == MenuAction::CloseTerminalTab
            && matches!(i.label_key, crate::i18n::Key::ItemCloseAgentTab)));
        // The rows the sidebar gains when `versioned` turns true are exactly the git ones, so
        // the difference is the list of what must not appear here — kept as a difference
        // rather than spelled out, so a git row added tomorrow is covered without editing this.
        let plain: Vec<MenuAction> =
            context_items(ContextTarget::Sidebar, false).iter().map(|i| i.action).collect();
        let git: Vec<MenuAction> = context_items(ContextTarget::Sidebar, true)
            .into_iter()
            .map(|i| i.action)
            .filter(|a| !plain.contains(a))
            .collect();
        assert!(!git.is_empty(), "the sidebar's versioned half has gone missing");
        for action in git {
            assert!(
                items.iter().all(|i| i.action != action),
                "the drawer menu carries a git errand"
            );
        }
    }

    #[test]
    fn no_shortcut_is_advertised_that_some_keyboards_cannot_send() {
        for (_, it) in command_entries() {
            let Some(sc) = it.shortcut else { continue };
            // The key itself is the last part of the chord; everything before it is modifiers,
            // so "Alt+Shift+↓" is an arrow and not, as a first-character test would have it, S.
            let pressed = sc.rsplit('+').next().unwrap_or(sc);
            let is_letter_or_digit = pressed.chars().count() == 1
                && pressed.chars().next().is_some_and(|c| c.is_ascii_alphanumeric());
            assert!(
                !(sc.contains("Alt+") && is_letter_or_digit),
                "{sc} needs Option-as-Meta, which macOS does not give non-US layouts"
            );
            let f_key = pressed
                .strip_prefix('F')
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
            assert!(!f_key, "{sc} is a function key, which needs Fn on a laptop");
            assert!(!sc.contains("PgUp") && !sc.contains("PgDn"), "{sc} needs Fn on a laptop");
        }
    }
}
