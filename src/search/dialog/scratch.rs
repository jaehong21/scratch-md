//! Scratch's command mode shares the search field, focus, selection and scroll handle.
use super::*;
use crate::design::{self, Kbd, KbdGroup, MenuItem, MenuLabel};
use crate::l10n::tr;
use crate::store::PageWidth;
use fdl_core::board::fuzzy::{fuzzy_match, palette_query};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Rename,
    Duplicate,
    Convert(bool),
    CopyPath,
    CopyRelativePath,
    CopyMarkdown,
    RevealInFinder,
    Pin(bool),
    Lock(bool),
    OpenInNewWindow,
    Catalogue(bool),
    Refs(bool),
    PageWidth(PageWidth),
    ExportPdf,
    ExportMarkdown,
    Print,
    Delete,
    ReadMode(bool),
    FocusMode(bool),
    ToggleTypewriter,
    ToggleParagraphFocus,
    ToggleVim,
    ToggleDarkMode,
    ToggleSidebar,
    RevealInSidebar,
    ToggleLayout,
    ToggleShortcuts,
    NewNote,
    NewFolder,
    NewBoard,
    NewTable,
    OpenFile,
    CollapseAll,
    QuickNote,
    SplitRight,
    SplitDown,
    CloseOtherTabs,
    Settings(usize),
}

impl Command {
    fn is_document(self) -> bool {
        matches!(
            self,
            Self::Rename | Self::Duplicate | Self::Convert(_) | Self::CopyPath
                | Self::CopyRelativePath | Self::CopyMarkdown | Self::RevealInFinder
                | Self::Pin(_) | Self::Lock(_) | Self::OpenInNewWindow
                | Self::Catalogue(_) | Self::Refs(_) | Self::PageWidth(_)
                | Self::ExportPdf | Self::ExportMarkdown | Self::Print | Self::Delete
        )
    }
}

pub(crate) enum Ask {
    Open(String),
    Documents,
    Run(Command, Option<String>),
}

pub(crate) struct Item {
    pub command: Command,
    pub icon: &'static str,
    pub label: &'static str,
    pub keywords: &'static str,
}

impl Item {
    fn settings(&self) -> bool { matches!(self.command, Command::Settings(_)) }
    fn global(&self) -> bool { !self.command.is_document() && self.command != Command::CollapseAll }

    fn group(&self) -> [&'static str; 2] {
        match self.command {
            Command::Settings(_) => [tr("设置", "Settings"), "settings"],
            Command::CollapseAll => [tr("顶层文件夹", "Top-level folder"), "folder"],
            Command::QuickNote | Command::SplitRight | Command::SplitDown | Command::CloseOtherTabs => [tr("窗口", "Window"), "window"],
            Command::NewNote | Command::NewFolder | Command::NewBoard | Command::NewTable | Command::OpenFile => [tr("文件", "File"), "file"],
            Command::ReadMode(_) | Command::FocusMode(_) | Command::ToggleTypewriter | Command::ToggleParagraphFocus
                | Command::ToggleVim | Command::ToggleDarkMode | Command::ToggleSidebar | Command::RevealInSidebar
                | Command::ToggleLayout | Command::ToggleShortcuts => [tr("视图", "View"), "view"],
            _ => [tr("文档", "Document"), "document"],
        }
    }
}

#[derive(Default)]
pub(crate) struct Palette {
    pub target: Option<String>,
    pub title: String,
    pub top: Option<(String, String)>, // key and display title
    pub items: Vec<Item>,
}

impl Palette {
    fn run(&self, command: Command) -> Ask {
        let target = if command == Command::CollapseAll {
            self.top.as_ref().map(|(key, _)| key.clone())
        } else if command.is_document() {
            self.target.clone()
        } else {
            None
        };
        Ask::Run(command, target)
    }

    // Rank words independently: "settings shortcuts" and "shortcuts settings" both work.
    pub(crate) fn matches(&self, query: &str) -> Vec<usize> {
        if query.trim().is_empty() { return (0..self.items.len()).collect() }
        let words: Vec<_> = query.split_whitespace().map(palette_query).collect();
        let mut hits: Vec<_> = self.items.iter().enumerate().filter_map(|(i, item)| {
            let group = item.group();
            let terms: Vec<_> = [item.label].into_iter().chain(item.keywords.split_whitespace()).chain(group).map(palette_query).collect();
            let score = words.iter().try_fold(0., |sum, w| {
                terms.iter().filter_map(|term| fuzzy_match(w, term)).reduce(f64::max).map(|best| sum + best)
            })?;
            Some((i, score))
        }).collect();
        hits.sort_by(|a, b| b.1.total_cmp(&a.1));
        hits.into_iter().map(|(i, _)| i).collect()
    }

    // Group headings are children of the scrolling list too. With a query, keep score order.
    fn heading(&self, hits: &[usize], row: usize, grouped: bool) -> bool {
        grouped && (row == 0 || self.items[hits[row - 1]].group() != self.items[hits[row]].group())
    }
}

impl SearchDialog {
    pub(crate) fn in_palette(&self) -> bool { self.palette.is_some() }

    pub(crate) fn show_palette(&mut self, palette: Palette, query: &str, cx: &mut Context<Self>) {
        self.field.update(cx, |f, cx| {
            f.set_placeholder(tr("搜索命令…", "Search commands…"), cx);
            f.set_text(query, cx);
        });
        self.sel = (!palette.matches(query).is_empty()).then_some(0);
        self.palette = Some((crate::l10n::lang(), palette));
        cx.notify();
    }

    // Another window can change the interface language with this search still open.
    pub(crate) fn refresh_palette(&mut self, build: impl FnOnce(&App) -> Palette, cx: &mut Context<Self>) {
        if let Some((lang, p)) = &self.palette && *lang != crate::l10n::lang() {
            let mut updated = build(cx);
            if updated.target != p.target { updated.items.retain(Item::global); }
            let query = self.field.read(cx).text.clone();
            self.show_palette(updated, &query, cx);
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
    }

    pub(super) fn palette_event(&mut self, ev: &TextFieldEvent, cx: &mut Context<Self>) -> bool {
        let text = &self.field.read(cx).text;
        let Some((_, p)) = &self.palette else {
            if matches!(ev, TextFieldEvent::Changed) && let Some(query) = text.strip_prefix('>') {
                cx.emit(SearchAsk::Palette(Ask::Open(query.to_string())));
                return true;
            }
            return false;
        };
        let hits = p.matches(text);
        match ev {
            TextFieldEvent::Changed => {
                self.sel = (!hits.is_empty()).then_some(0);
                self.scroll.set_offset(point(px(0.), px(0.)));
            }
            TextFieldEvent::Up | TextFieldEvent::Down if !hits.is_empty() => {
                let step = if matches!(ev, TextFieldEvent::Up) { hits.len() - 1 } else { 1 };
                let next = (self.sel.unwrap_or(0) + step) % hits.len();
                self.sel = Some(next);
                let headings = (0..=next).filter(|&i| p.heading(&hits, i, text.trim().is_empty())).count();
                if next == 0 { self.scroll.set_offset(point(px(0.), px(0.))); }
                else { self.scroll.scroll_to_item(next + headings); }
            }
            TextFieldEvent::Submit => {
                if let Some(&i) = self.sel.and_then(|s| hits.get(s)) {
                    cx.emit(SearchAsk::Palette(p.run(p.items[i].command)));
                }
            }
            TextFieldEvent::BackspaceEmpty => cx.emit(SearchAsk::Palette(Ask::Documents)),
            TextFieldEvent::Cancel => cx.emit(SearchAsk::Close),
            _ => {}
        }
        cx.notify();
        true
    }

    pub(super) fn render_palette(&self, p: &Palette, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let query = &self.field.read(cx).text;
        let hits = p.matches(query);
        let grouped = query.trim().is_empty();
        let g = design::geo();
        let input = div().flex_none().h(px(46.)).px(px(16.)).flex().items_center().gap(px(12.))
            .child(icon("chevron-right", 16., Theme::icon_muted()))
            .child(div().flex_1().min_w_0().child(self.field.clone()))
            .child(Kbd::new("Esc"));
        let mut list = div().id("palette-list").flex_1().min_h_0().flex().flex_col().overflow_y_scroll()
            .track_scroll(&self.scroll).py(px(g.menu_pad)).px(px(4.));
        if hits.is_empty() {
            list = list.child(div().p(px(16.)).text_size(px(g.text)).text_color(Theme::text_caption())
                .child(tr("没有匹配的命令……", "No matching commands...")));
        }
        for (row, &i) in hits.iter().enumerate() {
            let item = &p.items[i];
            if p.heading(&hits, row, grouped) {
                list = list.child(MenuLabel::new(item.group()[0]));
            }
            let command = item.command;
            let shortcut = match command {
                Command::CopyPath => Some("workspace::CopyPath"),
                Command::CopyRelativePath => Some("workspace::CopyRelativePath"),
                Command::CopyMarkdown => Some("editor::CopyMarkdown"),
                Command::ReadMode(true) => Some("workspace::ReadMode"),
                Command::ReadMode(false) => Some("workspace::EditMode"),
                Command::FocusMode(_) => Some("workspace::ToggleFocus"),
                Command::ToggleTypewriter => Some("workspace::ToggleTypewriter"),
                Command::ToggleParagraphFocus => Some("workspace::ToggleParagraphFocus"),
                Command::ToggleVim => Some("workspace::ToggleVim"),
                Command::ToggleDarkMode => Some("workspace::ToggleDarkMode"),
                Command::ToggleSidebar => Some("workspace::ToggleSidebar"),
                Command::RevealInSidebar => Some("workspace::RevealInSidebar"),
                Command::ToggleLayout => Some("workspace::ToggleLayout"),
                Command::ToggleShortcuts => Some("workspace::ToggleShortcuts"),
                Command::NewNote => Some("workspace::NewDoc"),
                Command::OpenFile => Some("workspace::OpenFile"),
                Command::QuickNote => Some("quick_note::QuickNew"),
                _ => None,
            }
            .filter(|action| !crate::shortcuts::key_of(cx, action).is_empty());
            list = list.child(MenuItem::new(("palette-command", i)).icon(item.icon).label(item.label)
                .selected(self.sel == Some(row)).destructive(command == Command::Delete)
                .when_some(shortcut, |d, action| d.child(keycaps(action, cx)))
                .when(item.settings(), |d| d.child(icon("chevron-right", 14., Theme::icon_muted())))
                .on_mouse_move(cx.listener(move |d, _: &MouseMoveEvent, _, cx| {
                    if d.sel != Some(row) { d.sel = Some(row); cx.notify(); }
                }))
                .on_click(cx.listener(move |d, _, _, cx| {
                    if let Some((_, p)) = &d.palette { cx.emit(SearchAsk::Palette(p.run(command))); }
                })));
        }
        let selected = self.sel.and_then(|s| hits.get(s)).map(|&i| &p.items[i]);
        let target = match selected {
            Some(c) if c.global() => c.group()[0].to_string(),
            Some(c) if c.command == Command::CollapseAll => p.top.as_ref().map(|(_, title)| title.clone()).unwrap_or_default(),
            Some(_) => p.title.clone(),
            None => String::new(),
        };
        let footer = div().flex_none().h(px(36.)).px(px(14.)).flex().items_center().gap(px(14.))
            .border_t_1().border_color(Theme::line_divider()).rounded_b(px(g.dialog_r)).bg(Theme::bg_overlay())
            .text_size(px(g.text_xs)).text_color(Theme::text_caption()).whitespace_nowrap().overflow_hidden()
            .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().child(target))
            .child(div().id("palette-search").cursor_pointer().flex().items_center().gap(px(6.))
                .child(tr("搜索文档", "Search documents")).child(keycaps("workspace::FocusSearch", cx))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(SearchAsk::Palette(Ask::Documents)))))
            .child(div().flex().items_center().gap(px(5.)).child(Kbd::new("↑↓")).child(tr("选择", "Select")))
            .child(div().flex().items_center().gap(px(5.)).child(Kbd::new("↵")).child(tr("运行", "Run")));
        let size = window.viewport_size();
        // The input stays put while a shorter list draws the footer up underneath it.
        let chrome = 46. + 1. + 36. + g.menu_pad * 2.;
        let max = (chrome + design::menu::LABEL_H * 2. + g.menu_row_h * 9.).min((f32::from(size.height) - 80.).max(160.));
        let labels = (0..hits.len()).filter(|&i| p.heading(&hits, i, grouped)).count();
        let height = (chrome + design::menu::LABEL_H * labels as f32 + g.menu_row_h * hits.len().max(2) as f32).min(max);
        let dialog = Dialog::new("command-palette").w(px(540f32.min(f32::from(size.width) - 24.))).h(px(height)).p_0().gap_0()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(input).child(Separator::new())
            .child(div().relative().flex_1().min_h_0().flex().flex_col().child(self.scrollbar.make_room(list, 6.)).child(self.scrollbar.render(&self.scroll)))
            .child(footer);
        deferred(scrim().id("palette-mask").pb(px(max - height)).on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.emit(SearchAsk::Close)))
            .child(dialog)).with_priority(design::layer::DIALOG).into_any_element()
    }
}

fn keycaps(action: &str, cx: &App) -> KbdGroup {
    KbdGroup::new(crate::shortcuts::strokes(&crate::shortcuts::key_of(cx, action)))
}
