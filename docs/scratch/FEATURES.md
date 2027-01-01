# Scratch features and fixes

This page tracks where Scratch differs from Quiet. Shared features follow the Quiet revision merged into Scratch.

The [Scratch landing page](../../site/scratch/build.py) reuses Quiet’s styles, sample notebook and attributed posts. After upstream site changes, check the two-line heading, macOS build link, Quiet demo and post cards on desktop and mobile. Replace the generator if upstream provides a configurable fork template.

For `scratch.jaehong21.com`, use Workers Builds on `scratch-md-site` with root `site/scratch`, production branch `main`, previews off and watch paths `site/scratch/*`, `site/public/*`, `LICENSE`. Set the build command to `python3 build.py` and deploy command to `npx --yes cf@1.4.0 deploy public`. These settings live in Cloudflare. To test locally, run both commands from the same directory, adding `--dry-run` to the deploy command.

| Area | What Scratch changes | Where to check |
|---|---|---|
| [Sidebar keyboard navigation](#sidebar-keyboard-navigation) | Focus the revealed row and browse with Vim keys. | [Tree keys](../../src/app/session/tree_keys.rs) |
| [Sidebar files](#sidebar-files) | Browse images, PDFs, video and audio alongside notes. | [File types](../../crates/core/src/shown.rs) and [sidebar rows](../../src/sidebar_tree/rows.rs) |
| [PDF opening](#pdf-opening) | Choose Quiet’s built-in PDF editor or the system app. | [Tab routing](../../src/app/tabs.rs) |
| [Arrow shortcuts](#arrow-shortcuts) | Convert typed arrows independently of Smart punctuation. | [Typing tests](../../crates/core/src/editor/core.rs) and [preferences](../../src/prefs.rs) |
| [Vim clipboard](#vim-clipboard) | Share Vim's unnamed register with the system clipboard. | [Vim commands](../../crates/core/src/editor/vim_tests.rs) and [clipboard tests](../../src/editor/vim/scratch.rs) |
| [Vim to-dos](#vim-to-dos) | Toggle the current or selected to-dos with ⌘Enter. | [Vim tests](../../crates/core/src/editor/vim_tests.rs) |
| [Command palette](#command-palette) | Run document actions and jump to individual settings pages from the keyboard. | [Commands](../../src/app/session/search/scratch.rs) and [search dialog](../../src/search/dialog/scratch.rs) |
| [Quick notes](#reusing-quick-notes) | Reopen a daily note or inbox without making numbered copies. | [File matching and preferences](../../src/app/quick_note/scratch.rs) and the window check below |
| [About](#updating-from-about) | Check and build a specific commit from Scratch main. | [Update tests](../../src/update/scratch.rs) and [bundle checks](../../scripts/scratch/check.sh) |
| [Fork contracts](#fork-contracts) | Keep the app, notes, credentials and CLI separate from Quiet. Disable usage and crash reporting. | [Paths and URLs](../../crates/core/tests/scratch.rs) and [bundle and CLI checks](../../scripts/scratch/check.sh) |

Update the relevant entry in the same change as each Scratch feature or fix. For a new difference, add a row and describe the use case, expected behavior, regression check and when Quiet could replace the patch. For a bug fix, include the steps that used to trigger it. Use a [temporary library](README.md#test-isolation) for every check.

## PDF opening

Scratch uses Quiet’s PDF editor, worker and first-page cards. Edits such as highlights and underlines are saved in the PDF. General → Files and folders can route PDF clicks to the system app. Scratch registers as an alternate handler for Quiet's supported types.

In a disposable library open a multipage PDF from the sidebar and grid. Verify one tab, text selection, find, zoom and reopening an annotation. The bundle self-test checks the worker and a saved underline. Check the external-app preference separately. Remove the routing override when Quiet offers the same choice and preserves the saved preference.

## Sidebar keyboard navigation

Reveal in Sidebar (⌘⇧B) shows the current row and gives it keyboard focus. In the three-column layout the tree shows the containing folder. Search results keep their usual focus. With Vim enabled, `j` / `k` and Ctrl+N / Ctrl+P move down / up, `h` / `l` act like left / right, `gg` / `G` go to the first / last row and Ctrl+D / Ctrl+U move half a viewport. Enter toggles a folder in place or opens a document, including a document with children. Space opens a note while keeping tree focus. Esc returns to the open editor.

In a temporary library, hide the sidebar with a nested note open, press ⌘⇧B and check its focus ring. Move to its parent, fold and unfold with Enter, then preview a sibling with Space and open it with Enter. Check that Esc returns to the editor and that a new reveal overrides the previous cursor. Disable Vim and check that arrows still work and letters do not move the cursor. Remove this patch when Quiet supports the same focus and Vim tree navigation.

## Sidebar files

In three columns, the middle list shows notes. Regular files stay in the left tree under expanded folders, including folders that contain only files. Toggle twice with ⌘⇧\ and verify a PDF stays visible while a Markdown note moves to the middle and back. Keep this integration until Quiet supports regular files in both layouts.

Scratch desktop lists regular files alongside notes in the sidebar, grid and list. Each direct child counts once, including pictures. PDFs, code and text use Quiet's native entries and editors. The command palette excludes them from document conversion. Other common documents and media open with the system app. Unsupported scripts, executables and unknown types are revealed in the file manager. Ignored paths and managed `.assets` directories stay hidden. Extra file rows do not participate in document editing or batch actions.

Settings → General → Files and folders defaults to all files except dotfiles. Switch to notes and media or notes only, enable hidden files, or exclude extensions (comma-separated, case insensitive). `.DS_Store`, AppleDouble sidecars and hidden directories always stay out. These settings only affect browsing.

In a temporary library, put a PDF at the root and a PNG, MOV, DOCX, JSON, Python script and extensionless file in a nested folder. Check six items in the parent, grid, list and expanded sidebar. Exclude `JSON`, verify five, then check two in media mode and zero in notes mode. Rename a file externally and verify refresh. Verify the photo gallery still works. Remove this patch when Quiet lists, filters, counts and opens these files safely.

During an [upstream sync](UPSTREAM.md#review-the-merge), remove an entry only after verifying that Quiet covers the same behavior without the local patch. Keep the regression test and record the upstream commit in the sync PR.

## Arrow shortcuts

Settings → Editing → **Auto-convert arrows** is off by default and works independently of Smart punctuation. In the note body, typing `->`, `<-` or `<->` inserts →, ← or ↔. A freshly converted ← becomes ↔ when you type `>` next. Titles, code and pasted text stay as written.

The `auto_arrows` tests cover saved preferences, typing, code, formatting and undo. An upstream option can replace this one if it supports all three sequences independently of Smart punctuation and preserves the saved choice.

## Vim clipboard

Previously, `yy` followed by Paste in another app left the old clipboard contents in place. In Vim mode, yanking, deleting or changing text (`y`, `yy`, `d`, `x`, `c`, including Visual selections) now replaces the system clipboard. Whole lines include a final newline. Normal-mode `p` and `P` read the current clipboard, keeping Scratch formatting and treating external text literally. Text ending in a newline goes below or above the current line. Use the regular Paste shortcut for external images or rich HTML.

Run `scripts/scratch/check.sh`. In a disposable note, yank a heading with `yy`, paste in a text editor, then use `p` in Scratch and check the heading style. Copy a word in the other app and check that `P` inserts it before the cursor. Quiet can replace this patch when its Vim register shares copies, deletions and changes with the system clipboard in both directions and preserves line placement and formatting.

## Link clicks and Vim selections

Quiet handles link clicks, including the right half of a one-character label such as `#`, and respects the modifier preference. Scratch's Visual (`v`) and Visual Line (`V`) modes show the mouse selection toolbar. ⌘K and its link button include both endpoints and keep the selection for further formatting.

Run `scripts/scratch/check.sh`. In a disposable note, click both halves of a linked `#`. Select `F-ALF` backwards with `v4h`, apply a link, and check both Fs. Repeat with a single character, `V`, and a mouse drag ending just before another character. Quiet can replace these changes when Visual selections share toolbar and link bounds with the highlight.

## Vim to-dos

Previously, ⌘Enter worked only in Insert with Vim enabled. In Normal it toggles the current to-do. In Visual (`v`) and Visual Line (`V`) it flips each visible checkbox in the selection, including nested items, and leaves the selection in place. Ordinary text and folded children stay unchanged.

Run `scripts/scratch/check.sh`. In a disposable note, press ⌘Enter on a to-do, then select it and another to-do with `Vj` and press ⌘Enter again. Both checkboxes should flip. Press `Esc` then `u` to undo the batch in one step. Quiet can replace this patch when its to-do shortcut covers Normal and both Visual modes with the same selection and undo behavior.

## Command palette

Quiet now refreshes the shared query field on theme changes ([#1015](https://github.com/s1dashu/quiet-md/issues/1015)), replacing the local refresh. Run `tools/harness/issue_search_appearance.py` and check the command palette after switching between light and dark. The query follows the current text color and the placeholder stays muted.

The palette's Print and Export PDF commands use Quiet's `print_page_now` just like the page menu. Compare output for a note with relative image paths in a disposable library. Retire these handlers when Quiet provides equivalent palette commands.

Open **View → Command palette** (⇧⌘P, configurable in Settings → Shortcuts) or start a document search with `>`. Type a command or settings page, use ↑/↓ to select, Enter to run and Esc to close. Backspace in an empty palette or the Search documents shortcut returns to document search. The board keeps its own palette.

- **Document**: rename, duplicate, convert between Quiet Document and Markdown, copy path / relative path / Markdown, reveal in Finder, pin / unpin, lock / unlock, open in new window, show / hide table of contents (when headings exist and outline is enabled), show / hide references, switch page width (Standard / Wide / Full), export PDF / Markdown, print and delete (always asking for confirmation). Locked documents hide destructive or edit actions.
- **View**: reading / edit mode, enter / exit Focus Mode, Typewriter Mode, Paragraph Focus, Vim mode, Toggle Dark Mode, show / hide sidebar, reveal in sidebar, toggle two / three columns and show shortcuts, each displaying its configured shortcut when set.
- **File**: new note (following the configured Quick new format), new folder, new board, new database (hidden when no top-level folder is open) and Open File….
- **Window**: quick note (with reuse behavior and configured shortcut hint), split right, split down and close other tabs (when another unpinned tab exists in the focused pane).
- **Top-level folder**: collapse all (scoped to the active top-level folder when subfolders are open, naming the folder in the footer).
- **Settings**: jump to any Settings page or Trash (`trash`).

In a temporary library, rebind Search documents to ⌘P. Try ⌘P then `>rename`, edit the sidebar name and press Enter. Use ⇧⌘P to test document actions (`duplicate`, `finder`, `lock`, `page width`, `references`, `export pdf`, `print`, `pin`, `toc`, format conversion and `delete` confirmation), view toggles (`dark mode`, `vim`, `focus mode`, `reading mode`, `sidebar`), creation (`new note`, `new folder`, `new board`, `new database`, `open file`), window/tab actions (`quick note`, `split right`, `split down`, `close other tabs`), `collapse all` and `shortcuts`. Check that locked documents offer no edits and that incompatible commands stay hidden. Quiet can replace this patch when its palette supports these commands, search prefix, configured shortcut hints and safeguards.

## Reusing quick notes

In Settings → Editing → Quick notes, set **When a note already exists** to **Open existing note**. Use `YYYY.MM.DD` for a daily note or `[Inbox]` for a single inbox. The global shortcut and New Note Window both use the selected folder and expanded subfolder. The default **Create a new note** keeps numbered copies. An empty name format always creates a new note.

Scratch looks for the unnumbered Markdown or XML file. If both exist, Quick new decides which one to open. A reopened note starts at the end of the text. For a large Markdown file, Scratch waits for the whole note before positioning the caret so new text cannot land at the end of the first chunk. An open tab comes forward with its editing position intact. Remove empty notes on close applies only to notes created by that window.

Run `scripts/scratch/check.sh`, then in a disposable library open a named quick note twice, close it and open it again. Check that the same window comes forward on the second request and that typing after reopening appends to the single file. An upstream option can replace this feature if it preserves the folder, filename and window behavior and appends at the true end of large notes.

For the [large-note regression test](../../scripts/scratch/quick-note.py), run the following from the repository root. It opens a temporary inbox twice, checks that only one quick note window exists, then closes and reopens it. Both edits must appear at the end of the same file.

```sh
cargo build --locked --profile quick --features scratch,devtools --bin quiet_md
python3 scripts/scratch/quick-note.py
```

## Updating from About

Settings → About shows the Quiet base version and the first eight characters of the Scratch build commit. The installer marks a modified checkout. Opening About or pressing **Check Now** compares the installed commit with both `jaehong21/scratch-md` and `s1dashu/quiet-md` main. The two branches have separate refs in a private Git cache. Each count includes all commits reachable from that branch and missing from the build, including merged history. An unpublished build may have no comparable history.

**Quiet upstream** also compares the base version with GitHub’s latest stable Quiet release. Quiet cuts releases on a separate branch, so the latest release can still be behind main. **Release notes** opens Quiet’s latest release on GitHub. Settings → Changelog keeps the notes bundled with this build. The Quiet row is read-only and never offers a download, merge or install.

When a trial merge of the release into reviewed Quiet main adds only package versions, [sync the version metadata](UPSTREAM.md#release-version-check) so About shows **Latest release** even after later development. Keep the alert for unverified differences. A build containing the recorded Quiet commit should show zero missing commits at that tip. `scripts/scratch/check.sh` tests later development, missing fixes, stale versions and a squash with identical files but missing history. Retire the version step when Quiet consistently publishes the same versions on main and its tags.

For adjacent changes such as the v0.2.19 image relocation fix next to main's newer whiteboard writer, verify that the shared fix and newer writer both survive. `scripts/scratch/test-quiet-release.py` also rejects a distinct release-only writer.

For v0.2.19 the reviewed Markdown and store conflicts preserve mixed line endings and source imports alongside lone CR support and copied table widths. The offline tests reject changes to a reviewed hunk or tag. Remove these exceptions once the release no longer needs verification.

For regression checks, run `scripts/scratch/check.sh` and open About in a disposable library. Check that a matching release can show missing main commits, a newer release shows the base → latest version, and a failed lookup leaves the other results intact. **Check Now** must refresh both rows. This patch can be retired if upstream offers separate fork and upstream comparisons with a read-only release link.

**Update Scratch** builds the displayed revision locally and restarts when ready. **Switch to main** does the same for a build outside main. Both run the installer from the fork’s source, so use them only while you trust that repository. The app must be running from `/Applications/Scratch.app` with the local build tools and signing identity available. The first release build can take several minutes. You can keep editing during the build.

A temporary shallow clone leaves developer branches and edits alone. If main moved before cloning, check again. Before quitting, Scratch checks the signed bundle’s ID, revision and signing team, then uses the usual save flow. The macOS helper waits for exit, swaps the bundle and reopens it. Build failures leave the current app running. See `~/Library/Logs/scratch-md/update.log` for build output. Git history and Cargo artifacts under `~/Library/Caches/scratch-md/builds` can be removed while Scratch is closed.

The Scratch checks exercise an isolated Git history, failed fetches, the install location guard and signed revision metadata. Quiet’s release updater could replace this path only if it supported local builds of the fork by commit.

## Fork contracts

With Auto-convert arrows enabled, `A -> [[Page]] <-> B` shows `A → Page ↔ B` and keeps the page link with auto-pairing on or off. Run `scratch_arrows_and_wiki_links_share_a_paragraph` before replacing Scratch's conversion with an upstream equivalent.

The upstream Quick Look extension requests a sandbox read exception for `/`. Scratch builds omit the extension. Check the built app has no `Contents/PlugIns/QuietQuickLook.appex`; reconsider bundling when previews can use file-scoped access.

About links to Scratch and omits Quiet's GitHub Star action, including its update-card prompt. Check both surfaces in a disposable library. Scratch suppresses even the one-time switch-off counts (`scratch_blocks_both_regular_and_switch_off_reports`). Replace these guards when Quiet supports configuring the repository and disabling all reporting and Star prompts.

`scratch skill --compact` uses the same command names as `scratch help`. Keep the full guide identical to Quiet’s reference. `compact_skill_tracks_search_and_section_syntax` covers the summaries; drop the adaptation when Quiet generates them using the active product name.

| Surface | Scratch behavior to preserve |
|---|---|
| macOS | Scratch.app, bundle ID `com.jaehong21.scratch`, URL scheme `scratchmd://`. Keep the existing artwork until the branding pass. |
| Notes | Default `~/Documents/Scratch`. No automatic adoption of Quiet.md or Quiet Notes. Preserve the compatible `.quiet` on-disk format inside a library. Opening an existing folder explicitly edits its real files. |
| Local state | Settings, folder list, recovery, device and cloud state under `~/Library/Application Support/scratch-md`. Separate caches, logs in `~/Library/Logs/scratch-md` and window-control scope. |
| Credentials | Keychain services `com.jaehong21.scratch.cloud` and `com.jaehong21.scratch.feishu`. No import of Quiet credentials. |
| Updates and reporting | User-initiated Scratch builds in About. No Quiet update, rollback, forced-update polling, old-bundle cleanup, app or CLI usage reporting, or crash uploads. Network features such as cloud sync, remote images and font downloads still use upstream providers when used. |
| CLI | `/Applications/Scratch.app/Contents/MacOS/scratch` uses the app's data and URL scheme. Settings → Agent can create `~/.local/bin/scratch` if free. Never replace `quiet`. Upstream guides and some strings still mention Quiet. Use `scratch` for this library. |

Keep these boundaries across upstream merges. If Quiet adds a way to configure them, verify each affected row before replacing local code. The automated checks cover the bundle identity, paths, URL handling, CLI operations and usage files. Review changes to Keychain services, crash uploads and updater entry points separately.
