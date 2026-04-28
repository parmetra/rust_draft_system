use crate::random::RandomProvider;
use rand::RngExt;

/// Стандартная реализация `RandomProvider`, использующая локальный для потока (Thread-Local)
/// генератор псевдослучайных чисел из крейта `rand`.
///
/// Оптимизирована для скорости симуляций и не является криптографически стойкой.
pub struct DefaultRandomProvider;

impl DefaultRandomProvider {
    /// Создает новый экземпляр провайдера по умолчанию.
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultRandomProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl RandomProvider for DefaultRandomProvider {
    fn get_int(&self, max: u64) -> u64 {
        let mut rng = rand::rng();
        rng.random_range(0..max)
    }

    fn get_float(&self) -> f64 {
        let mut rng = rand::rng();
        rng.random_range(0.0..1.0)
    }
}
