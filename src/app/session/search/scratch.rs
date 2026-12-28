//! The command palette targets the document in front, never a lingering sidebar selection.
use crate::app::Workspace;
use crate::l10n::{display_title, tr};
use crate::search::scratch::{Ask, Command, Item, Palette};
use crate::settings::{NAV, Page};
use crate::shell::View;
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
    if w.store.quick_note_folder().is_some() {
        p.items.push(quick_note_item());
    }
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
        let writable = !e.meta.local() && !w.current_locked();
        let convertible = writable && e.meta.kind.is_doc() && !e.meta.html() && !e.meta.raw() && w.row_of(id) == *id;
        p.target = Some(id.clone());
        p.title = display_title(&e.title);
        p.items = document_items(writable, convertible.then_some(e.meta.markdown));
        p.items.push(pin_item(e.meta.pinned));
        if let Some(pinned) = w.editor.as_ref().and_then(|ed| ed.read(cx).catalogue_pinned()) {
            p.items.push(catalogue_item(pinned));
        }
    }
    p
}

pub(super) fn answer(w: &mut Workspace, ask: &Ask, window: &mut Window, cx: &mut Context<Workspace>) {
    let (cmd, target) = match ask {
        Ask::Open(query) => return open(w, query, window, cx),
        Ask::Documents => return w.open_search(window, cx),
        Ask::Run(cmd, target) => (*cmd, target),
    };
    w.close_search(window, cx);
    if w.confirm.is_some() { return }
    if cmd == Command::CollapseAll {
        if let Some(key) = target && active_top(w) == Some(key.as_str()) {
            let row = crate::shared_store::top_row(key);
            w.tops_act(crate::folder_tops::Act::CollapseAll { key: key.clone(), row }, window, cx);
        }
        return;
    }
    if cmd == Command::QuickNote {
        if w.store.quick_note_folder().is_some() {
            cx.defer(crate::app::quick_note::open);
        }
        return;
    }
    if let Command::Settings(i) = cmd {
        match NAV.get(i) {
            Some(Some(page)) => w.open_settings(*page, cx),
            Some(None) => w.show_view(View::Trash, cx),
            None => {}
        }
        return;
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
        Command::Convert(markdown) => w.ask_convert(id, markdown, window, cx),
        Command::CopyPath => crate::copy_path::copy(id, false, window, cx),
        Command::Pin(_) => w.toggle_pin(id, cx),
        Command::Catalogue(show) => if let Some(ed) = &w.editor {
            ed.update(cx, |ed, cx| ed.set_cat_pinned(show, cx));
        },
        Command::Delete => w.request_delete(id, true, window, cx),
        Command::Settings(_) | Command::CollapseAll | Command::QuickNote => unreachable!(),
    }
}

fn pin_item(pinned: bool) -> Item {
    if pinned {
        Item { command: Command::Pin(false), icon: "pin-off", label: tr("从“置顶”移除", "Unpin"), keywords: "unpin pin" }
    } else {
        Item { command: Command::Pin(true), icon: "pin", label: tr("添加到“置顶”", "Pin"), keywords: "pin" }
    }
}

fn catalogue_item(pinned: bool) -> Item {
    if pinned {
        Item { command: Command::Catalogue(false), icon: "catalogue-collapse", label: tr("收起目录", "Hide table of contents"), keywords: "hide toc outline table of contents" }
    } else {
        Item { command: Command::Catalogue(true), icon: "catalogue-list", label: tr("展开目录", "Show table of contents"), keywords: "show toc outline table of contents" }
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
    if writable {
        items.push(Item { command: Command::Delete, icon: "bin", label: tr("删除", "Delete"), keywords: "delete remove" });
    }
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
    fn palette_finds_only_available_commands() {
        let mut p = Palette { items: document_items(true, Some(false)), ..Default::default() };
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
        assert_eq!(commands(true, None), [Command::Rename, Command::CopyPath, Command::Delete]);
        assert_eq!(commands(true, Some(true)), [Command::Rename, Command::Convert(false), Command::CopyPath, Command::Delete]);
    }
}
