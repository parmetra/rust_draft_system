//! Типы данных для хранения и вывода статистики симуляций.

use std::collections::HashMap;

/// Статистика по одному конкретному участнику драфта.
#[derive(Debug, Clone)]
pub struct ParticipantStats {
    /// Массив, где индекс - это позиция на драфте (0 = 1-й пик),
    /// а значение - количество раз, когда участник получил эту позицию.
    pub positions: Vec<usize>,
    /// Среднее математическое занятой позиции по всем симуляциям.
    pub average_position: f64,
}

/// Хэш-таблица, связывающая имя участника с его итоговой статистикой.
pub type DraftStatistics = HashMap<String, ParticipantStats>;
