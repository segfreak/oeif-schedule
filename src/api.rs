#![allow(unused)]

use reqwest::blocking::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::error::Error;
use chrono::{
    DateTime,
    NaiveDate,
    NaiveTime,
    NaiveDateTime,
    TimeZone,
};
use chrono_tz::Tz;

use crate::schedule::Schedule;
use crate::shutdown::{Shutdown, TIMEZONE};

const API_URL: &str =
    "https://be-svitlo.oe.if.ua/schedule-by-queue";

const QUEUES_URL: &str =
    "https://be-svitlo.oe.if.ua/gpv-queue-list";

#[derive(Debug, Clone, Deserialize)]
pub struct Queue {
    pub id: u32,
    pub code: String,
    pub label: String,
}

#[derive(Deserialize)]
struct RawShutdown {
    from: String,
    to: String,

    #[serde(default)]
    status: i32,
}

#[derive(Deserialize)]
struct RawSchedule {
    #[serde(rename = "eventDate")]
    event_date: String,

    queues: HashMap<String, Vec<RawShutdown>>,

    #[serde(rename = "createdAt")]
    created_at: String,

    #[serde(rename = "scheduleApprovedSince")]
    approved_since: String,
}

pub struct ScheduleClient {
    client: Client,
}

impl ScheduleClient {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let user_agent =
            ua::build_user_agent(ua::UaStrictness::BestEffort)?;

        let client = Client::builder()
            .user_agent(user_agent)
            .build()?;

        Ok(Self { client })
    }

    pub fn get_queues(&self) -> Result<Vec<Queue>, Box<dyn Error>> {
        let queues = self.client
            .get(QUEUES_URL)
            .send()?
            .error_for_status()?
            .json::<Vec<Queue>>()?;

        Ok(queues)
    }

    pub fn find_queue(
        &self,
        code: &str,
    ) -> Result<Option<Queue>, Box<dyn Error>> {
        let queues = self.get_queues()?;

        Ok(queues.into_iter().find(|q| q.code == code))
    }

    pub fn get_schedule(
        &self,
        queue: &str,
    ) -> Result<Schedule, Box<dyn Error>> {
        let raw = self.client
            .get(API_URL)
            .query(&[("queue", queue)])
            .send()?
            .error_for_status()?
            .json::<Vec<RawSchedule>>()?;

        let raw = raw.into_iter()
            .next()
            .ok_or("empty response")?;

        let date = NaiveDate::parse_from_str(
            &raw.event_date,
            "%d.%m.%Y",
        )?;

        let created_at = parse_datetime(
            &raw.created_at,
            "%d.%m.%Y %H:%M",
        )?;

        let approved_since = parse_datetime(
            &raw.approved_since,
            "%d.%m.%Y %H:%M",
        )?;

        let raw_shutdowns = raw.queues
            .get(queue)
            .ok_or("queue not found")?;

        let mut shutdowns = Vec::new();

        for raw in raw_shutdowns {
            let begin = NaiveTime::parse_from_str(
                &raw.from,
                "%H:%M",
            )?;

            let end = NaiveTime::parse_from_str(
                &raw.to,
                "%H:%M",
            )?;

            shutdowns.push(Shutdown::new(
                date,
                begin,
                end,
                raw.status,
            )?);
        }

        Ok(Schedule::new(
            date,
            queue.to_string(),
            shutdowns,
            created_at,
            approved_since,
        ))
    }
}

fn parse_datetime(
    value: &str,
    format: &str,
) -> Result<DateTime<Tz>, Box<dyn Error>> {
    let naive = NaiveDateTime::parse_from_str(
        value,
        format,
    )?;

    TIMEZONE
        .from_local_datetime(&naive)
        .single()
        .ok_or_else(|| "invalid local datetime".into())
}
