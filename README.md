# oeif-schedule

A command-line utility written in Rust for retrieving and displaying electricity outage schedules from [Прикарпаттяобленерго](https://oe.if.ua/).

## Features

- Retrieve available outage queues directly from the API.
- Fetch the schedule for a selected queue.
- Display scheduled power outages and their durations.
- Show current power status (ON/OFF).
- Display the time remaining until the next outage or power restoration.
- Export schedule data as JSON.
- Dynamically validate queue values using the available queues returned by the API.

## Installation

### Build from source

Requirements:
- Rust
- Cargo

Clone the repository and build:

```bash
git clone https://github.com/segfreak/oeif-schedule.git
cd oeif-schedule

cargo build --release
```

The executable will be available at:

```text
target/release/oeif-schedule
```

## Usage

```bash
oeif-schedule --queue <QUEUE>
```

### Examples

Get the schedule for queue `3.2`:

```bash
oeif-schedule --queue 3.2
```

Output schedule as JSON:

```bash
oeif-schedule --queue 3.2 --json
```

Display help:

```bash
oeif-schedule --help
```

Available queue values are retrieved dynamically from the API.

## Data source

Schedule information is retrieved from the official `Прикарпаттяобленерго` website API:

- Queue list: `https://be-svitlo.oe.if.ua/gpv-queue-list`
- Schedule: `https://be-svitlo.oe.if.ua/schedule-by-queue?queue=N.M`

All schedule times are interpreted in the `Europe/Kyiv` timezone.

## Dependencies

- [clap](https://crates.io/crates/clap) — command-line argument parsing.
- [reqwest](https://crates.io/crates/reqwest) — HTTP client.
- [serde](https://crates.io/crates/serde) — serialization and deserialization.
- [chrono](https://crates.io/crates/chrono) — date and time handling.
- [chrono-tz](https://crates.io/crates/chrono-tz) — timezone support.

## License

License information will be added.