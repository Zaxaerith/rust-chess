//! Shared presentation of existing settings; no persistence or window ownership.
use crate::{
    assets::PieceSet,
    i18n::Language,
    preferences::*,
    theme::BoardStyle,
    ui_model::{PreferenceItem, Settings, UiAction},
};
use std::time::Duration;
pub(crate) const DISPLAY_PREFERENCES: [PreferenceItem; 13] = [
    PreferenceItem::BoardStyle,
    PreferenceItem::PieceSet,
    PreferenceItem::ZenMode,
    PreferenceItem::PieceNotation,
    PreferenceItem::Coordinates,
    PreferenceItem::MagnifyDraggedPiece,
    PreferenceItem::DragTarget,
    PreferenceItem::PieceAnimation,
    PreferenceItem::ImmersiveMode,
    PreferenceItem::PieceDestinations,
    PreferenceItem::BoardHighlights,
    PreferenceItem::ShowMoveList,
    PreferenceItem::ClockPosition,
];

pub(crate) const BEHAVIOR_PREFERENCES: [PreferenceItem; 7] = [
    PreferenceItem::Premoves,
    PreferenceItem::Takebacks,
    PreferenceItem::AutoPromotion,
    PreferenceItem::AutoThreefold,
    PreferenceItem::MoveConfirmation,
    PreferenceItem::ConfirmResignDraw,
    PreferenceItem::CastlingMethod,
];

pub(crate) const CLOCK_PREFERENCES: [PreferenceItem; 4] = [
    PreferenceItem::ChessClockEnabled,
    PreferenceItem::GiveMoreTime,
    PreferenceItem::ClockWarning,
    PreferenceItem::ClockTenths,
];

pub(crate) fn localized(
    language: Language,
    simplified: &'static str,
    traditional: &'static str,
    english: &'static str,
) -> &'static str {
    match language {
        Language::Chinese => simplified,
        Language::TraditionalChinese => traditional,
        _ => language.desktop_word(english),
    }
}

pub(crate) fn preference_label(item: PreferenceItem, language: Language) -> &'static str {
    if item == PreferenceItem::BoardStyle {
        return language.text().board_skin;
    }
    if item == PreferenceItem::PieceSet {
        return language.text().piece_skin;
    }
    let (zh, tw, en) = match item {
        PreferenceItem::BoardStyle | PreferenceItem::PieceSet => unreachable!(),
        PreferenceItem::ZenMode => ("禅意模式", "禪意模式", "Zen mode"),
        PreferenceItem::PieceNotation => ("记谱模式", "記譜模式", "Move notation"),
        PreferenceItem::Coordinates => ("棋盘坐标", "棋盤座標", "Board coordinates"),
        PreferenceItem::MagnifyDraggedPiece => {
            ("放大拖动的棋子", "放大拖動的棋子", "Magnify dragged piece")
        }
        PreferenceItem::DragTarget => (
            "拖动棋子落点标记",
            "拖動棋子落點標記",
            "Dragged piece target",
        ),
        PreferenceItem::PieceAnimation => ("棋子动画", "棋子動畫", "Piece animation"),
        PreferenceItem::ImmersiveMode => ("沉浸模式", "沉浸模式", "Immersive mode"),
        PreferenceItem::PieceDestinations => (
            "棋子落点（有效走法与预走棋）",
            "棋子落點（有效走法與預走棋）",
            "Piece destinations",
        ),
        PreferenceItem::BoardHighlights => (
            "棋盘高亮（最后一步与将军）",
            "棋盤高亮（最後一步與將軍）",
            "Board highlights",
        ),
        PreferenceItem::ShowMoveList => (
            "对局时显示可走着法",
            "對局時顯示可走著法",
            "Show move list while playing",
        ),
        PreferenceItem::ClockPosition => ("棋钟位置", "棋鐘位置", "Clock position"),
        PreferenceItem::Premoves => ("预走棋", "預走棋", "Premoves"),
        PreferenceItem::Takebacks => (
            "悔棋选项（需对手同意）",
            "悔棋選項（需對手同意）",
            "Takebacks (with opponent approval)",
        ),
        PreferenceItem::AutoPromotion => {
            ("自动升变后", "自動升變后", "Promote to queen automatically")
        }
        PreferenceItem::AutoThreefold => (
            "三次重复局面自动提和",
            "三次重複局面自動提和",
            "Claim threefold draw automatically",
        ),
        PreferenceItem::MoveConfirmation => ("着法确认", "著法確認", "Move confirmation"),
        PreferenceItem::ConfirmResignDraw => (
            "确认认输和提和请求",
            "確認認輸和提和請求",
            "Confirm resignation and draw offers",
        ),
        PreferenceItem::CastlingMethod => ("王车易位方式", "王車易位方式", "Castling method"),
        PreferenceItem::ChessClockEnabled => ("启用棋钟", "啟用棋鐘", "Enable chess clock"),
        PreferenceItem::GiveMoreTime => ("给对方更多时间", "給對方更多時間", "Give more time"),
        PreferenceItem::ClockWarning => (
            "时间不足时声音提醒",
            "時間不足時聲音提醒",
            "Sound when time gets critical",
        ),
        PreferenceItem::ClockTenths => ("显示十分之一秒", "顯示十分之一秒", "Tenths of seconds"),
    };
    localized(language, zh, tw, en)
}

#[cfg(test)]
pub(crate) fn preference_value(
    item: PreferenceItem,
    settings: &Settings,
    language: Language,
) -> String {
    let board = settings.board;
    let yes_no = |enabled| {
        localized(
            language,
            if enabled { "是" } else { "否" },
            if enabled { "是" } else { "否" },
            if enabled { "On" } else { "Off" },
        )
        .to_string()
    };
    let value = match item {
        PreferenceItem::BoardStyle => return settings.board_style.label().to_string(),
        PreferenceItem::PieceSet => return settings.piece_set.label().to_string(),
        PreferenceItem::ZenMode => match board.zen_mode {
            ZenMode::No => localized(language, "否", "否", "No"),
            ZenMode::Yes => localized(language, "是", "是", "Yes"),
            ZenMode::GameOnly => localized(language, "仅在对局中", "僅在對局中", "In game only"),
        },
        PreferenceItem::PieceNotation => match board.piece_notation {
            PieceNotation::Symbols => localized(language, "棋子符号", "棋子符號", "Piece symbols"),
            PieceNotation::Letters => localized(language, "字母", "字母", "Letters"),
        },
        PreferenceItem::Coordinates => return yes_no(board.coordinates),
        PreferenceItem::MagnifyDraggedPiece => return yes_no(board.magnify_dragged_piece),
        PreferenceItem::DragTarget => match board.drag_target {
            DragTarget::Circle => localized(language, "圆形", "圓形", "Circle"),
            DragTarget::Square => localized(language, "方形", "方形", "Square"),
            DragTarget::None => localized(language, "无", "無", "None"),
        },
        PreferenceItem::PieceAnimation => return yes_no(board.piece_animation),
        PreferenceItem::ImmersiveMode => return yes_no(board.immersive_mode),
        PreferenceItem::PieceDestinations => return yes_no(board.piece_destinations),
        PreferenceItem::BoardHighlights => return yes_no(board.board_highlights),
        PreferenceItem::ShowMoveList => return yes_no(board.show_move_list),
        PreferenceItem::ClockPosition => match board.clock_position {
            ClockPosition::Left => localized(language, "左侧", "左側", "Left"),
            ClockPosition::Right => localized(language, "右侧", "右側", "Right"),
        },
        PreferenceItem::Premoves => return yes_no(board.premoves),
        PreferenceItem::Takebacks => access_value(board.takebacks, language),
        PreferenceItem::AutoPromotion => match board.auto_promotion {
            AutoPromotion::Never => localized(language, "从不", "從不", "Never"),
            AutoPromotion::Premove => localized(language, "预走棋时", "預走棋時", "On premove"),
            AutoPromotion::Always => localized(language, "总是", "總是", "Always"),
        },
        PreferenceItem::AutoThreefold => match board.auto_threefold {
            AutoThreefold::Always => localized(language, "总是", "總是", "Always"),
            AutoThreefold::Never => localized(language, "从不", "從不", "Never"),
            AutoThreefold::UnderThirtySeconds => localized(
                language,
                "剩余时间小于30秒时",
                "剩餘時間小於30秒時",
                "When under 30 seconds",
            ),
        },
        PreferenceItem::MoveConfirmation => return yes_no(board.move_confirmation),
        PreferenceItem::ConfirmResignDraw => return yes_no(board.confirm_resign_draw),
        PreferenceItem::CastlingMethod => match board.castling_method {
            CastlingMethod::KingOntoRook => localized(
                language,
                "将王移到车上",
                "將王移到車上",
                "Move king onto rook",
            ),
            CastlingMethod::KingTwoSquares => localized(
                language,
                "将王移动两格",
                "將王移動兩格",
                "Move king two squares",
            ),
        },
        PreferenceItem::ChessClockEnabled => return yes_no(board.chess_clock_enabled),
        PreferenceItem::GiveMoreTime => access_value(board.give_more_time, language),
        PreferenceItem::ClockWarning => return yes_no(board.clock_warning),
        PreferenceItem::ClockTenths => match board.clock_tenths {
            ClockTenths::Never => localized(language, "从不", "從不", "Never"),
            ClockTenths::UnderTenSeconds => localized(
                language,
                "剩余时间小于10秒时",
                "剩餘時間小於10秒時",
                "When under 10 seconds",
            ),
            ClockTenths::Always => localized(language, "总是", "總是", "Always"),
        },
    };
    value.to_string()
}

pub(crate) fn preference_options(
    item: PreferenceItem,
    settings: &Settings,
    language: Language,
) -> Vec<(String, UiAction)> {
    let labels: Vec<String> = match item {
        PreferenceItem::BoardStyle => BoardStyle::ALL
            .iter()
            .map(|style| style.label().to_string())
            .collect(),
        PreferenceItem::PieceSet => PieceSet::ALL
            .iter()
            .map(|set| set.label().to_string())
            .collect(),
        PreferenceItem::ZenMode => [
            localized(language, "否", "否", "No"),
            localized(language, "是", "是", "Yes"),
            localized(language, "仅在对局中", "僅在對局中", "In game only"),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        PreferenceItem::PieceNotation => [
            localized(language, "棋子符号", "棋子符號", "Piece symbols"),
            localized(language, "字母", "字母", "Letters"),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        PreferenceItem::Coordinates
        | PreferenceItem::MagnifyDraggedPiece
        | PreferenceItem::PieceAnimation
        | PreferenceItem::ImmersiveMode
        | PreferenceItem::PieceDestinations
        | PreferenceItem::BoardHighlights
        | PreferenceItem::ShowMoveList
        | PreferenceItem::Premoves
        | PreferenceItem::MoveConfirmation
        | PreferenceItem::ConfirmResignDraw
        | PreferenceItem::ChessClockEnabled
        | PreferenceItem::ClockWarning => [
            localized(language, "否", "否", "Off"),
            localized(language, "是", "是", "On"),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        PreferenceItem::DragTarget => [
            localized(language, "圆形", "圓形", "Circle"),
            localized(language, "方形", "方形", "Square"),
            localized(language, "无", "無", "None"),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        PreferenceItem::ClockPosition => [
            localized(language, "左侧", "左側", "Left"),
            localized(language, "右侧", "右側", "Right"),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        PreferenceItem::Takebacks | PreferenceItem::GiveMoreTime => [
            localized(language, "从不", "從不", "Never"),
            localized(
                language,
                "仅限休闲对局",
                "僅限休閒對局",
                "Casual games only",
            ),
            localized(language, "总是", "總是", "Always"),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        PreferenceItem::AutoPromotion => [
            localized(language, "从不", "從不", "Never"),
            localized(language, "预走棋时", "預走棋時", "On premove"),
            localized(language, "总是", "總是", "Always"),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        PreferenceItem::AutoThreefold => [
            localized(language, "总是", "總是", "Always"),
            localized(language, "从不", "從不", "Never"),
            localized(
                language,
                "剩余时间小于30秒时",
                "剩餘時間小於30秒時",
                "When under 30 seconds",
            ),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        PreferenceItem::CastlingMethod => [
            localized(
                language,
                "将王移到车上",
                "將王移到車上",
                "Move king onto rook",
            ),
            localized(
                language,
                "将王移动两格",
                "將王移動兩格",
                "Move king two squares",
            ),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        PreferenceItem::ClockTenths => [
            localized(language, "从不", "從不", "Never"),
            localized(
                language,
                "剩余时间小于10秒时",
                "剩餘時間小於10秒時",
                "When under 10 seconds",
            ),
            localized(language, "总是", "總是", "Always"),
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
    };
    let selected = preference_selected_index(item, settings);
    labels
        .into_iter()
        .enumerate()
        .map(|(index, label)| {
            (
                if index == selected {
                    format!("[x] {label}")
                } else {
                    format!("[ ] {label}")
                },
                UiAction::SetPreference(item, index),
            )
        })
        .collect()
}

pub(crate) fn preference_selected_index(item: PreferenceItem, settings: &Settings) -> usize {
    let board = settings.board;
    match item {
        PreferenceItem::BoardStyle => BoardStyle::ALL
            .iter()
            .position(|style| *style == settings.board_style)
            .unwrap_or(0),
        PreferenceItem::PieceSet => PieceSet::ALL
            .iter()
            .position(|set| *set == settings.piece_set)
            .unwrap_or(0),
        PreferenceItem::ZenMode => match board.zen_mode {
            ZenMode::No => 0,
            ZenMode::Yes => 1,
            ZenMode::GameOnly => 2,
        },
        PreferenceItem::PieceNotation => match board.piece_notation {
            PieceNotation::Symbols => 0,
            PieceNotation::Letters => 1,
        },
        PreferenceItem::Coordinates => board.coordinates as usize,
        PreferenceItem::MagnifyDraggedPiece => board.magnify_dragged_piece as usize,
        PreferenceItem::DragTarget => match board.drag_target {
            DragTarget::Circle => 0,
            DragTarget::Square => 1,
            DragTarget::None => 2,
        },
        PreferenceItem::PieceAnimation => board.piece_animation as usize,
        PreferenceItem::ImmersiveMode => board.immersive_mode as usize,
        PreferenceItem::PieceDestinations => board.piece_destinations as usize,
        PreferenceItem::BoardHighlights => board.board_highlights as usize,
        PreferenceItem::ShowMoveList => board.show_move_list as usize,
        PreferenceItem::ClockPosition => match board.clock_position {
            ClockPosition::Left => 0,
            ClockPosition::Right => 1,
        },
        PreferenceItem::Premoves => board.premoves as usize,
        PreferenceItem::Takebacks => access_index(board.takebacks),
        PreferenceItem::AutoPromotion => match board.auto_promotion {
            AutoPromotion::Never => 0,
            AutoPromotion::Premove => 1,
            AutoPromotion::Always => 2,
        },
        PreferenceItem::AutoThreefold => match board.auto_threefold {
            AutoThreefold::Always => 0,
            AutoThreefold::Never => 1,
            AutoThreefold::UnderThirtySeconds => 2,
        },
        PreferenceItem::MoveConfirmation => board.move_confirmation as usize,
        PreferenceItem::ConfirmResignDraw => board.confirm_resign_draw as usize,
        PreferenceItem::CastlingMethod => match board.castling_method {
            CastlingMethod::KingOntoRook => 0,
            CastlingMethod::KingTwoSquares => 1,
        },
        PreferenceItem::ChessClockEnabled => board.chess_clock_enabled as usize,
        PreferenceItem::GiveMoreTime => access_index(board.give_more_time),
        PreferenceItem::ClockWarning => board.clock_warning as usize,
        PreferenceItem::ClockTenths => match board.clock_tenths {
            ClockTenths::Never => 0,
            ClockTenths::UnderTenSeconds => 1,
            ClockTenths::Always => 2,
        },
    }
}

fn access_index(policy: AccessPolicy) -> usize {
    match policy {
        AccessPolicy::Never => 0,
        AccessPolicy::Casual => 1,
        AccessPolicy::Always => 2,
    }
}

#[cfg(test)]
fn access_value(policy: AccessPolicy, language: Language) -> &'static str {
    match policy {
        AccessPolicy::Never => localized(language, "从不", "從不", "Never"),
        AccessPolicy::Casual => localized(
            language,
            "仅限休闲对局",
            "僅限休閒對局",
            "Casual games only",
        ),
        AccessPolicy::Always => localized(language, "总是", "總是", "Always"),
    }
}

pub(crate) fn move_notation(san: &str, notation: PieceNotation) -> String {
    if notation == PieceNotation::Letters {
        return san.to_string();
    }
    san.chars()
        .map(|ch| match ch {
            'K' => '♔',
            'Q' => '♕',
            'R' => '♖',
            'B' => '♗',
            'N' => '♘',
            _ => ch,
        })
        .collect()
}

pub(crate) fn format_clock(remaining: Duration, tenths: ClockTenths) -> String {
    let show_tenths = match tenths {
        ClockTenths::Never => false,
        ClockTenths::UnderTenSeconds => remaining < Duration::from_secs(10),
        ClockTenths::Always => true,
    };
    // Integer units avoid rounding 59.99 to the invalid display 0:60.0.
    let seconds = remaining.as_secs();
    let minutes = seconds / 60;
    if show_tenths {
        format!(
            "{minutes}:{:02}.{}",
            seconds % 60,
            remaining.subsec_millis() / 100
        )
    } else {
        format!("{minutes}:{:02}", seconds % 60)
    }
}
