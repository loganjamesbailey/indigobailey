//! Civil year from a Unix timestamp. Howard Hinnant's `civil_from_days`.

/// Year in the proleptic Gregorian calendar for a UTC Unix timestamp.
pub fn year_from_unix_seconds(seconds: i64) -> Option<i32> {
    let days = seconds.div_euclid(86_400);
    let z = days.checked_add(719_468)?;
    let era = if z >= 0 {
        z / 146_097
    } else {
        z.checked_sub(146_096)? / 146_097
    };
    let doe = z.checked_sub(era.checked_mul(146_097)?)?;
    if !(0..146_097).contains(&doe) {
        return None;
    }
    let doe = u64::try_from(doe).ok()?;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = i64::try_from(yoe)
        .ok()?
        .checked_add(era.checked_mul(400)?)?;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y.checked_add(1)? } else { y };
    i32::try_from(year).ok()
}

#[cfg(test)]
mod tests {
    use super::year_from_unix_seconds;

    #[test]
    fn known_utc_years() {
        let cases = [
            (0, 1970),
            (-1, 1969),
            (-86_400, 1969),
            (946_684_800, 2000),
            (951_782_400, 2000),
            (1_000_000_000, 2001),
            (1_672_531_200, 2023),
            (1_700_000_000, 2023),
            (1_796_601_600, 2026),
            (-62_135_596_800, 1),
        ];
        for (seconds, year) in cases {
            assert_eq!(year_from_unix_seconds(seconds), Some(year), "{seconds}");
        }
    }
}
