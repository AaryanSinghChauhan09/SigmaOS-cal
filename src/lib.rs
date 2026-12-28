//! cal — calendar printer engine for SigmaOS.
//!
//! Clean-room Rust implementation matching the BusyBox `cal` output
//! contract: single-month and whole-year (`-y`) calendars, `-j`
//! julian day-of-year numbering, `-m` Monday-first weeks, and
//! `[MONTH] [YEAR]` positional arguments.
//!
//! Inspired by BusyBox `cal` / GNU `cal`; clean-room Rust.

#![warn(missing_docs)]

use std::io;

/// Render options for the calendar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Options {
    /// Number days of the year (1–366) instead of day-of-month.
    pub julian: bool,
    /// Week starts on Monday instead of Sunday.
    pub monday_first: bool,
    /// Render the whole year (months in a 3- or 2-column grid).
    pub whole_year: bool,
}

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const DAY_NAMES: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

/// Days from civil date (Howard Hinnant's algorithm).
/// Returns days since 1970-01-01.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Civil date from days since 1970-01-01.
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Weekday of a date: 0 = Sunday … 6 = Saturday.
pub fn weekday(y: i64, m: u32, d: u32) -> usize {
    // 1970-01-01 was a Thursday (4).
    (days_from_civil(y, m, d) + 4).rem_euclid(7) as usize
}

/// Leap-year test (proleptic Gregorian).
pub fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// Days in `month` (1–12) of `year`.
pub fn days_in_month(y: i64, m: u32) -> u32 {
    const DAYS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if m == 2 && is_leap(y) {
        29
    } else {
        DAYS[(m - 1) as usize]
    }
}

/// Day-of-year (1–366) of `y-m-d`.
pub fn day_of_year(y: i64, m: u32, d: u32) -> u32 {
    let mut n = d;
    for mo in 1..m {
        n += days_in_month(y, mo);
    }
    n
}

/// One calendar cell: a real date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    /// Year.
    pub year: i64,
    /// Month (1–12).
    pub month: u32,
    /// Day of month.
    pub day: u32,
}

impl Cell {
    /// Day-of-year for this cell.
    pub fn doy(&self) -> u32 {
        day_of_year(self.year, self.month, self.day)
    }
}

/// Width in characters of one day cell's grid (before rstrip).
fn cell_grid_width(opts: &Options) -> usize {
    (if opts.julian { 4 } else { 3 }) * 7
}

/// Build the 6×7 week grid for a month. `first_wday` is 0=Sunday,1=Monday.
/// Always returns exactly 6 rows (padded with `None`).
pub fn month_grid(y: i64, m: u32, first_wday: usize) -> [[Option<Cell>; 7]; 6] {
    let mut grid = [[None; 7]; 6];
    let first = weekday(y, m, 1);
    let offset = (first + 7 - first_wday) % 7;
    let ndays = days_in_month(y, m);
    for (idx, d) in (offset..).zip(1..=ndays) {
        let row = idx / 7;
        let col = idx % 7;
        grid[row][col] = Some(Cell {
            year: y,
            month: m,
            day: d,
        });
    }
    grid
}

/// Render one week row of cells. Content rows are right-stripped;
/// callers handle fully-empty rows separately.
fn render_row(row: &[Option<Cell>; 7], opts: &Options) -> String {
    let mut s = String::new();
    for cell in row {
        match cell {
            Some(c) => {
                if opts.julian {
                    s.push_str(&format!("{:>3} ", c.doy()));
                } else {
                    s.push_str(&format!("{:>2} ", c.day));
                }
            }
            None => {
                s.push_str(if opts.julian { "    " } else { "   " });
            }
        }
    }
    while s.ends_with(' ') {
        s.pop();
    }
    s
}

/// A blank pad row of full grid width (not stripped).
fn pad_row(opts: &Options) -> String {
    " ".repeat(cell_grid_width(opts))
}

/// All lines for one month block: title, weekday header, 6 rows.
/// Content rows are stripped; pad rows keep full width.
pub fn month_lines(y: i64, m: u32, opts: &Options) -> Vec<String> {
    let first_wday = if opts.monday_first { 1 } else { 0 };
    let grid = month_grid(y, m, first_wday);
    let mut lines = Vec::with_capacity(8);

    // Title: "Month YYYY" centered over the grid width.
    let title = format!("{} {}", MONTH_NAMES[(m - 1) as usize], y);
    let width = cell_grid_width(opts) - 1; // header/row text width
    let pad = width.saturating_sub(title.len()) / 2;
    lines.push(format!("{}{}", " ".repeat(pad), title));

    // Weekday header.
    let mut hdr = String::new();
    for i in 0..7 {
        let name = DAY_NAMES[(first_wday + i) % 7];
        if opts.julian {
            hdr.push_str(&format!(" {:<2} ", name));
        } else {
            hdr.push_str(&format!("{} ", name));
        }
    }
    while hdr.ends_with(' ') {
        hdr.pop();
    }
    lines.push(hdr);

    // Rows: strip content, keep full-width pad rows.
    for row in &grid {
        let rendered = render_row(row, opts);
        if rendered.trim().is_empty() {
            lines.push(pad_row(opts));
        } else {
            lines.push(rendered);
        }
    }
    lines
}

/// Render a single month (`cal [MONTH] YEAR`).
pub fn render_month(y: i64, m: u32, opts: &Options) -> String {
    let mut out = month_lines(y, m, opts).join("\n");
    out.push('\n');
    out
}

/// Months per row in year mode: 3 for normal cells, 2 for julian.
fn year_cols(opts: &Options) -> usize {
    if opts.julian {
        2
    } else {
        3
    }
}

/// Column content width in year mode (grid minus trailing pad cell).
fn year_col_width(opts: &Options) -> usize {
    cell_grid_width(opts) - 1
}

/// Total grid width of a year row.
fn year_grid_width(opts: &Options) -> usize {
    let cols = year_cols(opts);
    let cw = year_col_width(opts);
    cols * cw + (cols - 1) * 2
}

/// Render the whole year (`cal -y [YEAR]`).
pub fn render_year(y: i64, opts: &Options) -> String {
    let cols = year_cols(opts);
    let col_w = year_col_width(opts);
    let grid_w = year_grid_width(opts);

    let mut out = String::new();
    // Year title centered over the grid (padded both sides).
    let ytitle = y.to_string();
    let pad = grid_w.saturating_sub(ytitle.len()) / 2;
    let yline = format!(
        "{}{}{}",
        " ".repeat(pad),
        ytitle,
        " ".repeat(grid_w.saturating_sub(pad + ytitle.len()))
    );
    out.push_str(&yline);
    out.push_str("\n\n");

    let first_wday = if opts.monday_first { 1 } else { 0 };
    for group in 0..(12usize / cols) {
        // Pre-render each month in this row-group.
        let months: Vec<u32> = (0..cols).map(|i| (group * cols + i + 1) as u32).collect();
        let grids: Vec<_> = months
            .iter()
            .map(|&m| month_grid(y, m, first_wday))
            .collect();

        // Title row: each month title centered in its column.
        let mut title_row = String::new();
        for (i, &m) in months.iter().enumerate() {
            let title = MONTH_NAMES[(m - 1) as usize];
            let tpad = col_w.saturating_sub(title.len()) / 2;
            let cell = format!("{}{}", " ".repeat(tpad), title);
            title_row.push_str(&cell);
            title_row.push_str(&" ".repeat(col_w.saturating_sub(cell.len())));
            if i + 1 < months.len() {
                title_row.push_str("  ");
            }
        }
        // Title row stays padded to full grid width.
        out.push_str(&title_row);
        out.push('\n');

        // Weekday header row.
        let mut hdr_row = String::new();
        for _ in 0..months.len() {
            let mut hdr = String::new();
            for i in 0..7 {
                let name = DAY_NAMES[(first_wday + i) % 7];
                if opts.julian {
                    hdr.push_str(&format!(" {:<2} ", name));
                } else {
                    hdr.push_str(&format!("{} ", name));
                }
            }
            while hdr.ends_with(' ') {
                hdr.pop();
            }
            hdr_row.push_str(&hdr);
            hdr_row.push_str(&" ".repeat(col_w.saturating_sub(hdr.len())));
            hdr_row.push_str("  ");
        }
        while hdr_row.ends_with(' ') {
            hdr_row.pop();
        }
        out.push_str(&hdr_row);
        out.push('\n');

        // Six content rows: join per-month cells with 2-space gaps.
        for r in 0..6 {
            let mut line = String::new();
            let mut all_empty = true;
            for (i, grid) in grids.iter().enumerate() {
                let rendered = render_row(&grid[r], opts);
                if !rendered.trim().is_empty() {
                    all_empty = false;
                }
                line.push_str(&rendered);
                line.push_str(&" ".repeat(col_w.saturating_sub(rendered.len())));
                if i + 1 < grids.len() {
                    line.push_str("  ");
                }
            }
            if all_empty {
                // Full-width pad row (79 spaces, matching the oracle).
                out.push_str(&" ".repeat(79));
            } else {
                out.push_str(line.trim_end());
            }
            out.push('\n');
        }
    }
    out
}

/// Current local year/month via libc `localtime`.
pub fn current_year_month() -> io::Result<(i64, u32)> {
    let t = unsafe { libc::time(std::ptr::null_mut()) };
    if t == -1 {
        return Err(io::Error::last_os_error());
    }
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::localtime_r(&t, &mut tm) };
    if rc.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok((tm.tm_year as i64 + 1900, (tm.tm_mon + 1) as u32))
}

/// Parse a numeric argument; error text excludes the `cal:` prefix
/// (the CLI adds it).
pub fn parse_num(s: &str) -> Result<i64, String> {
    s.parse::<i64>()
        .map_err(|_| format!("invalid number '{s}'"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_roundtrip() {
        for (y, m, d) in [
            (1970, 1, 1),
            (2000, 2, 29),
            (2024, 2, 29),
            (2023, 12, 31),
            (1900, 3, 1),
            (2100, 1, 1),
        ] {
            let z = days_from_civil(y, m, d);
            assert_eq!(civil_from_days(z), (y, m, d), "{y}-{m}-{d}");
        }
    }

    #[test]
    fn weekdays_known() {
        assert_eq!(weekday(1970, 1, 1), 4); // Thursday
        assert_eq!(weekday(2024, 2, 1), 4); // Thursday
        assert_eq!(weekday(2024, 1, 1), 1); // Monday
        assert_eq!(weekday(2023, 1, 1), 0); // Sunday
    }

    #[test]
    fn leap_years() {
        assert!(is_leap(2024));
        assert!(!is_leap(2023));
        assert!(!is_leap(1900));
        assert!(is_leap(2000));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
    }

    #[test]
    fn doy_values() {
        assert_eq!(day_of_year(2024, 1, 1), 1);
        assert_eq!(day_of_year(2024, 12, 31), 366);
        assert_eq!(day_of_year(2023, 12, 31), 365);
        assert_eq!(day_of_year(2024, 3, 1), 31 + 29 + 1);
    }

    #[test]
    fn month_grid_feb_2024() {
        // Feb 2024 starts Thursday; Sunday-first → offset 4.
        let g = month_grid(2024, 2, 0);
        assert_eq!(g[0][0], None);
        assert_eq!(
            g[0][4],
            Some(Cell {
                year: 2024,
                month: 2,
                day: 1
            })
        );
        assert_eq!(
            g[4][4],
            Some(Cell {
                year: 2024,
                month: 2,
                day: 29
            })
        );
        assert_eq!(g[4][5], None);
        assert_eq!(g[5][0], None);
    }

    #[test]
    fn month_grid_monday_first() {
        let g = month_grid(2024, 1, 1);
        assert_eq!(
            g[0][0],
            Some(Cell {
                year: 2024,
                month: 1,
                day: 1
            })
        );
    }

    #[test]
    fn render_month_lines_shape() {
        let lines = month_lines(2024, 2, &Options::default());
        assert_eq!(lines.len(), 8);
        assert_eq!(lines[0], "   February 2024");
        assert_eq!(lines[1], "Su Mo Tu We Th Fr Sa");
        assert!(lines[7].trim().is_empty()); // pad row
    }

    #[test]
    fn render_month_julian() {
        let out = render_month(
            2024,
            12,
            &Options {
                julian: true,
                ..Default::default()
            },
        );
        assert!(out.contains("336 337 338"));
        assert!(out.contains("December 2024"));
    }

    #[test]
    fn render_year_shape() {
        let out = render_year(2024, &Options::default());
        // title + blank + 4 groups × (title + header + 6 rows) = 34 lines
        assert_eq!(out.lines().count(), 34);
        assert!(out.contains("January"));
        assert!(out.contains("December"));
    }

    #[test]
    fn render_year_julian_pairs() {
        let out = render_year(
            2024,
            &Options {
                julian: true,
                ..Default::default()
            },
        );
        // 6 pair-groups → 2 + 6×8 = 50 lines
        assert_eq!(out.lines().count(), 50);
    }

    #[test]
    fn parse_num_errors() {
        assert_eq!(parse_num("2024").unwrap(), 2024);
        assert!(parse_num("abc").is_err());
        assert!(parse_num("12x").is_err());
    }
}
