//! The command palette targets the document in front, never a lingering sidebar selection.
use crate::app::Workspace;
use crate::docmenu::Page as DocPage;
use crate::l10n::{display_title, tr};
use crate::search::scratch::{Ask, Command, Item, Palette};
use crate::settings::{NAV, Page};
use crate::shell::View;
use crate::store::PageWidth;
use gpui::{App, Context, Window};

pub(super) fn open(w: &mut Workspace, query: &str, window: &mut Window, cx: &mut Context<Workspace>) {
    if w.confirm.is_some() || w.move_dlg.is_some() || w.rename.is_some() || w.doc_info.is_some()
        || w.export_md.is_some() || w.import_apps.is_some() || w.settings.read(cx).shortcut_recording.is_some()
        || w.history_open(cx) || w.previewing(cx) || w.still_loading(cx) { return }
    let p = palette(w, cx);
    w.show_search(window, cx);
    w.search_dlg.update(cx, |d, cx| d.show_palette(p, query, cx));
}

pub(super) fn palette(w: &Workspace, cx: &App) -> Palette {
    let mut p = document_commands(w, cx);
    if let Some(key) = active_top(w) {
        let row = crate::shared_store::top_row(key);
        if w.open_inside_top(key, &row, cx)
            && let Some(top) = w.entries.iter().find(|e| e.id == row) {
            p.top = Some((key.to_owned(), display_title(&top.title)));
            p.items.push(collapse_item());
        }
    }
    p.items.extend(view_items(w, cx));
    p.items.extend(file_items(w.store.quick_note_folder().is_some()));
    p.items.extend(window_items(w));
    p.items.extend(setting_items());
    p
}

fn active_top(w: &Workspace) -> Option<&str> {
    let id = match w.view {
        View::Doc => w.current.as_ref()?,
        View::Folder => w.folder_current.as_ref()?,
        _ => return None,
    };
    w.entries.iter().find(|e| e.id == *id).map(|e| e.top.as_str())
}

fn active_page(w: &Workspace, cx: &App) -> DocPage {
    w.editor.as_ref().map_or(DocPage::Doc, |e| {
        let e = e.read(cx);
        if e.pdf_file.is_some() { DocPage::Pdf }
        else if e.code_file.is_some() { DocPage::Code }
        else if e.table_file { DocPage::Table }
        else if e.board_file { DocPage::BoardFile }
        else if e.board_open() { DocPage::Board }
        else { DocPage::Doc }
    })
}

fn collapse_item() -> Item {
    Item { command: Command::CollapseAll, icon: "chevrons-down-up", label: tr("全部折叠", "Collapse all"), keywords: "collapse all folders sidebar" }
}

fn quick_note_item() -> Item {
    Item { command: Command::QuickNote, icon: "sticky-note", label: tr("快速新建笔记", "Quick note"), keywords: "quick note quicknote new window" }
}

fn document_commands(w: &Workspace, cx: &App) -> Palette {
    let mut p = Palette::default();
    if w.view == View::Doc && !w.previewing(cx) && !w.batch.read(cx).on()
        && let Some(id) = &w.current
        && let Some(e) = w.entries.iter().find(|e| e.id == *id && !e.meta.attachment() && e.meta.folder.is_none()) {
        let page = active_page(w, cx);
        let local = e.meta.local();
        let read_only = e.meta.read_only_file();
        let writable = !local && !w.current_locked();
        let convertible = writable && e.meta.kind.is_doc() && !e.meta.html() && !e.meta.raw() && w.row_of(id) == *id;
        p.target = Some(id.clone());
        p.title = display_title(&e.title);
        p.items = document_items(writable, convertible.then_some(e.meta.markdown));
        if !local {
            p.items.push(duplicate_item());
        }
        p.items.push(copy_relative_path_item());
        if matches!(page, DocPage::Doc | DocPage::Board) {
            p.items.push(copy_markdown_item());
        }
        if crate::local_files::can_reveal() && w.store.file_path(id).is_some() {
            p.items.push(reveal_in_finder_item());
        }
        p.items.push(pin_item(e.meta.pinned));
        if !local && page != DocPage::Pdf {
            p.items.push(lock_item(w.store.lock_of(id).is_some()));
        }
        p.items.push(open_in_new_window_item());
        if let Some(pinned) = w.editor.as_ref().and_then(|ed| ed.read(cx).catalogue_pinned()) {
            p.items.push(catalogue_item(pinned));
        }
        if matches!(page, DocPage::Doc | DocPage::Board) && !read_only {
            p.items.push(refs_item(!e.meta.refs_hidden));
        }
        if page == DocPage::Doc {
            let current_width = e.meta.width.unwrap_or_else(crate::prefs::page_width);
            p.items.extend(page_width_items(current_width));
        }
        if crate::printing::SUPPORTED && matches!(page, DocPage::Doc | DocPage::Board | DocPage::BoardFile) {
            p.items.push(export_pdf_item());
        }
        if matches!(page, DocPage::Doc | DocPage::Board) {
            p.items.push(export_markdown_item());
        }
        if crate::printing::SUPPORTED && matches!(page, DocPage::Doc | DocPage::Board | DocPage::BoardFile) {
            p.items.push(print_item());
        }
        if writable {
            p.items.push(delete_item());
        }
    }
    p
}

fn view_items(w: &Workspace, cx: &App) -> Vec<Item> {
    let mut items = Vec::new();
    if w.view == View::Doc && !w.previewing(cx) && !w.batch.read(cx).on()
        && let Some(id) = &w.current
        && let Some(e) = w.entries.iter().find(|e| e.id == *id && !e.meta.attachment() && e.meta.folder.is_none())
        && matches!(active_page(w, cx), DocPage::Doc | DocPage::Board)
        && !e.meta.read_only_file() {
        items.push(read_mode_item(w.reading()));
    }
    if w.focus_mode.on() || w.can_focus(cx) {
        items.push(focus_mode_item(w.focus_mode.on()));
    }
    items.push(Item { command: Command::ToggleTypewriter, icon: crate::typewriter::ICON, label: tr("打字机模式", "Typewriter Mode"), keywords: "typewriter mode scroll center" });
    items.push(Item { command: Command::ToggleParagraphFocus, icon: "pen-line", label: tr("段落聚焦", "Paragraph Focus"), keywords: "paragraph focus dim highlight" });
    items.push(Item { command: Command::ToggleVim, icon: "keyboard", label: tr("Vim 编辑模式", "Vim mode"), keywords: "vim mode editor modal" });
    items.push(Item { command: Command::ToggleDarkMode, icon: "palette", label: tr("切换深色 / 浅色", "Toggle Dark Mode"), keywords: "dark light theme mode appearance" });
    items.push(sidebar_item(w.sidebar_open && !w.focus_mode.on()));
    if (w.view == View::Doc && w.current.is_some()) || (w.view == View::Folder && w.folder_current.is_some()) {
        items.push(Item { command: Command::RevealInSidebar, icon: "sidebar", label: tr("在侧栏中显示", "Reveal in Sidebar"), keywords: "reveal sidebar locate tree" });
    }
    items.push(Item { command: Command::ToggleLayout, icon: "page-width", label: tr("切换双栏 / 三栏布局", "Toggle two / three columns"), keywords: "layout columns two three pane" });
    items.push(Item { command: Command::ToggleShortcuts, icon: "keyboard", label: tr("查看快捷键", "Show shortcuts"), keywords: "shortcuts keyboard keymap help" });
    items
}

fn file_items(has_library: bool) -> Vec<Item> {
    let mut items = Vec::new();
    if has_library {
        items.push(Item { command: Command::NewNote, icon: "doc", label: tr("新建笔记", "New note"), keywords: "new note document doc markdown create" });
        items.push(Item { command: Command::NewFolder, icon: "folder-plus", label: tr("新建文件夹", "New folder"), keywords: "new folder directory create" });
        items.push(Item { command: Command::NewBoard, icon: "whiteboard", label: tr("新建画板", "New board"), keywords: "new board whiteboard excalidraw create" });
        items.push(Item { command: Command::NewTable, icon: "doc-table", label: tr("新建数据库", "New database"), keywords: "new database table sqlite create" });
    }
    items.push(Item { command: Command::OpenFile, icon: "file-text", label: tr("打开文件…", "Open File…"), keywords: "open file local markdown" });
    items
}

fn window_items(w: &Workspace) -> Vec<Item> {
    let mut items = Vec::new();
    if w.store.quick_note_folder().is_some() {
        items.push(quick_note_item());
    }
    if w.tabs_on() {
        items.push(Item { command: Command::SplitRight, icon: "page-width", label: tr("向右分屏", "Split Right"), keywords: "split right pane vertical tab" });
        items.push(Item { command: Command::SplitDown, icon: "page-width", label: tr("向下分屏", "Split Down"), keywords: "split down pane horizontal tab" });
        let pane = &w.tabs.panes[w.tabs.focused()];
        if pane.tabs.iter().enumerate().any(|(i, t)| i != pane.active && !t.pinned) {
            items.push(Item { command: Command::CloseOtherTabs, icon: "x", label: tr("关闭其他标签页", "Close Other Tabs"), keywords: "close other tabs" });
        }
    }
    items
}

pub(super) fn answer(w: &mut Workspace, ask: &Ask, window: &mut Window, cx: &mut Context<Workspace>) {
    let (cmd, target) = match ask {
        Ask::Open(query) => return open(w, query, window, cx),
        Ask::Documents => return w.open_search(window, cx),
        Ask::Run(cmd, target) => (*cmd, target),
    };
    w.close_search(window, cx);
    if w.confirm.is_some() { return }
    match cmd {
        Command::CollapseAll => {
            if let Some(key) = target && active_top(w) == Some(key.as_str()) {
                let row = crate::shared_store::top_row(key);
                w.tops_act(crate::folder_tops::Act::CollapseAll { key: key.clone(), row }, window, cx);
            }
            return;
        }
        Command::QuickNote => {
            if w.store.quick_note_folder().is_some() {
                cx.defer(crate::app::quick_note::open);
            }
            return;
        }
        Command::SplitRight => {
            let p = w.tabs.focus;
            w.split_pane(p, crate::tabs::Zone::Right, None, window, cx);
            return;
        }
        Command::SplitDown => {
            let p = w.tabs.focus;
            w.split_pane(p, crate::tabs::Zone::Bottom, None, window, cx);
            return;
        }
        Command::CloseOtherTabs => {
            let t = w.tabs.front();
            w.close_tabs_but(t, false, window, cx);
            return;
        }
        Command::NewNote => {
            if w.store.quick_note_folder().is_some() {
                w.new_doc(window, cx);
            }
            return;
        }
        Command::NewFolder => {
            if w.store.quick_note_folder().is_some() {
                let parent = w.creation_parent();
                w.new_folder(parent, window, cx);
            }
            return;
        }
        Command::NewBoard => {
            if w.store.quick_note_folder().is_some() {
                let parent = w.creation_parent();
                w.create_board(parent, window, cx);
            }
            return;
        }
        Command::NewTable => {
            if w.store.quick_note_folder().is_some() {
                let parent = w.creation_parent();
                w.create_table(parent, window, cx);
            }
            return;
        }
        Command::OpenFile => {
            w.open_file_dialog(window, cx);
            return;
        }
        Command::ReadMode(on) => {
            if w.view == View::Doc && !w.previewing(cx) {
                w.set_mode(on, window, cx);
            }
            return;
        }
        Command::FocusMode(_) => {
            w.toggle_focus(window, cx);
            return;
        }
        Command::ToggleTypewriter => {
            crate::typewriter::set(!crate::prefs::typewriter(), true, window, cx);
            return;
        }
        Command::ToggleParagraphFocus => {
            crate::typewriter::set_paragraph_focus(!crate::prefs::paragraph_focus(), true, window, cx);
            return;
        }
        Command::ToggleVim => {
            crate::editor::vim::toggle(window, cx);
            return;
        }
        Command::ToggleDarkMode => {
            let to = if crate::theme::dark() { "light" } else { "dark" };
            w.set_pref(|p| p.appearance = to.into(), cx);
            return;
        }
        Command::ToggleSidebar => {
            if w.focus_mode.on() { w.leave_focus(window, cx); w.set_sidebar(true, cx); }
            else { let open = !w.sidebar_open; w.set_sidebar(open, cx); }
            return;
        }
        Command::RevealInSidebar => {
            w.reveal_current(window, cx);
            return;
        }
        Command::ToggleLayout => {
            if w.notes.focus.is_focused(window) { window.focus(&w.focus, cx); }
            w.set_pref(|p| p.three_pane = !p.three_pane, cx);
            return;
        }
        Command::ToggleShortcuts => {
            w.shortcuts = !w.shortcuts;
            cx.notify();
            return;
        }
        Command::Settings(i) => {
            match NAV.get(i) {
                Some(Some(page)) => w.open_settings(*page, cx),
                Some(None) => w.show_view(View::Trash, cx),
                None => {}
            }
            return;
        }
        _ => {}
    }
    // A tab switch, conversion or lock while the palette was open invalidates the old command.
    let Some(id) = target else { return };
    let current = document_commands(w, cx);
    if current.target != *target || !current.items.iter().any(|item| item.command == cmd) { return }
    match cmd {
        Command::Rename => {
            if w.focus_mode.on() { w.leave_focus(window, cx); }
            w.start_rename(&w.row_of(id), window, cx);
        }
        Command::Duplicate => w.duplicate_doc(id, window, cx),
        Command::Convert(markdown) => w.ask_convert(id, markdown, window, cx),
        Command::CopyPath => crate::copy_path::copy(id, false, window, cx),
        Command::CopyRelativePath => crate::copy_path::copy(id, true, window, cx),
        Command::CopyMarkdown => if let Some(ed) = w.editor.clone() {
            ed.update(cx, |e, cx| e.copy_markdown(cx));
            w.show_toast(crate::l10n::text("已复制为 Markdown"), cx);
        },
        Command::RevealInFinder => if let Some(path) = w.store.file_path(id) {
            cx.reveal_path(&path);
        },
        Command::Pin(_) => w.toggle_pin(id, cx),
        Command::Lock(_) => match w.store.lock_of(id) {
            None => w.set_locked(id, true, window, cx),
            Some(crate::store::LockedBy::Own) => w.set_locked(id, false, window, cx),
            Some(_) => { crate::lock_ui::refuse(&w.store, id, w.window, cx); }
        },
        Command::OpenInNewWindow => {
            let (opener, main) = (w.opener(window), w.frame == crate::quick_note::Frame::Main);
            let id = id.clone();
            cx.defer(move |cx| if main { crate::app::quick_note::open_document(Some(id), opener, cx) } else { crate::app::quick_note::show_document(id, None, cx) });
        }
        Command::Catalogue(show) => if let Some(ed) = &w.editor {
            ed.update(cx, |ed, cx| ed.set_cat_pinned(show, cx));
        },
        Command::Refs(show) => w.ask_refs(show, cx),
        Command::PageWidth(width) => w.set_page_width(width, cx),
        Command::ExportPdf => {
            let d = w.print_page_now(id, cx);
            crate::export::pdf(d, window, cx);
        }
        Command::ExportMarkdown => w.open_export_md(id, window, cx),
        Command::Print => {
            let d = w.print_page_now(id, cx);
            crate::export::print(d, window, cx);
        }
        Command::Delete => w.request_delete(id, true, window, cx),
        _ => unreachable!(),
    }
}

fn duplicate_item() -> Item {
    Item { command: Command::Duplicate, icon: "copy", label: tr("创建副本", "Duplicate"), keywords: "duplicate copy clone" }
}

fn copy_relative_path_item() -> Item {
    Item { command: Command::CopyRelativePath, icon: "copy", label: tr("复制相对路径", "Copy Relative Path"), keywords: "copy relative path" }
}

fn copy_markdown_item() -> Item {
    Item { command: Command::CopyMarkdown, icon: "doc-md", label: tr("复制为 Markdown", "Copy as Markdown"), keywords: "copy markdown md" }
}

fn reveal_in_finder_item() -> Item {
    Item { command: Command::RevealInFinder, icon: "folder", label: crate::local_files::show_in_files(), keywords: "reveal show finder folder file" }
}

fn pin_item(pinned: bool) -> Item {
    if pinned {
        Item { command: Command::Pin(false), icon: "pin-off", label: tr("从“置顶”移除", "Unpin"), keywords: "unpin pin" }
    } else {
        Item { command: Command::Pin(true), icon: "pin", label: tr("添加到“置顶”", "Pin"), keywords: "pin" }
    }
}

fn lock_item(locked: bool) -> Item {
    if locked {
        Item { command: Command::Lock(false), icon: "lock-open", label: tr("解锁", "Unlock"), keywords: "unlock lock edit" }
    } else {
        Item { command: Command::Lock(true), icon: "lock", label: tr("锁定", "Lock"), keywords: "lock readonly protect" }
    }
}

fn open_in_new_window_item() -> Item {
    Item { command: Command::OpenInNewWindow, icon: "copy", label: tr("在新窗口中打开", "Open in New Window"), keywords: "open new window popout" }
}

fn catalogue_item(pinned: bool) -> Item {
    if pinned {
        Item { command: Command::Catalogue(false), icon: "catalogue-collapse", label: tr("收起目录", "Hide table of contents"), keywords: "hide toc outline table of contents" }
    } else {
        Item { command: Command::Catalogue(true), icon: "catalogue-list", label: tr("展开目录", "Show table of contents"), keywords: "show toc outline table of contents" }
    }
}

fn refs_item(shown: bool) -> Item {
    if shown {
        Item { command: Command::Refs(false), icon: "list", label: tr("隐藏引用列表", "Hide references"), keywords: "hide references backlinks links" }
    } else {
        Item { command: Command::Refs(true), icon: "list", label: tr("显示引用列表", "Show references"), keywords: "show references backlinks links" }
    }
}

fn page_width_items(current: PageWidth) -> Vec<Item> {
    [
        (PageWidth::Standard, tr("标准页宽", "Page width: Standard"), "page width standard normal narrow"),
        (PageWidth::Wide, tr("较宽页宽", "Page width: Wide"), "page width wide"),
        (PageWidth::Full, tr("全宽页宽", "Page width: Full"), "page width full max"),
    ]
    .into_iter()
    .filter(|(w, _, _)| *w != current)
    .map(|(w, label, keywords)| Item { command: Command::PageWidth(w), icon: "page-width", label, keywords })
    .collect()
}

fn export_pdf_item() -> Item {
    Item { command: Command::ExportPdf, icon: "export", label: tr("导出 PDF", "Export PDF"), keywords: "export pdf download" }
}

fn export_markdown_item() -> Item {
    Item { command: Command::ExportMarkdown, icon: "export", label: tr("导出 Markdown", "Export Markdown"), keywords: "export markdown md download" }
}

fn print_item() -> Item {
    Item { command: Command::Print, icon: "printer", label: tr("打印", "Print"), keywords: "print pdf" }
}

fn delete_item() -> Item {
    Item { command: Command::Delete, icon: "bin", label: tr("删除", "Delete"), keywords: "delete remove" }
}

fn read_mode_item(reading: bool) -> Item {
    if reading {
        Item { command: Command::ReadMode(false), icon: "pen-line", label: tr("编辑模式", "Edit mode"), keywords: "edit mode reading write" }
    } else {
        Item { command: Command::ReadMode(true), icon: "eye-open", label: tr("阅读模式", "Reading mode"), keywords: "reading mode read view" }
    }
}

fn focus_mode_item(on: bool) -> Item {
    if on {
        Item { command: Command::FocusMode(false), icon: crate::focus::ICON, label: tr("退出专注模式", "Exit Focus Mode"), keywords: "exit leave focus mode zen" }
    } else {
        Item { command: Command::FocusMode(true), icon: crate::focus::ICON, label: tr("进入专注模式", "Enter Focus Mode"), keywords: "enter focus mode zen" }
    }
}

fn sidebar_item(open: bool) -> Item {
    if open {
        Item { command: Command::ToggleSidebar, icon: "sidebar", label: tr("收起侧栏", "Hide sidebar"), keywords: "hide toggle sidebar panel" }
    } else {
        Item { command: Command::ToggleSidebar, icon: "sidebar", label: tr("展开侧栏", "Show sidebar"), keywords: "show toggle sidebar panel" }
    }
}

fn document_items(writable: bool, markdown: Option<bool>) -> Vec<Item> {
    let mut items = Vec::new();
    if writable {
        items.push(Item { command: Command::Rename, icon: "pen-line", label: tr("重命名", "Rename"), keywords: "rename title" });
        if let Some(md) = markdown {
            items.push(if md {
                Item { command: Command::Convert(false), icon: "doc", label: tr("转换为 Quiet 文档", "Convert to Quiet Document"), keywords: "convert quiet xml" }
            } else {
                Item { command: Command::Convert(true), icon: "doc-md", label: tr("转换为 Markdown", "Convert to Markdown"), keywords: "convert markdown md" }
            });
        }
    }
    items.push(Item { command: Command::CopyPath, icon: "copy", label: tr("复制路径", "Copy Path"), keywords: "copy path" });
    items
}

fn setting_items() -> impl Iterator<Item = Item> {
    NAV.into_iter().enumerate().map(|(i, page)| {
        let command = Command::Settings(i);
        let Some(page) = page else {
            return Item { command, icon: "bin", label: tr("回收站", "Trash"), keywords: "trash bin" };
        };
        let keywords = match page {
            Page::General => "general language",
            Page::Appearance => "appearance theme font dark",
            Page::Editing => "editing editor vim",
            Page::Shortcuts => "shortcuts keyboard keymap hotkeys",
            Page::Sync => "sync",
            Page::Privacy => "network privacy proxy",
            Page::Agents => "agent cli",
            Page::Changelog => "changelog release",
            Page::About => "about update version",
        };
        Item { command, icon: page.icon(), label: page.title(), keywords }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_finds_quick_note_without_a_document() {
        let mut p = Palette { items: vec![quick_note_item()], ..Default::default() };
        p.items.extend(setting_items());
        for query in ["quick", "quick note", "new note", "note window", "quicknote"] {
            assert_eq!(p.items[p.matches(query)[0]].command, Command::QuickNote, "{query}");
        }
        assert_eq!(p.items[p.matches("app")[0]].command, Command::Settings(NAV.iter().position(|&p| p == Some(Page::Appearance)).unwrap()));
    }

    #[test]
    fn palette_finds_collapse_without_a_document() {
        let mut p = Palette { items: vec![collapse_item()], ..Default::default() };
        p.items.extend(setting_items());
        for query in ["collapse all", "sidebar", "folder collapse"] {
            assert_eq!(p.items[p.matches(query)[0]].command, Command::CollapseAll);
        }
    }

    #[test]
    fn palette_offers_current_pin_and_catalogue_actions() {
        for pinned in [false, true] {
            let mut p = Palette { items: document_items(false, None), ..Default::default() };
            p.items.push(pin_item(pinned));
            p.items.push(catalogue_item(pinned));
            p.items.extend(setting_items());
            assert_eq!(p.items[p.matches("pin")[0]].command, Command::Pin(!pinned));
            assert_eq!(p.matches("unpin").is_empty(), !pinned);
            for query in ["toc", "outline", "table of contents", if pinned { "hide toc" } else { "show toc" }] {
                assert_eq!(p.items[p.matches(query)[0]].command, Command::Catalogue(!pinned));
            }
        }
    }

    #[test]
    fn palette_offers_document_export_width_lock_refs_and_file_commands() {
        let mut p = Palette { items: document_items(true, Some(false)), ..Default::default() };
        p.items.push(duplicate_item());
        p.items.push(copy_relative_path_item());
        p.items.push(copy_markdown_item());
        p.items.push(reveal_in_finder_item());
        p.items.push(lock_item(false));
        p.items.push(open_in_new_window_item());
        p.items.push(refs_item(true));
        p.items.extend(page_width_items(PageWidth::Standard));
        p.items.push(export_pdf_item());
        p.items.push(export_markdown_item());
        p.items.push(print_item());
        p.items.push(delete_item());
        p.items.extend(file_items(true));
        p.items.push(Item { command: Command::SplitRight, icon: "page-width", label: tr("向右分屏", "Split Right"), keywords: "split right pane vertical tab" });
        p.items.push(Item { command: Command::SplitDown, icon: "page-width", label: tr("向下分屏", "Split Down"), keywords: "split down pane horizontal tab" });
        p.items.push(Item { command: Command::CloseOtherTabs, icon: "x", label: tr("关闭其他标签页", "Close Other Tabs"), keywords: "close other tabs" });
        p.items.push(read_mode_item(false));
        p.items.push(focus_mode_item(false));
        p.items.push(Item { command: Command::ToggleVim, icon: "keyboard", label: tr("Vim 编辑模式", "Vim mode"), keywords: "vim mode editor modal" });
        p.items.push(Item { command: Command::ToggleDarkMode, icon: "palette", label: tr("切换深色 / 浅色", "Toggle Dark Mode"), keywords: "dark light theme mode appearance" });
        p.items.extend(setting_items());

        let first = |q| p.matches(q).first().map(|&i| p.items[i].command);
        assert_eq!(first("duplicate"), Some(Command::Duplicate));
        assert_eq!(first("relative path"), Some(Command::CopyRelativePath));
        assert_eq!(first("copy markdown"), Some(Command::CopyMarkdown));
        assert_eq!(first("finder"), Some(Command::RevealInFinder));
        assert_eq!(first("lock"), Some(Command::Lock(true)));
        assert_eq!(first("new window"), Some(Command::OpenInNewWindow));
        assert_eq!(first("references"), Some(Command::Refs(false)));
        assert_eq!(first("page width wide"), Some(Command::PageWidth(PageWidth::Wide)));
        assert_eq!(first("page width full"), Some(Command::PageWidth(PageWidth::Full)));
        assert!(!p.items.iter().any(|item| item.command == Command::PageWidth(PageWidth::Standard)));
        assert_eq!(first("export pdf"), Some(Command::ExportPdf));
        assert_eq!(first("export markdown"), Some(Command::ExportMarkdown));
        assert_eq!(first("print"), Some(Command::Print));
        assert_eq!(first("new note"), Some(Command::NewNote));
        assert_eq!(first("new folder"), Some(Command::NewFolder));
        assert_eq!(first("new board"), Some(Command::NewBoard));
        assert_eq!(first("new database"), Some(Command::NewTable));
        assert_eq!(first("open file"), Some(Command::OpenFile));
        assert_eq!(first("split right"), Some(Command::SplitRight));
        assert_eq!(first("split down"), Some(Command::SplitDown));
        assert_eq!(first("close other tabs"), Some(Command::CloseOtherTabs));
        assert_eq!(first("reading mode"), Some(Command::ReadMode(true)));
        assert_eq!(first("focus mode"), Some(Command::FocusMode(true)));
        assert_eq!(first("vim mode"), Some(Command::ToggleVim));
        assert_eq!(first("dark mode"), Some(Command::ToggleDarkMode));
    }

    #[test]
    fn palette_finds_only_available_commands() {
        let mut p = Palette { items: document_items(true, Some(false)), ..Default::default() };
        p.items.push(delete_item());
        p.items.extend(setting_items());
        let first = |q| p.matches(q).first().map(|&i| p.items[i].command);
        assert_eq!(first(""), Some(Command::Rename));
        assert_eq!(first("rnm"), Some(Command::Rename));
        assert_eq!(first("DEL"), Some(Command::Delete));
        assert_eq!(first("md"), Some(Command::Convert(true)));
        assert_eq!(first("convert quiet"), None);
        assert_eq!(first("copy path"), Some(Command::CopyPath));
        assert_eq!(first("no such command"), None);
        assert_eq!(first("shortcut settings"), Some(Command::Settings(NAV.iter().position(|&p| p == Some(Page::Shortcuts)).unwrap())));
        for (i, page) in NAV.iter().enumerate() {
            assert_eq!(first(page.map_or("trash", Page::title)), Some(Command::Settings(i)));
        }
        let commands = |writable, md| document_items(writable, md).into_iter().map(|item| item.command).collect::<Vec<_>>();
        assert_eq!(commands(false, Some(true)), [Command::CopyPath]);
        assert_eq!(commands(true, None), [Command::Rename, Command::CopyPath]);
        assert_eq!(commands(true, Some(true)), [Command::Rename, Command::Convert(false), Command::CopyPath]);
    }
}
