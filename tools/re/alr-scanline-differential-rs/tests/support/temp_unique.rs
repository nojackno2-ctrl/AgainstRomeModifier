use std::{cell::RefCell, fs, path::{Path, PathBuf}, sync::atomic::{AtomicU64, Ordering}, time::{SystemTime, UNIX_EPOCH}};

/// 目前測試執行緒建立的暫存路徑。libtest 每個測試各用一個執行緒，執行緒結束時
/// （包含測試 panic）會釋放此值並清除路徑，因此呼叫端不需自行處理失敗路徑。
struct Cleanup(RefCell<Vec<PathBuf>>);

impl Drop for Cleanup {
    fn drop(&mut self) {
        for path in self.0.get_mut().drain(..).rev() {
            // 盡力清除；測試可能已自行刪除，或仍有子行程占用檔案。
            let _ = if path.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
        }
    }
}

thread_local! {
    static CLEANUP: Cleanup = const { Cleanup(RefCell::new(Vec::new())) };
}

/// 登記由目前測試擁有的暫存路徑，測試執行緒結束時自動刪除。
#[allow(dead_code)]
pub fn track(path: PathBuf) -> PathBuf {
    CLEANUP.with(|cleanup| cleanup.0.borrow_mut().push(path.clone()));
    path
}

pub fn under(base: &Path, label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    fs::create_dir_all(base).expect("建立測試根目錄");
    loop {
        let path = base.join(format!("{label}-{}-{}-{}", std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).expect("取得測試時間").as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)));
        match fs::create_dir(&path) {
            Ok(()) => return track(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("建立測試目錄 {}: {error}", path.display()),
        }
    }
}

#[allow(dead_code)]
pub fn dir(label: &str) -> PathBuf {
    under(&std::env::temp_dir(), label)
}
