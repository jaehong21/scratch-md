//! A quick note can be a daily page or a single, fixed inbox.
use crate::shared_store::SharedStore;
use fdl_core::library_paths::file_name_for;
use gpui::App;

/// Match the unnumbered file, not the displayed title (numbered XML copies can share it).
/// The folder and title use the same date expansion as creation.
pub(in crate::app) fn existing(store: &SharedStore, path: &[String], title: &str) -> Option<String> {
    if title.trim().is_empty() { return None }
    let top = store.quick_note_folder()?;
    let dir = path.iter().map(|s| file_name_for(s)).collect::<Vec<_>>().join("/");
    let name = file_name_for(title);
    let stem = if dir.is_empty() { name } else { format!("{dir}/{name}") };
    let (md, xml) = store.listed(|folders| {
        let mut found = (None, None);
        if let Some((_, entries)) = folders.iter().find(|(key, _)| key == &top) {
            for e in entries {
                if e.meta.folder.is_some() || e.meta.local() || !e.meta.kind.is_doc() { continue }
                let Some((base, ext)) = e.meta.rel.rsplit_once('.') else { continue };
                if !base.eq_ignore_ascii_case(&stem) { continue }
                if ext.eq_ignore_ascii_case("md") { found.0 = Some(e.id.clone()); }
                if ext.eq_ignore_ascii_case("xml") { found.1 = Some(e.id.clone()); }
            }
        }
        found
    });
    // A change to Quick new needn't split an inbox. Only use the preference to break a tie.
    if md.is_some() && xml.is_some() {
        let markdown = store.top_path(&top).is_some_and(|p| fdl_core::markdown::markdown_by_default(&p.join(dir)));
        if !crate::prefs::quick_new_markdown_in(markdown) { return xml }
    }
    md.or(xml)
}

/// Check the live tabs before opening a window. A new window checks the fresh listing again.
pub(super) fn bring_forward(cx: &mut App) -> bool {
    let p = crate::prefs::prefs();
    if !p.quick_note_reuse { return false }
    let Some(store) = cx.try_global::<SharedStore>() else { return false };
    let (path, title) = super::destination(&p, crate::time::now());
    let Some(id) = existing(store, &path, &title) else { return false };
    let twins = store.twin_ids(&id);
    crate::app::workspaces(cx).into_iter().any(|h| h.update(cx, |w, window, cx| {
        let tab = std::iter::once(&id).chain(&twins).find_map(|i| w.tab_showing(i));
        if let Some(tab) = tab {
            if w.activate_tab(tab, window, cx) { w.focus_page(window, cx); }
        } else if w.opening.as_ref() != Some(&id) && w.downloading.as_ref() != Some(&id) {
            return false
        }
        crate::local_files::bring_forward(window, cx);
        true
    }).unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::Preferences;
    use fdl_core::{top_folders::TopFolders, vfs};

    #[test]
    fn quick_note_reuse_is_opt_in_and_survives_restart() {
        let mut prefs: Preferences = serde_json::from_str("{}").unwrap();
        assert!(!prefs.quick_note_reuse);
        prefs.quick_note_reuse = true;
        let saved = serde_json::to_vec(&prefs).unwrap();
        assert!(serde_json::from_slice::<Preferences>(&saved).unwrap().quick_note_reuse);
    }

    #[test]
    fn quick_note_reuses_only_the_original_in_the_selected_folder() {
        let dir = vfs::TestDir::new("scratch-daily").canonical();
        vfs::create_dir_all(dir.join("Scratch/2026")).unwrap();
        vfs::write(dir.join("Scratch/2026/2026.12.22.md"), "first entry").unwrap();
        vfs::write(dir.join("Scratch/2026/2026.12.22 (2).md"), "second entry").unwrap();
        vfs::write(dir.join("2026.12.22.md"), "different folder").unwrap();
        vfs::write(dir.join("Scratch/2026/Inbox.xml"), "<title>Inbox</title>\n<p>hello</p>").unwrap();
        let mut tops = TopFolders::transient();
        tops.add(&dir).unwrap();
        let mut store = SharedStore::with_top_folders(tops);
        store.list();
        let mut prefs = Preferences { quick_note_path: "Scratch/YYYY/".into(), quick_note_name: "YYYY.MM.DD".into(), ..Default::default() };
        let lookup = |store: &SharedStore, p: &Preferences, day| {
            let (path, title) = super::super::destination(p, crate::time::local_to_unix(2026, 12, day, 9, 0) as u64);
            existing(store, &path, &title).and_then(|id| store.file_path(&id))
        };
        let original = dir.join("Scratch/2026/2026.12.22.md");
        assert_eq!(lookup(&store, &prefs, 22), Some(original.clone()));
        assert_eq!(lookup(&store, &prefs, 23), None);
        vfs::remove_file(original).unwrap();
        store.list();
        assert_eq!(lookup(&store, &prefs, 22), None);
        prefs.quick_note_name = "[Inbox]".into();
        for day in [22, 23] {
            assert_eq!(lookup(&store, &prefs, day), Some(dir.join("Scratch/2026/Inbox.xml")));
        }
        prefs.quick_note_name.clear();
        assert_eq!(lookup(&store, &prefs, 22), None);
    }
}
