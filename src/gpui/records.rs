//! Compact access to the existing live-game record actions; no PGN/FEN parser.
use super::*;
use crate::records_ui::{Action as R, Text};
impl Studio {
    pub(super) fn records_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.adapter.modal.is_some() || self.adapter.app.advanced.pending.is_some() {
            return None;
        }
        let lang = self.adapter.app.settings.language;
        let label = |t| crate::records_ui::label(lang, t);
        let mut body = div().flex().flex_col().gap_3();
        if self.adapter.app.records.fen_input.is_some() {
            body = body
                .child(label(Text::InputFen))
                .child(KitInput::new(&self.text_input))
                .child(self.adapter.app.records.message.clone().unwrap_or_default());
            for (i, t, a) in [
                (0, Text::Apply, R::ApplyFen),
                (1, Text::Paste, R::PasteFen),
                (2, Text::Cancel, R::Cancel),
            ] {
                body = body.child(self.button(
                    ("live-fen", i as usize),
                    label(t),
                    Command::Record(a),
                    false,
                    true,
                    cx,
                ));
            }
        } else if self.game_files {
            body = body.child("PGN / FEN");
            for (i, t, a) in [
                (0, Text::Open, R::OpenPgn),
                (1, Text::Export, R::ExportPgn),
                (2, Text::CopyFen, R::CopyFen),
                (3, Text::InputFen, R::InputFen),
            ] {
                body = body.child(self.button(
                    ("live-record", i as usize),
                    label(t),
                    Command::Record(a),
                    false,
                    true,
                    cx,
                ));
            }
            body = body.child(self.button(
                "live-files-close",
                label(Text::Cancel),
                Command::GameFiles,
                false,
                true,
                cx,
            ));
        } else {
            return None;
        }
        Some(self.modal_frame("live-records", body))
    }
}
