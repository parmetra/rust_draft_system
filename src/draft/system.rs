//! Основной движок генерации лотереи драфта.

use std::collections::HashMap;

use crate::draft::error::DraftError;
use crate::draft::participant::Candidate;
use crate::draft::{DraftParticipant, DraftStatistics, ParticipantStats};
use crate::random::RandomProvider;

/// Система управления драфтом на основе взвешенных вероятностей.
///
/// Параметризуется дженериком `R`, который реализует трейт `RandomProvider`.
/// Это позволяет легко подменять генератор случайных чисел в тестах или бенчмарках.
pub struct DraftSystem<R>
where
    R: RandomProvider,
{
    participants: Vec<DraftParticipant>,
    random_provider: R,
}

impl<R> DraftSystem<R>
where
    R: RandomProvider,
{
    /// Инициализирует новую систему драфта.
    pub fn new(participants: Vec<DraftParticipant>, random_provider: R) -> Self {
        Self {
            participants,
            random_provider,
        }
    }

    /// Генерирует одну случайную очередь драфта (Draft Order).
    ///
    /// Возвращает вектор строк — имен участников, от первого пика к последнему.
    /// Алгоритм использует "паттерн индексов" для минимизации аллокаций памяти.
    pub fn generate_single_draft(&self) -> Result<Vec<String>, DraftError> {
        if self.participants.is_empty() {
            return Err(DraftError::EmptyParticipants);
        }

        let mut max_rating = self.participants[0].rating();
        for p in &self.participants {
            if p.rating() > max_rating {
                max_rating = p.rating()
            }
        }

        const BASE_CONSTANT: f64 = 5.0;

        // 1. Создаем легковесных кандидатов с индексами
        let mut candidates: Vec<Candidate> = Vec::with_capacity(self.participants.len());
        for (index, p) in self.participants.iter().enumerate() {
            let weight =
                self.calculate_weight_from_rating(p.rating(), max_rating, BASE_CONSTANT)?;
            candidates.push(Candidate::new(index, weight));
        }

        let mut draft_order: Vec<String> = Vec::with_capacity(self.participants.len());

        // 2. Используем плоский массив логических флагов для мгновенной (O(1)) проверки выбранных
        let mut selected = vec![false; self.participants.len()];

        // 3. Создаем буфер заранее, чтобы избежать перевыделений памяти в цикле while
        let mut remaining: Vec<Candidate> = Vec::with_capacity(candidates.len());

        while draft_order.len() < self.participants.len() {
            remaining.clear(); // Очищаем данные, но сохраняем capacity

            for c in &candidates {
                if !selected[c.index()] {
                    // Копируется только примитивная структура (usize + f64)
                    remaining.push(*c);
                }
            }

            let selected_candidate = self.select_random_weighted(&remaining)?;

            // 4. Транслируем индекс победителя обратно в реальное имя (выполняется 1 раз на пик)
            let winner_name = self.participants[selected_candidate.index()]
                .name()
                .to_string();

            draft_order.push(winner_name);
            selected[selected_candidate.index()] = true; // Отмечаем участника как выбранного
        }

        Ok(draft_order)
    }

    /// Рассчитывает шансы (вес) участника на основе его отставания от лидера.
    fn calculate_weight_from_rating(
        &self,
        rating: f64,
        max_rating: f64,
        base_constant: f64,
    ) -> Result<f64, DraftError> {
        let delta = (max_rating - rating) / 10.0 + base_constant;

        if !delta.is_sign_positive() {
            return Err(DraftError::InvalidRating);
        }

        return Ok(delta.powi(3));
    }

    /// Выбирает одного кандидата с учетом его веса (колеса рулетки).
    fn select_random_weighted(&self, candidates: &[Candidate]) -> Result<Candidate, DraftError> {
        let valid_candidates: Vec<Candidate> = candidates
            .iter()
            .filter(|c| c.weight() > 0.0)
            .cloned()
            .collect();

        if valid_candidates.is_empty() {
            return Err(DraftError::EmptyParticipants);
        }

        let first_weight = valid_candidates[0].weight();
        let all_equal = valid_candidates.iter().all(|c| c.weight() == first_weight);

        // Если все равны (например, если рейтинги идентичны), применяем чистый рандом
        if all_equal {
            let rand_index = self.random_provider.get_int(valid_candidates.len() as u64) as usize;

            return Ok(valid_candidates[rand_index].clone());
        }

        let selected = self.select_with_cumulative_weights(&valid_candidates);
        return Ok(selected);
    }

    /// Вспомогательная функция для выбора на основе кумулятивной суммы весов.
    fn select_with_cumulative_weights(&self, candidates: &[Candidate]) -> Candidate {
        let total_weight = candidates.iter().fold(0.0, |acc, c| acc + c.weight());

        let random_value = self.random_provider.get_float() * total_weight;

        let mut cumulative_weight = 0.0;
        for c in candidates {
            cumulative_weight += c.weight();
            if random_value <= cumulative_weight {
                return c.clone();
            }
        }

        // Страховочный fallback на последний элемент (теоретически недостижим)
        return candidates[candidates.len() - 1];
    }

    /// Выполняет серию симуляций и возвращает агрегированную статистику.
    ///
    /// Используется метод Монте-Карло для определения вероятности получения
    /// каждого конкретного пика для каждого участника.
    pub fn simulate(&self, iterations: usize) -> Result<DraftStatistics, DraftError> {
        if self.participants.is_empty() {
            return Err(DraftError::EmptyParticipants);
        }

        if iterations == 0 {
            return Err(DraftError::InvalidIterations);
        }

        let positions_count = self.participants.len();
        let mut stats: DraftStatistics = HashMap::with_capacity(self.participants.len());

        for participant in &self.participants {
            stats.insert(
                participant.name().to_string(),
                ParticipantStats {
                    positions: vec![0; positions_count],
                    average_position: 0.0,
                },
            );
        }

        for _ in 0..iterations {
            let draft_order = self.generate_single_draft()?;

            for (position, name) in draft_order.iter().enumerate() {
                let participant_stats =
                    stats.get_mut(name).ok_or(DraftError::ParticipantNotFound)?;

                participant_stats.positions[position] += 1;
            }
        }

        self.calculate_average_positions(&mut stats, iterations);

        return Ok(stats);
    }

    /// Высчитывает среднее место на драфте по итогам всех симуляций.
    fn calculate_average_positions(&self, stats: &mut DraftStatistics, iterations: usize) {
        for participant in &self.participants {
            if let Some(participant_stats) = stats.get_mut(participant.name()) {
                let sum: usize = participant_stats
                    .positions
                    .iter()
                    .enumerate()
                    .map(|(index, count)| (index + 1) * count)
                    .sum();

                participant_stats.average_position = sum as f64 / iterations as f64;
            }
        }
    }
}
