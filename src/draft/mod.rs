//! Ядро системы драфта.
//!
//! Содержит основные структуры данных, логику генерации очереди выбора
//! и инструменты для сбора статистики по методу Монте-Карло.

mod error;
mod participant;
mod statistics;
mod system;

pub use error::DraftError;
pub use participant::DraftParticipant;
pub use statistics::{DraftStatistics, ParticipantStats};
pub use system::DraftSystem;
