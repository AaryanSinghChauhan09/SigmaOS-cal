# STATUS — SigmaOS-SigmaOS-cal

## State

Implemented. Rust crate `sigmaos-cal` (lib `sigmaos_cal_lib`) +
`sigmaos-cal` CLI binary.

## What works

- `cal [MONTH] YEAR`, `cal YEAR` (year grid), `cal` (current month via
  `localtime_r`).
- `-j` julian day-of-year cells (4-wide), `-m` Monday-first,
  `-y` whole-year grid (3 cols normal / 2 cols julian).
- Proleptic-Gregorian date math (Hinnant days-from-civil), leap
  years, day-of-year.
- BusyBox-identical error text for invalid numbers / month range.

## Verification

- 21 tests green (11 lib + 10 CLI).
- **Differential oracle**: 320/320 byte-identical vs `busybox cal`
  across years 1999–2026, months {1,2,3,6,9,12}, flag sets
  {none, -j, -m, -j -m} for both single-month and year-grid output.
- clippy `-D warnings` clean; fmt clean.

## Known limits

- No GNU cal extras (`-A/-B` ranges, `-w` week numbers, `-v/-b`
  layouts, `-H` highlighting, `-d` date anchor, holiday colors).
- Weekday names are C-locale English abbreviations only.
- Year-grid all-empty pad row is the BusyBox 79-space quirk (not
  generalized to other busybox versions).
- No localization; month/day names fixed English.

## Next

- GitHub publication pending (repo-create rate limit).
