#[cfg(windows)]
pub fn offset() -> i64 {
    use windows_sys::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    const SUMMER: u32 = 2;
    // SAFETY: the structure is only numbers, and the call writes into it and nowhere else
    let (season, zone) = unsafe {
        let mut zone: TIME_ZONE_INFORMATION = std::mem::zeroed();
        (GetTimeZoneInformation(&mut zone), zone)
    };
    let more = if season == SUMMER { zone.DaylightBias } else { zone.StandardBias };
    -60 * i64::from(zone.Bias + more)
}

#[cfg(unix)]
pub fn offset() -> i64 {
    let now = crate::files::now() as libc::time_t;
    // SAFETY: the structure is filled by the call before it is read
    unsafe {
        let mut told: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut told).is_null() { 0 } else { told.tm_gmtoff as i64 }
    }
}

pub fn days_between(then: u64, now: u64, offset: i64) -> u64 {
    let day = |t: u64| (t as i64 + offset).div_euclid(86400);
    (day(now) - day(then)).max(0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yesterday_begins_at_midnight_and_not_after_24_hours() {
        let (late, early) = (1_798_840_800, 1_798_873_200);
        assert_eq!(days_between(late, early, 3600), 1);
        assert_eq!(days_between(early, early + 3600, 3600), 0);
        assert_eq!(days_between(early, late, 3600), 0);
        assert!((-14 * 3600..=14 * 3600).contains(&offset()));
    }
}
