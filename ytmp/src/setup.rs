use crate::Event;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{mpsc::Sender, Arc},
    time::Duration,
};

const TOOLS: [&str; 4] = ["yt-dlp.exe", "deno.exe", "ffmpeg.exe", "ffprobe.exe"];
pub fn settings() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("ytmp/tools-v1.txt")
}
pub fn ready(path: &Path) -> bool {
    path.is_absolute() && TOOLS.iter().all(|n| path.join(n).is_file())
}
pub fn saved() -> Option<PathBuf> {
    let s = fs::read_to_string(settings()).ok()?;
    let path = PathBuf::from(s.trim_start_matches('\u{feff}').trim());
    ready(&path).then_some(path)
}
pub fn get(url: &str) -> Result<Box<dyn Read + Send + Sync>, String> {
    let tls = ureq::native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
    let agent = ureq::AgentBuilder::new()
        .tls_connector(Arc::new(tls))
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .build();
    let response = agent
        .get(url)
        .set("User-Agent", "ytmp/1.1")
        .call()
        .map_err(|e| e.to_string())?;
    Ok(response.into_reader())
}
fn package(
    url: &str,
    digest: &str,
    out: &Path,
    label: &str,
    tx: &Sender<Event>,
) -> Result<(), String> {
    let mut stream = get(url)?;
    let mut hash = Sha256::new();
    let mut file = File::create(out).map_err(|e| e.to_string())?;
    let mut buf = vec![0; 128 * 1024];
    let mut total = 0;
    loop {
        let n = stream.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        if total / 1_000_000 != (total + n) / 1_000_000 {
            let _ = tx.send(Event::Message(format!(
                "Downloading {label}…  {} MB",
                (total + n) / 1_000_000
            )));
        }
        total += n;
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
    }
    if format!("{:x}", hash.finalize()) != digest {
        return Err(format!("{label} verification failed. Please retry."));
    }
    Ok(())
}
fn extract(path: &Path, names: &[&str]) -> io::Result<()> {
    let mut zip = zip::ZipArchive::new(File::open(path)?)?;
    for name in names {
        let entry = zip
            .file_names()
            .find(|p| p.rsplit('/').next() == Some(*name))
            .ok_or_else(|| io::Error::other("Incomplete release archive"))?
            .to_owned();
        let mut file = zip.by_name(&entry)?;
        io::copy(&mut file, &mut File::create(path.with_file_name(name))?)?;
    }
    drop(zip);
    fs::remove_file(path)
}
pub fn install(target: &Path, config: &Path, tx: &Sender<Event>) -> Result<(), String> {
    let io_err = |e: io::Error| e.to_string();
    let parent = target
        .parent()
        .filter(|_| target.is_absolute())
        .ok_or("Choose a full folder path.")?;
    if target.exists() && fs::read_dir(target).map_err(io_err)?.next().is_some() {
        return Err("Choose a new or empty folder.".into());
    }
    fs::create_dir_all(parent).map_err(io_err)?;
    let temp = tempfile::Builder::new()
        .prefix(".ytmp-")
        .tempdir_in(parent)
        .map_err(io_err)?;
    let dir = temp.path();
    package(
        "https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe",
        "4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6",
        &dir.join("yt-dlp.exe"),
        "yt-dlp",
        tx,
    )?;
    let archive = dir.join("tool.zip");
    package("https://github.com/denoland/deno/releases/download/v2.9.10/deno-x86_64-pc-windows-msvc.zip","a450f28de01bcad49005eb4a1963883e871c19a0a1f642292882e5d079f3482d",&archive,"Deno",tx)?;
    extract(&archive, &["deno.exe"]).map_err(io_err)?;
    package("https://github.com/yt-dlp/FFmpeg-Builds/releases/download/autobuild-2026-12-26-18-48/ffmpeg-N-130957-gd1fe912794-win64-gpl.zip","cba997828124a607c599ef5875135edb2ffd072a46694aeefdb5fb5ab072d492",&archive,"FFmpeg",tx)?;
    let _ = tx.send(Event::Message("Installing verified tools…".into()));
    extract(&archive, &["ffmpeg.exe", "ffprobe.exe"]).map_err(io_err)?;
    let prefs = config.parent().ok_or("Missing preferences directory")?;
    fs::create_dir_all(prefs).map_err(io_err)?;
    let mut next = tempfile::NamedTempFile::new_in(prefs).map_err(io_err)?;
    write!(next, "{}", target.display()).map_err(io_err)?;
    if target.exists() {
        fs::remove_dir(target).map_err(io_err)?;
    }
    fs::rename(dir, target).map_err(io_err)?;
    if let Err(e) = next.persist(config) {
        let _ = fs::rename(target, dir);
        return Err(e.to_string());
    }
    Ok(())
}
