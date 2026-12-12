#![allow(unused)]

use chrono::{DateTime, Duration, NaiveDate, Utc};
use chrono_tz::Tz;
use serde::Serialize;

use crate::shutdown::{Shutdown, TIMEZONE};

#[derive(Debug, Clone, Serialize)]
pub struct Schedule {
    date: NaiveDate,
    queue: String,
    shutdowns: Vec<Shutdown>,
    created_at: DateTime<Tz>,
    approved_since: DateTime<Tz>,
}

impl Schedule {
    pub fn new(date: NaiveDate, queue: String, mut shutdowns: Vec<Shutdown>, created_at: DateTime<Tz>, approved_since: DateTime<Tz>) -> Self {
        shutdowns.sort_by_key(|s| s.begin().timestamp());

        Self {
            date,
            queue,
            shutdowns,
            created_at,
            approved_since,
        }
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn queue(&self) -> &str {
        &self.queue
    }

    pub fn shutdowns(&self) -> &[Shutdown] {
        &self.shutdowns
    }

    pub fn shutdowns_mut(&mut self) -> &mut Vec<Shutdown> {
        &mut self.shutdowns
    }

    pub fn created_at(&self) -> &DateTime<Tz> {
        &self.created_at
    }

    pub fn approved_since(&self) -> &DateTime<Tz> {
        &self.approved_since
    }

    pub fn active_shutdown_at(&self, now: DateTime<Tz>) -> Option<&Shutdown> {
        self.shutdowns.iter().find(|s| s.is_active_at(now))
    }

    pub fn next_shutdown_at(&self, now: DateTime<Tz>) -> Option<&Shutdown> {
        self.shutdowns.iter().find(|s| s.is_upcoming_at(now))
    }

    pub fn next_event_at(&self, now: DateTime<Tz>) -> Option<&Shutdown> {
        self.shutdowns.iter().find(|s| !s.is_finished_at(now))
    }

    pub fn active_shutdown(&self) -> Option<&Shutdown> {
        self.active_shutdown_at(Utc::now().with_timezone(&TIMEZONE))
    }

    pub fn next_shutdown(&self) -> Option<&Shutdown> {
        self.next_shutdown_at(Utc::now().with_timezone(&TIMEZONE))
    }

    pub fn time_until_next_shutdown_at(&self, now: DateTime<Tz>) -> Option<Duration> {
        self.next_shutdown_at(now)
            .map(|s| s.begin().signed_duration_since(now))
    }

    pub fn time_until_end_at(&self, now: DateTime<Tz>) -> Option<Duration> {
        self.active_shutdown_at(now)
            .map(|s| s.end().signed_duration_since(now))
    }

    pub fn is_power_off_at(&self, now: DateTime<Tz>) -> bool {
        self.active_shutdown_at(now).is_some()
    }

    pub fn is_power_off(&self) -> bool {
        self.active_shutdown().is_some()
    }

    pub fn shutdown_count(&self) -> usize {
        self.shutdowns.len()
    }

    pub fn total_shutdown_duration(&self) -> Duration {
        self.shutdowns.iter().map(|s| s.duration()).sum()
    }
}
