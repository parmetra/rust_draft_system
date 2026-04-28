//! Инструменты для вывода данных в стандартный поток (терминал).

use comfy_table::{Table, presets::UTF8_FULL};

use crate::draft::DraftStatistics;

/// Выводит подробную таблицу со статистикой вероятностей пиков на драфте.
///
/// Использует крейт `comfy_table` для отрисовки аккуратной UTF-8 таблицы.
/// Столбцы таблицы представляют позиции на драфте (1-е место, 2-е и т.д.),
/// а строки — участников. Значения в ячейках отображают вероятность в процентах.
/// Участники в таблице автоматически сортируются по алфавиту для удобства чтения.
///
/// # Аргументы
/// * `stats` - Ссылка на хэш-таблицу со статистикой, полученную из метода `simulate`.
/// * `total_iterations` - Общее количество проведенных симуляций (необходимо для точного расчета процентов).
pub fn print_statistics_table(stats: &DraftStatistics, total_iterations: usize) {
    let mut table = Table::new();

    // Проверяем, есть ли данные для вывода.
    // Конструкция `let else` — отличный идиоматичный способ раннего возврата в Rust.
    let Some(first_stats) = stats.values().next() else {
        println!("Нет статистики для вывода");
        return;
    };

    let positions_count = first_stats.positions.len();

    // Формируем заголовки колонок
    let mut headers = vec!["Игрок".to_string()];
    for position in 1..=positions_count {
        headers.push(format!("{}-е", position));
    }
    headers.push("Среднее".to_string());

    // Настраиваем внешний вид таблицы
    table.load_preset(UTF8_FULL).set_header(headers);

    // Собираем имена участников и сортируем их по алфавиту
    let mut names: Vec<&String> = stats.keys().collect();
    names.sort();

    // Заполняем строки данными
    for name in names {
        let data = &stats[name];
        let mut row = vec![name.clone()];

        for count in &data.positions {
            let percentage = (*count as f64 / total_iterations as f64) * 100.0;
            row.push(format!("{:.2}%", percentage));
        }

        row.push(format!("{:.2}", data.average_position));
        table.add_row(row);
    }

    println!("{table}");
}

/// Форматирует итоговый порядок случайного драфта в виде нумерованного списка.
///
/// Автоматически выравнивает нумерацию ведущими нулями (или пробелами),
/// основываясь на максимальной длине индекса (например, `01.` и `10.`),
/// чтобы список смотрелся ровно в моноширинном шрифте терминала.
///
/// # Аргументы
/// * `draft_order` - Срез (slice) строк с именами участников в порядке их выбора.
///
/// # Возвращает
/// Отформатированную строку с переносами строк.
pub fn format_draft_order_list(draft_order: &[String]) -> String {
    let max_index_len = draft_order.len().to_string().len();
    let mut result = String::new();

    for (index, name) in draft_order.iter().enumerate() {
        result.push_str(&format!(
            "\n{:0width$}. {}",
            index + 1,
            name,
            width = max_index_len,
        ));
    }

    result
}
