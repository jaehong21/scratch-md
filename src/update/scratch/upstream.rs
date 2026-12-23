//! Read-only Quiet status for About. Release tags are cut on a separate
//! branch, so compare version numbers and main history independently.
use super::{button, cache, commit, compare, current_badge};
use crate::design::{Badge, Item, color};
use crate::l10n::tr;
use crate::update::{curl, newer};
use anyhow::{Context, Result, ensure};
use gpui::{App, Global, ParentElement, Task};

const REMOTE: &str = "https://github.com/s1dashu/quiet-md.git";
const LATEST: &str = "https://api.github.com/repos/s1dashu/quiet-md/releases/latest";
const NOTES: &str = "https://github.com/s1dashu/quiet-md/releases/latest";

enum Status {
    Checking,
    Checked { latest: Option<String>, behind: Option<u64> },
}
impl Global for Status {}

pub(super) fn checking(cx: &App) -> bool { matches!(cx.try_global::<Status>(), Some(Status::Checking)) }

fn parse_release(body: &[u8]) -> Result<String> {
    #[derive(serde::Deserialize)]
    struct Release { tag_name: String, draft: bool, prerelease: bool }
    let release: Release = serde_json::from_slice(body)?;
    let tag = release.tag_name.strip_prefix('v').unwrap_or(&release.tag_name);
    ensure!(!release.draft && !release.prerelease && tag.split('.').count() == 3
        && tag.split('.').all(|p| p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u64>().is_ok()), "Invalid Quiet release");
    Ok(tag.into())
}

pub(super) fn start(cx: &mut App) -> Task<Result<String>> {
    cx.set_global(Status::Checking);
    cx.background_executor().spawn(async {
        let body = curl(&["--max-time", "15", "--max-filesize", "1048576", "-H", "Cache-Control: no-cache", LATEST]).map_err(anyhow::Error::msg)?;
        parse_release(&body)
    })
}

pub(super) fn behind() -> Result<u64> {
    let build = commit().context("Unknown Scratch revision")?;
    let main = compare(&cache()?.join("history.git"), REMOTE, "refs/remotes/quiet/main", build)?;
    Ok(main.distance.context("No shared history with Quiet")?.1)
}

pub(super) fn finish(latest: Result<String>, behind: Result<u64>, cx: &mut App) {
    if let Err(e) = &latest { crate::logging::write(&format!("Quiet release: {e}")); }
    if let Err(e) = &behind { crate::logging::write(&format!("Quiet main: {e}")); }
    cx.set_global(Status::Checked { latest: latest.ok(), behind: behind.ok() });
    cx.refresh_windows();
}

fn summary(latest: Option<&str>, behind: Option<u64>) -> (Badge, String) {
    let base = env!("CARGO_PKG_VERSION");
    let failed = || Badge::colored(format!("•  {}", tr("检查失败", "Check failed")), (color::warning_soft(), color::warning_foreground()));
    if latest.is_none() && behind.is_none() {
        return (failed(), tr("无法检查 Quiet 的版本和提交。", "Could not check Quiet releases or commits.").into())
    }
    let (badge, version) = match latest {
        Some(v) if newer(v, base) => (Badge::chip(format!("•  {}", tr("新发布", "New release")), 0), format!("{base} → {v}")),
        Some(v) if newer(base, v) => (Badge::secondary(tr("领先于发布版", "Ahead of release")), crate::localized_format!("最新发布版 {v}", "Latest release {v}")),
        Some(_) => (current_badge(tr("最新发布版", "Latest release")), crate::localized_format!("基于 {base}", "Based on {base}")),
        None => (failed(), tr("无法检查最新发布版", "Latest release unavailable").into()),
    };
    let history = match behind {
        Some(0) => tr("已包含 Quiet 的 main 分支的所有提交", "Includes all Quiet main commits").into(),
        Some(n) => crate::localized_count!(n, "落后于 Quiet 的 main 分支 {n} 个提交", "{n} commit behind Quiet main", "{n} commits behind Quiet main"),
        None => tr("无法比较 Quiet 的 main 分支", "Could not compare with Quiet main").into(),
    };
    (badge, format!("{version} · {history}"))
}

pub(super) fn row(cx: &App) -> Item {
    let (badge, detail) = match cx.try_global::<Status>() {
        Some(Status::Checked { latest, behind }) => summary(latest.as_deref(), *behind),
        _ => (Badge::secondary(tr("正在检查…", "Checking…")), tr("正在检查 Quiet 的发布版和提交…", "Checking Quiet releases and commits…").into()),
    };
    let notes = button("quiet-releases", format!("{}  ↗", tr("发布说明", "Release notes")))
        .on_click(|_, _, cx| { crate::urls::open(cx, NOTES); });
    Item::new(tr("Quiet 上游", "Quiet upstream")).badge(badge).description(Some(detail)).child(notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_and_commit_status_survive_independent_lookup_failures() {
        let base = env!("CARGO_PKG_VERSION");
        let (_, current) = summary(Some(base), Some(731));
        assert!(current.contains(base) && current.contains("731") && !current.contains('→'));
        let (_, new) = summary(Some("999.0.0"), None);
        assert!(new.contains(&format!("{base} → 999.0.0")));
        let (_, commits) = summary(None, Some(731));
        assert!(commits.contains("731") && !commits.contains(base));
        let (_, failed) = summary(None, None);
        assert_ne!(commits, failed);
    }

    #[test]
    fn only_stable_numeric_release_tags_are_comparable() {
        let parse = |tag: &str, draft: bool, prerelease: bool| parse_release(serde_json::json!({
            "tag_name": tag, "draft": draft, "prerelease": prerelease,
        }).to_string().as_bytes());
        assert_eq!(parse("v0.2.16", false, false).unwrap(), "0.2.16");
        assert!(parse("0.2.17", true, false).is_err());
        assert!(parse("0.2.17", false, true).is_err());
        for tag in ["v0.2.17-rc1", "v0.2", "v0..3", "v0.2.17/other", "v0.2.+1"] {
            assert!(parse(tag, false, false).is_err(), "{tag}");
        }
        assert!(parse_release(br#"{"message":"rate limited"}"#).is_err());
    }
}
