#[cfg(test)]
use crate::Key;
use crate::{
    App, Instant, Screen,
    i18n::Language,
    ui_model::{UiAction, ViewState},
};

#[derive(Clone, Copy, Debug)]
#[expect(
    dead_code,
    reason = "Historical wrappers remain tested alongside direct native actions"
)]
pub enum Action {
    Advanced(crate::advanced_app::Action),
    Library(crate::library_app::Action),
    Opening(crate::opening_app::Action),
    Puzzle(crate::puzzle_app::Action),
    Repertoire(crate::repertoire_app::Action),
    Workspace(crate::position_workspace::Action),
    OpenPgn,
    ExportPgn,
    CopyFen,
    InputFen,
    ApplyFen,
    PasteFen,
    Cancel,
    Replay,
    Back,
    First,
    Previous,
    Next,
    Last,
    Jump(usize),
    Resume,
    New,
    Later,
    Dismiss,
}
#[derive(Clone, Copy)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Original translated labels and theme colors are preserved for compatibility"
    )
)]
pub enum Text {
    Open,
    Export,
    Replay,
    CopyFen,
    InputFen,
    Back,
    Resume,
    New,
    Later,
    Apply,
    Cancel,
    Paste,
    Error,
    MainlineOnly,
    ReadOnly,
    Live,
    Notice,
    SaveFailed,
}

pub fn label(lang: Language, text: Text) -> &'static str {
    let words = match lang {
        Language::Chinese => [
            "打开棋谱",
            "导出 PGN",
            "复盘",
            "复制 FEN",
            "导入 FEN",
            "返回",
            "继续上次对局",
            "开始新局",
            "暂不恢复",
            "应用局面",
            "取消",
            "粘贴",
            "操作失败",
            "仅载入主线；注释、评价与变化未保留，导出也不包含它们。",
            "外部棋谱（着法只读）",
            "当前对局复盘",
            "提示",
            "自动存档失败",
        ],
        Language::TraditionalChinese => [
            "開啟棋譜",
            "匯出 PGN",
            "復盤",
            "複製 FEN",
            "匯入 FEN",
            "返回",
            "繼續上次對局",
            "開始新局",
            "暫不恢復",
            "套用局面",
            "取消",
            "貼上",
            "操作失敗",
            "僅載入主線；註解、評價與變化未保留，匯出亦不包含。",
            "外部棋譜（著法唯讀）",
            "目前對局復盤",
            "提示",
            "自動存檔失敗",
        ],
        Language::English => [
            "Open PGN",
            "Export PGN",
            "Replay",
            "Copy FEN",
            "Load FEN",
            "Back",
            "Resume game",
            "New game",
            "Not now",
            "Apply position",
            "Cancel",
            "Paste",
            "Operation failed",
            "Mainline only: comments, NAGs and variations were omitted and will not be exported.",
            "Imported PGN (moves read-only)",
            "Live game replay",
            "Notice",
            "Autosave failed",
        ],
        Language::French => [
            "Ouvrir PGN",
            "Exporter PGN",
            "Revoir",
            "Copier FEN",
            "Charger FEN",
            "Retour",
            "Reprendre",
            "Nouvelle partie",
            "Plus tard",
            "Appliquer",
            "Annuler",
            "Coller",
            "Échec",
            "Ligne principale seule : commentaires, NAG et variantes omis, y compris à l'export.",
            "PGN importé (coups non modifiables)",
            "Relecture de partie",
            "Information",
            "Échec sauvegarde",
        ],
        Language::Spanish => [
            "Abrir PGN",
            "Exportar PGN",
            "Repetición",
            "Copiar FEN",
            "Cargar FEN",
            "Volver",
            "Continuar partida",
            "Nueva partida",
            "Ahora no",
            "Aplicar",
            "Cancelar",
            "Pegar",
            "Error",
            "Solo línea principal: comentarios, NAG y variantes omitidos, también al exportar.",
            "PGN importado (jugadas fijas)",
            "Repetición de partida",
            "Aviso",
            "Error de guardado",
        ],
        Language::Latin => [
            "Aperire PGN",
            "Exportare PGN",
            "Repetitio",
            "Copiare FEN",
            "Legere FEN",
            "Redire",
            "Pergere",
            "Novus ludus",
            "Non nunc",
            "Applicare",
            "Revocare",
            "Inserere",
            "Error",
            "Sola series principalis: commentaria et variationes omissa nec exportantur.",
            "PGN externum (motus fixi)",
            "Repetitio ludi",
            "Notitia",
            "Error servandi",
        ],
        Language::Japanese => [
            "PGNを開く",
            "PGN出力",
            "棋譜再生",
            "FENコピー",
            "FEN読込",
            "戻る",
            "対局を再開",
            "新しい対局",
            "後で",
            "局面を適用",
            "キャンセル",
            "貼り付け",
            "操作失敗",
            "本譜のみ読込：コメント・評価・変化は省略し、出力にも含みません。",
            "外部棋譜（着手は変更不可）",
            "現在の対局の再生",
            "通知",
            "自動保存失敗",
        ],
        Language::Korean => [
            "PGN 열기",
            "PGN 내보내기",
            "기보 재생",
            "FEN 복사",
            "FEN 불러오기",
            "뒤로",
            "대국 계속",
            "새 대국",
            "나중에",
            "국면 적용",
            "취소",
            "붙여넣기",
            "작업 실패",
            "본선만 불러옵니다. 주석, 평가와 변화는 생략되며 내보내지 않습니다.",
            "외부 기보 (착수 변경 불가)",
            "현재 대국 재생",
            "알림",
            "자동 저장 실패",
        ],
        Language::German => [
            "PGN öffnen",
            "PGN speichern",
            "Wiedergabe",
            "FEN kopieren",
            "FEN laden",
            "Zurück",
            "Fortsetzen",
            "Neue Partie",
            "Später",
            "Übernehmen",
            "Abbrechen",
            "Einfügen",
            "Fehler",
            "Nur Hauptlinie: Kommentare, NAGs und Varianten entfallen auch beim Export.",
            "PGN importiert (Züge unveränderlich)",
            "Partiewiedergabe",
            "Hinweis",
            "Speichern fehlgeschlagen",
        ],
        Language::Italian => [
            "Apri PGN",
            "Esporta PGN",
            "Rivedi",
            "Copia FEN",
            "Carica FEN",
            "Indietro",
            "Riprendi",
            "Nuova partita",
            "Più tardi",
            "Applica",
            "Annulla",
            "Incolla",
            "Errore",
            "Solo linea principale: commenti, NAG e varianti omessi anche nell'esportazione.",
            "PGN importato (mosse fisse)",
            "Replay della partita",
            "Avviso",
            "Salvataggio fallito",
        ],
        Language::Russian => [
            "Открыть PGN",
            "Экспорт PGN",
            "Повтор",
            "Копировать FEN",
            "Загрузить FEN",
            "Назад",
            "Продолжить",
            "Новая партия",
            "Позже",
            "Применить",
            "Отмена",
            "Вставить",
            "Ошибка",
            "Только главная линия: комментарии, NAG и варианты пропущены и не экспортируются.",
            "Импорт PGN (ходы неизменяемы)",
            "Повтор текущей партии",
            "Сообщение",
            "Ошибка автосохранения",
        ],
    };
    words[text as usize]
}

pub fn record_action(action: UiAction) -> Option<Action> {
    if let UiAction::Record(action) = action {
        Some(action)
    } else {
        None
    }
}

impl App {
    pub(crate) fn handle_record_action(&mut self, action: Action) {
        if !matches!(action, Action::Workspace(_))
            && self.defer_workspace_loss(crate::advanced_app::Intent::Record(action))
        {
            return;
        }
        if matches!(action, Action::New | Action::Resume | Action::Replay)
            && self.defer_replay_loss(crate::advanced_app::Intent::Record(action))
        {
            return;
        }
        let result: Result<(), String> = (|| {
            match action {
                Action::Advanced(a) => self.handle_advanced_action(a),
                Action::Library(a) => self.handle_library_action(a),
                Action::Opening(a) => self.handle_opening_action(a),
                Action::Puzzle(a) => self.handle_puzzle_action(a),
                Action::Repertoire(a) => self.handle_repertoire_action(a),
                Action::Workspace(a) => self.handle_workspace_action(a),
                Action::OpenPgn => self.import_pgn_dialog()?,
                Action::ExportPgn => self.export_pgn_dialog()?,
                Action::CopyFen => {
                    crate::native_files::copy_text(&self.display_fen(), self.records.owner)?
                }
                Action::InputFen => {
                    self.tick_clock();
                    let text = self.display_fen();
                    self.records.fen_cursor = text.len();
                    self.records.fen_input = Some(text);
                }
                Action::ApplyFen => {
                    if let Some(text) = self.records.fen_input.clone() {
                        self.import_fen(&text)?;
                    }
                }
                Action::PasteFen => {
                    let text = crate::native_files::paste_text(self.records.owner)?;
                    if !text.is_ascii() || text.len() > 256 {
                        return Err("FEN requires ASCII text, maximum 256 bytes".into());
                    }
                    self.records.fen_cursor = text.trim().len();
                    self.records.fen_input = Some(text.trim().into());
                }
                Action::Cancel => {
                    self.records.fen_input = None;
                    self.clock_last_tick = Instant::now();
                }
                Action::Dismiss => self.records.message = None,
                Action::Replay => {
                    let game = self.record().validate()?;
                    self.enter_replay(game, false);
                }
                Action::Back => self.leave_replay(),
                Action::First
                | Action::Previous
                | Action::Next
                | Action::Last
                | Action::Jump(_) => {
                    self.cancel_analysis();
                    if let Some(r) = &mut self.records.replay {
                        match action {
                            Action::First => r.first(),
                            Action::Previous => r.step(-1),
                            Action::Next => r.step(1),
                            Action::Last => r.last(),
                            Action::Jump(ply) => r.jump(ply),
                            _ => {}
                        }
                        r.scroll = r.path_cursor().saturating_sub(2);
                    }
                    self.advanced.last_tick = Instant::now();
                }
                Action::Resume => {
                    if self.records.replay.is_some() {
                        self.leave_replay();
                    }
                    if let Some(save) = self.records.resume.clone() {
                        self.restore_snapshot(save)?;
                    } else if self.records.has_game {
                        self.screen = Screen::Game;
                        self.clock_last_tick = Instant::now();
                        self.maybe_spawn_ai();
                    }
                }
                Action::New => {
                    self.records.resume_prompt = false;
                    self.start_game();
                }
                Action::Later => self.records.resume_prompt = false,
            }
            Ok(())
        })();
        if let Err(e) = result {
            self.records.message = Some(format!(
                "{}: {e}",
                label(self.settings.language, Text::Error)
            ));
        }
    }
    #[cfg(test)]
    pub(crate) fn record_keys(&mut self, keys: &[Key], chars: &[char], ctrl: bool) {
        if self.records.message.is_some() {
            if keys.contains(&Key::Enter) || keys.contains(&Key::Escape) {
                self.records.message = None;
            }
            return;
        }
        if self.records.resume_prompt {
            if keys.contains(&Key::Escape) {
                self.records.resume_prompt = false;
            }
            return;
        }
        if self.repertoire_keys(keys, chars, ctrl) {
            return;
        }
        if self.workspace_keys(keys, chars, ctrl) {
            return;
        }
        if self.screen == Screen::Puzzle {
            if keys.contains(&Key::Escape) {
                self.handle_puzzle_action(crate::puzzle_app::Action::Back);
            }
            if keys.contains(&Key::Left) {
                self.handle_puzzle_action(crate::puzzle_app::Action::Previous);
            }
            if keys.contains(&Key::Right) {
                self.handle_puzzle_action(crate::puzzle_app::Action::Forward);
            }
            return;
        }
        if self.opening_keys(keys, chars, ctrl) {
            return;
        }
        if self.library_keys(keys, chars, ctrl) {
            return;
        }
        if self.advanced_keys(keys, chars, ctrl) {
            return;
        }
        if self.records.fen_input.is_some() {
            if keys.contains(&Key::Escape) {
                self.handle_record_action(Action::Cancel);
                return;
            }
            if keys.contains(&Key::Enter) {
                self.handle_record_action(Action::ApplyFen);
                return;
            }
            if ctrl && keys.contains(&Key::V) {
                self.handle_record_action(Action::PasteFen);
                return;
            }
            if let Some(text) = &mut self.records.fen_input {
                let cursor = &mut self.records.fen_cursor;
                *cursor = (*cursor).min(text.len());
                // FEN is ASCII; keep input caret navigation separate from replay shortcuts.
                if ctrl && keys.contains(&Key::A) {
                    text.clear();
                    *cursor = 0;
                }
                if keys.contains(&Key::Home) {
                    *cursor = 0;
                }
                if keys.contains(&Key::End) {
                    *cursor = text.len();
                }
                if keys.contains(&Key::Left) {
                    *cursor = cursor.saturating_sub(1);
                }
                if keys.contains(&Key::Right) {
                    *cursor = (*cursor + 1).min(text.len());
                }
                if keys.contains(&Key::Backspace) && *cursor > 0 {
                    *cursor -= 1;
                    text.remove(*cursor);
                }
                if keys.contains(&Key::Delete) && *cursor < text.len() {
                    text.remove(*cursor);
                }
                if !ctrl {
                    for c in chars {
                        if c.is_ascii() && !c.is_control() && text.len() < 256 {
                            text.insert(*cursor, *c);
                            *cursor += 1;
                        }
                    }
                }
            }
            return;
        }
        if self.screen == Screen::Replay {
            for key in keys {
                match key {
                    Key::Left => self.handle_record_action(Action::Previous),
                    Key::Right => self.handle_record_action(Action::Next),
                    Key::Home => self.handle_record_action(Action::First),
                    Key::End => self.handle_record_action(Action::Last),
                    Key::Escape => self.handle_record_action(Action::Back),
                    _ => {}
                }
            }
        } else if keys.contains(&Key::Escape) {
            self.exit_requested = true;
        }
    }
    pub(crate) fn replay_view(&self, view: &mut ViewState) {
        if let Some(r) = &self.records.replay {
            view.pos = r.position().clone();
            view.history_sans = r
                .path_ids()
                .iter()
                .skip(1)
                .map(|id| r.tree.nodes[*id].san.clone())
                .collect();
            view.selected = None;
            view.last_move = r.tree.nodes[r.node]
                .mv
                .as_ref()
                .and_then(crate::uci_protocol::move_arrow);
            view.legal_targets.clear();
            view.ai_thinking = false;
            view.hint_thinking = false;
            view.suggestion = None;
            view.promotion = None;
            view.move_confirmation_pending = false;
            view.animations.clear();
            view.dragging_from = None;
            view.game_over_progress = 0.0;
            view.result = None;
        }
    }
}

#[cfg(test)]
#[path = "test_support/records_ui.rs"]
mod pixel_tests;
#[cfg(test)]
pub(crate) use pixel_tests::{Canvas, draw};
