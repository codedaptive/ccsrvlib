//! When a process started, as the OS reports it.

/// The OS start time of `pid`, None when it cannot be read (no such process, no permission), as the fork's
/// `processStartTime`: on Linux `linux:<boot id>:<start ticks>` from `/proc`, on other unix the `ps` start time
/// in UTC to the second (`YYYY-MM-DDTHH:MM:SSZ`), None off unix. Two readings of one process agree; a pid reused
/// by a process started at another moment does not. Used to tell a lock's writer from a later process with its
/// pid.
pub fn process_start_time(pid: u32) -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let fields: Vec<&str> = stat.rsplit_once(')')?.1.split_whitespace().collect();
        let ticks = fields.get(19)?;
        let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
        Some(format!("linux:{}:{ticks}", boot.trim()))
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        let out = std::process::Command::new("ps")
            .args(["-o", "lstart=", "-p", &pid.to_string()])
            .env("TZ", "UTC")
            .env("LC_ALL", "C")
            .output()
            .ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        let parts: Vec<&str> = text.split_whitespace().collect();
        let [_, month, day, time, year] = parts.as_slice() else {
            return None;
        };
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let month = MONTHS.iter().position(|m| m == month)? + 1;
        let day: u32 = day.parse().ok()?;
        Some(format!("{year}-{month:02}-{day:02}T{time}Z"))
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        None
    }
}
