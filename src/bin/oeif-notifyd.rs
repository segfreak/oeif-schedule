use chrono::Utc;
use clap::{
    CommandFactory, FromArgMatches, Parser,
    builder::{PossibleValue, PossibleValuesParser},
};
use notify_rust::Notification;
use oeif_schedule::api::{Queue, ScheduleClient};
use std::{
    collections::HashSet,
    error::Error,
    sync::OnceLock,
    thread,
    time::{Duration, Instant},
};

const ALERTS: &[(i64, &str)] = &[
    (30, "30 minutes until the power outage."),
    (15, "15 minutes until the power outage."),
    (5, "5 minutes until the power outage."),
];

const REFRESH_INTERVAL: u64 = 60;

#[derive(Parser, Debug)]
#[command(name = "oeif-notifyd")]
#[command(version)]
#[command(about = "Electricity shutdown notification daemon")]
struct Args {
    #[arg(short, long, required = true)]
    queue: String,

    #[arg(short, long, default_value_t = 5)]
    check_interval: u64,

    #[arg(short, long, default_value_t = REFRESH_INTERVAL)]
    refresh_interval: u64,
}

fn notify(title: &str, body: &str) -> Result<(), Box<dyn Error>> {
    Notification::new()
        .appname("oeif-notifyd")
        .summary(title)
        .body(body)
        .icon("dialog-information")
        .timeout(10_000)
        .show()?;

    Ok(())
}

static CLIENT: OnceLock<ScheduleClient> = OnceLock::new();
static QUEUES: OnceLock<Vec<Queue>> = OnceLock::new();

fn main() -> Result<(), Box<dyn Error>> {
    let _ = env_logger::try_init();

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

    log::info!("queue: {}", args.queue);
    log::info!("check interval: {}s", args.check_interval);
    log::info!("refresh interval: {}s", args.refresh_interval);

    let mut schedule = client.get_schedule(&args.queue)?;

    if let Some(_) = schedule.active_shutdown() {
        log::warn!("already in a shutdown period, notifications will be sent for the next one.");
    }

    log::info!("schedule loaded: {}", schedule.date());
    log::debug!("monitoring started.");

    let started_at = Utc::now().timestamp();
    let mut previous_check = started_at;

    let mut last_refresh = Instant::now();

    let mut notified: HashSet<(i64, i64)> = HashSet::new();

    loop {
        let now = Utc::now().timestamp();

        if last_refresh.elapsed() >= Duration::from_secs(args.refresh_interval.max(1)) {
            match client.get_schedule(&args.queue) {
                Ok(new_schedule) => {
                    schedule = new_schedule;

                    log::debug!("schedule updated",);
                }

                Err(error) => {
                    log::error!("schedule update failure: {}", error);
                }
            }

            last_refresh = Instant::now();
        }

        for shutdown in schedule.shutdowns() {
            let begin = shutdown.begin().timestamp();

            for &(minutes, message) in ALERTS {
                let alert_time = begin - minutes * 60;
                let key = (begin, minutes);

                if alert_time <= started_at {
                    continue;
                }

                if previous_check < alert_time && now >= alert_time {
                    if notified.insert(key) {
                        let title = "oeif - Electricity shutdown";

                        match notify(title, message) {
                            Ok(()) => {
                                log::debug!("notification sent: {} minutes", minutes);
                            }

                            Err(error) => {
                                log::error!("notify failure: {}", error);

                                notified.remove(&key);
                            }
                        }
                    }
                }
            }
        }

        previous_check = now;

        thread::sleep(Duration::from_secs(args.check_interval.max(1)));
    }
}
