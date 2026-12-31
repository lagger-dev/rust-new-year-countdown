use chrono::{DateTime, Datelike, TimeZone, Utc};

fn main() {
    let now: DateTime<Utc> = Utc::now();
    let next_year = now.year() + 1;
    let next_new_year = Utc
        .with_ymd_and_hms(next_year, 1, 1, 0, 0, 0)
        .single()
        .unwrap();
    let remaining = next_new_year.signed_duration_since(now);

    let days = remaining.num_days();
    let hours = remaining.num_hours() % 24;
    let minutes = remaining.num_minutes() % 60;
    let seconds = remaining.num_seconds() % 60;

    println!("Now: {}", now.format("%Y-%m-%d %H:%M:%S UTC"));
    println!("Next New Year: {}-01-01 00:00:00 UTC", next_year);
    println!("Remaining: {days}d {hours}h {minutes}m {seconds}s");
}
