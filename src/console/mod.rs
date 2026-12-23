mod demo;
mod discord;
mod inspire;
mod tickets;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("tickets:sla-check").every_fifteen_minutes();
}
