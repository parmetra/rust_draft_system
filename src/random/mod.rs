//! Модуль для работы со случайными числами.
//! Предоставляет абстракцию генератора для удобного тестирования и подмены реализации.

mod default;
mod provider;

pub use default::DefaultRandomProvider;
pub use provider::RandomProvider;
