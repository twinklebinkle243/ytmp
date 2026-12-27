use std::{
    io::{BufRead, BufReader, Read},
    os::windows::{ffi::OsStringExt, process::CommandExt},
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc::Sender,
    thread,
};
type H = isize;
#[link(name = "shell32")]
extern "system" {
    fn SHGetKnownFolderPath(id: *const [u8; 16], flags: u32, token: H, out: *mut *mut u16) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(p: *mut u16);
}

pub fn folder() -> Result<PathBuf, String> {
    let id = [
        0x90, 0xe2, 0x4d, 0x37, 0x3f, 0x12, 0x65, 0x45, 0x91, 0x64, 0x39, 0xc4, 0x92, 0x5e, 0x46,
        0x7b,
    ];
    unsafe {
        let mut p = std::ptr::null_mut();
        if SHGetKnownFolderPath(&id, 0, 0, &mut p) < 0 {
            return Err("Windows could not locate Downloads.".into());
        }
        let mut len = 0;
        while *p.add(len) != 0 {
            len += 1
        }
        let path = PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(
            p, len,
        )));
        CoTaskMemFree(p);
        Ok(path)
    }
}
pub fn run_download(
    url: String,
    audio: bool,
    events: Sender<crate::Event>,

    tools: PathBuf,
    dest: PathBuf,
) -> Result<String, String> {
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let staging = dest.join(format!(".ytmp-{}-{stamp}", std::process::id()));
    std::fs::create_dir(&staging).map_err(|e| e.to_string())?;
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(staging.clone());
    let mut cmd = Command::new(tools.join("yt-dlp.exe"));
    cmd.args([
        "--ignore-config",
        "--encoding",
        "utf-8",
        "--no-playlist",
        "--playlist-items",
        "1",
        "--print",
        "video:TITLE %(title)s",
        "--print",
        "video:IMAGE %(thumbnail)s",
        "--no-simulate",
        "--windows-filenames",
        "--trim-filenames",
        "165",
        "--newline",
        "--progress",
        "--progress-delta",
        "0.5",
        "--progress-template",
        "download:PROGRESS %(progress._percent_str)s at %(progress._speed_str)s",
        "--print",
        "after_move:FILE %(filepath)s",
        "-N",
        "4",
        "--ffmpeg-location",
    ])
    .arg(&tools)
    .arg("--js-runtimes")
    .arg(format!("deno:{}", tools.join("deno.exe").display()))
    .arg("-P")
    .arg(&staging);
    if audio {
        cmd.args([
            "-f",
            "ba/b",
            "-x",
            "--audio-format",
            "mp3",
            "--audio-quality",
            "0",
        ]);
    } else {
        cmd.args([
            "-f",
            "bv+ba/b",
            "--merge-output-format",
            "mp4",
            "--remux-video",
            "mp4",
        ]);
    }
    cmd.arg("-o")
        .arg("%(title).150B.%(ext)s")
        .arg("--")
        .arg(url)
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Could not start yt-dlp. {e}"))?;
    let stderr = child.stderr.take().unwrap();
    let errors = thread::spawn(move || {
        let mut buf = String::new();
        let _ = BufReader::new(stderr).read_to_string(&mut buf);
        buf
    });
    let mut file = None;
    for line in BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
    {
        if line.starts_with("TITLE ") || line.starts_with("IMAGE ") {
            let _ = events.send(crate::Event::Message(line));
        } else if let Some(p) = line.strip_prefix("FILE ") {
            file = Some(PathBuf::from(p))
        } else if let Some(p) = line.strip_prefix("PROGRESS ") {
            let _ = events.send(crate::Event::Message(format!("PROGRESS {}", p.trim())));
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let errors = errors.join().unwrap_or_default();
    if !status.success() {
        return Err(errors
            .lines()
            .rev()
            .find(|s| s.contains("ERROR"))
            .or_else(|| errors.lines().last())
            .unwrap_or("Download failed.")
            .into());
    }
    let file = file
        .filter(|p| p.is_file())
        .ok_or("Download finished without a file.")?;
    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileW(src: *const u16, dst: *const u16) -> i32;
    }
    use std::os::windows::ffi::OsStrExt;
    let wide = |p: &std::path::Path| {
        p.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let stem = file.file_stem().ok_or("Missing title")?.to_string_lossy();
    let ext = file.extension().ok_or("Missing format")?.to_string_lossy();
    for index in 1u32.. {
        let name = if index == 1 {
            format!("{stem}.{ext}")
        } else {
            format!("{stem} - {index}.{ext}")
        };
        let target = dest.join(name);
        if unsafe { MoveFileW(wide(&file).as_ptr(), wide(&target).as_ptr()) } != 0 {
            return Ok(target.display().to_string());
        }
        let err = std::io::Error::last_os_error();
        if !matches!(err.raw_os_error(), Some(80 | 183)) {
            return Err(err.to_string());
        }
    }
    Err("No available filename".into())
}
