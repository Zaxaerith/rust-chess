//! Compact sidebar overlay; board geometry and real game state stay unchanged.
use crate::{App, i18n::Language, uci::Status};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Shared action vocabulary retained for historical regression adapters"
    )
)]
pub enum Action {
    Review(crate::review_ui::ReviewAction),
    Toggle,
    Choose,
    Enable,
    Disable,
    Analyze,
    Stop,
    Time,
    Threads,
    Hash,
    MultiPV,
    Select(usize),
    First,
    Previous,
    Next,
    Last,
}
pub fn words(language: Language) -> [&'static str; 23] {
    match language {
        Language::Chinese => [
            "UCI 分析",
            "选择引擎",
            "启用引擎",
            "关闭引擎",
            "分析当前局面",
            "停止分析",
            "时间",
            "线程",
            "Hash",
            "评分（白方）",
            "深度",
            "最佳着法",
            "主变化",
            "未启用",
            "初始化",
            "就绪",
            "分析中",
            "已完成",
            "已停止",
            "失败",
            "返回棋谱",
            "外部引擎",
            "引擎参数降级",
        ],
        Language::TraditionalChinese => [
            "UCI 分析",
            "選擇引擎",
            "啟用引擎",
            "關閉引擎",
            "分析目前局面",
            "停止分析",
            "時間",
            "執行緒",
            "Hash",
            "評分（白方）",
            "深度",
            "最佳著法",
            "主變化",
            "未啟用",
            "初始化",
            "就緒",
            "分析中",
            "已完成",
            "已停止",
            "失敗",
            "返回棋譜",
            "外部引擎",
            "引擎參數降級",
        ],
        Language::English => [
            "UCI analysis",
            "Choose engine",
            "Enable engine",
            "Close engine",
            "Analyze position",
            "Stop analysis",
            "Time",
            "Threads",
            "Hash",
            "Score (White)",
            "Depth",
            "Best move",
            "PV",
            "Disabled",
            "Initializing",
            "Ready",
            "Analyzing",
            "Complete",
            "Stopped",
            "Failed",
            "Back to record",
            "External engine",
            "Engine option fallback",
        ],
        Language::French => [
            "Analyse UCI",
            "Choisir moteur",
            "Activer moteur",
            "Fermer moteur",
            "Analyser position",
            "Arrêter analyse",
            "Temps",
            "Threads",
            "Hash",
            "Score (Blancs)",
            "Profondeur",
            "Meilleur coup",
            "Variante",
            "Désactivé",
            "Initialisation",
            "Prêt",
            "Analyse",
            "Terminé",
            "Arrêté",
            "Échec",
            "Retour partie",
            "Moteur externe",
            "Options par défaut",
        ],
        Language::Spanish => [
            "Análisis UCI",
            "Elegir motor",
            "Activar motor",
            "Cerrar motor",
            "Analizar posición",
            "Detener análisis",
            "Tiempo",
            "Hilos",
            "Hash",
            "Puntos (blancas)",
            "Profundidad",
            "Mejor jugada",
            "Variante",
            "Desactivado",
            "Iniciando",
            "Listo",
            "Analizando",
            "Completo",
            "Detenido",
            "Error",
            "Volver a partida",
            "Motor externo",
            "Opciones por defecto",
        ],
        Language::Latin => [
            "Analysis UCI",
            "Elige machinam",
            "Activa machinam",
            "Claude machinam",
            "Explora positionem",
            "Siste analysin",
            "Tempus",
            "Fila",
            "Hash",
            "Valor (Albi)",
            "Altitudo",
            "Optimus motus",
            "Variatio",
            "Inactiva",
            "Initium",
            "Parata",
            "Explorans",
            "Perfecta",
            "Sistit",
            "Error",
            "Ad historiam",
            "Machina externa",
            "Optiones ordinariae",
        ],
        Language::Japanese => [
            "UCI 解析",
            "エンジン選択",
            "起動",
            "エンジン終了",
            "現在局面を解析",
            "解析停止",
            "時間",
            "スレッド",
            "Hash",
            "評価（白視点）",
            "深さ",
            "最善手",
            "読み筋",
            "無効",
            "初期化中",
            "準備完了",
            "解析中",
            "完了",
            "停止",
            "失敗",
            "棋譜に戻る",
            "外部エンジン",
            "既定の設定を使用",
        ],
        Language::Korean => [
            "UCI 분석",
            "엔진 선택",
            "엔진 시작",
            "엔진 종료",
            "현재 국면 분석",
            "분석 중지",
            "시간",
            "스레드",
            "Hash",
            "평가 (백 기준)",
            "깊이",
            "최선의 수",
            "주 변형",
            "비활성",
            "초기화",
            "준비",
            "분석 중",
            "완료",
            "중지됨",
            "실패",
            "기보로 돌아가기",
            "외부 엔진",
            "기본 설정 사용",
        ],
        Language::German => [
            "UCI-Analyse",
            "Engine wählen",
            "Engine starten",
            "Engine schließen",
            "Stellung analysieren",
            "Analyse stoppen",
            "Zeit",
            "Threads",
            "Hash",
            "Wertung (Weiß)",
            "Tiefe",
            "Bester Zug",
            "Variante",
            "Deaktiviert",
            "Initialisierung",
            "Bereit",
            "Analyse läuft",
            "Fertig",
            "Gestoppt",
            "Fehler",
            "Zur Partie",
            "Externe Engine",
            "Standardoptionen",
        ],
        Language::Italian => [
            "Analisi UCI",
            "Scegli motore",
            "Avvia motore",
            "Chiudi motore",
            "Analizza posizione",
            "Ferma analisi",
            "Tempo",
            "Thread",
            "Hash",
            "Valore (Bianco)",
            "Profondità",
            "Mossa migliore",
            "Variante",
            "Disabilitato",
            "Avvio",
            "Pronto",
            "Analisi",
            "Completato",
            "Fermato",
            "Errore",
            "Torna alla partita",
            "Motore esterno",
            "Opzioni predefinite",
        ],
        Language::Russian => [
            "Анализ UCI",
            "Выбрать движок",
            "Запустить движок",
            "Закрыть движок",
            "Анализ позиции",
            "Остановить анализ",
            "Время",
            "Потоки",
            "Hash",
            "Оценка (белые)",
            "Глубина",
            "Лучший ход",
            "Вариант",
            "Отключён",
            "Запуск",
            "Готов",
            "Анализ",
            "Завершён",
            "Остановлен",
            "Ошибка",
            "К партии",
            "Внешний движок",
            "Стандартные опции",
        ],
    }
}
impl App {
    pub(crate) fn handle_analysis_action(&mut self, action: Action) {
        if self.review.owns_engine()
            && matches!(
                action,
                Action::Choose
                    | Action::Analyze
                    | Action::Stop
                    | Action::Time
                    | Action::Threads
                    | Action::Hash
                    | Action::MultiPV
            )
        {
            self.analysis.error = Some(
                "Game Review owns engine; cancel it before manual analysis/configuration".into(),
            );
            return;
        }
        let result = (|| {
            match action {
                Action::Review(action) => self.handle_review_action(action),
                Action::Toggle => {
                    self.analysis.panel = !self.analysis.panel;
                    if !self.analysis.panel {
                        self.cancel_analysis();
                    }
                }
                Action::Choose => {
                    if let Some(path) = crate::native_files::choose_engine(self.records.owner)? {
                        self.close_analysis_engine();
                        self.analysis.config.path = path;
                        self.analysis.error = None;
                        self.save_analysis_config();
                    }
                }
                Action::Enable => self.enable_analysis()?,
                Action::Disable => {
                    self.close_analysis_engine();
                    self.analysis.error = None;
                }
                Action::Analyze => self.request_analysis()?,
                Action::Stop => {
                    self.cancel_analysis();
                    self.analysis.error = None;
                }
                Action::Select(i) => {
                    if self
                        .analysis
                        .report
                        .lines
                        .get(i)
                        .is_some_and(|l| l.is_some())
                    {
                        self.analysis.selected_line = i;
                    }
                }
                Action::MultiPV => {
                    let again = matches!(
                        self.analysis.report.status,
                        Status::Searching | Status::Complete
                    );
                    self.cancel_analysis();
                    self.analysis.config.multipv = self.analysis.config.multipv % 3 + 1;
                    if let Some(c) = &self.analysis.controller {
                        c.set_multipv(self.analysis.config.multipv);
                    }
                    self.save_analysis_config();
                    if again && self.analysis.controller.is_some() {
                        self.request_analysis()?;
                    }
                }
                Action::Time | Action::Threads | Action::Hash => {
                    self.close_analysis_engine();
                    let (value, values): (&mut u32, &[u32]) = match action {
                        Action::Time => (
                            &mut self.analysis.config.movetime,
                            &[100, 500, 1000, 3000, 10000],
                        ),
                        Action::Threads => (&mut self.analysis.config.threads, &[1, 2, 4, 8]),
                        _ => (&mut self.analysis.config.hash, &[16, 32, 64, 128, 256]),
                    };
                    *value = values
                        .iter()
                        .copied()
                        .find(|n| *n > *value)
                        .unwrap_or(values[0]);
                    self.analysis.error = None;
                    self.save_analysis_config();
                }
                action => {
                    let action = match action {
                        Action::First => crate::records_ui::Action::First,
                        Action::Previous => crate::records_ui::Action::Previous,
                        Action::Next => crate::records_ui::Action::Next,
                        _ => crate::records_ui::Action::Last,
                    };
                    self.handle_record_action(action);
                }
            }
            Ok::<_, String>(())
        })();
        if let Err(e) = result {
            self.analysis.error = Some(e);
        }
    }
}
/// Candidates / waiting for PV / invalid PV / MultiPV range/unsupported.
#[cfg(test)]
pub fn extra_words(lang: Language) -> [&'static str; 4] {
    match lang {
        Language::Chinese => ["候选", "等待变化", "非法变化", "MultiPV 不支持或受限"],
        Language::TraditionalChinese => ["候選", "等待變化", "非法變化", "MultiPV 不支援或受限"],
        Language::English => [
            "Candidates",
            "Waiting for PV",
            "Invalid PV",
            "MultiPV unsupported or limited",
        ],
        Language::French => [
            "Variantes",
            "Attente variante",
            "Variante illégale",
            "MultiPV absent ou limité",
        ],
        Language::Spanish => [
            "Candidatas",
            "Esperando variante",
            "Variante ilegal",
            "MultiPV ausente o limitado",
        ],
        Language::Latin => [
            "Variationes",
            "Exspectans",
            "Variatio illicita",
            "MultiPV abest vel limitata",
        ],
        Language::Japanese => ["候補", "読み筋待機", "不正な読み筋", "MultiPV 非対応・制限"],
        Language::Korean => ["후보", "변형 대기", "불법 변형", "MultiPV 미지원 또는 제한"],
        Language::German => [
            "Kandidaten",
            "Warte auf Variante",
            "Ungültige Variante",
            "MultiPV fehlt oder begrenzt",
        ],
        Language::Italian => [
            "Candidate",
            "Attesa variante",
            "Variante illegale",
            "MultiPV assente o limitato",
        ],
        Language::Russian => [
            "Варианты",
            "Ожидание варианта",
            "Неверный вариант",
            "MultiPV отсутствует / ограничен",
        ],
    }
}

#[cfg(test)]
#[path = "test_support/analysis_ui.rs"]
mod pixel_tests;
#[cfg(test)]
pub(crate) use pixel_tests::{Canvas, candidate_rect, captures, draw, wrap_pv};
