//! Типы ошибок, возникающих в процессе работы системы драфта.

/// Ошибки, которые могут возникнуть при инициализации или симуляции драфта.
#[derive(Debug, PartialEq, Eq)]
pub enum DraftError {
    /// Возникает, если попытаться запустить драфт с пустым списком участников.
    EmptyParticipants,
    /// Возникает, если математика разрывов (gaps) выдает отрицательную дельту.
    InvalidRating,
    /// Возникает, если вес участника для случайного выбора рассчитан неверно.
    InvalidWeight,
    /// Возникает, если запрошено 0 итераций симуляции.
    InvalidIterations,
    /// Возникает, если при агрегации статистики не удалось найти исходного участника.
    ParticipantNotFound,
}

impl std::fmt::Display for DraftError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DraftError::EmptyParticipants => {
                write!(f, "нет участников для драфта")
            }
            DraftError::InvalidRating => {
                write!(f, "некорректный рейтинг: дельта должна быть положительной")
            }
            DraftError::InvalidWeight => {
                write!(f, "некорректный вес кандидата для взвешенного выбора")
            }
            DraftError::InvalidIterations => {
                write!(f, "количество симуляций должно быть больше нуля")
            }
            DraftError::ParticipantNotFound => {
                write!(f, "участник не найден во внутренней статистике")
            }
        }
    }
}

impl std::error::Error for DraftError {}
