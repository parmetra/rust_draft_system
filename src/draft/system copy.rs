use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

use crate::draft::error::DraftError;
use crate::draft::participant::Candidate;
use crate::draft::{DraftParticipant, DraftStatistics, ParticipantStats};
use crate::random::RandomProvider;

pub struct DraftSystem<R>
where
    R: RandomProvider,
{
    participants: Vec<DraftParticipant>,
    random_provider: R,
}

impl<R> DraftSystem<R>
where
    R: RandomProvider + Send + Sync,
{
    pub fn new(participants: Vec<DraftParticipant>, random_provider: R) -> Self {
        Self {
            participants,
            random_provider,
        }
    }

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

        // 3. Считаем веса
        let mut candidates: Vec<Candidate> = Vec::with_capacity(self.participants.len());

        for p in &self.participants {
            let weight =
                self.calculate_weight_from_rating(p.rating(), max_rating, BASE_CONSTANT)?;
            candidates.push(Candidate::new(p.name().to_string(), weight));
        }

        let mut draft_order: Vec<String> = Vec::with_capacity(self.participants.len());
        let mut selected: HashSet<String> = HashSet::new();

        while draft_order.len() < self.participants.len() {
            let mut remaining = Vec::with_capacity(candidates.len() - draft_order.len());
            for c in &candidates {
                if !selected.contains(c.name()) {
                    remaining.push(c.clone());
                }
            }

            let selected_candidate = self.select_random_weighted(&remaining)?;

            draft_order.push(selected_candidate.name().to_string());
            selected.insert(selected_candidate.name().to_string());
        }

        Ok(draft_order)
    }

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

        if all_equal {
            let rand_index = self.random_provider.get_int(valid_candidates.len() as u64) as usize;

            return Ok(valid_candidates[rand_index].clone());
        }

        let selected = self.select_with_cumulative_weights(&valid_candidates);
        return Ok(selected);
    }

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

        let fallback_candidate = &candidates[candidates.len() - 1];
        return fallback_candidate.clone();
    }

    // pub fn simulate(&self, iterations: usize) -> Result<DraftStatistics, DraftError> {
    //     if self.participants.is_empty() {
    //         return Err(DraftError::EmptyParticipants);
    //     }

    //     if iterations == 0 {
    //         return Err(DraftError::EmptyParticipants);
    //     }

    //     let positions_count = self.participants.len();

    //     let mut stats: DraftStatistics = HashMap::with_capacity(self.participants.len());

    //     for participant in &self.participants {
    //         stats.insert(
    //             participant.name().to_string(),
    //             ParticipantStats {
    //                 positions: vec![0; positions_count],
    //                 average_position: 0.0,
    //             },
    //         );
    //     }

    //     for _ in 0..iterations {
    //         let draft_order = self.generate_single_draft()?;

    //         for (position, name) in draft_order.iter().enumerate() {
    //             let participant_stats = stats.get_mut(name).ok_or(DraftError::EmptyParticipants)?;

    //             participant_stats.positions[position] += 1;
    //         }
    //     }

    //     self.calculate_average_positions(&mut stats, iterations);

    //     Ok(stats)
    // }

    pub fn simulate(&self, iterations: usize) -> Result<DraftStatistics, DraftError> {
        if self.participants.is_empty() || iterations == 0 {
            return Err(DraftError::EmptyParticipants);
        }

        let positions_count = self.participants.len();

        // Создаем "шаблон" пустой статистики.
        // Мы будем клонировать его для каждого воркера, чтобы не собирать мапу с нуля.
        let mut base_stats: DraftStatistics = HashMap::with_capacity(positions_count);
        for p in &self.participants {
            base_stats.insert(
                p.name().to_string(),
                ParticipantStats {
                    positions: vec![0; positions_count],
                    average_position: 0.0,
                },
            );
        }

        // Магия Rayon: into_par_iter() автоматически разбивает 1_000_000 итераций
        // на чанки по количеству твоих ядер CPU.
        let mut final_stats = (0..iterations)
            .into_par_iter()
            // try_fold — это локальная работа каждого воркера (Map)
            .try_fold(
                || base_stats.clone(), // Инициализация локальной мапы для воркера
                |mut local_stats, _| {
                    // Генерируем драфт
                    let draft_order = self.generate_single_draft()?;

                    // Записываем результаты в ЛОКАЛЬНУЮ мапу
                    for (position, name) in draft_order.iter().enumerate() {
                        let participant_stats = local_stats
                            .get_mut(name)
                            .ok_or(DraftError::EmptyParticipants)?;
                        participant_stats.positions[position] += 1;
                    }
                    Ok(local_stats)
                },
            )
            // try_reduce — это слияние результатов всех воркеров (Reduce)
            .try_reduce(
                || base_stats.clone(), // Базовое значение на случай пустых результатов
                |mut stats_a, stats_b| {
                    // Сливаем мапу B в мапу A
                    for (name, b_data) in stats_b {
                        if let Some(a_data) = stats_a.get_mut(&name) {
                            for i in 0..positions_count {
                                a_data.positions[i] += b_data.positions[i];
                            }
                        }
                    }
                    Ok(stats_a)
                },
            )?; // Знак вопроса пробросит ошибку наверх, если любой воркер упадет

        // Считаем средние значения по уже собранной итоговой таблице
        self.calculate_average_positions(&mut final_stats, iterations);

        Ok(final_stats)
    }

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
