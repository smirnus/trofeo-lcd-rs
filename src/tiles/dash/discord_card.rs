//! (fork) The DISCORD VOICE card of the dash layouts (`cards = ..., discord`).
//!
//! The voice data comes from `src/discord.rs`, adapted from Overlayed 0.6.2
//! (https://github.com/overlayeddev/overlayed), licensed under AGPL-3.0 — see
//! THIRD_PARTY_NOTICES.md. The Discord code is kept in these two files only, so it can be
//! traced, updated or removed on its own.
//!
//! Hooked in by `fork.rs` (`fill_discord`, `draw_discord`).

use super::*;

/// Most participants listed (two columns of a tall card).
const MAX_PEOPLE: usize = 24;

/// Voice-activity icon colours: very dark green while silent, light green while speaking.
const SILENT: Rgb = (18, 62, 32);
const SPEAKING: Rgb = (96, 245, 140);
/// Muted / deafened icons (a crossed microphone / crossed headphones): dark red.
const OFF: Rgb = (139, 16, 32);

/// The texts of the card: room name, participant count and one line per participant
/// (`speaking|state|name`, state = `m` muted, `d` deafened, empty otherwise).
pub(super) fn fill_panel(p: &mut Panel) {
    let voice = crate::discord::snapshot();
    p.title = "DISCORD VOICE".into();
    p.text = true;
    if voice.channel.is_empty() {
        p.hero = if voice.connected { "NOT IN VOICE".into() } else { "CONNECT DISCORD".into() };
        p.sub = if voice.error.is_empty() { "WAITING FOR VOICE CHANNEL".into() } else { "RPC CONNECTION ERROR".into() };
    } else {
        p.hero = voice.channel;
        p.sub = format!("{} PARTICIPANTS", voice.users.len());
        p.lines = voice
            .users
            .iter()
            .take(MAX_PEOPLE)
            .map(|u| {
                // deafened also mutes, so it wins
                let state = if u.self_deafened || u.deafened { "d" } else if u.self_muted || u.muted { "m" } else { "" };
                format!("{}|{state}|{}", if u.speaking { "1" } else { "0" }, u.name)
            })
            .collect();
    }
}

/// The room name, then the participants: a voice-activity icon and the name, in one column,
/// or two columns split by a thin vertical line when they don't fit in one.
pub(super) fn draw(p: &mut Painter, _c: &Ctx, panel: &Panel, _idx: usize, g: &CardGeom) {
    let CardGeom { x, y, h, pad, inner, lbase, ink, .. } = *g;
    let room_size = (h * 0.1).clamp(10.0, 19.0);
    let room_base = lbase + pad * 0.55 + room_size;
    if panel.hero == "NOT IN VOICE" || panel.hero == "CONNECT DISCORD" {
        p.text(x + pad, room_base, &clip(p, &panel.hero, room_size, inner, W::Medium), room_size, W::Medium, ink, 225);
        return;
    }
    p.text(x + pad, room_base, &clip(p, &panel.hero, room_size, inner, W::Medium), room_size, W::Medium, ink, 235);

    let top = room_base + room_size * 0.55;
    let bottom = y + h - pad * 0.55;
    let area_h = (bottom - top).max(1.0);
    let n = panel.lines.len();
    if n == 0 {
        return;
    }
    let mut name_size = (h * 0.072).clamp(9.0, 14.0);
    let rows_for = |size: f32| ((area_h / (size * 1.7)).floor() as usize).max(1);
    let cols = if n > rows_for(name_size) { 2 } else { 1 };
    let col_gap = pad * 0.9;
    let col_w = if cols == 2 { (inner - col_gap) / 2.0 } else { inner };
    if cols == 2 {
        // narrower columns: a smaller name (down to 9 px) so typical names fit whole
        name_size = (col_w / 8.5).clamp(9.0, name_size);
    }
    let row_h = name_size * 1.7;
    let rows = rows_for(name_size);
    let slots = rows * cols;
    if cols == 2 {
        let used_rows = rows.min(n) as f32;
        let lx = x + pad + col_w + col_gap * 0.5;
        p.layer.fill_rrect_solid((lx - 0.5, top + row_h * 0.12, 1.0, used_rows * row_h - row_h * 0.24), 0.5, ink, 70);
    }
    for (i, line) in panel.lines.iter().take(slots).enumerate() {
        let col = i / rows;
        let row = i % rows;
        let cx = x + pad + col as f32 * (col_w + col_gap);
        let mid = top + row as f32 * row_h + row_h * 0.5;
        // the last slot says how many more there are
        if i + 1 == slots && n > slots {
            let more = format!("+{} more", n - slots + 1);
            p.text(cx, mid + name_size * 0.36, &more, name_size, W::Regular, ink, 160);
            break;
        }
        let mut parts = line.splitn(3, '|');
        let (speaking, state, name) = (parts.next().unwrap_or("0"), parts.next().unwrap_or(""), parts.next().unwrap_or(line));
        let icon_w = match state {
            "m" => mic_off_icon(p, cx, mid, name_size),
            "d" => headphones_off_icon(p, cx, mid, name_size),
            _ => voice_icon(p, cx, mid, name_size, speaking == "1"),
        };
        let tx = cx + icon_w + name_size * 0.5;
        let max_w = (cx + col_w - tx).max(1.0);
        p.text(tx, mid + name_size * 0.36, &clip(p, name, name_size, max_w, W::Regular), name_size, W::Regular, ink, if speaking == "1" { 245 } else { 205 });
    }
}

/// Three rounded bars (a sound wave) centred on `mid`; returns the width used.
fn voice_icon(p: &mut Painter, x: f32, mid: f32, size: f32, speaking: bool) -> f32 {
    let col = if speaking { SPEAKING } else { SILENT };
    let bar_w = (size * 0.2).max(2.0);
    let gap = bar_w * 0.65;
    for (i, frac) in [0.5f32, 0.95, 0.65].iter().enumerate() {
        let bh = size * frac;
        let bx = x + i as f32 * (bar_w + gap);
        p.layer.fill_rrect_solid((bx, mid - bh * 0.5, bar_w, bh), bar_w * 0.5, col, 255);
    }
    3.0 * bar_w + 2.0 * gap
}

/// Width of the participant icons (the same for all, so the names line up).
fn icon_width(size: f32) -> f32 {
    let bar_w = (size * 0.2).max(2.0);
    3.0 * bar_w + 2.0 * bar_w * 0.65
}

/// A line of `thick` pixels from `a` to `b` (drawn as overlapping dots).
fn line(p: &mut Painter, a: (f32, f32), b: (f32, f32), thick: f32, col: Rgb) {
    let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let steps = (len * 2.0).ceil().max(1.0) as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        p.layer.dot(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, thick * 0.5, col, 255);
    }
}

/// An arc of radius `r` around `c`, from angle `a0` to `a1` (radians, 0 = right, y down).
fn arc(p: &mut Painter, c: (f32, f32), r: f32, a0: f32, a1: f32, thick: f32, col: Rgb) {
    let steps = ((a1 - a0).abs() * r * 2.0).ceil().max(2.0) as usize;
    for i in 0..=steps {
        let a = a0 + (a1 - a0) * i as f32 / steps as f32;
        p.layer.dot(c.0 + r * a.cos(), c.1 + r * a.sin(), thick * 0.5, col, 255);
    }
}

/// The slash across a crossed icon, from the top left to the bottom right of its box.
fn slash(p: &mut Painter, x: f32, mid: f32, w: f32, size: f32) {
    let h = size * 0.5;
    line(p, (x, mid - h), (x + w, mid + h), (size * 0.13).max(1.6), OFF);
}

/// A crossed microphone (muted); returns the width used.
fn mic_off_icon(p: &mut Painter, x: f32, mid: f32, size: f32) -> f32 {
    let w = icon_width(size);
    let cx = x + w * 0.5;
    let top = mid - size * 0.5;
    let t = (size * 0.1).max(1.4);
    // capsule, cradle, stem and foot
    p.layer.fill_rrect_solid((cx - size * 0.16, top, size * 0.32, size * 0.56), size * 0.16, OFF, 255);
    arc(p, (cx, top + size * 0.36), size * 0.3, 0.0, std::f32::consts::PI, t, OFF);
    p.layer.fill_rrect_solid((cx - t * 0.5, top + size * 0.66, t, size * 0.22), 0.0, OFF, 255);
    p.layer.fill_rrect_solid((cx - size * 0.18, top + size * 0.86, size * 0.36, t), t * 0.5, OFF, 255);
    slash(p, x, mid, w, size);
    w
}

/// Crossed headphones (deafened); returns the width used.
fn headphones_off_icon(p: &mut Painter, x: f32, mid: f32, size: f32) -> f32 {
    let w = icon_width(size);
    let cx = x + w * 0.5;
    let top = mid - size * 0.5;
    let t = (size * 0.11).max(1.4);
    let r = w * 0.42;
    // head band, then the two ear cups
    arc(p, (cx, top + size * 0.55), r, std::f32::consts::PI, 2.0 * std::f32::consts::PI, t, OFF);
    let cup_w = size * 0.24;
    let cup_h = size * 0.4;
    p.layer.fill_rrect_solid((cx - r - t * 0.5, top + size * 0.55, cup_w, cup_h), cup_w * 0.35, OFF, 255);
    p.layer.fill_rrect_solid((cx + r + t * 0.5 - cup_w, top + size * 0.55, cup_w, cup_h), cup_w * 0.35, OFF, 255);
    slash(p, x, mid, w, size);
    w
}
