use super::login_screen::Matches;
use serde::Serialize;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use windows::Win32::System::SystemInformation::GetLocalTime;

const CURRENT: &str = "lol-guide.jsonl";
const PREVIOUS: &str = "lol-guide.previous.jsonl";

// 只接受程序内的固定原因和匹配结果。禁止传入状态全文、配置、窗口标题或错误原文。
#[derive(Serialize)]
struct Entry {
    time: String,
    step: usize,
    reason: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    matches: Option<Matches>,
}

pub(super) struct Diagnostics {
    file: File,
    last: Option<(usize, &'static str, Option<Matches>)>,
}

impl Diagnostics {
    pub fn begin(dir: &Path) -> std::io::Result<Self> {
        fs::create_dir_all(dir)?;
        let current = dir.join(CURRENT);
        if current.try_exists()? {
            fs::rename(&current, dir.join(PREVIOUS))?;
        }
        let file = File::create_new(current)?;
        Ok(Self { file, last: None })
    }

    pub fn record(
        &mut self,
        step: usize,
        reason: &'static str,
        matches: Option<Matches>,
    ) -> Result<(), String> {
        if self.last == Some((step, reason, matches)) {
            return Ok(());
        }
        let t = unsafe { GetLocalTime() };
        let time = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
            t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds
        );
        let mut line = serde_json::to_vec(&Entry {
            time,
            step,
            reason,
            matches,
        })
        .map_err(|e| e.to_string())?;
        line.push(b'\n');
        self.file
            .write_all(&line)
            .map_err(|e| format!("无法写入本地引导诊断：{e}"))?;
        self.last = Some((step, reason, matches));
        Ok(())
    }

    pub fn step(&self) -> usize {
        self.last.map_or(1, |entry| entry.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_sessions_only_readable_while_open_and_after_reopening() {
        let dir = std::env::temp_dir().join(format!(
            "lol-guide-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let flags = Matches {
            inside: true,
            qq: false,
            switch: false,
            quick: false,
            confirm: true,
            normal_confirm: false,
            region: false,
            selected_row: Some(312),
            target_region: false,
        };
        for step in 1..=3 {
            let mut log = Diagnostics::begin(&dir).unwrap();
            for _ in 0..2 {
                log.record(step, "等待标识", Some(flags)).unwrap();
            }
            let content = fs::read_to_string(dir.join(CURRENT)).unwrap();
            assert_eq!(content.lines().count(), 1);
            let entry: serde_json::Value = serde_json::from_str(&content).unwrap();
            assert_eq!(entry.as_object().unwrap().len(), 4);
            assert_eq!(entry["step"], step);
            assert_eq!(entry["matches"]["account_selected"], true);
            assert!(entry["matches"].get("selected_row").is_none());
            assert_eq!(entry["reason"], "等待标识");
            assert_eq!(entry["time"].as_str().unwrap().len(), 23);
            assert!(entry["matches"]
                .as_object()
                .unwrap()
                .values()
                .all(|b| b.is_boolean()));
            log.record(step, "已取消", None).unwrap();
        }
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        for (file, step) in [(CURRENT, 3), (PREVIOUS, 2)] {
            let path = dir.join(file);
            let records = fs::read_to_string(&path).unwrap();
            assert_eq!(records.lines().count(), 2);
            for line in records.lines() {
                let e: serde_json::Value = serde_json::from_str(line).unwrap();
                assert_eq!(e["step"], step);
                assert!(e
                    .as_object()
                    .unwrap()
                    .keys()
                    .all(|k| matches!(k.as_str(), "time" | "step" | "reason" | "matches")));
            }
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }
}
