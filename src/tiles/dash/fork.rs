//! (fork) What only this fork adds to the dash layouts, on top of the author's code and of the
//! features offered to him as pull requests (Spectrum cards, DRIVES, CPU threads, history
//! contrast, which live in their own files and may become part of upstream):
//!
//! - the DISCORD VOICE card (`discord_card.rs`, adapted from Overlayed, AGPL-3.0);
//! - in `cards`, the GPU card shows its hot spot as the big number and its history;
//! - the DRIVES card is titled DRIVERS, and `drivers` is accepted as its name.
//!
//! `dash.rs` only calls into this file: `fork::parse_kind`, `fork::kind_weight`,
//! `fork::fill_discord`, `fork::draw_discord`, `fork::finish_panel` and the `gpu_hotspot` history.

use super::*;

/// The DISCORD VOICE card (adapted from Overlayed, AGPL-3.0): kept in its own file.
#[path = "discord_card.rs"]
mod discord_card;

/// Card names only this fork knows (`PKind::parse` falls back to this).
pub(super) fn parse_kind(name: &str) -> Option<PKind> {
    Some(match name {
        "drivers" => PKind::Drives,
        "discord" | "discord_voice" => PKind::Discord,
        _ => return None,
    })
}

/// `PKind::weight` for the kinds the author's match doesn't list.
pub(super) fn kind_weight(kind: PKind) -> f32 {
    match kind {
        PKind::Discord => 1.1,
        _ => 1.0,
    }
}

/// The geometry `card()` has worked out, for the Discord card.
#[derive(Clone, Copy)]
pub(super) struct CardGeom {
    pub x: f32,
    pub y: f32,
    pub h: f32,
    pub pad: f32,
    pub inner: f32,
    pub lbase: f32,
    pub ink: Rgb,
}

pub(super) fn fill_discord(p: &mut Panel) {
    discord_card::fill_panel(p);
}

pub(super) fn draw_discord(p: &mut Painter, c: &Ctx, panel: &Panel, idx: usize, g: CardGeom) {
    discord_card::draw(p, c, panel, idx, &g);
}

/// Called by `DashScreen::draw` on each panel: DRIVERS as the title of the drives card, and in
/// `cards` the GPU with its hot spot as the big number (and its history behind the card), with
/// LOAD, POWER and TEMP below.
pub(super) fn finish_panel(mut p: Panel, style: Style, d: &WidgetData, s: &Settings) -> Panel {
    if p.kind == PKind::Drives {
        p.title = "DRIVERS".into();
    }
    if style == Style::Cards {
        gpu_hotspot_first(&mut p, d, s);
    }
    p
}

fn gpu_hotspot_first(p: &mut Panel, d: &WidgetData, s: &Settings) {
    if p.kind != PKind::Gpu || s.hero_load {
        return;
    }
    let Some(hot) = d.gpu_hotspot else { return };
    let deg = if s.font == FontStyle::Smooth { "\u{b0}C" } else { "C" };
    p.hero = hot.to_string();
    p.unit = deg.into();
    p.frac = Some(hot as f32 / 100.0);
    p.series = Some(("gpu_hotspot", 12.0));
    // LOAD, POWER, TEMP first (like LOAD, POWER, CLOCK on the CPU card), then the rest. The
    // author only lists LOAD when the edge temperature is the big number, so it is added here.
    let mut first = Vec::new();
    if let Some(g) = d.gpu_pct {
        first.push(stat("LOAD", format!("{:.*}", opts().percent_decimals as usize, g), "%"));
    }
    if let Some(w) = d.gpu_power {
        first.push(stat("POWER", w.to_string(), "W"));
    }
    if let Some(t) = d.gpu_temp {
        first.push(stat("TEMP", t.to_string(), deg));
    }
    p.stats.retain(|st| !matches!(st.label.as_str(), "LOAD" | "POWER" | "TEMP" | "HOTSPOT"));
    first.append(&mut p.stats);
    p.stats = first;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fork_names_are_understood() {
        assert_eq!(PKind::parse("drivers"), Some(PKind::Drives));
        assert_eq!(PKind::parse("drives"), Some(PKind::Drives));
        assert_eq!(PKind::parse("discord"), Some(PKind::Discord));
        assert_eq!(PKind::parse("nonsense"), None);
        assert!(trofeo_lcd::schema::PANEL_KINDS.iter().any(|(k, _, _)| *k == "discord"));
    }

    #[test]
    fn the_cards_gpu_shows_the_hotspot_big_and_load_power_temp_below() {
        let (s, ts) = (Settings::default(), tiles::Settings::default());
        let hw = lhm::Readings::default();
        let now = Local::now();
        for temp in [Some(58), None] {
            let d = WidgetData { gpu_pct: Some(46.0), gpu_temp: temp, gpu_hotspot: Some(70), gpu_power: Some(142), ..Default::default() };
            let p = finish_panel(panel(PKind::Gpu, &d, &hw, &s, &ts, &now), Style::Cards, &d, &s);
            assert_eq!(p.hero, "70", "temp {temp:?}");
            assert_eq!(p.series.map(|x| x.0), Some("gpu_hotspot"));
            let labels: Vec<&str> = p.stats.iter().map(|x| x.label.as_str()).take(3).collect();
            let want: &[&str] = if temp.is_some() { &["LOAD", "POWER", "TEMP"] } else { &["LOAD", "POWER"] };
            assert_eq!(&labels[..want.len()], want, "temp {temp:?}");
            // the other dash layouts keep the author's GPU panel
            let deck = finish_panel(panel(PKind::Gpu, &d, &hw, &s, &ts, &now), Style::Deck, &d, &s);
            assert!(deck.stats.iter().any(|x| x.label == "HOTSPOT"));
        }
    }

    /// `TROFEO_DUMP_DIR=<folder> cargo test --release dump_cards_preview` writes cards_preview.png
    /// and discord_card.png with sample readings.
    #[test]
    fn dump_cards_preview() {
        let Ok(dir) = std::env::var("TROFEO_DUMP_DIR") else { return };
        let users = ["Paulo", "Ana Beatriz", "Rafa", "Lucas_gamer", "Marina", "Joao Pedro", "Bia", "Thiago", "Carol", "Diego"];
        crate::discord::set_for_test(crate::discord::VoiceSnapshot {
            channel: "Squad - Ranked".into(),
            connected: true,
            users: users
                .iter()
                .enumerate()
                .map(|(i, n)| crate::discord::VoiceUser { name: n.to_string(), speaking: i % 3 == 0, self_muted: i == 4 || i == 6, self_deafened: i == 6, ..Default::default() })
                .collect(),
            ..Default::default()
        });
        spectrum_cards::set_preview_frame(1.0);
        let eff = effect::Settings::default();
        let env = Env { fps: 30.0, ffmpeg: None, effect: &eff, secs: Some(0.0) };
        let ts = tiles::Settings::default();
        let file = ConfigFile::parse("cards = clock | cpu | gpu | ram, disk | music, net | discord, drivers\ncards_cpu_threads = true\ncards_history_contrast = 200\n").unwrap();
        let s = super::super::parse(&file).unwrap();
        let d = WidgetData {
            cpu_pct: 37.0, cpu_temp: Some(61.0), cpu_power: Some(48.0), cpu_mhz: Some(4350),
            cpu_threads: (0..16).map(|i| (i * 37 % 90) as f32 + 5.0).collect(), cpu_cores: Some(8),
            gpu_pct: Some(46.0), gpu_temp: Some(58), gpu_hotspot: Some(70), gpu_power: Some(142), fps: None,
            used_mb: 11500, total_mb: 32768, net_kb: (850.0, 120.0), disk_mb: (14.0, 3.0),
            now_playing: Some("Artist - Song title".into()), weather: None, ticker: Vec::new(),
        };
        let mut fb = Framebuffer::new(trofeo_lcd::Resolution::new(1920, 462));
        fb.clear(12, 12, 20);
        DashScreen::new().draw(&mut fb, (0, 0, 1920, 462), Style::Cards, &d, ColorMode::Default, &s, &ts, &env);
        trofeo_lcd::png_save::save_to(&fb, &std::path::Path::new(&dir).join("cards_preview.png")).unwrap();
        let s = super::super::parse(&ConfigFile::parse("cards = discord\n").unwrap()).unwrap();
        let mut fb = Framebuffer::new(trofeo_lcd::Resolution::new(560, 462));
        fb.clear(12, 12, 20);
        DashScreen::new().draw(&mut fb, (0, 0, 560, 462), Style::Cards, &WidgetData::default(), ColorMode::Default, &s, &ts, &env);
        trofeo_lcd::png_save::save_to(&fb, &std::path::Path::new(&dir).join("discord_card.png")).unwrap();
    }
}
