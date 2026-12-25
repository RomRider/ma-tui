//! How old something the server measured is.
//!
//! Music Assistant says when it took a playback position. Its clock need not
//! agree with this computer's, so the `Date` of its answers is compared too.
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn unix_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

/// An HTTP date, `Fri, 25 Dec 2026 15:11:00 GMT`, in seconds since 1970.
pub fn http_date(text: &str) -> Option<f64> {
    let mut parts = text.split_once(", ")?.1.split(' ');
    let day: i64 = parts.next()?.parse().ok()?;
    let month = parts.next()?;
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|name| *name == month)? as i64
        + 1;
    let year: i64 = parts.next()?.parse().ok()?;
    let mut clock = parts
        .next()?
        .split(':')
        .map(|part| part.parse::<i64>().ok());
    let (hour, minute, second) = (clock.next()??, clock.next()??, clock.next()??);
    let valid = (1970..=9999).contains(&year)
        && (1..=31).contains(&day)
        && (0..24).contains(&hour)
        && (0..60).contains(&minute)
        && (0..=60).contains(&second);
    if !valid || parts.next() != Some("GMT") {
        return None;
    }
    // Years that start in March put the leap day at their end.
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let days = year * 365 + year / 4 - year / 100 + year / 400 + (month * 153 + 2) / 5 + day - 1;
    Some(((days - 719_468) * 86_400 + hour * 3600 + minute * 60 + second) as f64)
}

/// The server's time, given ours and the date of an answer that just came. That
/// has whole seconds only, so clocks that seem to agree are taken to.
pub fn server_now(ours: f64, date: &str) -> Option<f64> {
    let middle = http_date(date)? + 0.5;
    Some(if (ours - middle).abs() <= 1.5 {
        ours
    } else {
        middle
    })
}

/// How long ago a playing queue was at the position it gives.
pub fn age(queue: &Value, now: f64) -> Duration {
    let measured = queue["elapsed_time_last_updated"].as_f64();
    let seconds = measured
        .filter(|_| queue["state"] == "playing")
        .map_or(0.0, |measured| now - measured);
    // More would be a mistake somewhere, and moves the position too far.
    if (0.0..=600.0).contains(&seconds) {
        Duration::from_secs_f64(seconds)
    } else {
        Duration::ZERO
    }
}
