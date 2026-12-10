#![allow(unused)]

use chrono::{
    DateTime,
    Duration,
    NaiveDate,
    NaiveTime,
    TimeZone,
    Utc,
};
use chrono_tz::Tz;
use serde::Serialize;
use std::error::Error;

pub const TIMEZONE: Tz = chrono_tz::Europe::Kyiv;

#[derive(Debug, Clone, Serialize)]
pub struct Shutdown {
    begin: DateTime<Tz>,
    end: DateTime<Tz>,
    status: i32,
}

impl Shutdown {
    pub fn new(
        date: NaiveDate,
        begin: NaiveTime,
        end: NaiveTime,
        status: i32,
    ) -> Result<Self, Box<dyn Error>> {
        let end_date = if end <= begin {
            date.succ_opt().ok_or("invalid end date")?
        } else {
            date
        };

        let begin = TIMEZONE
            .from_local_datetime(&date.and_time(begin))
            .single()
            .ok_or("invalid begin datetime")?;

        let end = TIMEZONE
            .from_local_datetime(&end_date.and_time(end))
            .single()
            .ok_or("invalid end datetime")?;

        Ok(Self {
            begin,
            end,
            status,
        })
    }

    pub fn begin(&self) -> &DateTime<Tz> {
        &self.begin
    }

    pub fn end(&self) -> &DateTime<Tz> {
        &self.end
    }

    pub fn status(&self) -> i32 {
        self.status
    }

    pub fn duration(&self) -> Duration {
        self.end - self.begin
    }

    pub fn is_active_at(&self, now: DateTime<Tz>) -> bool {
        self.begin <= now && now < self.end
    }

    pub fn is_upcoming_at(&self, now: DateTime<Tz>) -> bool {
        self.begin > now
    }

    pub fn is_finished_at(&self, now: DateTime<Tz>) -> bool {
        self.end <= now
    }

    pub fn starts_in_at(&self, now: DateTime<Tz>) -> Option<Duration> {
        if self.begin > now {
            Some(self.begin - now)
        } else {
            None
        }
    }

    pub fn ends_in_at(&self, now: DateTime<Tz>) -> Option<Duration> {
        if self.end > now {
            Some(self.end - now)
        } else {
            None
        }
    }

    pub fn is_active(&self) -> bool {
        self.is_active_at(Utc::now().with_timezone(&TIMEZONE))
    }

    pub fn starts_in(&self) -> Option<Duration> {
        self.starts_in_at(Utc::now().with_timezone(&TIMEZONE))
    }

    pub fn ends_in(&self) -> Option<Duration> {
        self.ends_in_at(Utc::now().with_timezone(&TIMEZONE))
    }
}
