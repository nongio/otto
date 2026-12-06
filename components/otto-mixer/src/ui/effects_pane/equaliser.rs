//! An equaliser's editor: its response plot, the points on it and the
//! band cards.

use super::labels::band_label;
use super::plot::{db_text, freq_at, freq_short, freq_text, grid_step, plot_range, x_of, y_of};
use super::*;

impl Ui {
    pub(super) fn draw_equaliser(
        &mut self,
        canvas: &Canvas,
        area: Rect,
        effect: &Effect,
        theme: &Theme,
    ) {
        let cells = effect.bands.len() + 1;
        let columns = ((area.width() + BAND_GAP) / (BAND_CARD_MIN_W + BAND_GAP))
            .floor()
            .max(1.0) as usize;
        let card_rows = cells.div_ceil(columns).max(1) as f32;
        let grid_h = card_rows * (BAND_CARD_H + BAND_GAP);
        let response_h = (area.height() - grid_h - 40.0).clamp(RESPONSE_MIN_H, RESPONSE_H);
        let card = Rect::from_xywh(area.left, area.top, area.width(), response_h);
        self.draw_response(canvas, card, effect, theme);

        let top = card.bottom + 16.0;
        let card_w = (area.width() - (columns - 1) as f32 * BAND_GAP) / columns as f32;
        let cell = |index: usize| {
            Rect::from_xywh(
                area.left + (index % columns) as f32 * (card_w + BAND_GAP),
                top + (index / columns) as f32 * (BAND_CARD_H + BAND_GAP),
                card_w,
                BAND_CARD_H,
            )
        };
        for (index, band) in effect.bands.iter().enumerate() {
            self.draw_band_card(canvas, cell(index), index, band, theme);
        }
        let mut bottom = top;
        if effect.bands.len() < MAX_BANDS {
            let add = cell(effect.bands.len());
            let rr = RRect::new_rect_xy(add, 10.0, 10.0);
            canvas.draw_rrect(rr, &stroke(theme.fill_secondary, 1.5));
            Label::new(t!("audio-effects-add-band"))
                .with_style(styles::SUBHEADLINE)
                .with_color(theme.text_secondary)
                .centered_at(add.center_x(), add.center_y())
                .render(canvas);
            self.targets
                .push((add, Action::Effect(EffectAction::AddBand)));
            bottom = add.bottom;
        } else if let Some(last) = effect.bands.len().checked_sub(1) {
            bottom = cell(last).bottom;
        }
        let note = self
            .effects
            .note
            .clone()
            .unwrap_or_else(|| t!("audio-effects-hint").to_string());
        let font = styles::SUBHEADLINE.font();
        for (i, line) in wrap(&font, &note, area.width(), 2).iter().enumerate() {
            Label::new(line)
                .with_style(styles::SUBHEADLINE)
                .with_color(theme.text_secondary)
                .centered_on(area.left, bottom + 18.0 + i as f32 * 16.0)
                .render(canvas);
        }
    }

    fn draw_response(&mut self, canvas: &Canvas, card: Rect, effect: &Effect, theme: &Theme) {
        let rr = RRect::new_rect_xy(card, 12.0, 12.0);
        canvas.draw_rrect(rr, &fill(graph_view::card_ground(theme)));
        canvas.draw_rrect(rr, &stroke(theme.hairline, 1.0));
        card_heading(
            canvas,
            t!("audio-effects-response"),
            card.left + 16.0,
            card.top + 18.0,
            theme,
        );

        // The preamp, scrubbed like a band's values.
        let value = db_text(effect.preamp);
        let value_font = styles::SUBHEADLINE_EMPHASIZED.font();
        let value_w = value_font.measure_str(&value, None).0;
        let label = t!("audio-effects-preamp");
        let label_w = styles::SUBHEADLINE.font().measure_str(label, None).0;
        let vx = card.right - 16.0 - value_w;
        Label::new(value)
            .with_style(styles::SUBHEADLINE_EMPHASIZED)
            .with_color(theme.text_primary)
            .centered_on(vx, card.top + 18.0)
            .render(canvas);
        Label::new(label)
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_secondary)
            .centered_on(vx - 6.0 - label_w, card.top + 18.0)
            .render(canvas);
        self.targets.push((
            Rect::from_ltrb(
                vx - 6.0 - label_w,
                card.top + 6.0,
                card.right - 10.0,
                card.top + 30.0,
            ),
            Action::Effect(EffectAction::Scrub(0, Field::Preamp)),
        ));

        let plot = Rect::from_ltrb(
            card.left + 40.0,
            card.top + 36.0,
            card.right - 16.0,
            card.bottom - 26.0,
        );
        self.effects.plot = plot;
        let fitted = plot_range(effect, plot);
        // While a point is dragged the scale only grows, so the point stays
        // under the pointer.
        let range = if matches!(self.effects.drag, Some(EffectDrag::Point(_))) {
            fitted.max(self.effects.range)
        } else {
            fitted
        };
        self.effects.range = range;
        self.targets
            .push((plot, Action::Effect(EffectAction::Plot)));
        let grid = stroke(theme.hairline, 1.0);
        let caption = |canvas: &Canvas, text: &str, x: f32, y: f32, centred: bool| {
            let label = Label::new(text)
                .with_style(styles::CAPTION_2)
                .with_color(theme.text_tertiary);
            let label = if centred {
                label.centered_at(x, y)
            } else {
                label.centered_on(x, y)
            };
            label.render(canvas);
        };
        for freq in GRID_FREQS {
            let x = x_of(plot, freq);
            canvas.draw_line(Point::new(x, plot.top), Point::new(x, plot.bottom), &grid);
            caption(canvas, &freq_short(freq), x, plot.bottom + 12.0, true);
        }
        let lines = grid_step(range);
        let marks = (range / lines).floor() as i32;
        for db in (-marks..=marks)
            .filter(|m| *m != 0)
            .map(|m| m as f32 * lines)
        {
            let y = y_of(plot, range, db);
            canvas.draw_line(Point::new(plot.left, y), Point::new(plot.right, y), &grid);
        }
        let zero = y_of(plot, range, 0.0);
        canvas.draw_line(
            Point::new(plot.left, zero),
            Point::new(plot.right, zero),
            &stroke(theme.fill_secondary, 1.0),
        );
        let top = ((range - 0.01) / lines).floor() * lines;
        for (db, text) in [
            (top, format!("+{top:.0}")),
            (0.0, "0".to_string()),
            (-top, format!("\u{2212}{top:.0}")),
        ] {
            caption(
                canvas,
                &text,
                card.left + 12.0,
                y_of(plot, range, db),
                false,
            );
        }

        // The curve, and the area between it and 0 dB.
        canvas.save();
        canvas.clip_rect(plot, None, Some(true));
        let steps = (plot.width() / 2.0).max(8.0) as usize;
        let mut line = PathBuilder::new();
        let mut area = PathBuilder::new();
        area.move_to((plot.left, zero));
        for i in 0..=steps {
            let x = plot.left + plot.width() * i as f32 / steps as f32;
            let db = response_db(effect.preamp, &effect.bands, freq_at(plot, x));
            let y = y_of(plot, range, db);
            if i == 0 {
                line.move_to((x, y));
            } else {
                line.line_to((x, y));
            }
            area.line_to((x, y));
        }
        area.line_to((plot.right, zero));
        area.close();
        let a = theme.accent;
        let tint = if effect.enabled {
            a
        } else {
            theme.fill_secondary
        };
        canvas.draw_path(
            &area.detach(),
            &fill(Color::from_argb(0x1f, tint.r(), tint.g(), tint.b())),
        );
        let mut curve = stroke(tint, 2.5);
        curve.set_stroke_join(otto_kit::skia::paint::Join::Round);
        canvas.draw_path(&line.detach(), &curve);
        canvas.restore();

        // The bands' points, on top.
        for (index, band) in effect.bands.iter().enumerate() {
            let center = self.point_of(effect, band);
            let selected = self.effects.band == Some(index);
            let r = if selected { POINT_R + 2.0 } else { POINT_R };
            let ground = if selected {
                tint
            } else {
                graph_view::card_ground(theme)
            };
            canvas.draw_circle(center, r, &fill(ground));
            canvas.draw_circle(center, r, &stroke(tint, 2.0));
            Label::new((index + 1).to_string())
                .with_style(styles::CAPTION_2_EMPHASIZED)
                .with_color(if selected { Color::WHITE } else { tint })
                .centered_at(center.x, center.y)
                .render(canvas);
            self.targets.push((
                Rect::from_xywh(
                    center.x - POINT_HIT,
                    center.y - POINT_HIT,
                    POINT_HIT * 2.0,
                    POINT_HIT * 2.0,
                ),
                Action::Effect(EffectAction::Point(index)),
            ));
        }
    }

    /// Where `band`'s point sits on the plot: at its frequency and gain, or
    /// on the curve for a filter with no gain.
    fn point_of(&self, effect: &Effect, band: &Band) -> Point {
        let plot = self.effects.plot;
        let range = self.effects.range;
        let db = if band.kind.has_gain() {
            band.gain
        } else {
            response_db(effect.preamp, &effect.bands, band.freq)
        };
        Point::new(
            x_of(plot, band.freq),
            y_of(plot, range, db.clamp(-range, range)),
        )
    }

    fn draw_band_card(
        &mut self,
        canvas: &Canvas,
        card: Rect,
        index: usize,
        band: &Band,
        theme: &Theme,
    ) {
        let selected = self.effects.band == Some(index);
        let rr = RRect::new_rect_xy(card, 10.0, 10.0);
        canvas.draw_rrect(rr, &fill(graph_view::card_ground(theme)));
        if selected {
            canvas.draw_rrect(rr, &stroke(theme.accent, 2.0));
        } else {
            canvas.draw_rrect(rr, &stroke(theme.hairline, 1.0));
        }
        self.targets
            .push((card, Action::Effect(EffectAction::Band(index))));
        let left = card.left + 12.0;
        let head = card.top + 18.0;
        let title = t_owned!("audio-effects-band", number = index + 1);
        let title_w = styles::SUBHEADLINE_EMPHASIZED
            .font()
            .measure_str(&title, None)
            .0;
        Label::new(title)
            .with_style(styles::SUBHEADLINE_EMPHASIZED)
            .with_color(theme.text_primary)
            .centered_on(left, head)
            .render(canvas);

        // Remove, top right, and the type as a pop-up left of it.
        let close = Rect::from_xywh(card.right - 26.0, head - 9.0, 18.0, 18.0);
        let c = Point::new(close.center_x(), close.center_y());
        let mut cross = stroke(theme.text_tertiary, 1.4);
        cross.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
        canvas.draw_line(
            Point::new(c.x - 3.5, c.y - 3.5),
            Point::new(c.x + 3.5, c.y + 3.5),
            &cross,
        );
        canvas.draw_line(
            Point::new(c.x - 3.5, c.y + 3.5),
            Point::new(c.x + 3.5, c.y - 3.5),
            &cross,
        );
        self.targets
            .push((close, Action::Effect(EffectAction::RemoveBand(index))));
        let font = styles::SUBHEADLINE.font();
        let kind = format!("{} ▾", band_label(band.kind));
        let kind = ellipsize(&font, &kind, close.left - 10.0 - left - title_w);
        let kind_w = font.measure_str(&kind, None).0;
        let kind_x = close.left - 4.0 - kind_w;
        Label::new(kind)
            .with_style(styles::SUBHEADLINE)
            .with_color(theme.text_secondary)
            .centered_on(kind_x, head)
            .render(canvas);
        self.targets.push((
            Rect::from_ltrb(kind_x - 4.0, head - 10.0, close.left, head + 10.0),
            Action::Effect(EffectAction::BandTypeMenu(index)),
        ));

        let gain = if band.kind.has_gain() {
            db_text(band.gain)
        } else {
            "\u{2014}".to_string()
        };
        let rows = [
            (t!("audio-effects-freq"), freq_text(band.freq), Field::Freq),
            (t!("audio-effects-gain"), gain, Field::Gain),
            (t!("audio-effects-q"), format!("{:.2}", band.q), Field::Q),
        ];
        for (row, (label, value, field)) in rows.into_iter().enumerate() {
            let cy = card.top + 44.0 + row as f32 * 20.0;
            Label::new(label)
                .with_style(styles::SUBHEADLINE)
                .with_color(theme.text_tertiary)
                .centered_on(left, cy)
                .render(canvas);
            Label::new(value)
                .with_style(styles::SUBHEADLINE)
                .with_color(theme.text_primary)
                .centered_on(left + 44.0, cy)
                .render(canvas);
            if field != Field::Gain || band.kind.has_gain() {
                self.targets.push((
                    Rect::from_ltrb(left + 40.0, cy - 9.0, card.right - 8.0, cy + 9.0),
                    Action::Effect(EffectAction::Scrub(index, field)),
                ));
            }
        }
    }
}
