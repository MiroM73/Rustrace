//! Fitting a table column to its content by a double click on its separator (#75).
//!
//! `egui_extras` 0.37 has this built in, but `TableBuilder::header` looks for the double click
//! under another id than the one the separators are drawn with, so it never fires. The request is
//! read here and passed on as `Column::auto_size_this_frame`: the table then measures the drawn
//! (visible) cells of that column in a sizing pass and takes the widest one as its width.

use crate::app::*;

/// Room right of the widest value of a fitted column, so it is not cut off by a rounded width.
const FIT_PADDING: f32 = 4.0;

/// Part of the table's width a fitted column leaves free: room for the line number column and the
/// scroll bar, so the separator of a long message stays in view.
const FIT_MARGIN: f32 = 80.0;

/// The widest a fitted column gets in a table of this visible width.
pub(in crate::app) fn max_width(table_width: f32) -> f32 {
    table_width - FIT_MARGIN
}

/// The column whose separator (the line at its right edge) was double-clicked. `salt` = the
/// `id_salt` of the table that is built in `ui`; `columns` = the number of its columns.
pub(in crate::app) fn requested(
    ui: &egui::Ui,
    salt: impl egui::AsIdSalt,
    columns: usize,
) -> Option<usize> {
    let table = ui.scope_id().with(egui::IdSalt::new(salt));
    (0..columns).find(|&i| {
        ui.ctx()
            .read_response(table.with("resize_column").with(i))
            .is_some_and(|r| r.double_clicked())
    })
}

/// The one-line text of a table cell: cut off with "…" at the width of the column; in the sizing
/// pass that fits the column laid out whole, so the table measures it.
pub(in crate::app) fn cell_label(ui: &mut egui::Ui, label: egui::Label) {
    let label = label.selectable(false);
    if ui.is_sizing_pass() {
        ui.add(label.extend());
        ui.allocate_space(egui::vec2(FIT_PADDING, 0.0));
    } else {
        ui.add(label.truncate());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table with one resizable column, its texts and a column filling the rest, in a headless
    /// egui context – the double click goes through the real `egui_extras` separator.
    struct Harness {
        ctx: egui::Context,
        time: f64,
        /// Width of the first column and left edge of the second one in the last frame.
        width: f32,
        edge: f32,
    }

    impl Harness {
        fn frame(&mut self, texts: &[&str], events: Vec<egui::Event>) {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 400.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let (mut width, mut edge) = (0.0, 0.0);
            self.ctx
                .clone()
                .run_ui(input, |ui| {
                    let salt = "test_table";
                    let fit = requested(ui, salt, 2);
                    let mut first = Column::initial(150.0).at_least(40.0).clip(true);
                    if fit == Some(0) {
                        first = first.at_most(500.0).auto_size_this_frame(true);
                    }
                    TableBuilder::new(ui)
                        .id_salt(salt)
                        .resizable(true)
                        .column(first)
                        .column(Column::remainder().clip(true))
                        .body(|body| {
                            body.rows(20.0, texts.len(), |mut row| {
                                let text = texts[row.index()];
                                let (_, cell) =
                                    row.col(|ui| cell_label(ui, egui::Label::new(text)));
                                width = cell.rect.width();
                                let (_, next) = row.col(|_| {});
                                edge = next.rect.left();
                            });
                        });
                    if fit.is_some() {
                        ui.ctx().request_discard("test");
                    }
                })
                .drop_without_applying_deltas();
            (self.width, self.edge) = (width, edge);
        }

        fn double_click_separator(&mut self, texts: &[&str]) {
            // Half of the item spacing left of the second column.
            let pos = egui::pos2(self.edge - 4.0, 10.0);
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            self.frame(texts, vec![egui::Event::PointerMoved(pos)]);
            for _ in 0..2 {
                self.frame(texts, vec![button(true)]);
                self.frame(texts, vec![button(false)]);
            }
            self.frame(texts, Vec::new());
            self.frame(texts, Vec::new());
            // Next double click: not a triple click.
            self.time += 2.0;
        }
    }

    #[test]
    fn double_click_on_the_separator_fits_the_column() {
        let mut h = Harness {
            ctx: egui::Context::default(),
            time: 0.0,
            width: 0.0,
            edge: 0.0,
        };
        let short = ["a", "abc"];
        h.frame(&short, Vec::new());
        h.frame(&short, Vec::new());
        assert_eq!(h.width.round(), 150.0);

        // Shrinks to the content, not below the minimum.
        h.double_click_separator(&short);
        assert_eq!(h.width.round(), 40.0);

        // Grows to the widest value.
        let long = [
            "a",
            "a considerably longer value of a cell, which needs room",
        ];
        h.frame(&long, Vec::new());
        assert_eq!(h.width.round(), 40.0);
        h.double_click_separator(&long);
        assert!(h.width > 200.0 && h.width < 500.0, "width {}", h.width);

        // At most the given maximum.
        let huge = "wide ".repeat(400);
        h.double_click_separator(&[huge.as_str()]);
        assert_eq!(h.width.round(), 500.0);
    }
}
