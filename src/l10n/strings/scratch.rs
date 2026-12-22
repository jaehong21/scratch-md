//! Scratch for macOS. 繁體中文, 日本語, 한국어, Français, Español, العربية, Türkçe, Tiếng Việt.
pub(super) const STRINGS: &[super::Row] = &[
    ("提交未知", ["提交不明", "コミット不明", "커밋 알 수 없음", "commit inconnu", "commit desconocido", "إيداع غير معروف", "bilinmeyen commit", "không rõ commit"]),
    ("Quiet {quiet}  ·  Scratch {hash}（含本地修改）", ["Quiet {quiet}  ·  Scratch {hash}（含本機修改）", "Quiet {quiet}  ·  Scratch {hash}（ローカルで変更あり）", "Quiet {quiet}  ·  Scratch {hash} (로컬 변경 포함)", "Quiet {quiet}  ·  Scratch {hash} (modifications locales)", "Quiet {quiet}  ·  Scratch {hash} (con cambios locales)", "Quiet {quiet}  ·  Scratch {hash} (مع تعديلات محلية)", "Quiet {quiet}  ·  Scratch {hash} (yerel değişikliklerle)", "Quiet {quiet}  ·  Scratch {hash} (có thay đổi cục bộ)"]),
    ("正在检查 Scratch 的 main 分支…", ["正在檢查 Scratch 的 main 分支…", "Scratch の main ブランチを確認中…", "Scratch main 확인 중…", "Vérification de la branche main de Scratch…", "Comprobando la rama main de Scratch…", "جارٍ التحقق من فرع main في Scratch…", "Scratch main dalı denetleniyor…", "Đang kiểm tra nhánh main của Scratch…"]),
    ("已是 Scratch 的 main 分支最新提交", ["已是 Scratch 的 main 分支最新提交", "Scratch の main ブランチの最新コミットです", "Scratch main 최신 커밋입니다", "Dernier commit de la branche main de Scratch", "Último commit de la rama main de Scratch", "تستخدم أحدث إيداع في فرع main في Scratch", "Scratch main dalındaki en son commit’i kullanıyorsunuz", "Đang dùng commit mới nhất trên nhánh main của Scratch"]),
    ("无法将此提交与 Scratch 的 main 分支比较", ["無法將此提交與 Scratch 的 main 分支比較", "このコミットは Scratch の main ブランチと比較できません", "이 빌드의 커밋을 Scratch main과 비교할 수 없습니다", "Impossible de comparer ce commit à la branche main de Scratch", "No se puede comparar este commit con la rama main de Scratch", "لا يمكن مقارنة هذا الإيداع بفرع main في Scratch", "Bu commit, Scratch main dalıyla karşılaştırılamıyor", "Không thể so sánh commit này với nhánh main của Scratch"]),
    ("落后于 Scratch 的 main 分支 {n} 个提交", ["比 Scratch 的 main 分支落後 {n} 個提交", "Scratch の main ブランチより {n} コミット遅れています", "Scratch main보다 {n}커밋 뒤처져 있습니다", "{n|one:# commit|other:# commits} de retard sur la branche main de Scratch", "{n|one:# commit|other:# commits} por detrás de la rama main de Scratch", "تتأخر عن فرع main في Scratch بمقدار {n|one:إيداع واحد|two:إيداعين|few:# إيداعات|many:# إيداعًا|other:# إيداع}", "Scratch main dalının {n} commit gerisindesiniz", "Chậm hơn nhánh main của Scratch {n} commit"]),
    ("与 Scratch 的 main 分支相比，领先 {a} 个提交，落后 {b} 个提交", ["與 Scratch 的 main 分支相比，領先 {a} 個提交，落後 {b} 個提交", "Scratch の main ブランチより {a} コミット先行、{b} コミット遅れ", "Scratch main 기준 {a}커밋 앞섬 · {b}커밋 뒤처짐", "Scratch main · {a|one:# commit|other:# commits} d’avance · {b|one:# commit|other:# commits} de retard", "Scratch main · {a|one:# commit|other:# commits} por delante · {b|one:# commit|other:# commits} por detrás", "مقارنة بفرع main في Scratch · تقدّم بمقدار {a|one:إيداع واحد|two:إيداعين|few:# إيداعات|many:# إيداعًا|other:# إيداع} · تأخّر بمقدار {b|one:إيداع واحد|two:إيداعين|few:# إيداعات|many:# إيداعًا|other:# إيداع}", "Scratch main dalına göre {a} commit ileride · {b} commit geride", "So với nhánh main của Scratch · đi trước {a} commit · chậm hơn {b} commit"]),
    ("在本机构建 {short}，保存打开的文档并重启。", ["在本機建置 {short}，儲存開啟的文件並重新啟動。", "{short} をローカルでビルドし、開いているドキュメントを保存して再起動します。", "로컬에서 {short} 빌드 후 문서를 저장하고 재시작합니다.", "Compiler {short} sur ce Mac, enregistrer les documents ouverts et redémarrer Scratch.", "Compilar {short} en este Mac, guardar los documentos abiertos y reiniciar Scratch.", "سيُبنى الإصدار {short} محليًا، ثم تُحفظ المستندات المفتوحة ويُعاد تشغيل Scratch.", "{short} bu Mac’te derlenecek, açık belgeler kaydedilecek ve Scratch yeniden başlatılacak.", "Biên dịch {short} trên máy này, lưu các tài liệu đang mở rồi khởi động lại Scratch."]),
    ("更新 Scratch", ["更新 Scratch", "Scratch をアップデート", "업데이트", "Mettre à jour Scratch", "Actualizar Scratch", "تحديث Scratch", "Scratch’i Güncelle", "Cập nhật Scratch"]),
    ("切换到 main 分支", ["切換到 main 分支", "main に切り替える", "main으로 전환", "Passer à main", "Cambiar a main", "التبديل إلى فرع main", "main Dalına Geç", "Chuyển sang main"]),
    ("正在构建 Scratch {short}…", ["正在建置 Scratch {short}…", "Scratch {short} をビルド中…", "Scratch {short} 빌드 중…", "Compilation de Scratch {short}…", "Compilando Scratch {short}…", "جارٍ بناء Scratch {short}…", "Scratch {short} derleniyor…", "Đang biên dịch Scratch {short}…"]),
    ("构建完成后，Scratch 会自动保存文档并重启。", ["建置完成後，Scratch 會自動儲存文件並重新啟動。", "ビルドが完了すると、Scratch はドキュメントを自動保存して再起動します。", "빌드가 끝나면 자동으로 저장하고 재시작합니다.", "Une fois la compilation terminée, Scratch enregistrera les documents et redémarrera.", "Cuando termine la compilación, Scratch guardará los documentos y se reiniciará.", "عند اكتمال البناء، سيحفظ Scratch المستندات تلقائيًا ثم يُعيد التشغيل.", "Derleme tamamlandığında Scratch belgeleri otomatik olarak kaydedip yeniden başlayacak.", "Khi biên dịch xong, Scratch sẽ tự động lưu tài liệu và khởi động lại."]),
    ("正在重启 Scratch…", ["正在重新啟動 Scratch…", "Scratch を再起動中…", "재시작 중…", "Redémarrage de Scratch…", "Reiniciando Scratch…", "جارٍ إعادة تشغيل Scratch…", "Scratch yeniden başlatılıyor…", "Đang khởi động lại Scratch…"]),
    ("无法确定此版本的提交。", ["無法判斷此版本的提交。", "このビルドのコミットを特定できませんでした。", "이 빌드의 커밋을 확인할 수 없습니다.", "Impossible d’identifier le commit de cette version.", "No se ha podido identificar el commit de esta versión.", "تعذّر تحديد إيداع هذا الإصدار.", "Bu sürümün commit’i belirlenemedi.", "Không xác định được commit của bản dựng này."]),
    ("请从 /Applications/Scratch.app 启动后再更新。", ["請從 /Applications/Scratch.app 啟動後再更新。", "/Applications/Scratch.app を起動してからアップデートしてください。", "/Applications/Scratch.app에서 업데이트할 수 있습니다.", "Ouvrez /Applications/Scratch.app pour effectuer la mise à jour.", "Abre /Applications/Scratch.app para actualizar.", "افتح /Applications/Scratch.app لإجراء التحديث.", "Güncellemek için /Applications/Scratch.app uygulamasını açın.", "Hãy mở /Applications/Scratch.app để cập nhật."]),
    ("应用标识符与 Scratch 不符。", ["App 識別碼與 Scratch 不符。", "アプリのバンドル識別子が Scratch と一致しません。", "앱의 번들 식별자가 Scratch와 일치하지 않습니다.", "L’identifiant du paquet de l’app ne correspond pas à celui de Scratch.", "El identificador de la app no coincide con el de Scratch.", "معرّف حزمة التطبيق لا يطابق معرّف Scratch.", "Uygulamanın paket kimliği Scratch ile eşleşmiyor.", "Mã định danh gói ứng dụng không khớp với Scratch."]),
    ("安装的应用或签名团队已更改。", ["已安裝的 App 或簽署團隊已變更。", "インストール済みのアプリまたは署名チームが変更されました。", "설치된 앱이나 서명 팀이 변경되었습니다.", "L’app installée ou l’équipe de signature a changé.", "Ha cambiado la app instalada o el equipo de firma.", "تغيّر التطبيق المثبّت أو فريق التوقيع.", "Yüklü uygulama veya imzalayan ekip değişti.", "Ứng dụng đã cài đặt hoặc nhóm ký đã thay đổi."]),
    ("构建失败。请查看日志 {}", ["建置失敗。請查看記錄檔 {}", "ビルドに失敗しました。ログを確認してください（{}）", "빌드에 실패했습니다. 다음 로그를 확인하세요. {}", "Échec de la compilation. Consultez le journal {}", "Error de compilación. Consulta el registro {}", "فشل البناء. راجع السجل {}", "Derleme başarısız oldu. {} günlük dosyasına bakın.", "Biên dịch thất bại. Xem nhật ký {}"]),
    ("详情请查看日志 {}", ["詳情請查看記錄檔 {}", "詳しくはログを確認してください（{}）", "자세한 내용은 다음 로그를 확인하세요. {}", "Pour en savoir plus, consultez le journal {}", "Consulta los detalles en el registro {}", "لمزيد من التفاصيل، راجع السجل {}", "Ayrıntılar için {} günlük dosyasına bakın.", "Xem chi tiết trong nhật ký {}"]),
];

#[cfg(test)]
mod tests {
    use crate::l10n::{Lang, get, refill};

    #[test]
    fn scratch_translations_are_registered_and_keep_commit_counts() {
        for lang in Lang::ALL {
            if matches!(lang, Lang::Zh | Lang::En) { continue }
            for (key, _) in super::STRINGS {
                assert!(get(lang, key).is_some_and(|s| !s.is_empty()), "{lang:?} missing {key}");
            }
            let text = refill(lang, "与 Scratch 的 main 分支相比，领先 {a} 个提交，落后 {b} 个提交", "与 Scratch 的 main 分支相比，领先 3 个提交，落后 17 个提交").unwrap();
            assert!(text.contains('3') && text.contains("17"), "{lang:?} {text}");
        }
        let behind = |lang, n| refill(lang, "落后于 Scratch 的 main 分支 {n} 个提交", &format!("落后于 Scratch 的 main 分支 {n} 个提交")).unwrap();
        assert!(behind(Lang::Fr, 1).starts_with("1 commit "));
        assert!(behind(Lang::Fr, 2).starts_with("2 commits "));
        assert!(behind(Lang::Ar, 2).contains("إيداعين"));
    }
}
