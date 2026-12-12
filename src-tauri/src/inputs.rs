use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct SnapshotDir(PathBuf);

impl SnapshotDir {
    fn new(path: PathBuf) -> Result<Self, String> {
        std::fs::create_dir(&path).map_err(|e| e.to_string())?;
        Ok(Self(path))
    }
}

impl Drop for SnapshotDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub enum Source {
    Paths(Vec<PathBuf>),
    Inline(Value),
}

pub fn arguments(args: impl IntoIterator<Item = String>, cwd: &Path) -> Vec<String> {
    args.into_iter()
        .skip(1)
        .filter(|arg| !arg.is_empty() && !arg.starts_with("--"))
        .map(|arg| cwd.join(arg))
        .filter(|path| path.exists())
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

fn pasted_text(text: String) -> Result<Source, String> {
    if text.is_empty() {
        return Err("The clipboard is empty.".into());
    }
    // Only interpret a whole list of paths. Preserve whitespace and line endings in prose.
    let paths: Option<Vec<_>> = text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|line| {
            let raw = line
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .unwrap_or(line);
            if raw
                .get(..5)
                .is_some_and(|s| s.eq_ignore_ascii_case("file:"))
            {
                return tauri::Url::parse(raw).ok()?.to_file_path().ok();
            }
            let path = Path::new(raw);
            (path.is_absolute()
                || raw.starts_with("./")
                || raw.starts_with("../")
                || raw.starts_with(".\\")
                || raw.starts_with("..\\"))
            .then(|| path.to_owned())
        })
        .collect();
    if let Some(paths) = paths.filter(|p| !p.is_empty()) {
        return Ok(Source::Paths(paths));
    }
    Ok(Source::Inline(
        json!({"id": uuid::Uuid::new_v4().to_string(),
        "name": "Pasted text", "types": ["text"], "text": text}),
    ))
}

fn snapshot(
    dir: &Mutex<Option<SnapshotDir>>,
    path: &Path,
    image: arboard::ImageData<'_>,
) -> Result<Source, String> {
    let mut session = dir.lock().unwrap();
    if session.is_none() {
        *session = Some(SnapshotDir::new(path.to_owned())?);
    }
    let id = uuid::Uuid::new_v4().to_string();
    let path = session.as_ref().unwrap().0.join(format!("{id}.png"));
    image::save_buffer(
        &path,
        &image.bytes,
        image.width as u32,
        image.height as u32,
        image::ColorType::Rgba8,
    )
    .map_err(|e| format!("Could not save the pasted image. {e}"))?;
    let mut input = super::describe_one(&path)?;
    input["name"] = json!("Pasted image.png");
    input["temporary"] = json!(true);
    input["types"] = json!(["images"]);
    Ok(Source::Inline(input))
}

pub fn paste(dir: &Mutex<Option<SnapshotDir>>, path: &Path) -> Result<Source, String> {
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    if let Ok(paths) = clipboard.get().file_list() {
        if !paths.is_empty() {
            return Ok(Source::Paths(paths));
        }
    }
    if let Ok(image) = clipboard.get_image() {
        return snapshot(dir, path, image);
    }
    let text = clipboard
        .get_text()
        .map_err(|_| "Copy an image, files, folders, paths or text first.")?;
    pasted_text(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_path() -> PathBuf {
        std::env::temp_dir().join(format!("ndc-input-test-{}", uuid::Uuid::new_v4()))
    }

    #[test]
    fn mixed_text_is_preserved() {
        let text = "  ./alpha\r\nsome text \r\n";
        let Source::Inline(input) = pasted_text(text.into()).unwrap() else {
            panic!()
        };
        assert_eq!(input["text"], text);
        assert!(pasted_text(String::new()).is_err());
    }

    #[test]
    fn quoted_paths_and_urls() {
        let dir = SnapshotDir::new(scratch_path()).unwrap();
        let first = dir.0.join("a b");
        let second = dir.0.join("c d");
        let raw = format!(
            "\"{}\"\r\n{}\r\n",
            first.display(),
            tauri::Url::from_file_path(&second).unwrap()
        );
        let Source::Paths(paths) = pasted_text(raw).unwrap() else {
            panic!()
        };
        assert_eq!(paths, [first, second]);
    }

    #[test]
    fn arguments_skip_missing_paths_and_keep_existing_paths_in_order() {
        let dir = SnapshotDir::new(scratch_path()).unwrap();
        let cwd = &dir.0;
        let file = cwd.join("first file");
        let folder = cwd.join("second");
        std::fs::write(&file, "example").unwrap();
        std::fs::create_dir(&folder).unwrap();
        let args = ["app", "--", "first file", "missing", "second"].map(str::to_owned);
        assert_eq!(
            arguments(args, cwd),
            [file, folder].map(|path| path.to_string_lossy().into_owned())
        );
    }

    #[test]
    fn pasted_folder_paths_run_a_real_scan() {
        let root = SnapshotDir::new(scratch_path()).unwrap();
        let left = root.0.join("before");
        let right = root.0.join("after");
        std::fs::create_dir(&left).unwrap();
        std::fs::create_dir(&right).unwrap();
        std::fs::write(right.join("added.txt"), "new").unwrap();
        let Source::Paths(paths) =
            pasted_text(format!("{}\n{}", left.display(), right.display())).unwrap()
        else {
            panic!()
        };
        let inputs = paths
            .iter()
            .map(|p| crate::describe_one(p).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(inputs[0]["types"], json!(["folders"]));
        let result = crate::compare::run(
            &json!({"type":"folders", "left":inputs[0], "right":inputs[1]}),
            &root.0,
            &std::sync::atomic::AtomicBool::new(false),
            |_| {},
            |_| {},
        )
        .unwrap();
        assert_eq!(result["entries"][0]["status"], "added");
    }

    #[test]
    fn snapshot_round_trip_and_cleanup() {
        let dir = Mutex::new(None);
        let snapshot_dir = scratch_path();
        let pixels = vec![1, 2, 3, 4];
        let Source::Inline(input) = snapshot(
            &dir,
            &snapshot_dir,
            arboard::ImageData {
                width: 1,
                height: 1,
                bytes: pixels.clone().into(),
            },
        )
        .unwrap() else {
            panic!()
        };
        let path = Path::new(input["path"].as_str().unwrap());
        assert_eq!(input["temporary"], true);
        assert_eq!(image::open(path).unwrap().to_rgba8().into_raw(), pixels);
        std::fs::create_dir_all(path.parent().unwrap().join("cache/comparison-assets")).unwrap();
        let result = crate::compare::run(&json!({"id": uuid::Uuid::new_v4().to_string(), "type":"images", "left":input, "right":input}), path.parent().unwrap(), &std::sync::atomic::AtomicBool::new(false), |_| {}, |_| {}).unwrap();
        assert_eq!(result["changed"], 0);
        drop(dir);
        assert!(!path.exists());
    }
}
