mod authors;
mod comments;
mod digest;
mod tokens;

use laravel::schedule::{self, Schedule, Weekday};

use crate::jobs::SendWeeklyDigest;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .job(SendWeeklyDigest)
        .weekly_on(Weekday::Monday, "09:00")
        .on_one_runner();

    // Wake runs whose wake-up job got lost (a crashed worker, a cleared queue), and clean up
    // finished ones. Without recover, a lost wake-up means an unconfirmed address is never forgotten...
    schedule.command("workflow:recover").every_five_minutes().on_one_runner();
    schedule.command("workflow:prune").daily().on_one_runner();
}
