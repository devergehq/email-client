//! List-row times as the inbox design frame shows them: "9:41" today,
//! "Yesterday", a weekday within the week, then "12 Dec" (or "12 Dec 2025"
//! in another year).

const DAY_MS: i64 = 86_400_000;

fn local_days(ms: i64, tz_min: i32) -> (i64, i64) {
    let local = ms + tz_min as i64 * 60_000;
    (local.div_euclid(DAY_MS), local.rem_euclid(DAY_MS))
}

/// (year, month 1-12, day) for days since 1970-01-01 (Howard Hinnant's algorithm).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const WEEKDAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];

/// The time shown at the right of a list row.
pub fn list_time(ms: i64, now_ms: i64, tz_min: i32) -> String {
    let (day, in_day) = local_days(ms, tz_min);
    let (today, _) = local_days(now_ms, tz_min);
    match today - day {
        0 => {
            let mins = in_day / 60_000;
            let h = (mins / 60) % 12;
            format!("{}:{:02}", if h == 0 { 12 } else { h }, mins % 60)
        }
        1 => "Yesterday".into(),
        2..=6 => WEEKDAYS[day.rem_euclid(7) as usize].into(),
        _ => {
            let (y, m, d) = civil(day);
            let (ty, _, _) = civil(today);
            if y == ty { format!("{d} {}", MONTHS[m as usize - 1]) } else { format!("{d} {} {y}", MONTHS[m as usize - 1]) }
        }
    }
}

/// The time on the reader's "to … · 9:41 am" line: the clock time with
/// am/pm today, else the list's day label before it ("Yesterday, 4:10 pm").
pub fn reader_time(ms: i64, now_ms: i64, tz_min: i32) -> String {
    let (day, in_day) = local_days(ms, tz_min);
    let (today, _) = local_days(now_ms, tz_min);
    let mins = in_day / 60_000;
    let h = mins / 60;
    let clock = format!("{}:{:02} {}", if h % 12 == 0 { 12 } else { h % 12 }, mins % 60, if h < 12 { "am" } else { "pm" });
    if day == today {
        clock
    } else {
        format!("{}, {clock}", list_time(ms, now_ms, tz_min))
    }
}

/// A collapsed message's time in the thread view: "9:41 am" today, else
/// the list's day label and the clock ("Mon 2:10 pm", the thread-reading frame).
pub fn card_time(ms: i64, now_ms: i64, tz_min: i32) -> String {
    let full = reader_time(ms, now_ms, tz_min);
    full.replacen(", ", " ", 1)
}

#[cfg(test)]
mod tests {
    #[test]
    fn iso_date_is_the_civil_date_in_the_offset() {
        assert_eq!(super::iso_date(0, 0), "1970-01-01");
        assert_eq!(super::iso_date(1_800_000_000_000, 0), "2027-01-15");
        assert_eq!(super::iso_date(1_766_000_000_000, 600), "2025-12-18");
        assert_eq!(super::iso_date(951_782_400_000, 0), "2000-02-29");
    }

    use super::*;
    // 2026-12-11 09:41 at UTC+11 is 2026-12-10 22:41 UTC.
    const NOW: i64 = 1_796_942_460_000;
    const AEDT: i32 = 660;

    #[test]
    fn reader_time_today_and_earlier() {
        assert_eq!(reader_time(NOW, NOW, AEDT), "9:41 am");
        assert_eq!(reader_time(NOW + 4 * 3_600_000, NOW, AEDT), "1:41 pm");
        assert_eq!(reader_time(NOW - 10 * 3_600_000, NOW, AEDT), "Yesterday, 11:41 pm");
    }

    #[test]
    fn card_time_weekday_and_clock() {
        assert_eq!(card_time(NOW, NOW, AEDT), "9:41 am");
        assert_eq!(card_time(NOW - 5491 * 60_000, NOW, AEDT), "Mon 2:10 pm");
        assert_eq!(card_time(NOW - 4356 * 60_000, NOW, AEDT), "Tue 9:05 am");
    }

    #[test]
    fn today_yesterday_weekday_date() {
        assert_eq!(list_time(NOW, NOW, AEDT), "9:41");
        assert_eq!(list_time(NOW - 29 * 60_000, NOW, AEDT), "9:12");
        assert_eq!(list_time(NOW - 5 * 3_600_000, NOW, AEDT), "4:41");
        assert_eq!(list_time(NOW - 10 * 3_600_000, NOW, AEDT), "Yesterday", "23:41 the day before");
        assert_eq!(list_time(NOW - 8 * 3_600_000, NOW, AEDT - 60), "12:41", "an hour west, just after midnight: still today");
        assert_eq!(list_time(NOW - DAY_MS, NOW, AEDT), "Yesterday");
        assert_eq!(list_time(NOW - 3 * DAY_MS, NOW, AEDT), "Tue");
        assert_eq!(list_time(NOW - 30 * DAY_MS, NOW, AEDT), "11 Nov");
        assert_eq!(list_time(NOW - 400 * DAY_MS, NOW, AEDT), "6 Nov 2025");
        assert_eq!(list_time(NOW - 9 * 3_600_000 - 41 * 60_000 + 30 * 60_000, NOW, AEDT), "12:30", "after midnight shows 12, not 0");
    }
}

/// `YYYY-MM-DD` for a Unix-ms instant in the given offset (Settings rows' dates).
pub fn iso_date(ms: i64, tz_min: i32) -> String {
    let days = (ms + tz_min as i64 * 60_000).div_euclid(86_400_000);
    // Howard Hinnant's civil-from-days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}
