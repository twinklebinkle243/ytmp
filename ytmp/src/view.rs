use super::*;
use std::time::Duration;
const WHITE: Color32 = Color32::from_rgb(246, 248, 255);
const MUTED: Color32 = Color32::from_rgb(182, 192, 208);
const BLUE: Color32 = Color32::from_rgb(52, 111, 239);
const SECONDARY: Color32 = Color32::from_rgb(48, 55, 67);
const INPUT: Color32 = Color32::from_rgb(32, 37, 46);
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn font(size: f32, weight: &str) -> FontId {
    FontId::new(size, FontFamily::Name(weight.into()))
}
fn text(ui: &Ui, p: Pos2, s: &str, size: f32, color: Color32) {
    ui.painter()
        .text(p, Align2::LEFT_CENTER, s, font(size, "Segoe"), color);
}
fn button(ui: &Ui, r: Rect, name: &str, color: Color32) -> bool {
    let res = ui
        .interact(r, Id::new(name), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let fill = if res.is_pointer_button_down_on() {
        color.gamma_multiply(0.7)
    } else if res.hovered() {
        color.gamma_multiply(0.84)
    } else {
        color
    };
    ui.painter().rect_filled(r, 8, fill);
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        name,
        font(13., "Semibold"),
        WHITE,
    );
    res.clicked() || (res.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
}
fn truncated(ui: &Ui, r: Rect, s: &str, f: FontId) {
    let mut job = text::LayoutJob::simple_singleline(s.into(), f, WHITE);
    job.wrap.max_width = r.width();
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(
        pos2(r.left(), r.center().y - galley.size().y / 2.),
        galley,
        WHITE,
    );
}
fn wrap(ui: &Ui, r: Rect, s: &str, c: Color32) {
    let g = ui
        .painter()
        .layout(s.into(), font(14., "Segoe"), c, r.width());
    ui.painter().with_clip_rect(r).galley(r.min, g, c);
}
fn edit(ui: &mut Ui, r: Rect, value: &mut String, id: &str) -> Response {
    ui.put(
        r,
        TextEdit::singleline(value)
            .id(Id::new(id))
            .frame(false)
            .font(font(15., "Segoe"))
            .text_color(WHITE)
            .desired_width(r.width())
            .margin(Margin::ZERO),
    )
}
fn ease(v: f32) -> f32 {
    v * v * (3. - 2. * v)
}
fn resize(ctx: &Context, r: Rect) {
    use ResizeDirection::*;
    let Some(p) = ctx.pointer_hover_pos() else {
        return;
    };
    let side = |n: f32, max: f32| {
        if n < 5. {
            -1
        } else if n > max - 5. {
            1
        } else {
            0
        }
    };
    let (direction, icon) = match (side(p.x, r.width()), side(p.y, r.height())) {
        (-1, -1) => (NorthWest, CursorIcon::ResizeNwSe),
        (1, 1) => (SouthEast, CursorIcon::ResizeNwSe),
        (-1, 1) => (SouthWest, CursorIcon::ResizeNeSw),
        (1, -1) => (NorthEast, CursorIcon::ResizeNeSw),
        (-1, 0) => (West, CursorIcon::ResizeHorizontal),
        (1, 0) => (East, CursorIcon::ResizeHorizontal),
        (0, -1) => (North, CursorIcon::ResizeVertical),
        (0, 1) => (South, CursorIcon::ResizeVertical),
        _ => return,
    };
    ctx.set_cursor_icon(icon);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction))
    }
}
impl App {
    fn caption(&mut self, ui: &Ui, r: Rect) {
        let ctx = ui.ctx();
        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let radius = if max { 0 } else { 12 };
        ui.painter()
            .rect_filled(r, radius, Color32::from_rgb(17, 19, 23));
        ui.painter().rect_filled(
            rect(0., 0., r.width(), 32.),
            CornerRadius {
                nw: radius,
                ne: radius,
                sw: 0,
                se: 0,
            },
            Color32::from_rgb(27, 29, 33),
        );
        ui.painter().image(
            self.logo.id(),
            rect(10., 8., 16., 16.),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            WHITE,
        );
        text(
            ui,
            pos2(34., 16.),
            if self.tools.is_some() {
                "ytmp"
            } else {
                "Set up ytmp"
            },
            12.,
            WHITE,
        );
        let count = if self.tools.is_some() { 3 } else { 1 };
        let bar = ui.interact(
            rect(5., 5., r.width() - count as f32 * 44. - 5., 27.),
            Id::new("caption"),
            Sense::click_and_drag(),
        );
        if bar.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag)
        }
        if bar.double_clicked() && count == 3 {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!max))
        }
        for n in 0..count {
            let area = rect(r.width() - 44. * (n + 1) as f32, 0., 44., 32.);
            let res = ui.interact(area, Id::new(("caption", n)), Sense::click());
            if res.hovered() {
                ui.painter().rect_filled(
                    area,
                    CornerRadius {
                        ne: if n == 0 { radius } else { 0 },
                        ..Default::default()
                    },
                    if n == 0 {
                        Color32::from_rgb(196, 43, 28)
                    } else {
                        SECONDARY
                    },
                );
            }
            let p = area.center();
            let pen = Stroke::new(1.0_f32, WHITE);
            let line = |x, y| {
                ui.painter()
                    .line_segment([p - vec2(x, y), p + vec2(x, y)], pen)
            };
            match n {
                0 => {
                    line(5., 5.);
                    line(5., -5.);
                }
                1 => {
                    let area = Rect::from_center_size(p, Vec2::splat(10.));
                    if max {
                        ui.painter().rect_stroke(
                            area.translate(vec2(2., -2.)),
                            0,
                            pen,
                            StrokeKind::Inside,
                        );
                    }
                    ui.painter().rect(
                        area,
                        0,
                        Color32::from_rgb(27, 29, 33),
                        pen,
                        StrokeKind::Inside,
                    );
                }
                _ => {
                    line(5., 0.);
                }
            }
            if res.clicked() {
                match n {
                    0 if self.running => {
                        self.notice = "Please wait for the current operation to finish.".into()
                    }
                    0 => ctx.send_viewport_cmd(ViewportCommand::Close),
                    1 => ctx.send_viewport_cmd(ViewportCommand::Maximized(!max)),
                    _ => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                }
            }
        }
        if count == 3 && !max {
            resize(ctx, r)
        }
    }
    fn setup_view(&mut self, ui: &mut Ui, r: Rect) {
        let width = r.width() - 56.;
        ui.painter().image(
            self.logo.id(),
            rect(28., 55., 36., 36.),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            WHITE,
        );
        ui.painter().text(
            pos2(76., 73.),
            Align2::LEFT_CENTER,
            "Set up ytmp",
            font(24., "Semibold"),
            WHITE,
        );
        wrap(ui,rect(28.,110.,width,48.),"Allow ytmp to download yt-dlp, Deno, FFmpeg and ffprobe from GitHub and install them in the folder below?",WHITE);
        text(
            ui,
            pos2(28., 166.),
            "About 276 MB to download  ·  Allow 750 MB of free space",
            14.,
            MUTED,
        );
        text(ui, pos2(28., 201.), "Install tools in", 14., WHITE);
        let field = rect(28., 218., width - 108., 40.);
        ui.painter().rect(
            field,
            6,
            INPUT,
            Stroke::new(1.0_f32, SECONDARY),
            StrokeKind::Inside,
        );
        let area = field.shrink2(vec2(9., 9.));
        if self.running {
            truncated(ui, area, &self.destination, font(14., "Segoe"));
        } else {
            edit(ui, area, &mut self.destination, "folder");
        }
        if button(
            ui,
            rect(field.right() + 8., 218., 100., 40.),
            "Browse…",
            SECONDARY,
        ) && !self.running
        {
            if let Some(p) = rfd::FileDialog::new()
                .set_title("Choose a parent folder for ytmp tools")
                .pick_folder()
            {
                self.destination = p.join("ytmp-tools").display().to_string();
                self.status.clear()
            }
        }
        let status = if self.status.is_empty() {
            "Choose a new or empty folder. You can move ytmp.exe after setup."
        } else {
            &self.status
        };
        wrap(ui, rect(28., 284., width, 58.), status, MUTED);
        if self.running {
            self.progress(ui, rect(28., 271., width, 4.));
        } else {
            if button(
                ui,
                rect(width - 160., r.height() - 64., 88., 38.),
                "Cancel",
                SECONDARY,
            ) {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close)
            }
            if button(
                ui,
                rect(width - 60., r.height() - 64., 88., 38.),
                "Install",
                BLUE,
            ) {
                self.install()
            }
        }
    }
    fn progress(&self, ui: &Ui, r: Rect) {
        ui.painter().rect_filled(r, 2, SECONDARY);
        let mut bar = r;
        if let Some(percent) = self.percent {
            bar.set_width(r.width() * percent)
        } else {
            let t = ui.input(|i| i.time) as f32;
            bar.set_width(r.width() * 0.26);
            bar = bar.translate(vec2(
                (t * 3.).sin().mul_add(0.5, 0.5) * r.width() * 0.74,
                0.,
            ));
        }
        ui.painter().rect_filled(bar, 2, BLUE);
    }
    fn form(&mut self, ui: &mut Ui, r: Rect) {
        let ctx = ui.ctx().clone();
        let mid = r.center().x;
        let width = (r.width() - 56.).min(670.);
        let x = mid - width / 2.;
        let lift =
            ease(ctx.animate_value_with_time(Id::new("lift"), self.running as u8 as f32, 0.36));
        let y = (r.center().y + 16. - 95. - 64. * lift).round();
        let label = ui
            .painter()
            .layout_no_wrap("ytmp".into(), font(37., "Bold"), WHITE);
        let start = mid - (57. + label.size().x) / 2.;
        ui.painter().image(
            self.logo.id(),
            rect(start, y, 46., 46.),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            WHITE,
        );
        ui.painter().galley(
            pos2(start + 57., y + 21. - label.size().y / 2.),
            label,
            WHITE,
        );
        let bar = rect(x, y + 76., width, 57.);
        ui.painter().rect(
            bar,
            13,
            INPUT,
            Stroke::new(1.0_f32, Color32::from_rgb(65, 73, 87)),
            StrokeKind::Inside,
        );
        let field = rect(x + 17., y + 92., width - 126., 25.);
        let focus = Id::new("link");
        let mut enter = false;
        if ui.memory(|m| m.has_focus(focus)) || self.input.is_empty() {
            let response = edit(ui, field, &mut self.input, "link");
            if response.changed() {
                self.notice.clear()
            }
            enter = response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        } else {
            truncated(ui, field, &self.input, font(15., "Segoe"));
            let preview = ui
                .interact(field, focus, Sense::click())
                .on_hover_cursor(CursorIcon::Text);
            if preview.clicked() {
                preview.request_focus();
            }
        }
        if self.input.is_empty() {
            text(
                ui,
                pos2(field.left() + 3., field.center().y),
                "Paste a video link",
                14.,
                MUTED,
            );
        }
        let empty = self.input.trim().is_empty();
        if button(
            ui,
            rect(bar.right() - 95., y + 83., 88., 43.),
            if empty { "Paste" } else { "Convert" },
            if self.running && !empty {
                SECONDARY
            } else {
                BLUE
            },
        ) || enter
        {
            self.activate()
        }
        let toggle = rect(mid - 78., y + 148., 156., 42.);
        ui.painter()
            .rect_filled(toggle, 11, Color32::from_rgb(33, 38, 48));
        let a = ctx.animate_value_with_time(Id::new("switch"), (!self.audio) as u8 as f32, 0.19);
        ui.painter().rect_filled(
            rect(
                mid - 74. + 74. * (1. - (1. - a).powi(3)),
                y + 152.,
                74.,
                34.,
            ),
            8,
            Color32::from_rgb(64, 78, 103),
        );
        for (i, s) in ["MP3", "MP4"].iter().enumerate() {
            if button(
                ui,
                rect(mid - 74. + 74. * i as f32, y + 152., 74., 34.),
                s,
                Color32::TRANSPARENT,
            ) {
                self.audio = i == 0
            }
        }
        if !self.notice.is_empty() {
            wrap(
                ui,
                rect(x, y + 204., width, 74.),
                &self.notice,
                Color32::from_rgb(255, 177, 172),
            );
        }
        if self.running {
            ui.scope(|ui| {
                ui.set_opacity((lift * 2.).min(1.));
                let top = y + 214. + if self.notice.is_empty() { 0. } else { 38. };
                if let Some(img) = &self.thumb {
                    ui.painter().image(
                        img.id(),
                        rect(x + 3., top, 120., 68.),
                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                        WHITE,
                    );
                }
                let left = x + 138.;
                truncated(
                    ui,
                    rect(left, top, width - 141., 22.),
                    &self.title,
                    font(16., "Semibold"),
                );
                truncated(
                    ui,
                    rect(left, top + 25., width - 141., 21.),
                    &self.status,
                    font(13., "Segoe"),
                );
                self.progress(ui, rect(left, top + 55., width - 141., 4.));
            });
        }
        if let Some((when, path)) = &self.toast {
            let t = when.elapsed().as_secs_f32();
            if t >= 3.3 {
                self.toast = None;
                return;
            }
            let opacity = (t / 0.24).min(1.) * ease(((3.3 - t) / 0.3).clamp(0., 1.));
            let area = rect(mid - 137., r.bottom() - 64., 274., 48.);
            ui.scope(|ui| {
                ui.set_opacity(opacity);
                ui.painter()
                    .rect_filled(area, 10, Color32::from_rgb(36, 41, 49));
                text(
                    ui,
                    area.min + vec2(14., 24.),
                    "Download completed.",
                    14.,
                    WHITE,
                );
                if button(
                    ui,
                    rect(area.right() - 98., area.top() + 8., 86., 32.),
                    "Show file",
                    SECONDARY,
                ) {
                    let _ = std::process::Command::new("explorer.exe")
                        .arg(format!("/select,{path}"))
                        .spawn();
                }
            });
            ctx.request_repaint();
        }
    }
}
impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        if self.running {
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose)
            }
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let r = ui.max_rect();
            self.caption(ui, r);
            if self.tools.is_none() {
                self.setup_view(ui, r)
            } else {
                self.form(ui, r)
            }
        });
    }
}
#[cfg(test)]
mod interface_tests {
    use super::*;
    #[test]
    fn switch_edit_and_toast() {
        let ctx = Context::default();
        let mut app = App::new(
            &ctx,
            Some(PathBuf::new()),
            ColorImage::new([2, 2], Color32::WHITE),
        );
        let mut time = 0.0;
        let mut frame = |app: &mut App, events: Vec<eframe::egui::Event>| {
            time += 0.05;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(760., 540.))),
                time: Some(time),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| app.form(ui, ui.max_rect()));
            });
        };
        frame(&mut app, vec![]);
        let click = |app: &mut App,
                     frame: &mut dyn FnMut(&mut App, Vec<eframe::egui::Event>),
                     pos: Pos2| {
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        eframe::egui::Event::PointerMoved(pos),
                        eframe::egui::Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                );
            }
        };
        click(&mut app, &mut frame, pos2(410., 360.));
        assert!(!app.audio);
        click(&mut app, &mut frame, pos2(100., 293.));
        frame(
            &mut app,
            vec![eframe::egui::Event::Text("https://example.com/a".into())],
        );
        assert_eq!(app.input, "https://example.com/a");
        app.toast = Some((
            Instant::now() - std::time::Duration::from_secs(4),
            "test".into(),
        ));
        frame(&mut app, vec![]);
        assert!(app.toast.is_none());
    }
}
