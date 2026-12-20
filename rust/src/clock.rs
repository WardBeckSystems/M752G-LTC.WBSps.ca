// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The clocks of the computer: the offset of the local zone and the NTP (Network Time Protocol) state, read on a side
//! thread.
//!
//! Why a separate file: the reads of the system clocks are one job, apart from the API (Application Programming
//! Interface, lib.rs) and the writer
//! (writer.rs). lib.rs calls `local_offset` (in `clocks`) and starts `watch_clocks` (in `start`).

use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::clocks;

/// Gives the offset of the local zone now, in seconds east of UTC (Coordinated Universal Time) (daylight saving included).
///
/// Why: the COMPUTER generators show the local wall time. Unix and Windows only; another operating system gives 0.
pub(crate) fn local_offset() -> i64 {
    #[cfg(unix)]
    // SAFETY: localtime_r writes only into `tm`.
    unsafe {
        let now_seconds = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now_seconds, &mut tm).is_null() {
            return 0;
        }
        #[allow(clippy::unnecessary_cast)] // c_long is i32 on some targets.
        return tm.tm_gmtoff as i64;
    }
    #[cfg(windows)]
    // SAFETY: gmtime_s / mktime read `now_seconds` and write only into `tm`.
    unsafe {
        let now_seconds = libc::time(std::ptr::null_mut());
        // Read the UTC fields back as local time. The difference is the offset of the zone (mktime adds daylight saving).
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::gmtime_s(&mut tm, &now_seconds) == 0 {
            tm.tm_isdst = -1;
            let back = _mktime64(&mut tm);
            if back != -1 {
                return (now_seconds - back) as i64;
            }
        }
    }
    #[allow(unreachable_code)]
    0
}

/// Tells if NTP disciplines the system clock (timedatectl NTPSynchronized).
///
/// Why: the lamp of each generator shows that its UTC is true. Without timedatectl, it gives false.
fn ntp_synchronized() -> bool {
    std::process::Command::new("timedatectl")
        .args(["show", "-p", "NTPSynchronized", "--value"])
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim() == "yes")
        .unwrap_or(false)
}

/// Runs the side thread: it reads the zone offset each second, and the NTP state and /dev/pps0 each 10 seconds.
///
/// Why: the writing loop must not block on input or output. This thread gives it the values through atomics.
pub(crate) fn watch_clocks() {
    let shared = clocks();
    let mut second_count = 0u64;
    loop {
        shared.local.store(local_offset(), Ordering::Relaxed);
        if second_count.is_multiple_of(10) {
            shared.ntp.store(ntp_synchronized(), Ordering::Relaxed);
            shared.pps.store(std::path::Path::new("/dev/pps0").exists(), Ordering::Relaxed);
        }
        second_count += 1;
        std::thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(windows)]
extern "C" {
    /// The mktime of the C runtime. UCRT and MSVCRT export it with this name; `mktime` is an inline in a header.
    /// Why: `local_offset` needs it on Windows.
    fn _mktime64(tm: *mut libc::tm) -> libc::time_t;
}
