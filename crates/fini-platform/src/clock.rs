//! The local clock's offset from UTC, for formatting list times.

/// Minutes east of UTC for the Mac's current time zone (0 elsewhere).
pub fn local_utc_offset_min() -> i32 {
    #[cfg(target_os = "macos")]
    {
        let tz = objc2_foundation::NSTimeZone::localTimeZone();
        (tz.secondsFromGMT() / 60) as i32
    }
    #[cfg(not(target_os = "macos"))]
    {
        0
    }
}
