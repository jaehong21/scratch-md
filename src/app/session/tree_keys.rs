//! The window's side of the sidebar tree's keys (`tree_keys`): F6 into it, the cursor moved, a
//! folder folded, a row opened, renamed or its menu shown from the keys.
use crate::app::Workspace;
use gpui::*;
use crate::tree_keys::tree_step;

mod scratch;

impl Workspace {
    /// The tree and a folder's background share the window focus. Fields and editors own theirs.
    pub(crate) fn select_list(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        use crate::shell::View;
        let page = self.page_nav.handle.is_focused(window);
        if (!page && !self.focus.is_focused(window)) || self.layer_open(window) || self.rename.is_some()
            || self.row_menu.is_some() || self.create.read(cx).open.is_some() || self.doc_menu || self.mode_menu
            || self.history_open(cx) || self.focus_mode.on() { return false }
        let tree = !page && self.sidebar_open && self.batch.read(cx).tree_focus;
        let ids = if tree {
            self.sidebar_scope(cx)
        } else if self.view == View::Folder && let Some(folder) = self.folder_current.clone() {
            let entries = self.level_entries(Some(&folder), cx);
            if !matches!(self.page_view(&folder, &entries, cx), Some(crate::masonry::PageView::Grid | crate::masonry::PageView::List)) { return false }
            self.folder_scope(&folder, cx)
        } else { return false };
        if ids.is_empty() { return false }
        self.batch.update(cx, |b, _| b.select(ids));
        cx.notify();
        true
    }

    /// The row the cursor is on, among `rows`: where it was, else the open page's or folder's, else none.
    fn tree_at(&self, rows: &[(String, usize)], cx: &App) -> Option<usize> {
        let current = if self.notes.width > 0. { &self.notes.folder } else { &self.current };
        self.sidebar.read(cx).cursor_at(rows, current, &self.folder_current)
    }

    /// F6 into the sidebar: the keys here, the cursor on the open page's row (or where it was).
    pub(crate) fn enter_tree(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        #[cfg(feature = "scratch")]
        self.sidebar.update(cx, |s, _| s.pending_g = false);
        let rows = self.tree_rows(cx);
        let Some(i) = self.tree_at(&rows, cx).or((!rows.is_empty()).then_some(0)) else { return false };
        self.sidebar.update(cx, |s, _| s.cursor = Some(rows[i].0.clone()));
        self.tree_reveal(i, cx);
        self.batch.update(cx, |b, _| b.tree_focus = true);
        window.focus(&self.focus, cx);
        crate::design::focus::show(window);
        cx.notify();
        true
    }

    /// A key with the keys on the sidebar: true when the tree took it.
    pub(crate) fn tree_key(&mut self, k: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.sidebar_open || self.focus_mode.on() || self.rename.is_some() || self.row_menu.is_some() || self.create.read(cx).open.is_some() { return false }
        let m = &k.modifiers;
        let menu = (k.key == "f10" && m.shift && !m.platform && !m.control && !m.alt) || k.key == "menu";
        let mut key = k.key.as_str();
        let mut jump = None;
        let vim = cfg!(feature = "scratch") && crate::prefs::vim() && self.batch.read(cx).tree_focus;
        if vim && (self.layer_open(window) || self.doc_menu || self.mode_menu || self.history_open(cx)) { return false }
        if vim {
            match self.sidebar.update(cx, |s, _| scratch::motion(k, &mut s.pending_g)) {
                Some(scratch::Motion::Prefix) => return true,
                Some(scratch::Motion::Key(name)) => key = name,
                Some(scratch::Motion::Half(down)) => jump = Some(down),
                None if !menu && m.modified() => return false,
                None => {}
            }
        } else if !menu && m.modified() { return false }
        let rows = self.tree_rows(cx);
        let at = self.tree_at(&rows, cx);
        let id_at = |i: usize| rows[i].0.clone();
        if let Some(down) = jump {
            let height = f32::from(self.sidebar.read(cx).list_scroll.bounds().size.height);
            let count = ((height / crate::sidebar_drag::PITCH / 2.) as usize).max(1);
            let Some(i) = at else { return false };
            let next = if down { (i + count).min(rows.len() - 1) } else { i.saturating_sub(count) };
            self.sidebar.update(cx, |s, _| s.cursor = Some(id_at(next)));
            self.tree_reveal(next, cx);
            cx.notify();
            return true;
        }
        if vim && key == "enter" && let Some(i) = at {
            let id = &rows[i].0;
            if self.entries.iter().any(|e| &e.id == id && e.meta.folder.is_some() && e.note.is_none()) {
                key = if self.sidebar.read(cx).expanded.contains(id) { "left" } else { "right" };
            }
        }
        match key {
            "enter" | "space" | "f2" if at.is_some() => {
                let id = id_at(at.unwrap());
                if k.key == "f2" && crate::sidebar_tree::is_media(&id) { return true }
                match key {
                    "f2" => self.start_rename(&id, window, cx),
                    "space" => { self.sidebar_click(&id, window, cx); window.focus(&self.focus, cx); }
                    // Opening an already displayed document otherwise leaves focus in the tree.
                    _ if vim && self.view == crate::shell::View::Doc && self.current.as_deref() == Some(&self.note_or(&id)) => self.focus_page(window, cx),
                    _ => self.sidebar_click(&id, window, cx),
                }
                cx.notify();
                return true;
            }
            _ if menu => {
                let Some(i) = at else { return false };
                if crate::sidebar_tree::is_media(&rows[i].0) { return true }
                let Some(b) = self.tree_row_box(i, cx) else { return false };
                let pos = point(b.left() + px(24.), b.bottom());
                self.row_menu = Some(self.row_menu_at(id_at(i), pos, false, window));
                cx.notify();
                return true;
            }
            _ => {}
        }
        let depths: Vec<usize> = rows.iter().map(|r| r.1).collect();
        let Some(step) = tree_step(&depths, at, key, |i| self.tree_opens(&rows[i].0, cx), |i| self.sidebar.read(cx).expanded.contains(&rows[i].0)) else { return false };
        self.batch.update(cx, |b, _| b.tree_focus = true);
        match step {
            Ok(i) => { self.sidebar.update(cx, |s, _| s.cursor = Some(id_at(i))); self.tree_reveal(i, cx); }
            Err(open) => {
                let id = id_at(at.unwrap());
                if open { crate::folder_page::release_visits(Some(&id)); self.sidebar.update(cx, |s, _| s.expanded.insert(id.clone())); } else { self.sidebar.update(cx, |s, _| s.expanded.remove(&id)); }
                self.sidebar.update(cx, |s, _| s.cursor = Some(id));
            }
        }
        cx.notify();
        true
    }

    /// The row the focus ring goes on this frame, if any.
    pub(crate) fn tree_ring(&self, window: &Window, cx: &App) -> Option<String> {
        (crate::design::focus::visible() && self.focus.is_focused(window)).then(|| self.sidebar.read(cx).cursor.clone()).flatten()
    }
}
