#![windows_subsystem = "windows"]

mod setup;
mod view;
mod worker;
use eframe::egui::*;
use std::{
    io::Read,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::Instant,
};
use url::Url;

enum Event {
    Message(String),
    Installed(Result<String, String>),
    Finished(Result<String, String>),
    Picture(u64, ColorImage),
}
fn parse(input: &str) -> Result<Url, String> {
    let raw = input.trim();
    let full = if raw.contains("://") {
        raw.to_string()
    } else {
        format!("https://{raw}")
    };
    Url::parse(&full)
        .ok()
        .filter(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.host_str().is_some_and(|h| h.contains('.'))
                && !raw.chars().any(char::is_whitespace)
        })
        .ok_or_else(|| "Enter a complete video or music link.".into())
}
fn early_image(link: &Url) -> Option<String> {
    let host = link.host_str()?;
    let id = if host == "youtu.be" {
        link.path().trim_matches('/').to_owned()
    } else if host == "youtube.com" || host.ends_with(".youtube.com") {
        link.query_pairs()
            .find(|(k, _)| k == "v")
            .map(|(_, v)| v.into_owned())
            .or_else(|| link.path_segments()?.nth(1).map(str::to_string))?
    } else {
        return None;
    };
    (id.len() == 11
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c)))
    .then(|| format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"))
}
fn picture(url: String, generation: u64, tx: Sender<Event>) {
    thread::spawn(move || {
        if !url.starts_with("https://") {
            return;
        }
        let Ok(stream) = setup::get(&url) else { return };
        let mut buf = Vec::new();
        if stream.take(8_000_000).read_to_end(&mut buf).is_err() {
            return;
        }
        if let Ok(img) = image::load_from_memory(&buf) {
            let pixels = img
                .resize_to_fill(240, 136, image::imageops::FilterType::Triangle)
                .into_rgba8();
            let _ = tx.send(Event::Picture(
                generation,
                ColorImage::from_rgba_unmultiplied([240, 136], &pixels),
            ));
        }
    });
}
struct App {
    tools: Option<PathBuf>,
    destination: String,
    logo: TextureHandle,
    audio: bool,
    input: String,
    submitted: String,
    running: bool,
    title: String,
    status: String,
    notice: String,
    percent: Option<f32>,
    thumb: Option<TextureHandle>,
    generation: u64,
    toast: Option<(Instant, String)>,
    tx: Sender<Event>,
    rx: Receiver<Event>,
}
impl App {
    fn new(ctx: &Context, tools: Option<PathBuf>, logo: ColorImage) -> Self {
        let (tx, rx) = mpsc::channel();
        let mut fonts = FontDefinitions::default();
        for (name, file) in [
            ("Segoe", "segoeui.ttf"),
            ("Bold", "segoeuib.ttf"),
            ("Semibold", "seguisb.ttf"),
        ] {
            let path = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_default())
                .join("Fonts")
                .join(file);
            let family = FontFamily::Name(name.into());
            let mut list = fonts.families[&FontFamily::Proportional].clone();
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert(name.into(), FontData::from_owned(bytes).into());
                list.insert(0, name.to_owned());
            }
            fonts.families.insert(family, list);
        }
        fonts.families.insert(
            FontFamily::Proportional,
            fonts.families[&FontFamily::Name("Segoe".into())].clone(),
        );
        ctx.set_fonts(fonts);
        let base = setup::settings().parent().unwrap().to_path_buf();
        let destination = (1..)
            .map(|i| {
                base.join(if i == 1 {
                    "MediaTools".into()
                } else {
                    format!("MediaTools-{i}")
                })
            })
            .find(|p| !p.exists())
            .unwrap();
        Self {
            tools,
            destination: destination.display().to_string(),
            logo: ctx.load_texture("ytmp", logo, Default::default()),
            audio: true,
            input: String::new(),
            submitted: String::new(),
            running: false,
            title: String::new(),
            status: String::new(),
            notice: String::new(),
            percent: None,
            thumb: None,
            generation: 0,
            toast: None,
            tx,
            rx,
        }
    }
    fn install(&mut self) {
        self.running = true;
        self.status = "Downloading and verifying yt-dlp…".into();
        let tx = self.tx.clone();
        let path = self.destination.trim().to_owned();
        thread::spawn(move || {
            let result = setup::install(std::path::Path::new(&path), &setup::settings(), &tx);
            let _ = tx.send(Event::Installed(result.map(|_| path)));
        });
    }
    fn activate(&mut self) {
        self.notice.clear();
        if self.input.trim().is_empty() {
            match arboard::Clipboard::new().and_then(|mut clip| clip.get_text()) {
                Ok(text) if parse(&text).is_ok() => self.input = text.trim().to_owned(),
                Ok(_) => self.notice = "The clipboard text is not a valid video link.".into(),
                Err(e) => self.notice = format!("Could not paste clipboard text. {e}"),
            }
            return;
        }
        if self.running {
            return;
        }
        let link = match parse(&self.input) {
            Ok(u) => u,
            Err(e) => {
                self.notice = e;
                return;
            }
        };
        let Some(tools) = self.tools.clone() else {
            return;
        };
        if !setup::ready(&tools) {
            self.notice = "Media tools missing. Reopen ytmp to run setup.".into();
            return;
        }
        self.submitted = self.input.clone();
        self.running = true;
        self.toast = None;
        self.thumb = None;
        self.percent = None;
        self.title = "Preparing download".into();
        self.status = "Checking media…".into();
        self.generation += 1;
        if let Some(url) = early_image(&link) {
            picture(url, self.generation, self.tx.clone())
        }
        let tx = self.tx.clone();
        let audio = self.audio;
        thread::spawn(move || {
            let result = worker::folder().and_then(|folder| {
                worker::run_download(link.into(), audio, tx.clone(), tools, folder)
            });
            let _ = tx.send(Event::Finished(result));
        });
    }
    fn poll(&mut self, ctx: &Context) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Installed(result) => {
                    self.running = false;
                    match result {
                        Ok(path) => {
                            self.tools = Some(path.into());
                            self.status.clear();
                            ctx.send_viewport_cmd(ViewportCommand::Resizable(true));
                            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(530., 480.)));
                            ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(760., 540.)));
                        }
                        Err(e) => self.status = format!("Setup failed. {e}"),
                    }
                }
                Event::Finished(result) => {
                    self.running = false;
                    match result {
                        Ok(path) => {
                            if self.input == self.submitted {
                                self.input.clear()
                            }
                            self.toast = Some((Instant::now(), path));
                        }
                        Err(e) => self.notice = e,
                    }
                }
                Event::Picture(id, img) => {
                    if id == self.generation && self.running {
                        self.thumb = Some(ctx.load_texture("preview", img, Default::default()))
                    }
                }
                Event::Message(s) => {
                    if let Some(t) = s.strip_prefix("TITLE ") {
                        self.title = t.to_owned()
                    } else if let Some(url) = s.strip_prefix("IMAGE ") {
                        if self.thumb.is_none() {
                            picture(url.into(), self.generation, self.tx.clone())
                        }
                    } else if let Some(p) = s.strip_prefix("PROGRESS ") {
                        self.percent = p
                            .split('%')
                            .next()
                            .and_then(|n| n.trim().parse::<f32>().ok())
                            .map(|n| (n / 100.).clamp(0., 1.));
                        self.status = if self.percent == Some(1.) {
                            "Finishing file…".into()
                        } else {
                            format!("Downloading  {p}")
                        };
                    } else {
                        self.status = s
                    }
                }
            }
        }
    }
}
fn main() -> eframe::Result {
    let tools = setup::saved();
    let installed = tools.is_some();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../logo.ico")).unwrap();
    let logo =
        ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
    let viewport = ViewportBuilder::default()
        .with_icon(icon)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(installed)
        .with_inner_size(if installed {
            [760., 540.]
        } else {
            [560., 410.]
        })
        .with_min_inner_size(if installed {
            [530., 480.]
        } else {
            [560., 410.]
        });
    eframe::run_native(
        "ytmp",
        eframe::NativeOptions {
            viewport,
            centered: true,
            ..Default::default()
        },
        Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx, tools, logo)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn youtube_variants() {
        for raw in [
            "music.youtube.com/watch?v=abcdefghijk&list=RDabc",
            "https://youtu.be/abcdefghijk?t=42",
            "youtube.com/shorts/abcdefghijk",
        ] {
            assert_eq!(
                early_image(&parse(raw).unwrap()).unwrap(),
                "https://i.ytimg.com/vi/abcdefghijk/mqdefault.jpg"
            );
        }
        assert!(parse("file:///C:/test.mp4").is_err());
        assert!(parse("hello world").is_err());
    }
    #[test]
    #[ignore = "Downloads the pinned releases and needs a local silent sample.mp4 fixture"]
    fn online_install_and_convert() {
        use std::{io::Write, net::TcpListener};
        let root = tempfile::tempdir().unwrap();
        let dest = root.path().join("chosen folder");
        let prefs = root.path().join("location.txt");
        let (tx, _rx) = mpsc::channel();
        setup::install(&dest, &prefs, &tx).unwrap();
        assert!(setup::ready(&dest));
        assert_eq!(
            std::fs::read_to_string(prefs).unwrap(),
            dest.display().to_string()
        );
        let media = std::fs::read(std::env::var_os("YTMP_SAMPLE").unwrap()).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let link = format!("http://{}/sample.mp4", listener.local_addr().unwrap());
        thread::spawn(move || {
            for mut socket in listener.incoming().flatten() {
                let mut buf = [0; 8192];
                let _ = socket.read(&mut buf);
                let _=write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",media.len());
                let _ = socket.write_all(&media);
            }
        });
        for (audio, name) in [
            (true, "sample.mp3"),
            (false, "sample.mp4"),
            (true, "sample - 2.mp3"),
        ] {
            let file = worker::run_download(
                link.clone(),
                audio,
                tx.clone(),
                dest.clone(),
                root.path().to_owned(),
            )
            .unwrap();
            assert!(file.ends_with(name));
            let result = std::process::Command::new(dest.join("ffprobe.exe"))
                .args([
                    "-v",
                    "error",
                    "-show_entries",
                    "stream=codec_type",
                    "-of",
                    "csv=p=0",
                    &file,
                ])
                .output()
                .unwrap();
            let types = String::from_utf8_lossy(&result.stdout);
            assert!(types.contains("audio"));
            assert_eq!(types.contains("video"), !audio);
        }
    }
}
