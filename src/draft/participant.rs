//! Структуры, описывающие участников драфта.

/// Публичная модель участника драфта.
/// Используется как входное DTO при инициализации системы.
#[derive(Debug, Clone)]
pub struct DraftParticipant {
    name: String,
    rating: f64,
}

impl DraftParticipant {
    /// Создает нового участника с заданным именем и рейтингом.
    pub fn new(name: String, rating: f64) -> Self {
        Self { name, rating }
    }

    /// Возвращает имя участника.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Возвращает рейтинг участника.
    pub fn rating(&self) -> f64 {
        self.rating
    }
}

/// Внутренняя (легковесная) структура кандидата.
///
/// Оптимизация производительности: вместо хранения клонов тяжелых строк (`String`),
/// кандидат хранит только свой индекс (`usize`) в исходном массиве `participants`.
#[derive(Clone, Copy)]
pub(crate) struct Candidate {
    index: usize,
    weight: f64,
}

impl Candidate {
    pub fn new(index: usize, weight: f64) -> Self {
        Self { index, weight }
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn weight(&self) -> f64 {
        self.weight
    }
}
