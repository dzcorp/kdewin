use crate::color::{Rgba, accent_shades};
use crate::ctx::{Ctx, fnv1a};
use crate::svg::{decode_png, n, png_dimensions, scale_pixmap};
use crate::tokens::Mode;
use anyhow::Result;
use std::fmt::Write;
use std::sync::{Arc, OnceLock};

const SIZES: [(u32, u32); 2] = [(3840, 2160), (2560, 1440)];
const SCALE_SALT: u64 = 0x5632_0000_0000_0000;

pub fn source_png(ctx: &Ctx, m: Mode) -> Option<Vec<u8>> {
    let name = if m == Mode::Dark { "wallpapers/lumen-dark.png" } else { "wallpapers/lumen-light.png" };
    std::fs::read(ctx.src(name)).ok()
}

struct SharedPng {
    bytes: Vec<u8>,
    hash: u64,
    dims: Option<(u32, u32)>,
    decoded: OnceLock<Result<resvg::tiny_skia::Pixmap, String>>,
}

impl SharedPng {
    fn new(bytes: Vec<u8>) -> Arc<Self> {
        let hash = fnv1a(&bytes);
        let dims = png_dimensions(&bytes);
        Arc::new(Self { bytes, hash, dims, decoded: OnceLock::new() })
    }

    fn render(&self, w: u32, h: u32) -> Result<Vec<u8>> {
        if self.dims == Some((w, h)) {
            return Ok(self.bytes.clone());
        }
        let pm = self
            .decoded
            .get_or_init(|| decode_png(&self.bytes).map_err(|e| e.to_string()))
            .as_ref()
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        scale_pixmap(pm, w, h, 0.0)
    }
}

/// Lumen wallpaper: renders curated 3D bloom PNG assets when present, or falls back to procedural SVG.
pub fn generate(ctx: &Ctx) -> Result<()> {
    let dir = "share/wallpapers/Lumen";
    enum Source {
        Png(Arc<SharedPng>),
        Svg(String),
    }
    let mut jobs: Vec<(String, Source, u32, u32)> = Vec::new();
    for m in Mode::ALL {
        let sub = if m == Mode::Dark { "images_dark" } else { "images" };
        let png = source_png(ctx, m).map(SharedPng::new);
        let svg = if png.is_none() { Some(bloom(ctx, m)) } else { None };
        let make_src = || match (&png, &svg) {
            (Some(p), _) => Source::Png(Arc::clone(p)),
            (_, Some(s)) => Source::Svg(s.clone()),
            _ => unreachable!(),
        };
        for &(w, h) in &SIZES {
            jobs.push((format!("{dir}/contents/{sub}/{w}x{h}.png"), make_src(), w, h));
        }
        if m == Mode::Dark {
            jobs.push((format!("{dir}/contents/screenshot.png"), make_src(), 400, 225));
        }
    }
    std::thread::scope(|scope| {
        let handles: Vec<_> = jobs
            .iter()
            .map(|(rel, src, w, h)| {
                scope.spawn(move || match src {
                    Source::Png(shared) => {
                        let key = shared.hash ^ SCALE_SALT ^ ((*w as u64) << 32 | *h as u64);
                        ctx.cached(rel, key, || shared.render(*w, *h))
                    }
                    Source::Svg(svg) => ctx.render(rel, svg, *w, *h),
                })
            })
            .collect();
        handles.into_iter().try_for_each(|j| j.join().expect("wallpaper thread"))
    })?;
    let sh = accent_shades(&ctx.t, ctx.t.color("accent.default"));
    ctx.write(
        format!("{dir}/metadata.json"),
        format!(
            "{{\n    \"KPackageStructure\": \"Wallpaper/Images\",\n    \"KPlugin\": {{\n        \"Authors\": [{{ \"Name\": \"{}\" }}],\n        \"Id\": \"Lumen\",\n        \"License\": \"CC-BY-SA-4.0\",\n        \"Name\": \"Lumen\"\n    }},\n    \"X-KDE-PlasmaImageWallpaper-AccentColor\": {{\n        \"Light\": \"{}\",\n        \"Dark\": \"{}\"\n    }}\n}}\n",
            ctx.t.s("meta.author"),
            sh.fill(false).hex(),
            sh.fill(true).hex(),
        ),
    )
}

pub fn bloom(ctx: &Ctx, m: Mode) -> String {
    let sh = accent_shades(&ctx.t, ctx.t.color("accent.default"));
    let dark = m == Mode::Dark;
    let (w, h) = (3840.0, 2160.0);
    let (bg0, bg1, glow) = if dark {
        (Rgba::parse("#09121f").unwrap(), Rgba::parse("#020408").unwrap(), sh.dark2)
    } else {
        (Rgba::parse("#eef4fb").unwrap(), Rgba::parse("#cfdff2").unwrap(), sh.light2)
    };
    let (root, tip) = if dark { (sh.dark2, sh.light2) } else { (sh.base, sh.light3) };
    let (cx, cy) = (w * 0.60, h * 0.60);
    let mut s = String::with_capacity(8192);
    write!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
<defs>
<linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{bg0}"/><stop offset="1" stop-color="{bg1}"/></linearGradient>
<radialGradient id="glow" cx="{gx}" cy="{gy}" r="0.55"><stop offset="0" stop-color="{glow}" stop-opacity="{go}"/><stop offset="1" stop-color="{glow}" stop-opacity="0"/></radialGradient>
<linearGradient id="petal" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="{root}" stop-opacity="0.95"/><stop offset="0.65" stop-color="{tip}" stop-opacity="0.85"/><stop offset="1" stop-color="{tip}" stop-opacity="0.35"/></linearGradient>
<filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="3"/></filter>
<filter id="haze" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="90"/></filter>
</defs>
<rect width="{w}" height="{h}" fill="url(#bg)"/>
<rect width="{w}" height="{h}" fill="url(#glow)"/>
"#,
        bg0 = bg0.hex(),
        bg1 = bg1.hex(),
        gx = n(cx / w),
        gy = n(cy / h),
        glow = glow.hex(),
        go = if dark { "0.55" } else { "0.5" },
        root = root.hex(),
        tip = tip.hex(),
    )
    .unwrap();

    let petals = 9;
    let blend = if dark { "screen" } else { "multiply" };
    let len = h * 0.55;
    writeln!(s, r#"<g transform="translate({},{})" filter="url(#haze)" opacity="0.6">"#, n(cx), n(cy)).unwrap();
    for i in 0..petals {
        let a = -150.0 + i as f64 * (130.0 / (petals - 1) as f64);
        writeln!(s, r#"<ellipse cx="{}" cy="0" rx="{}" ry="{}" transform="rotate({})" fill="{}"/>"#, n(len * 0.5), n(len * 0.5), n(len * 0.12), n(a), tip.hex()).unwrap();
    }
    s.push_str("</g>\n");
    writeln!(s, r#"<g transform="translate({},{})" filter="url(#soft)">"#, n(cx), n(cy)).unwrap();
    for i in 0..petals {
        let a = -150.0 + i as f64 * (130.0 / (petals - 1) as f64);
        let scale = 1.0 - (i as f64 - (petals as f64 - 1.0) / 2.0).abs() * 0.06;
        let l = len * scale;
        writeln!(
            s,
            r#"<ellipse cx="{}" cy="0" rx="{}" ry="{}" transform="rotate({})" fill="url(#petal)" style="mix-blend-mode:{blend}"/>"#,
            n(l * 0.5),
            n(l * 0.5),
            n(l * 0.13),
            n(a)
        )
        .unwrap();
    }
    s.push_str("</g>\n</svg>\n");
    s
}
