//! Основной исполняемый файл для тестирования системы драфта.
//! Демонстрирует работу алгоритма на примере 20 участников,
//! замеряет производительность симуляции и выводит результаты.

use std::time::Instant;

use rust_draft_system::{
    draft::{DraftParticipant, DraftSystem},
    output::console::{format_draft_order_list, print_statistics_table},
    random::DefaultRandomProvider,
};

fn main() {
    // Инициализация тестовой выборки участников.
    // В реальном сценарии эти данные могут загружаться из БД или API.
    let participants = vec![
        DraftParticipant::new("Player 766".to_string(), 766.0),
        DraftParticipant::new("Player 692".to_string(), 692.0),
        DraftParticipant::new("Player 685".to_string(), 685.0),
        DraftParticipant::new("Player 623".to_string(), 623.0),
        DraftParticipant::new("Player 617".to_string(), 617.0),
        DraftParticipant::new("Player 567".to_string(), 567.0),
        DraftParticipant::new("Player 566".to_string(), 566.0),
        DraftParticipant::new("Player 556".to_string(), 556.0),
        DraftParticipant::new("Player 514".to_string(), 514.0),
        DraftParticipant::new("Player 484".to_string(), 484.0),
        DraftParticipant::new("Player 483".to_string(), 483.0),
        DraftParticipant::new("Player 466".to_string(), 466.0),
        DraftParticipant::new("Player 438".to_string(), 438.0),
        DraftParticipant::new("Player 390".to_string(), 390.0),
        DraftParticipant::new("Player 368_a".to_string(), 368.0),
        DraftParticipant::new("Player 368_b".to_string(), 368.0),
        DraftParticipant::new("Player 352".to_string(), 352.0),
        DraftParticipant::new("Player 336".to_string(), 336.0),
        DraftParticipant::new("Player 309".to_string(), 309.0),
        DraftParticipant::new("Player 242".to_string(), 242.0),
    ];

    const SIM_COUNT: usize = 1_000_000;

    // Используем дефолтный генератор случайных чисел на базе Thread-Local RNG
    let random_provider = DefaultRandomProvider::new();
    let draft_system = DraftSystem::new(participants, random_provider);

    println!("Запуск симуляции ({} итераций)...", SIM_COUNT);
    let start = Instant::now();

    // Запускаем масштабную симуляцию для сбора вероятностей
    let stats = match draft_system.simulate(SIM_COUNT) {
        Ok(stats) => stats,
        Err(err) => {
            eprintln!("Ошибка симуляции: {}", err);
            return;
        }
    };

    let duration = start.elapsed();

    println!("Статистика по результатам {SIM_COUNT} симуляций:");
    println!("Время выполнения симуляции: {:?}", duration);
    print_statistics_table(&stats, SIM_COUNT);

    // Демонстрация генерации одного конкретного порядка драфта
    let single_draft = match draft_system.generate_single_draft() {
        Ok(order) => order,
        Err(err) => {
            eprintln!("Ошибка генерации драфта: {}", err);
            return;
        }
    };

    println!(
        "\nПорядок одного драфта:{}",
        format_draft_order_list(&single_draft)
    );
}
