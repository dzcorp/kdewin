use crate::color::{Rgba, accent_shades};
use crate::ctx::Ctx;
use crate::tokens::{Mode, Tokens, fmt_num};
use anyhow::Result;

pub fn generate(ctx: &Ctx) -> Result<()> {
    let t = &ctx.t;
    for m in Mode::ALL {
        let vars = vars(t, m);
        let theme = format!("share/themes/Lumen-{}", m.title());
        let common = subst(COMMON, &vars);
        ctx.write(format!("{theme}/gtk-3.0/gtk.css"), format!("{}{common}{}", subst(HEADER, &vars), subst(GTK3, &vars)))?;
        ctx.write(format!("{theme}/gtk-4.0/gtk.css"), format!("{}{common}{}", subst(HEADER, &vars), subst(GTK4, &vars)))?;
        let dark_import = |ver: &str| {
            if m == Mode::Dark {
                "@import url(\"gtk.css\");\n".to_owned()
            } else {
                format!("@import url(\"../../Lumen-Dark/gtk-{ver}/gtk.css\");\n")
            }
        };
        ctx.write(format!("{theme}/gtk-3.0/gtk-dark.css"), dark_import("3.0"))?;
        ctx.write(format!("{theme}/gtk-4.0/gtk-dark.css"), dark_import("4.0"))?;
        ctx.write(
            format!("{theme}/index.theme"),
            format!(
                "[Desktop Entry]\nType=X-GNOME-Metatheme\nName=Lumen {0}\nComment=Lumen {0} GTK theme\nEncoding=UTF-8\n\n[X-GNOME-Metatheme]\nGtkTheme=Lumen-{0}\n",
                m.title()
            ),
        )?;
        ctx.write(format!("config/gtk-4.0/lumen-{}.css", m.name()), subst(ADWAITA, &vars))?;
    }
    Ok(())
}

fn subst(tpl: &str, vars: &[(String, String)]) -> String {
    let mut out = String::with_capacity(tpl.len() + 1024);
    let mut rest = tpl;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find('}') {
            Some(j) if after[..j].chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && j > 0 => {
                let key = &after[..j];
                let v = vars.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or_else(|| panic!("gtk template var {key}"));
                out.push_str(v);
                rest = &after[j + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn vars(t: &Tokens, m: Mode) -> Vec<(String, String)> {
    let dark = m == Mode::Dark;
    let sh = accent_shades(t, t.color("accent.default"));
    let mut v: Vec<(String, String)> = Vec::new();
    let mut put = |k: &str, val: String| v.push((k.to_owned(), val));
    for k in t.table("color.dark").keys() {
        put(&format!("c_{k}"), t.c(m, k).css());
    }
    for k in t.table("palette.dark").keys() {
        put(&format!("p_{k}"), t.p(m, k).css());
    }
    put("accent", sh.base.hex());
    put("accent_fill", sh.fill(dark).hex());
    put("accent_text", sh.text(dark).hex());
    put("accent_mix", if dark { "mix(@accent, white, 0.38)".into() } else { "shade(@accent, 0.82)".into() });
    put("accent_text_mix", if dark { "mix(@accent, white, 0.55)".into() } else { "shade(@accent, 0.65)".into() });
    put("dark", if dark { "true".into() } else { "false".into() });
    put("scheme", if dark { "dark".into() } else { "light".into() });
    let px = |k: &str| format!("{}px", fmt_num(t.f(k)));
    put("r_control", px("radius.control"));
    put("r_overlay", px("radius.overlay"));
    put("r_window", px("radius.window"));
    put("r_tooltip", px("radius.tooltip"));
    put("menu_item_h", px("size.menu_item_h"));
    put("control_h", px("size.control_h"));
    put("font", t.s("font.ui").to_owned());
    put("ms_fast", format!("{}ms", t.i("motion.fast_ms")));
    put("ms_faster", format!("{}ms", t.i("motion.faster_ms")));
    put("ease", {
        let b = t.fv("motion.decel");
        format!("cubic-bezier({}, {}, {}, {})", fmt_num(b[0]), fmt_num(b[1]), fmt_num(b[2]), fmt_num(b[3]))
    });
    let shadow = |key: &str| {
        let col = if dark { 3 } else { 4 };
        t.fvv(&format!("shadow.{key}"))
            .iter()
            .map(|r| format!("0 {}px {}px {}", fmt_num(r[1]), fmt_num(r[2]), Rgba::BLACK.alpha(r[col]).css()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    put("shadow_window", shadow("window_active"));
    // GTK sizes a client-decorated window's buffer to its shadow, so a smaller unfocused shadow resized the whole
    // window on every focus change (the edge blinked when Start opened). Unfocused keeps the geometry, lighter.
    let col = if dark { 3 } else { 4 };
    let active = t.fvv("shadow.window_active");
    let inactive = t.fvv("shadow.window_inactive");
    put(
        "shadow_window_inactive",
        active
            .iter()
            .zip(&inactive)
            .map(|(a, i)| format!("0 {}px {}px {}", fmt_num(a[1]), fmt_num(a[2]), Rgba::BLACK.alpha(i[col]).css()))
            .collect::<Vec<_>>()
            .join(", "),
    );
    put("shadow_flyout", shadow("flyout"));
    put("shadow_tooltip", shadow("tooltip"));
    put("menu_alpha", fmt_num(t.fm("surface.menu_alpha", m)));
    v
}

const HEADER: &str = r#"/* Lumen GTK theme — generated by `lumen gen`. Do not edit. */

/* Defaults; kde-gtk-config's colors.css (user provider) overrides the *_breeze names live. */
@define-color theme_bg_color_breeze {p_window};
@define-color theme_fg_color_breeze {p_text};
@define-color theme_base_color_breeze {p_view};
@define-color theme_text_color_breeze {p_text};
@define-color theme_selected_bg_color_breeze {accent};
@define-color theme_selected_fg_color_breeze {p_selection_text};
@define-color theme_header_background_breeze {p_header};
@define-color theme_header_foreground_breeze {p_text};
@define-color theme_titlebar_background_breeze {p_header};
@define-color theme_titlebar_foreground_breeze {p_text};
@define-color theme_titlebar_background_backdrop_breeze {p_header_inactive};
@define-color theme_titlebar_foreground_backdrop_breeze {p_text_inactive};
@define-color tooltip_background_breeze {p_tooltip};
@define-color tooltip_text_breeze {p_text};
@define-color link_color_breeze {p_link};
@define-color link_visited_color_breeze {p_link_visited};
@define-color error_color_breeze {p_negative};
@define-color warning_color_breeze {p_neutral};
@define-color success_color_breeze {p_positive};
@define-color insensitive_fg_color_breeze {p_text_disabled};

@define-color accent @theme_selected_bg_color_breeze;
@define-color accent_fill {accent_mix};
@define-color accent_text {accent_text_mix};
@define-color on_accent {c_text_on_accent};
@define-color window_bg @theme_bg_color_breeze;
@define-color view_bg @theme_base_color_breeze;
@define-color header_bg @theme_titlebar_background_breeze;
@define-color header_bg_backdrop @theme_titlebar_background_backdrop_breeze;
@define-color fg @theme_fg_color_breeze;
@define-color fg_secondary {c_text_secondary};
@define-color fg_tertiary {c_text_tertiary};
@define-color fg_disabled {c_text_disabled};
@define-color tooltip_bg @tooltip_background_breeze;
@define-color menu_bg alpha({c_bg_quaternary}, {menu_alpha});
@define-color control {c_control_fill};
@define-color control_hover {c_control_fill_hover};
@define-color control_pressed {c_control_fill_pressed};
@define-color control_disabled {c_control_fill_disabled};
@define-color input_active {c_control_fill_input_active};
@define-color strong_fill {c_control_strong_fill};
@define-color solid_fill {c_control_solid_fill};
@define-color subtle_hover {c_subtle_fill_hover};
@define-color subtle_pressed {c_subtle_fill_pressed};
@define-color alt_fill {c_control_alt_fill};
@define-color alt_hover {c_control_alt_fill_hover};
@define-color alt_pressed {c_control_alt_fill_pressed};
@define-color stroke {c_control_stroke};
@define-color stroke2 {c_control_stroke_secondary};
@define-color strong_stroke {c_control_strong_stroke};
@define-color strong_stroke_disabled {c_control_strong_stroke_disabled};
@define-color card_bg {c_card_bg};
@define-color card_stroke {c_card_stroke};
@define-color surface_stroke {c_surface_stroke_flyout};
@define-color divider {c_divider};
@define-color focus_outer {c_focus_outer};
@define-color critical {c_critical};
@define-color caution {c_caution};
@define-color success {c_success};
@define-color close_hover {c_close_hover};

/* Standard names apps reference directly. */
@define-color theme_bg_color @window_bg;
@define-color theme_fg_color @fg;
@define-color theme_base_color @view_bg;
@define-color theme_text_color @fg;
@define-color theme_selected_bg_color @accent;
@define-color theme_selected_fg_color @theme_selected_fg_color_breeze;
@define-color insensitive_bg_color @window_bg;
@define-color insensitive_fg_color @fg_disabled;
@define-color insensitive_base_color @view_bg;
@define-color theme_unfocused_bg_color @window_bg;
@define-color theme_unfocused_fg_color @fg;
@define-color theme_unfocused_base_color @view_bg;
@define-color theme_unfocused_text_color @fg;
@define-color theme_unfocused_selected_bg_color @accent;
@define-color theme_unfocused_selected_fg_color @theme_selected_fg_color_breeze;
@define-color borders @stroke2;
@define-color unfocused_borders @stroke;
@define-color warning_color @warning_color_breeze;
@define-color error_color @error_color_breeze;
@define-color success_color @success_color_breeze;
@define-color accent_color @accent_text;
@define-color accent_bg_color @accent_fill;
@define-color accent_fg_color @on_accent;
@define-color window_bg_color @window_bg;
@define-color window_fg_color @fg;
@define-color view_bg_color @view_bg;
@define-color view_fg_color @fg;
@define-color headerbar_bg_color @header_bg;
@define-color headerbar_fg_color @fg;
@define-color card_bg_color @card_bg;
@define-color card_fg_color @fg;
@define-color popover_bg_color {c_bg_quaternary};
@define-color popover_fg_color @fg;
@define-color dialog_bg_color @window_bg;
@define-color dialog_fg_color @fg;
@define-color sidebar_bg_color @window_bg;
@define-color sidebar_fg_color @fg;

"#;

const COMMON: &str = r#"
* {
  outline-color: @focus_outer;
  outline-style: solid;
  outline-offset: -3px;
  outline-width: 0;
  -gtk-secondary-caret-color: @accent;
}

*:focus-visible { outline-width: 2px; }

window, .background { background-color: @window_bg; color: @fg; }

label.dim-label, .dim-label { color: @fg_secondary; }
label:disabled, *:disabled label { color: @fg_disabled; }
.title { font-weight: 600; }
.subtitle { font-size: 0.85em; color: @fg_secondary; }
.heading { font-weight: 600; }
.caption { font-size: 0.85em; }

*:link, button.link > label { color: @accent_text; }
*:link:visited { color: @link_visited_color_breeze; }
*:link:hover { text-decoration: underline; }

/* views */
.view, view, textview > text, iconview, treeview.view {
  background-color: @view_bg;
  color: @fg;
}
.view:selected, treeview.view:selected, iconview:selected, flowbox > flowboxchild:selected {
  background-color: alpha(@accent, 0.28);
  color: @fg;
}
textview > text selection, entry selection, label selection, text selection {
  background-color: alpha(@accent, 0.45);
  color: @fg;
}
rubberband, .rubberband { background-color: alpha(@accent, 0.2); border: 1px solid @accent; }

/* header bars */
headerbar, .titlebar:not(headerbar) {
  background-color: @header_bg;
  color: @fg;
  min-height: 40px;
  padding: 0 4px;
  border-bottom: 1px solid @divider;
  box-shadow: none;
}
.titlebar:not(headerbar) { padding: 0; border-bottom: none; }
headerbar:backdrop, .titlebar:not(headerbar):backdrop { background-color: @header_bg_backdrop; color: @fg_secondary; }
headerbar .title { font-weight: 400; }
headerbar entry,
headerbar button:not(.titlebutton):not(.minimize):not(.maximize):not(.close),
headerbar spinbutton { margin-top: 4px; margin-bottom: 4px; }

/* buttons */
button {
  min-height: 24px;
  min-width: 16px;
  padding: 3px 11px;
  border-radius: {r_control};
  border: 1px solid @stroke;
  border-top-color: @stroke2;
  background-color: @control;
  background-image: none;
  color: @fg;
  box-shadow: none;
  transition: background-color {ms_faster} linear, border-color {ms_faster} linear;
}
button:hover { background-color: @control_hover; }
button:active, button:checked { background-color: @control_pressed; border-color: @stroke; color: @fg_secondary; }
button:disabled { background-color: @control_disabled; color: @fg_disabled; border-color: @stroke; }
button.flat, button.image-button.flat, button.titlebutton {
  background-color: transparent;
  border-color: transparent;
}
button.flat:hover { background-color: @subtle_hover; }
button.flat:active, button.flat:checked { background-color: @subtle_pressed; }
button.image-button { padding: 4px; min-width: 24px; }
button.circular { border-radius: 9999px; padding: 4px; }
button.suggested-action, button.default {
  background-color: @accent_fill;
  border-color: alpha(white, 0.08);
  border-bottom-color: alpha(black, 0.14);
  color: @on_accent;
}
button.suggested-action:hover, button.default:hover { background-color: alpha(@accent_fill, 0.9); }
button.suggested-action:active, button.default:active { background-color: alpha(@accent_fill, 0.8); color: alpha(@on_accent, 0.75); }
button.suggested-action:disabled { background-color: @strong_stroke_disabled; color: @fg_disabled; }
button.destructive-action { background-color: @critical; border-color: transparent; color: @on_accent; }
button.destructive-action:hover { background-color: alpha(@critical, 0.9); }
button.toggle:checked, button:checked:not(.flat) {
  background-color: @accent_fill;
  border-color: transparent;
  color: @on_accent;
}

/* window controls (Win11 caption buttons) */
headerbar button.titlebutton,
.titlebar button.titlebutton,
button.titlebutton,
headerbar windowcontrols > button,
headerbar windowcontrols > button.image-button,
.titlebar windowcontrols > button,
.titlebar windowcontrols > button.image-button,
windowcontrols > button,
windowcontrols > button.image-button {
  min-width: 46px;
  min-height: 32px;
  margin: 0;
  padding: 0;
  border-radius: 0;
  border: none;
  background-color: transparent;
  color: @fg;
}
headerbar button.titlebutton:backdrop,
.titlebar button.titlebutton:backdrop,
button.titlebutton:backdrop,
headerbar windowcontrols > button:backdrop,
headerbar windowcontrols > button.image-button:backdrop,
windowcontrols > button:backdrop { color: @fg_tertiary; }
headerbar button.titlebutton:hover,
.titlebar button.titlebutton:hover,
button.titlebutton:hover,
headerbar windowcontrols > button:hover,
headerbar windowcontrols > button.image-button:hover,
windowcontrols > button:hover { background-color: @subtle_hover; color: @fg; }
headerbar button.titlebutton:active,
.titlebar button.titlebutton:active,
button.titlebutton:active,
headerbar windowcontrols > button:active,
headerbar windowcontrols > button.image-button:active,
windowcontrols > button:active { background-color: @subtle_pressed; color: alpha(@fg, 0.75); }
headerbar button.titlebutton.close:hover,
.titlebar button.titlebutton.close:hover,
button.titlebutton.close:hover,
headerbar windowcontrols > button.close:hover,
headerbar windowcontrols > button.image-button.close:hover,
windowcontrols > button.close:hover { background-color: @close_hover; color: white; }
headerbar button.titlebutton.close:active,
.titlebar button.titlebutton.close:active,
button.titlebutton.close:active,
headerbar windowcontrols > button.close:active,
headerbar windowcontrols > button.image-button.close:active,
windowcontrols > button.close:active { background-color: alpha(@close_hover, 0.9); color: alpha(white, 0.7); }

/* entries */
entry, spinbutton:not(.vertical), searchbar entry {
  min-height: 30px;
  padding: 0 10px;
  border-radius: {r_control};
  border: 1px solid @stroke;
  border-bottom-color: @strong_stroke;
  background-color: @control;
  color: @fg;
  caret-color: @fg;
  box-shadow: none;
}
entry:hover, spinbutton:hover { background-color: @control_hover; }
entry:focus-within, entry:focus, spinbutton:focus-within {
  background-color: @input_active;
  border-bottom-color: @accent_fill;
  box-shadow: inset 0 -1px @accent_fill;
}
entry:disabled { background-color: @control_disabled; color: @fg_disabled; border-bottom-color: @stroke; }
entry.error { border-bottom-color: @critical; box-shadow: inset 0 -1px @critical; }
entry image { color: @fg_secondary; }
spinbutton button { border: none; background: transparent; min-width: 24px; }

/* check & radio */
check, radio {
  min-width: 18px;
  min-height: 18px;
  margin: 0 6px 0 0;
  border: 1px solid @strong_stroke;
  background-color: @alt_fill;
  background-image: none;
  color: @on_accent;
  -gtk-icon-source: none;
}
check { border-radius: {r_control}; }
radio { border-radius: 9999px; }
check:hover, radio:hover { background-color: @alt_hover; }
check:active, radio:active { background-color: @alt_pressed; }
check:checked, check:indeterminate {
  background-color: @accent_fill;
  border-color: @accent_fill;
}
check:checked { -gtk-icon-source: -gtk-icontheme("object-select-symbolic"); }
check:indeterminate { -gtk-icon-source: -gtk-icontheme("list-remove-symbolic"); }
radio:checked {
  background-color: @on_accent;
  border-color: @accent_fill;
  box-shadow: inset 0 0 0 4px @accent_fill;
}
radio:checked:hover { box-shadow: inset 0 0 0 3px @accent_fill; }
check:disabled, radio:disabled { border-color: @strong_stroke_disabled; background-color: transparent; }
check:checked:disabled { background-color: @strong_stroke_disabled; border-color: transparent; }

/* switch */
switch {
  min-width: 38px;
  min-height: 18px;
  border-radius: 9999px;
  border: 1px solid @strong_stroke;
  background-color: @alt_fill;
  color: transparent;
  font-size: 0;
}
switch:hover { background-color: @alt_hover; }
switch:checked { background-color: @accent_fill; border-color: @accent_fill; }
switch slider {
  min-width: 12px;
  min-height: 12px;
  margin: 2px;
  border-radius: 9999px;
  border: none;
  background-color: @fg_secondary;
  transition: all {ms_fast} {ease};
}
switch:hover slider { min-width: 14px; min-height: 14px; margin: 1px; }
switch:checked slider { background-color: @on_accent; }
switch:disabled { border-color: @strong_stroke_disabled; }
switch:disabled slider { background-color: @fg_disabled; }

/* scale */
scale { padding: 8px; min-height: 20px; min-width: 20px; }
scale trough { min-height: 4px; min-width: 4px; border-radius: 2px; background-color: @strong_fill; border: none; }
scale highlight { border-radius: 2px; background-color: @accent_fill; }
scale slider {
  min-width: 20px;
  min-height: 20px;
  margin: -8px;
  border-radius: 9999px;
  border: 1px solid @stroke2;
  background-color: @accent_fill;
  box-shadow: inset 0 0 0 4px @solid_fill;
  transition: box-shadow {ms_fast} {ease};
}
scale slider:hover { box-shadow: inset 0 0 0 3px @solid_fill; }
scale slider:active { box-shadow: inset 0 0 0 5px @solid_fill; }
scale:disabled highlight, scale:disabled slider { background-color: @strong_stroke_disabled; }

/* progress & level */
progressbar trough { min-height: 3px; min-width: 3px; border-radius: 2px; background-color: @strong_stroke_disabled; border: none; }
progressbar progress { min-height: 3px; min-width: 3px; border-radius: 2px; background-color: @accent_fill; border: none; }
progressbar.osd trough { background-color: transparent; }
levelbar block { min-height: 4px; min-width: 4px; border-radius: 2px; }
levelbar block.filled, levelbar block.high { background-color: @accent_fill; }
levelbar block.low { background-color: @caution; }
levelbar block.empty { background-color: @strong_stroke_disabled; }

/* scrollbars: thin indicator, expands on hover */
scrollbar { background-color: transparent; border: none; transition: all {ms_fast} {ease}; }
scrollbar slider {
  min-width: 6px;
  min-height: 6px;
  margin: 3px;
  border-radius: 9999px;
  border: none;
  background-color: @strong_fill;
}
scrollbar slider:hover { background-color: @fg_secondary; }
scrollbar slider:active { background-color: @fg; }
scrollbar.overlay-indicator:not(.hovering) slider { min-width: 2px; min-height: 2px; margin: 4px; }
scrollbar.overlay-indicator.hovering { background-color: alpha(@window_bg, 0.6); }
scrollbar button { min-width: 0; min-height: 0; padding: 0; border: none; background: none; -gtk-icon-source: none; }

/* lists & sidebars */
list, listview, columnview { background-color: @view_bg; }
list > row, listview > row { padding: 2px 4px; border-radius: {r_control}; }
list > row:hover, listview > row:hover, columnview > listview > row:hover { background-color: @subtle_hover; }
list > row:selected, listview > row:selected, columnview > listview > row:selected { background-color: alpha(@accent, 0.24); color: @fg; }
.navigation-sidebar, placessidebar, stacksidebar, .sidebar { background-color: transparent; border: none; }
.navigation-sidebar > row, placessidebar row, stacksidebar row { margin: 1px 4px; min-height: 32px; border-radius: {r_control}; }
.navigation-sidebar > row:selected, placessidebar row:selected, stacksidebar row:selected {
  background-color: @subtle_hover;
  color: @fg;
  box-shadow: inset 3px 0 @accent_fill;
}
treeview.view header button {
  padding: 4px 8px;
  border: none;
  border-radius: 0;
  border-right: 1px solid @divider;
  background-color: transparent;
  color: @fg_secondary;
}
treeview.view header button:hover { background-color: @subtle_hover; color: @fg; }

/* notebook */
notebook > header { background-color: @window_bg; border: none; border-bottom: 1px solid @card_stroke; padding: 4px 4px 0; }
notebook > header tab {
  min-height: 28px;
  padding: 2px 12px;
  border: 1px solid transparent;
  border-radius: {r_overlay} {r_overlay} 0 0;
  color: @fg_secondary;
}
notebook > header tab:hover { background-color: @subtle_hover; color: @fg; }
notebook > header tab:checked { background-color: @view_bg; border-color: @card_stroke; border-bottom-color: @view_bg; color: @fg; }
notebook > stack:not(:only-child) { background-color: @view_bg; }

/* menus, popovers, tooltips */
menubar { padding: 0; box-shadow: none; }
menubar > menuitem, menubar > item { min-height: 28px; padding: 2px 10px; border-radius: {r_control}; }
menubar > menuitem:hover, menubar > item:hover { background-color: @subtle_hover; }
menu, .menu, .context-menu {
  margin: 0;
  padding: 4px;
  border-radius: {r_overlay};
  background-color: @menu_bg;
  border: 1px solid @surface_stroke;
}
menu menuitem, .menu menuitem {
  min-height: {menu_item_h};
  padding: 0 11px;
  border-radius: {r_control};
  color: @fg;
}
menu menuitem:hover, .menu menuitem:hover { background-color: @subtle_hover; }
menu menuitem:disabled { color: @fg_disabled; }
menu separator { margin: 4px -4px; background-color: @divider; min-height: 1px; }
menu menuitem accelerator { color: @fg_tertiary; }
tooltip, tooltip.background, .tooltip {
  padding: 6px 9px 8px;
  border-radius: {r_tooltip};
  background-color: @tooltip_bg;
  border: 1px solid @surface_stroke;
  color: @fg;
  box-shadow: none;
}
tooltip * { color: @fg; background-color: transparent; }

/* misc containers */
frame > border, .frame { border: 1px solid @card_stroke; border-radius: {r_control}; }
separator { background-color: @divider; min-width: 1px; min-height: 1px; }
paned > separator { background-color: @divider; }
toolbar, .toolbar, actionbar > revealer > box { background-color: @window_bg; padding: 4px; border: none; }
actionbar > revealer > box { border-top: 1px solid @divider; }
statusbar { color: @fg_secondary; padding: 2px 8px; }
infobar > revealer > box { padding: 8px; border-radius: {r_control}; border: 1px solid @card_stroke; }
infobar.info > revealer > box { background-color: alpha(@accent, 0.12); }
infobar.warning > revealer > box { background-color: {c_caution_bg}; }
infobar.error > revealer > box { background-color: {c_critical_bg}; }
infobar.question > revealer > box { background-color: alpha(@accent, 0.12); }
.card, .boxed-list { background-color: @card_bg; border: 1px solid @card_stroke; border-radius: {r_overlay}; }
calendar { background-color: @view_bg; border: 1px solid @card_stroke; border-radius: {r_control}; padding: 2px; }
calendar:selected { background-color: @accent_fill; color: @on_accent; border-radius: 9999px; }
calendar.header { border: none; }
combobox button.combo, dropdown > button { padding-right: 8px; }
spinner { color: @accent_fill; }
.osd { background-color: alpha({c_bg_quaternary}, 0.92); color: @fg; border-radius: {r_overlay}; }
"#;

const GTK3: &str = r#"
/* GTK3 */
* { -gtk-outline-radius: {r_control}; }
window.csd, messagedialog.csd { border-radius: {r_window}; }
window.csd.maximized, window.csd.tiled, window.csd.fullscreen,
window.csd.tiled-top, window.csd.tiled-left, window.csd.tiled-right, window.csd.tiled-bottom,
messagedialog.csd.maximized, messagedialog.csd.tiled, messagedialog.csd.fullscreen {
  border-radius: 0;
}
window.csd.popup, .popup.background { background-color: transparent; border-radius: 0; }
decoration {
  border-radius: {r_window} {r_window} {r_window} {r_window};
  box-shadow: 0 0 0 1px @surface_stroke, {shadow_window};
  margin: 10px;
}
decoration:backdrop { box-shadow: 0 0 0 1px @surface_stroke, {shadow_window_inactive}; }
window.maximized decoration, window.tiled decoration, window.fullscreen decoration,
window.tiled-top decoration, window.tiled-left decoration, window.tiled-right decoration, window.tiled-bottom decoration {
  border-radius: 0;
  box-shadow: none;
  margin: 0;
}
window.ssd decoration { box-shadow: none; margin: 0; border-radius: 0; }
window.solid-csd decoration { border-radius: 0; margin: 0; box-shadow: 0 0 0 1px @surface_stroke; }
.csd.popup decoration { border-radius: {r_overlay}; box-shadow: {shadow_flyout}; margin: 0; }
.csd headerbar, .csd .titlebar { border-radius: {r_window} {r_window} 0 0; }
.maximized headerbar, .tiled headerbar, .fullscreen headerbar,
.tiled-top headerbar, .tiled-left headerbar, .tiled-right headerbar, .tiled-bottom headerbar,
.maximized .titlebar, .tiled .titlebar, .fullscreen .titlebar,
.tiled-top .titlebar, .tiled-left .titlebar, .tiled-right .titlebar, .tiled-bottom .titlebar { border-radius: 0; }
headerbar separator.titlebutton, .titlebar separator.titlebutton {
  min-width: 0;
  min-height: 0;
  margin: 0;
  padding: 0;
  border: none;
  background: transparent;
}
headerbar > box.right, .titlebar > box.right { margin-right: -4px; }
headerbar > box.left, .titlebar > box.left { margin-left: -4px; }
headerbar > box.right > button.titlebutton + button.titlebutton,
headerbar > box.left > button.titlebutton + button.titlebutton,
.titlebar > box.right > button.titlebutton + button.titlebutton,
.titlebar > box.left > button.titlebutton + button.titlebutton {
  margin-left: -6px;
}
window.csd:not(.maximized):not(.tiled):not(.fullscreen):not(.tiled-top):not(.tiled-left):not(.tiled-right):not(.tiled-bottom) headerbar > box.right > button.titlebutton:last-child,
window.csd:not(.maximized):not(.tiled):not(.fullscreen):not(.tiled-top):not(.tiled-left):not(.tiled-right):not(.tiled-bottom) .titlebar > box.right > button.titlebutton:last-child {
  border-top-right-radius: {r_window};
}
window.csd:not(.maximized):not(.tiled):not(.fullscreen):not(.tiled-top):not(.tiled-left):not(.tiled-right):not(.tiled-bottom) headerbar > box.left > button.titlebutton:first-child,
window.csd:not(.maximized):not(.tiled):not(.fullscreen):not(.tiled-top):not(.tiled-left):not(.tiled-right):not(.tiled-bottom) .titlebar > box.left > button.titlebutton:first-child {
  border-top-left-radius: {r_window};
}
tooltip.csd decoration { border-radius: {r_tooltip}; box-shadow: {shadow_tooltip}; margin: 0; }
/* GTK3 GtkPopover is drawn inside the parent window surface (never blurred by KWin), so keep it opaque. */
popover, popover.background {
  padding: 4px;
  border-radius: {r_overlay};
  background-color: {c_bg_quaternary};
  border: 1px solid @surface_stroke;
  box-shadow: {shadow_flyout};
}
popover modelbutton, popover.menu modelbutton { min-height: {menu_item_h}; padding: 0 11px; border-radius: {r_control}; }
popover modelbutton:hover { background-color: @subtle_hover; }
menuitem check, menuitem radio { margin: 0 6px 0 -4px; }
GtkScrollbar, scrollbar { -GtkScrollbar-has-backward-stepper: false; -GtkScrollbar-has-forward-stepper: false; }
treeview.view { -GtkTreeView-horizontal-separator: 4; -GtkTreeView-grid-line-width: 1; }
.titlebar:not(headerbar) > separator { background-color: @divider; }
"#;

const GTK4: &str = r#"
/* GTK4 */
window.csd { border-radius: {r_window}; box-shadow: 0 0 0 1px @surface_stroke, {shadow_window}; }
window.csd:backdrop { box-shadow: 0 0 0 1px @surface_stroke, {shadow_window_inactive}; }
window.csd.maximized, window.csd.maximized:backdrop,
window.csd.tiled, window.csd.tiled:backdrop,
window.csd.fullscreen, window.csd.fullscreen:backdrop,
window.csd.tiled-top, window.csd.tiled-top:backdrop,
window.csd.tiled-left, window.csd.tiled-left:backdrop,
window.csd.tiled-right, window.csd.tiled-right:backdrop,
window.csd.tiled-bottom, window.csd.tiled-bottom:backdrop,
window.maximized, window.tiled, window.fullscreen,
window.tiled-top, window.tiled-left, window.tiled-right, window.tiled-bottom {
  border-radius: 0;
  box-shadow: none;
}
window.csd > .titlebar, window.csd > headerbar { border-radius: {r_window} {r_window} 0 0; }
window.maximized > .titlebar, window.maximized > headerbar,
window.tiled > .titlebar, window.tiled > headerbar,
window.fullscreen > .titlebar, window.fullscreen > headerbar,
window.tiled-top > .titlebar, window.tiled-top > headerbar,
window.tiled-left > .titlebar, window.tiled-left > headerbar,
window.tiled-right > .titlebar, window.tiled-right > headerbar,
window.tiled-bottom > .titlebar, window.tiled-bottom > headerbar {
  border-radius: 0;
}
window.csd:not(.maximized):not(.tiled):not(.fullscreen):not(.tiled-top):not(.tiled-left):not(.tiled-right):not(.tiled-bottom) windowcontrols.end > button:last-child {
  border-top-right-radius: {r_window};
}
window.csd:not(.maximized):not(.tiled):not(.fullscreen):not(.tiled-top):not(.tiled-left):not(.tiled-right):not(.tiled-bottom) windowcontrols.start > button:first-child {
  border-top-left-radius: {r_window};
}
headerbar windowcontrols, .titlebar windowcontrols, windowcontrols {
  border-spacing: 0;
  padding: 0;
  margin: 0;
}
headerbar windowcontrols.end, .titlebar windowcontrols.end { margin-right: -4px; }
headerbar windowcontrols.start, .titlebar windowcontrols.start { margin-left: -4px; }
tooltip.background { box-shadow: {shadow_tooltip}; }
popover.background { background-color: transparent; }
popover > contents {
  padding: 4px;
  border-radius: {r_overlay};
  background-color: @menu_bg;
  border: 1px solid @surface_stroke;
  box-shadow: {shadow_flyout};
  color: @fg;
}
popover > arrow { background-color: @menu_bg; border: 1px solid @surface_stroke; }
popover.menu modelbutton { min-height: {menu_item_h}; padding: 0 11px; border-radius: {r_control}; }
popover.menu modelbutton:hover, popover.menu modelbutton:selected { background-color: @subtle_hover; }
popover.menu separator { margin: 4px -4px; }
window.dialog.message .dialog-action-area > button, .message-dialog .response-area > button { border-radius: 0; }
dropdown popover listview > row { min-height: 30px; }
"#;

const ADWAITA: &str = r#"/* Lumen colors for libadwaita apps — generated by `lumen gen`. */
/* References kde-gtk-config's colors.css (@*_breeze) so Day/Night and accent changes apply live. */
@define-color accent_color @link_color_breeze;
@define-color accent_bg_color @theme_selected_bg_color_breeze;
@define-color accent_fg_color @theme_selected_fg_color_breeze;
@define-color destructive_color @error_color_breeze;
@define-color destructive_bg_color {c_close_hover};
@define-color destructive_fg_color #ffffff;
@define-color error_color @error_color_breeze;
@define-color error_bg_color @error_color_breeze;
@define-color error_fg_color @theme_selected_fg_color_breeze;
@define-color warning_color @warning_color_breeze;
@define-color warning_bg_color @warning_color_breeze;
@define-color warning_fg_color @theme_bg_color_breeze;
@define-color success_color @success_color_breeze;
@define-color success_bg_color @success_color_breeze;
@define-color success_fg_color @theme_bg_color_breeze;
@define-color window_bg_color @theme_bg_color_breeze;
@define-color window_fg_color @theme_fg_color_breeze;
@define-color view_bg_color @theme_base_color_breeze;
@define-color view_fg_color @theme_fg_color_breeze;
@define-color headerbar_bg_color @theme_header_background_breeze;
@define-color headerbar_fg_color @theme_header_foreground_breeze;
@define-color headerbar_backdrop_color @theme_header_background_backdrop_breeze;
@define-color headerbar_border_color @borders_breeze;
@define-color sidebar_bg_color @theme_bg_color_breeze;
@define-color sidebar_fg_color @theme_fg_color_breeze;
@define-color sidebar_backdrop_color @theme_header_background_backdrop_breeze;
@define-color sidebar_border_color @borders_breeze;
@define-color secondary_sidebar_bg_color @theme_bg_color_breeze;
@define-color secondary_sidebar_fg_color @theme_fg_color_breeze;
@define-color secondary_sidebar_backdrop_color @theme_header_background_backdrop_breeze;
@define-color card_bg_color @theme_button_background_normal_breeze;
@define-color card_fg_color @theme_fg_color_breeze;
@define-color dialog_bg_color @theme_bg_color_breeze;
@define-color dialog_fg_color @theme_fg_color_breeze;
@define-color popover_bg_color @tooltip_background_breeze;
@define-color popover_fg_color @tooltip_text_breeze;
@define-color thumbnail_bg_color @tooltip_background_breeze;
@define-color thumbnail_fg_color @tooltip_text_breeze;

:root {
  --accent-color: @accent_color;
  --accent-bg-color: @accent_bg_color;
  --accent-fg-color: @accent_fg_color;
  --destructive-color: @destructive_color;
  --destructive-bg-color: @destructive_bg_color;
  --destructive-fg-color: @destructive_fg_color;
  --error-color: @error_color;
  --error-bg-color: @error_bg_color;
  --error-fg-color: @error_fg_color;
  --warning-color: @warning_color;
  --warning-bg-color: @warning_bg_color;
  --warning-fg-color: @warning_fg_color;
  --success-color: @success_color;
  --success-bg-color: @success_bg_color;
  --success-fg-color: @success_fg_color;
  --window-bg-color: @window_bg_color;
  --window-fg-color: @window_fg_color;
  --view-bg-color: @view_bg_color;
  --view-fg-color: @view_fg_color;
  --headerbar-bg-color: @headerbar_bg_color;
  --headerbar-fg-color: @headerbar_fg_color;
  --headerbar-backdrop-color: @headerbar_backdrop_color;
  --headerbar-border-color: @headerbar_border_color;
  --sidebar-bg-color: @sidebar_bg_color;
  --sidebar-fg-color: @sidebar_fg_color;
  --sidebar-backdrop-color: @sidebar_backdrop_color;
  --sidebar-border-color: @sidebar_border_color;
  --secondary-sidebar-bg-color: @secondary_sidebar_bg_color;
  --secondary-sidebar-fg-color: @secondary_sidebar_fg_color;
  --secondary-sidebar-backdrop-color: @secondary_sidebar_backdrop_color;
  --card-bg-color: @card_bg_color;
  --card-fg-color: @card_fg_color;
  --dialog-bg-color: @dialog_bg_color;
  --dialog-fg-color: @dialog_fg_color;
  --popover-bg-color: @popover_bg_color;
  --popover-fg-color: @popover_fg_color;
  --thumbnail-bg-color: @thumbnail_bg_color;
  --thumbnail-fg-color: @thumbnail_fg_color;
  --border-color: @borders_breeze;
  --window-radius: {r_window};
}
"#;
