//! Scratch shares Vim's unnamed register with the regular system clipboard.

use super::Editor;
use crate::{clipboard, docxml, model::{Block, Document}};
use fdl_core::editor::vim::Register;
use gpui::{App, ClipboardEntry, ClipboardItem};

impl Editor {
    pub(super) fn write_vim_clipboard(&mut self, cx: &mut App) {
        let Some(reg) = self.vim.take_register_write() else { return };
        // Scripted deletions can run before the first `clip` command.
        if crate::devtools::scripted() {
            *clipboard::FAKE_CLIPBOARD.lock().unwrap() = Some(clipboard::FakeClipboard { text: plain_text(reg), ..Default::default() });
            return;
        }
        if reg.blocks.is_empty() {
            return clipboard::write_text(plain_text(reg), cx);
        }
        cx.write_to_clipboard(copied(reg, &self.img.with_local_copies(&reg.blocks)));
    }
}

fn plain_text(reg: &Register) -> String {
    // Vim represents a whole line with a final newline, including an empty line.
    let mut text = reg.text.clone();
    if reg.linewise { text.push('\n'); }
    text
}

fn copied(reg: &Register, local: &[Block]) -> ClipboardItem {
    let doc = Document { blocks: reg.blocks.clone(), ..Default::default() };
    clipboard::copied(plain_text(reg), docxml::serialize(&doc), local)
}

pub(super) fn read(cx: &App, markdown: bool) -> Register {
    let item = if crate::devtools::scripted() {
        clipboard::FAKE_CLIPBOARD.lock().unwrap().as_ref().map(|fake| ClipboardItem::new_string(fake.text.clone()))
    } else {
        cx.read_from_clipboard()
    };
    item.as_ref().map(|item| register(item, markdown)).unwrap_or_default()
}

fn register(item: &ClipboardItem, markdown: bool) -> Register {
    let Some(s) = item.entries().iter().find_map(|e| match e {
        ClipboardEntry::String(s) => Some(s),
        _ => None,
    }) else { return Register::default() };
    let mut text = s.text().replace("\r\n", "\n").replace('\r', "\n");
    let linewise = text.ends_with('\n');
    if linewise { text.pop(); }
    // Use the same DocxXML as ⌘C/⌘V. External text stays literal, even when it looks like Markdown.
    let mut blocks = s.metadata_json::<String>().and_then(|xml| docxml::parse(&xml).ok())
        .map(|doc| if markdown { crate::markdown::keepable(doc.blocks) } else { doc.blocks }).unwrap_or_default();
    if blocks.is_empty() && text.contains('\n') {
        blocks = text.split('\n').map(Block::text).collect();
    }
    Register { text, blocks, linewise }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BlockKind;
    use fdl_core::editor::{core::{Core, Pos, Selection}, vim::{VimKey, VimState}};

    fn editor(xml: &str) -> (Core, VimState) {
        let mut c = Core::new(docxml::parse(xml).unwrap());
        c.sel = Selection::caret(Pos::new(c.doc.blocks[0].id, 0));
        (c, VimState::default())
    }

    #[test]
    fn vim_clipboard_keeps_whole_lines_and_rich_text_across_editors() {
        let (mut c, mut v) = editor("<h2><b>제목</b> text</h2>");
        for ch in "yy".chars() { v.handle_key(&mut c, VimKey::char(ch)); }
        let reg = v.take_register_write().unwrap();
        let item = copied(reg, &reg.blocks);
        assert_eq!(item.text().unwrap(), "제목 text\n");
        let (mut other, mut vim) = editor("<p>ab</p>");
        vim.handle_key_with_register(&mut other, VimKey::char('p'), &mut |r| *r = register(&item, true));
        assert!(matches!(other.doc.blocks[1].kind, BlockKind::Heading { level: 2, .. }));
        assert!(other.doc.blocks[1].text.marks_at(0).bold);

        v.handle_key(&mut c, VimKey::char('v'));
        v.handle_key(&mut c, VimKey::char('y'));
        let reg = v.take_register_write().unwrap();
        let item = copied(reg, &reg.blocks);
        assert_eq!(item.text().unwrap(), "제");
        vim.handle_key_with_register(&mut other, VimKey::char('P'), &mut |r| *r = register(&item, false));
        assert_eq!(other.doc.blocks[1].text.text, "제제목 text");
    }

    #[test]
    fn vim_clipboard_external_text_replaces_stale_content_and_preserves_blank_lines() {
        let (mut c, mut v) = editor("<p>ab</p>");
        let mut put = |ch, text: &str| {
            let item = ClipboardItem::new_string(text.into());
            v.handle_key_with_register(&mut c, VimKey::char(ch), &mut |r| *r = register(&item, false));
        };
        put('p', "x");
        put('P', "");
        put('p', "# one\r\n\r\ntwo\r\n");
        assert_eq!(c.doc.blocks.iter().map(|b| b.text.text.as_str()).collect::<Vec<_>>(), ["axb", "# one", "", "two"]);
        assert!(c.doc.blocks.iter().all(|b| matches!(b.kind, BlockKind::Text)));
        assert_eq!(plain_text(&register(&ClipboardItem::new_string("\n".into()), false)), "\n");
    }

    #[test]
    fn vim_clipboard_put_in_code_keeps_the_last_empty_line() {
        let (mut c, mut v) = editor("<pre><code>first\nlast</code></pre>");
        let item = ClipboardItem::new_string("middle\n\n".into());
        v.handle_key_with_register(&mut c, VimKey::char('p'), &mut |r| *r = register(&item, false));
        assert_eq!(c.doc.blocks[0].text.text, "first\nmiddle\n\nlast");
    }
}
