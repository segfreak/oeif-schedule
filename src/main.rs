mod api;
mod schedule;
mod shutdown;

use chrono::Duration;
use clap::{
    CommandFactory, FromArgMatches, Parser,
    builder::{PossibleValue, PossibleValuesParser},
};
use std::{error::Error, sync::OnceLock};

use api::ScheduleClient;

#[derive(Parser, Debug)]
#[command(name = "oeif-schedule")]
#[command(version)]
#[command(about = "https://oe.if.ua Electricity shutdown schedule CLI")]
struct Args {
    #[arg(short, long, required = true)]
    queue: String,

    #[arg(long)]
    json: bool,
}

fn format_duration(duration: Duration) -> String {
    let seconds = duration.num_seconds().max(0);

    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;

    format!("{hours}h {minutes}m {seconds}s")
}

static CLIENT: OnceLock<ScheduleClient> = OnceLock::new();
static QUEUES: OnceLock<Vec<api::Queue>> = OnceLock::new();

fn main() -> Result<(), Box<dyn Error>> {
    let client = CLIENT.get_or_init(|| ScheduleClient::new().expect("Failed to create API client"));

    let queues = QUEUES.get_or_init(|| client.get_queues().expect("Failed to fetch queues"));

    let values: Vec<PossibleValue> = queues
        .iter()
        .map(|q| PossibleValue::new(q.code.as_str()))
        .collect();

    let mut command = Args::command();

    command = command.mut_arg("queue", |arg| {
        arg.value_parser(PossibleValuesParser::new(values))
    });

    let matches = command.get_matches();

    let args = Args::from_arg_matches(&matches)?;

    let schedule = client.get_schedule(&args.queue)?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&schedule)?);

        return Ok(());
    }

    println!("Queue: {}", schedule.queue());
    println!("Date: {}", schedule.date());
    println!();

    println!("Shutdowns:");

    for (index, shutdown) in schedule.shutdowns().iter().enumerate() {
        println!(
            "  {}. {} - {} ({})",
            index + 1,
            shutdown.begin(),
            shutdown.end(),
            format_duration(shutdown.duration()),
        );
    }

    println!();

    if let Some(shutdown) = schedule.active_shutdown() {
        println!("Power: OFF");

        if let Some(remaining) = shutdown.ends_in() {
            println!("Power restoration in: {}", format_duration(remaining));
        }
    } else {
        println!("Power: ON");

        if let Some(shutdown) = schedule.next_shutdown() {
            if let Some(remaining) = shutdown.starts_in() {
                println!("Next shutdown in: {}", format_duration(remaining));
            }

            println!("Next shutdown: {} - {}", shutdown.begin(), shutdown.end());
        } else {
            println!("No more shutdowns today");
        }
    }

    println!();
    println!("Created: {}", schedule.created_at());
    println!("Approved: {}", schedule.approved_since());

    Ok(())
}
