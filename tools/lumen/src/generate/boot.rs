use crate::color::{Rgba, accent_shades};
use crate::ctx::Ctx;
use crate::svg::n;
use crate::tokens::Mode;
use anyhow::Result;
use std::fmt::Write;

const PLY: &str = "system/plymouth/themes/lumen";

pub fn generate(ctx: &Ctx) -> Result<()> {
    plymouth(ctx)?;
    limine(ctx)?;
    vconsole(ctx)
}

/// Fluent cubic-bezier(0.4, 0.0, 0.2, 1.0) easing (C1-smooth at u=0 and u=1).
fn fluent_ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    let mut s = u;
    for _ in 0..6 {
        let x = ((1.6 * s - 1.8) * s + 1.2) * s;
        let dx = (4.8 * s - 3.6) * s + 1.2;
        s = (s - (x - u) / dx).clamp(0.0, 1.0);
    }
    (3.0 - 2.0 * s) * s * s
}

/// Start angle (degrees, 0 = 3 o'clock, clockwise) and sweep angle for a Win11 Fluent ProgressRing at phase `t` in [0, 1).
fn ring_arc(t: f64, min_sweep: f64, max_sweep: f64) -> (f64, f64) {
    let base = 360.0 * t;
    let (tail, head) = if t < 0.5 {
        let e = fluent_ease(t * 2.0);
        (0.0, min_sweep + (max_sweep - min_sweep) * e)
    } else {
        let e = fluent_ease((t - 0.5) * 2.0);
        (360.0 * e, max_sweep + (360.0 + min_sweep - max_sweep) * e)
    };
    (-90.0 + base + tail, head - tail)
}

fn plymouth(ctx: &Ctx) -> Result<()> {
    let t = &ctx.t;
    let size = t.f("boot.spinner_size");
    let stroke = t.f("boot.spinner_stroke");
    let frames = t.i("boot.spinner_frames") as usize;
    let min_sweep = t.f("boot.spinner_min_sweep");
    let max_sweep = t.f("boot.spinner_max_sweep");
    let color = t.color("boot.spinner").hex();
    let bgrt = t.s("boot.logo") == "bgrt";

    // Drop stale frames if frame count shrank, keeping 1..=frames so ctx.cached() stays warm.
    let ply_dir = ctx.out_path(PLY);
    if ply_dir.is_dir() {
        for entry in std::fs::read_dir(&ply_dir)? {
            let path = entry?.path();
            if let Some(name) = path.file_name().and_then(|s| s.to_str())
                && let Some(num) = name.strip_prefix("throbber-").and_then(|s| s.strip_suffix(".png"))
                && !num.parse::<usize>().is_ok_and(|i| (1..=frames).contains(&i))
            {
                let _ = std::fs::remove_file(path);
            }
        }
    }

    // Plymouth loads PNGs at device_scale=1 and multiplies by dst->device_scale, so render at 1× logical px.
    let px = size.round() as u32;
    let c = size / 2.0;
    let r = c - stroke / 2.0 - 1.0;
    for f in 0..frames {
        let (start_deg, sweep_deg) = ring_arc(f as f64 / frames as f64, min_sweep, max_sweep);
        let a0 = start_deg.to_radians();
        let a1 = (start_deg + sweep_deg).to_radians();
        let (x0, y0) = (c + r * a0.cos(), c + r * a0.sin());
        let (x1, y1) = (c + r * a1.cos(), c + r * a1.sin());
        let large = u8::from(sweep_deg > 180.0);
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}"><path d="M {x0},{y0} A {r},{r} 0 {large},1 {x1},{y1}" fill="none" stroke="{color}" stroke-width="{sw}" stroke-linecap="round"/></svg>"#,
            s = n(size),
            x0 = n(x0),
            y0 = n(y0),
            r = n(r),
            x1 = n(x1),
            y1 = n(y1),
            sw = n(stroke),
        );
        ctx.render(format!("{PLY}/throbber-{:04}.png", f + 1), &svg, px, px)?;
    }

    let w = 300.0;
    let h = 32.0;
    let entry = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><rect x="0.5" y="0.5" width="{}" height="{}" rx="4" fill="#ffffff" fill-opacity="0.08" stroke="#ffffff" stroke-opacity="0.14"/><rect x="3" y="{}" width="{}" height="2" rx="1" fill="{color}"/></svg>"##,
        n(w - 1.0),
        n(h - 1.0),
        n(h - 2.0),
        n(w - 6.0)
    );
    ctx.render(format!("{PLY}/entry.png"), &entry, w as u32, h as u32)?;
    ctx.render(format!("{PLY}/bullet.png"), r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><circle cx="5" cy="5" r="3.5" fill="#ffffff"/></svg>"##, 10, 10)?;
    ctx.render(
        format!("{PLY}/lock.png"),
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20"><path d="M6 9V6.5a4 4 0 0 1 8 0V9" fill="none" stroke="#ffffff" stroke-width="1.5" stroke-linecap="round"/><rect x="4" y="9" width="12" height="9" rx="2" fill="#ffffff"/></svg>"##,
        20,
        20,
    )?;
    ctx.render(
        format!("{PLY}/capslock.png"),
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20"><path d="M10 3 3 10h4v4h6v-4h4z" fill="none" stroke="#ffffff" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><rect x="7" y="16" width="6" height="1.5" rx="0.75" fill="#ffffff"/></svg>"##,
        20,
        20,
    )?;
    if bgrt {
        let _ = std::fs::remove_file(ply_dir.join("watermark.png"));
    } else {
        ctx.render(format!("{PLY}/watermark.png"), &mark(ctx, 128.0), 128, 128)?;
    }

    let bg = t.color("boot.background");
    let spinner = t.color("boot.spinner");
    let hex = |c: Rgba| format!("0x{}", &c.hex()[1..]);
    ctx.write(
        format!("{PLY}/lumen.plymouth"),
        format!(
            r#"[Plymouth Theme]
Name=Lumen
Description=Lumen boot splash: firmware logo with Windows 11 progress ring
ModuleName=two-step

[two-step]
Font=Sans 12
TitleFont=Sans 18
ImageDir=/usr/share/plymouth/themes/lumen
DialogHorizontalAlignment=.5
DialogVerticalAlignment=.62
TitleHorizontalAlignment=.5
TitleVerticalAlignment=.55
HorizontalAlignment=.5
VerticalAlignment=.75
WatermarkHorizontalAlignment=.5
WatermarkVerticalAlignment=.45
Transition=none
TransitionDuration=0.0
BackgroundStartColor={bg}
BackgroundEndColor={bg}
ProgressBarBackgroundColor=0x3a3a3a
ProgressBarForegroundColor={spinner}
DialogClearsFirmwareBackground=false
MessageBelowAnimation=true

[boot-up]
UseEndAnimation=false
UseFirmwareBackground={fw}

[shutdown]
UseEndAnimation=false
UseFirmwareBackground={fw}

[reboot]
UseEndAnimation=false
UseFirmwareBackground={fw}

[updates]
SuppressMessages=true
ProgressBarShowPercentComplete=true
UseProgressBar=true
Title=Working on updates
SubTitle=Don't turn off your computer

[system-upgrade]
SuppressMessages=true
ProgressBarShowPercentComplete=true
UseProgressBar=true
Title=Upgrading system
SubTitle=Don't turn off your computer

[firmware-upgrade]
SuppressMessages=true
ProgressBarShowPercentComplete=true
UseProgressBar=true
Title=Upgrading firmware
SubTitle=Don't turn off your computer

[system-reset]
SuppressMessages=true
ProgressBarShowPercentComplete=true
UseProgressBar=true
Title=Resetting system
SubTitle=Don't turn off your computer
"#,
            bg = hex(bg),
            spinner = hex(spinner),
            fw = if bgrt { "true" } else { "false" },
        ),
    )
}

/// Lumen mark: five accent petals.
fn mark(ctx: &Ctx, s: f64) -> String {
    let sh = accent_shades(&ctx.t, ctx.t.color("accent.default"));
    let c = s / 2.0;
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{0}" height="{0}"><defs><linearGradient id="p" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="{1}"/><stop offset="1" stop-color="{2}"/></linearGradient></defs><g transform="translate({3},{3})">"#,
        n(s),
        sh.base.hex(),
        sh.light2.hex(),
        n(c)
    );
    for i in 0..5 {
        write!(svg, r#"<ellipse cx="{0}" cy="0" rx="{0}" ry="{1}" transform="rotate({2})" fill="url(#p)" fill-opacity="0.9"/>"#, n(s * 0.22), n(s * 0.08), n(i as f64 * 72.0 - 90.0)).unwrap();
    }
    svg.push_str("</g></svg>");
    svg
}

fn limine(ctx: &Ctx) -> Result<()> {
    let t = &ctx.t;
    if let Some(bytes) = super::wallpaper::source_png(ctx, Mode::Dark) {
        let key = crate::ctx::fnv1a(&bytes) ^ ((2560u64 << 32) | 1440u64) ^ 0x45_44_49_4e;
        ctx.cached("system/limine/lumen.png", key, || crate::svg::scale_png(&bytes, 2560, 1440, 0.45))?;
    } else {
        let bloom = super::wallpaper::bloom(ctx, Mode::Dark);
        let dimmed = bloom.replacen("</svg>", r##"<rect width="100%" height="100%" fill="#000000" fill-opacity="0.45"/></svg>"##, 1);
        ctx.render("system/limine/lumen.png", &dimmed, 2560, 1440)?;
    }
    let ansi = t.sv("terminal.dark.ansi");
    let pal = |r: std::ops::Range<usize>| ansi[r].iter().map(|c| c.trim_start_matches('#').to_lowercase()).collect::<Vec<_>>().join(";");
    let fg = t.color("terminal.dark.foreground").hex();
    let style = t.s("boot.limine_wallpaper_style");
    ctx.write(
        "system/limine/theme.conf",
        format!(
            "# lumen-begin (managed by `lumen install --system`)\n\
             timeout: {}\n\
             interface_branding: Lumen\n\
             interface_help_hidden: yes\n\
             wallpaper: boot():/lumen.png\n\
             wallpaper_style: {style}\n\
             backdrop: 000000\n\
             term_palette: {}\n\
             term_palette_bright: {}\n\
             term_background: 66000000\n\
             term_foreground: {}\n\
             term_background_bright: 66202020\n\
             term_foreground_bright: ffffff\n\
             term_margin: 64\n\
             term_margin_gradient: 24\n\
             # lumen-end\n",
            t.i("boot.limine_timeout"),
            pal(0..8),
            pal(8..16),
            &fg[1..],
        ),
    )
}

fn vconsole(ctx: &Ctx) -> Result<()> {
    let colors: Vec<Rgba> = ctx.t.sv("terminal.dark.ansi").iter().map(|s| Rgba::parse(s)).collect::<Result<_>>()?;
    let mut s = String::new();
    for ch in 0..3 {
        let row: Vec<String> = colors.iter().map(|c| c.u8s()[ch].to_string()).collect();
        writeln!(s, "{}", row.join(","))?;
    }
    ctx.write("system/vconsole/vtrgb", s)?;
    ctx.write(
        "system/systemd/lumen-vtrgb.service",
        "[Unit]\nDescription=Lumen console palette\nDefaultDependencies=no\nAfter=systemd-vconsole-setup.service\nBefore=getty.target\n\n[Service]\nType=oneshot\nExecStart=/usr/bin/setvtrgb /usr/share/lumen/vtrgb\n\n[Install]\nWantedBy=sysinit.target\n",
    )
}
