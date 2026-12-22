//! Scratch's optional arrow shortcuts.
use super::*;

impl Core {
    pub(super) fn arrow_typed(&mut self, typed: &str) -> bool {
        let p = self.sel.head;
        if !matches!(typed, "-" | ">") || !self.sel.is_collapsed() || p.block == TITLE || self.is_code(p.block) { return false; }
        let Some(t) = self.text_of(p.block) else { return false };
        let before = &t.text[..p.offset];
        let (source, arrow) = match typed {
            "-" if before.ends_with("<-") => ("<-", "←"),
            ">" if before.ends_with("<->") => ("<->", "↔"),
            ">" if before.ends_with("->") && !before.ends_with("-->") => ("->", "→"),
            ">" if before.ends_with("←>") && self.left_arrow.is_some() => ("←>", "↔"),
            _ => return false,
        };
        let from = p.offset - source.len();
        // Markdown applies its code mark only when the closing backtick is typed.
        if self.typing.md_shortcuts && before[..from].matches('`').count() % 2 == 1 { return false; }
        if !t.all_marks(from..p.offset, |m| !m.code) { return false; }
        let mut replacement = RichText::default();
        replacement.push(arrow, t.marks_at(p.offset - 1));
        let generation = self.generation;
        self.checkpoint(EditKind::Typing);
        self.text_mut(p.block).unwrap().replace(from..p.offset, &replacement);
        self.sel = Selection::caret(Pos::new(p.block, from + arrow.len()));
        self.left_arrow = (arrow == "←").then_some((self.generation, self.sel.head));
        self.note_text(generation, p.block);
        true
    }
}
