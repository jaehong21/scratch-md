//! Paths are computed only. These checks never open a real library or Keychain.
#![cfg(all(feature = "scratch", target_os = "macos"))]

use fdl_core::{app_dirs, app_url, store::Store, top_folders::TopFolders};

#[test]
fn scratch_uses_its_own_folder_list_and_library_pointer() {
    let data = app_dirs::data_local().unwrap().join("scratch-md");
    assert_eq!(Store::location_file(), data.join("library.json"));
    assert_eq!(TopFolders::loose_dir(), data.join("loose-files"));
    if std::env::var_os("QUIET_MD_FOLDERS").is_none() {
        assert_eq!(TopFolders::list_file(), data.join("folders.json"));
    }
}

#[test]
fn scratch_links_only_navigate_in_scratch() {
    assert_eq!(app_url::Target::Trash.to_url(), "scratchmd://open?view=trash");
    assert_eq!(app_url::Target::parse("ScratchMD://open?view=trash"), Ok(app_url::Target::Trash));
    assert!(app_url::Target::parse("quietmd://open?view=trash").is_err());
    assert!(app_url::Target::parse("scratchmd://open?doc=d&run=x").is_err());
}
