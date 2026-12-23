//! Scratch only checks GitHub on About. Keep this independent of Quiet's
//! release feed, policy, rollback, and periodic checks.
mod upstream;

use crate::design::{Badge, Button, ButtonSize, Item, alpha, chip, rows::group};
use crate::l10n::tr;
use anyhow::{Context, Result, ensure};
use gpui::{App, Div, Global, IntoElement, ParentElement, div};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const REVISION: Option<&str> = option_env!("SCRATCH_REVISION");
const REMOTE: &str = "https://github.com/jaehong21/scratch-md.git";

fn sha(s: &str) -> bool { s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()) }
fn commit() -> Option<&'static str> { REVISION.map(|s| s.trim_end_matches("-dirty")).filter(|s| sha(s)) }

pub fn version() -> String {
    let hash = commit().map_or_else(|| tr("提交未知", "unknown commit"), |s| &s[..8]);
    let quiet = env!("CARGO_PKG_VERSION");
    if REVISION.is_some_and(|s| s.ends_with("-dirty")) {
        crate::localized_format!("Quiet {quiet}  ·  Scratch {hash}（含本地修改）", "Quiet {quiet}  ·  Scratch {hash} (modified)")
    } else { format!("Quiet {quiet}  ·  Scratch {hash}") }
}

enum State {
    Checking,
    Current,
    Available { target: String, distance: Option<(u64, u64)> },
    Building(String),
    Restarting,
    Failed(Failure),
}
impl Global for State {}

// Keep the failure until the next check. Render it in the current language
// even if the user switched languages while a build was running.
enum Failure { UnknownCommit, InstalledOnly, WrongBundle, Changed, Build(PathBuf), Log }

impl Failure {
    fn logged(error: impl std::fmt::Display) -> Self {
        crate::logging::write(&format!("Scratch update: {error}"));
        Self::Log
    }

    fn message(&self) -> String {
        match self {
            Self::UnknownCommit => tr("无法确定此版本的提交。", "Could not identify this build’s commit.").into(),
            Self::InstalledOnly => tr("请从 /Applications/Scratch.app 启动后再更新。", "Run /Applications/Scratch.app to update.").into(),
            Self::WrongBundle => tr("应用标识符与 Scratch 不符。", "The app’s bundle identifier does not match Scratch.").into(),
            Self::Changed => tr("安装的应用或签名团队已更改。", "The installed app or signing team changed.").into(),
            Self::Build(log) => crate::localized_format!("构建失败。请查看日志 {}", "Build failed. See {}", log.display()),
            Self::Log => crate::localized_format!("详情请查看日志 {}", "For details, see {}", crate::logging::path().display()),
        }
    }
}

impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self { Self::logged(e) }
}

fn cache() -> std::io::Result<PathBuf> {
    if std::env::var_os("QUIET_MD_HOME").is_some() {
        return Ok(fdl_core::app_dirs::local_data_dir().join("builds"))
    }
    Ok(dirs::cache_dir().ok_or_else(|| std::io::Error::other("Missing cache directory"))?.join("scratch-md/builds"))
}

// Only commit objects, in a private bare repository. Never fetch into a user's
// checkout or ask GitHub to resolve a potentially unpublished local build.
struct Comparison { target: String, distance: Option<(u64, u64)> }

fn compare(history: &Path, remote: &str, tracking: &str, build: &str) -> Result<Comparison> {
    ensure!(sha(build), "Unknown build revision");
    std::fs::create_dir_all(history)?;
    let git = |args: &[&str]| -> Result<String> {
        let out = Command::new("/usr/bin/git").current_dir(history)
            .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE")
            .env("GIT_TERMINAL_PROMPT", "0").env("GIT_NO_LAZY_FETCH", "1")
            .args(["-c", "http.lowSpeedLimit=100", "-c", "http.lowSpeedTime=20"])
            .args(args).output()?;
        ensure!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr).trim());
        Ok(String::from_utf8(out.stdout)?.trim().into())
    };
    if !history.join("HEAD").exists() { git(&["init", "--bare", "--quiet"])?; }
    git(&["fetch", "--quiet", "--no-tags", "--filter=tree:0", remote, &format!("+refs/heads/main:{tracking}")])?;
    let target = git(&["rev-parse", "--verify", tracking])?;
    ensure!(sha(&target), "Invalid main revision");
    let distance = if target == build { Some((0, 0)) } else if git(&["merge-base", build, &target]).is_ok() {
        let counts = git(&["rev-list", "--left-right", "--count", &format!("{build}...{target}")])?;
        let (ahead, behind) = counts.split_once('\t').context("Missing commit counts")?;
        Some((ahead.parse()?, behind.parse()?))
    } else { None };
    Ok(Comparison { target, distance })
}

fn lookup(history: &Path, remote: &str, build: &str) -> Result<State> {
    let Comparison { target, distance } = compare(history, remote, "refs/remotes/scratch/main", build)?;
    if target == build { Ok(State::Current) } else { Ok(State::Available { target, distance }) }
}

fn set(state: State, cx: &mut App) {
    cx.set_global(state);
    cx.refresh_windows();
}

pub fn check(cx: &mut App) {
    if matches!(cx.try_global::<State>(), Some(State::Checking | State::Building(_) | State::Restarting)) || upstream::checking(cx) { return }
    let release = upstream::start(cx);
    set(State::Checking, cx);
    let task = cx.background_executor().spawn(async {
        let build = commit().ok_or(Failure::UnknownCommit)?;
        lookup(&cache()?.join("history.git"), REMOTE, build).map_err(Failure::logged)
    });
    cx.spawn(async move |cx| {
        let state = task.await.unwrap_or_else(State::Failed);
        cx.update(|cx| set(state, cx));
        // Serialize fetches into the same bare cache. Scratch is already usable
        // while Quiet checks which commits are missing from the installed build.
        let behind = cx.background_executor().spawn(async { upstream::behind() }).await;
        let latest = release.await;
        cx.update(|cx| upstream::finish(latest, behind, cx));
    }).detach();
}

fn stage(app: &Path, revision: &str) -> Result<PathBuf, Failure> {
    use std::os::unix::fs::MetadataExt;
    if app != Path::new("/Applications/Scratch.app") || app.is_symlink() { return Err(Failure::InstalledOnly) }
    let original = std::fs::metadata(app)?.ino();
    let id = Command::new("/usr/bin/plutil").args(["-extract", "CFBundleIdentifier", "raw"]).arg(app.join("Contents/Info.plist")).output()?;
    if !id.status.success() || String::from_utf8_lossy(&id.stdout).trim() != crate::APP_ID { return Err(Failure::WrongBundle) }
    let cache = cache()?;
    super::private_dir(&cache).map_err(Failure::logged)?;
    let ready = cache.join(format!("Scratch-{}-{revision}.app", std::process::id()));
    let log = crate::logging::dir().join("update.log");
    let file = std::fs::File::create(&log)?;
    let mut cmd = Command::new("/bin/bash");
    cmd.arg("-c").arg(include_str!("../../scripts/scratch/stage-update.sh")).arg("stage-update")
        .arg(revision).arg(&cache).arg(&ready).arg(REMOTE)
        .stdin(Stdio::null()).stdout(file.try_clone()?).stderr(file);
    let team = super::team(app);
    if team.is_none() { cmd.env("SCRATCH_SIGN_IDENTITY", "-"); }
    if !cmd.status()?.success() { return Err(Failure::Build(log)) }
    // Builds can run for minutes. Do not replace a different installation.
    if !std::fs::symlink_metadata(app).is_ok_and(|m| m.ino() == original) || super::team(&ready) != team {
        let _ = std::fs::remove_dir_all(&ready);
        return Err(Failure::Changed)
    }
    Ok(ready)
}

fn install(cx: &mut App) {
    let Some(State::Available { target, .. }) = cx.try_global::<State>() else { return };
    let target = target.clone();
    set(State::Building(target.clone()), cx);
    let task = cx.background_executor().spawn(async move {
        stage(&super::app_bundle().ok_or(Failure::InstalledOnly)?, &target)
    });
    cx.spawn(async move |cx| {
        let result = task.await.and_then(|path| {
            super::start_installer(&path).map_err(|e| {
                let _ = std::fs::remove_dir_all(path);
                Failure::logged(e)
            })
        });
        cx.update(|cx| match result {
            Err(e) => set(State::Failed(e), cx),
            Ok(()) => {
                crate::platform::RESTARTING.store(true, std::sync::atomic::Ordering::Relaxed);
                set(State::Restarting, cx);
                cx.defer(|cx| if let Some(host) = super::HOST.get() { (host.quit)(cx) });
            }
        });
    }).detach();
}

fn button(id: &'static str, label: impl Into<gpui::SharedString>) -> Button {
    Button::outline(id).sized(ButtonSize::Sm).label(label)
}

pub fn row(cx: &App) -> Div {
    let refresh = || button("scratch-check", tr("检查更新", "Check Now")).disabled(upstream::checking(cx)).on_click(|_, _, cx| check(cx));
    let (title, detail, action): (String, Option<String>, _) = match cx.try_global::<State>() {
        None | Some(State::Checking) => (tr("正在检查 Scratch 的 main 分支…", "Checking Scratch main…").into(), None, None),
        Some(State::Current) => (tr("Scratch 的 main 分支", "Scratch main").into(), Some(tr("安装的版本与最新提交一致。", "The installed build matches the latest commit.").into()), Some(refresh())),
        Some(State::Available { target, distance }) => {
            let title = match *distance {
                None => tr("无法将此提交与 Scratch 的 main 分支比较", "This commit is outside the available main history").into(),
                Some((0, n)) => crate::localized_count!(n, "落后于 Scratch 的 main 分支 {n} 个提交", "{n} commit behind Scratch main", "{n} commits behind Scratch main"),
                Some((a, b)) => crate::localized_format!("与 Scratch 的 main 分支相比，领先 {a} 个提交，落后 {b} 个提交", "Scratch main · {a} ahead · {b} behind"),
            };
            let short = &target[..8];
            let detail = crate::localized_format!("在本机构建 {short}，保存打开的文档并重启。", "Build {short} locally, save open notes and restart.");
            let label = if matches!(distance, Some((0, _))) { tr("更新 Scratch", "Update Scratch") } else { tr("切换到 main 分支", "Switch to main") };
            (title, Some(detail), Some(button("scratch-build", label).on_click(|_, _, cx| install(cx))))
        }
        Some(State::Building(target)) => {
            let short = &target[..8];
            let title = crate::localized_format!("正在构建 Scratch {short}…", "Building Scratch {short}…");
            (title, Some(tr("构建完成后，Scratch 会自动保存文档并重启。", "Scratch will save and restart when the build finishes.").into()), None)
        }
        Some(State::Restarting) => (tr("正在重启 Scratch…", "Restarting Scratch…").into(), None, None),
        Some(State::Failed(e)) => (tr("更新失败", "Update failed").into(), Some(e.message()), Some(refresh())),
    };
    let mut scratch = Item::new(title).description(detail).child(div().children(action));
    if matches!(cx.try_global::<State>(), Some(State::Current)) {
        scratch = scratch.badge(current_badge(tr("最新", "Up to date")));
    }
    group("scratch-update", None, vec![scratch.into_any_element(), upstream::row(cx).into_any_element()])
}

fn current_badge(label: &str) -> Badge {
    let (fill, text) = chip::slot(17); // teal
    Badge::colored(format!("•  {label}"), (alpha(fill, 0.45), text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_against_fresh_main_and_never_reports_a_failed_fetch_as_current() {
        let dir = fdl_core::vfs::TestDir::new("scratch-update");
        let history = dir.join("history.git");
        let origin = dir.join("fixture.git");
        std::fs::create_dir(&origin).unwrap();
        let remote = origin.to_str().unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("/usr/bin/git").current_dir(&origin)
                .args(["-c", "user.name=Test", "-c", "user.email=test@example.org", "-c", "core.hooksPath=/dev/null"])
                .args(args).output().unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        git(&["init", "--bare", "--quiet"]);
        let tree = git(&["mktree"]);
        let first = git(&["commit-tree", &tree, "-m", "first"]);
        git(&["update-ref", "refs/heads/main", &first]);
        assert!(matches!(lookup(&history, remote, &first), Ok(State::Current)));
        let second = git(&["commit-tree", &tree, "-p", &first, "-m", "second"]);
        git(&["update-ref", "refs/heads/main", &second]);
        assert!(matches!(lookup(&history, remote, &first), Ok(State::Available { target, distance: Some((0, 1)) }) if target == second));
        assert!(matches!(lookup(&history, remote, &"f".repeat(40)), Ok(State::Available { distance: None, .. })));
        git(&["update-ref", "refs/heads/main", &first]);
        assert!(matches!(lookup(&history, remote, &second), Ok(State::Available { distance: Some((1, 0)), .. })));
        // Quiet diverged after the shared commit. Count only Quiet's side,
        // then compare again after the fork has merged it.
        let quiet = git(&["commit-tree", &tree, "-p", &first, "-m", "upstream"]);
        let merged = git(&["commit-tree", &tree, "-p", &second, "-p", &quiet, "-m", "sync"]);
        git(&["update-ref", "refs/heads/main", &merged]);
        assert!(matches!(lookup(&history, remote, &second), Ok(State::Available { .. })));
        git(&["update-ref", "refs/heads/main", &quiet]);
        let upstream = |build| compare(&history, remote, "refs/remotes/quiet/main", build);
        assert_eq!(upstream(&second).unwrap().distance, Some((1, 1)));
        assert_eq!(upstream(&merged).unwrap().distance, Some((2, 0)));
        assert_eq!(git(&["-C", history.to_str().unwrap(), "rev-parse", "refs/remotes/scratch/main"]), merged);
        std::fs::remove_dir_all(&origin).unwrap();
        assert!(upstream(&merged).is_err());
        assert!(lookup(&history, remote, &first).is_err());
        assert!(stage(&dir.join("Scratch.app"), &second).is_err());
    }
}
