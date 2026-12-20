use std::fs::OpenOptions;
use std::io::Write;
use std::time::Duration;

pub fn append_log(
    log_file_path: &str,
    url_path: &str,
    data_bytes: u64,
    duration_from_epoch: &Duration,
) {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .append(true)
        .open(log_file_path);
    if file.is_err() {
        return;
    }

    let mut file = file.unwrap();

    const JTC_OFFSET: u64 = 9 * 60 * 60; // UTC と JTC の時差は9時間
    let duration_second = duration_from_epoch.as_secs() + JTC_OFFSET;
    let sec = duration_second % 60;
    let duration_second = duration_second - sec;
    let min = (duration_second % 3600) / 60;
    let duration_second = duration_second - min * 60;
    let hour = (duration_second % 86400) / 3600;
    let duration_second = duration_second - hour * 3600;
    let mut duration_days = duration_second / 86400;
    let mut year = 1970;
    let mut month = 1;
    let mut day = 1;
    loop {
        let is_leap_year = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
        let days_in_year = if is_leap_year { 366 } else { 365 };

        if duration_days >= days_in_year {
            year += 1;
            duration_days -= days_in_year;
            continue;
        }

        const DAYS_IN_MONTH: [u64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

        for (i, day_in_month) in DAYS_IN_MONTH.iter().enumerate() {
            let leap_year_offset = if i == 1 && is_leap_year { 1 } else { 0 };
            if duration_days >= *day_in_month + leap_year_offset {
                month += 1;
                duration_days -= day_in_month;
                continue;
            }

            day += duration_days;
            break;
        }

        break;
    }

    let line = format!(
        "{}/{:0>2}/{:0>2}/{:0>2}:{:0>2}:{:0>2},{},{}\n",
        year, month, day, hour, min, sec, url_path, data_bytes
    );
    file.write_all(line.as_bytes()).unwrap();
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs;

    #[test]
    fn append_log_test() {
        const LOG_FILE_PATH: &str = "./test/traffic_log.txt";

        if fs::exists(LOG_FILE_PATH).unwrap() {
            fs::remove_file(LOG_FILE_PATH).unwrap();
        }

        append_log(LOG_FILE_PATH, "/test/url1", 100, &Duration::new(0, 0));
        append_log(LOG_FILE_PATH, "/test/url2", 1, &Duration::new(1, 0));
        append_log(
            LOG_FILE_PATH,
            "/test/url3",
            1,
            &Duration::new(1797739616, 0), // 2026/12/20 13:06:56
        );
        append_log(
            LOG_FILE_PATH,
            "/test/url4",
            1,
            &Duration::new(1582902000, 0), // 2020/02/29 00:00:00
        );

        let log_content = fs::read_to_string(LOG_FILE_PATH).unwrap();
        for (i, line) in log_content.lines().enumerate() {
            if i == 0 {
                assert_eq!("1970/01/01/09:00:00,/test/url1,100", line);
            } else if i == 1 {
                assert_eq!("1970/01/01/09:00:01,/test/url2,1", line);
            } else if i == 2 {
                assert_eq!("2026/12/20/13:06:56,/test/url3,1", line);
            } else {
                assert_eq!("2020/02/29/00:00:00,/test/url4,1", line);
            }
        }
    }
}
