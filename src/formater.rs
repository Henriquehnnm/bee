use crate::humanizer::bytes_to_human;
use crate::reader::MemStats;
use owo_colors::*;
use tabled::{
    Table, Tabled,
    settings::{Alignment, Style},
};

// TODO WARN: Gambiarra braba aqui, nao enconte sem refatorar!

#[derive(Tabled)]
struct MemRow {
    #[tabled(rename = "")]
    label: String,
    total: String,
    used: String,
    free: String,
    shared: String,
    cache: String,
    available: String,
}

#[derive(Tabled)]
struct SwapRow {
    #[tabled(rename = "")]
    label: String,
    #[tabled(rename = "")]
    total: String,
    #[tabled(rename = "")]
    used: String,
    #[tabled(rename = "")]
    free: String,
}

pub fn print_stats(stats: MemStats) {
    let used_percent: f64 = (stats.used as f64 / stats.total as f64) * 100.0;
    let raw_text: String = bytes_to_human(stats.used);
    let padded_text: String = format!("{:>6}", raw_text);
    let used_colors: String = match used_percent as u8 {
        90..=100 => padded_text.bold().red().to_string(),
        75..=89 => padded_text.bold().yellow().to_string(),
        _ => padded_text.bold().green().to_string(),
    };

    let swap_used_percent: f64 = (stats.used_swap as f64 / stats.total_swap as f64) * 100.0;
    let swap_raw_text: String = bytes_to_human(stats.used_swap);
    let swap_padded_text: String = format!("{:>6}", swap_raw_text);
    let swap_used_colors: String = match swap_used_percent as u8 {
        90..=100 => swap_padded_text.bold().red().to_string(),
        75..=89 => swap_padded_text.bold().yellow().to_string(),
        _ => swap_padded_text.bold().green().to_string(),
    };

    let mem: MemRow = MemRow {
        label: "Mem.".bright_black().bold().to_string(),

        total: format!("{:>6}", bytes_to_human(stats.total))
            .white()
            .bold()
            .to_string(),

        used: format!("{}", used_colors),

        free: format!("{:>6}", bytes_to_human(stats.free))
            .cyan()
            .bold()
            .to_string(),

        shared: format!("{:>6}", bytes_to_human(stats.shared))
            .magenta()
            .bold()
            .to_string(),

        cache: format!("{:>6}", bytes_to_human(stats.cache))
            .blue()
            .bold()
            .to_string(),

        available: format!("{:>6}", bytes_to_human(stats.available))
            .cyan()
            .bold()
            .to_string(),
    };

    // GAMBIARRA
    let mut mem_table: Table = Table::new([mem]);
    mem_table.with(Style::blank()).with(Alignment::right());

    let swap_condition = stats.total_swap > 0;
    if swap_condition {
        let swap: SwapRow = SwapRow {
            label: "Swap".bright_black().bold().to_string(),
            total: format!("{:>6}", bytes_to_human(stats.total_swap))
                .bold()
                .to_string(),
            used: format!("{}", swap_used_colors),
            free: format!("{:>6}", bytes_to_human(stats.free_swap))
                .cyan()
                .bold()
                .to_string(),
        };
        let mut swap_table: Table = Table::new([swap]);
        swap_table.with(Style::blank()).with(Alignment::right());
        println!("{}{}", mem_table, swap_table);
    } else {
        println!("{}", mem_table)
    };
}
