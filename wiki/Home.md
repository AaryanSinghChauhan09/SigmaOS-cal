# SigmaOS-cal

Calendar printer: month/year grids, julian numbering, Monday-first weeks; BusyBox cal byte-compatible

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-cal`, `cal`
- **Depends on:** none declared
- **Test evidence:** `21 tests green; 320/320 byte-identical vs busybox cal oracle`
- **Next milestone:** Published; ongoing maintenance

## Overview

A calendar printer for SigmaOS — clean-room Rust, byte-compatible
with BusyBox `cal` output.

## Usage

```sh
sigmaos-cal              # current month
sigmaos-cal 2 2024       # February 2024
sigmaos-cal 2024         # whole-year grid for 2024
sigmaos-cal -y           # whole-year grid, current year
sigmaos-cal -j 12 2024   # julian day-of-year numbering
sigmaos-cal -m 2 2024    # Monday-first weeks
```

Options: `-j` julian dates, `-m` Monday-first, `-y` whole year,
`-h/--help`, `-V/--version`.

## Compatibility

Output is byte-identical to BusyBox `cal` for single months and
year grids across all flag combinations (`-j`, `-m`, `-y`), verified
differentially over 10 years × 6 months × 4 flag sets (320 cases).

Known BusyBox-faithful quirks:

- One bare numeric argument renders the whole-year grid.
- Year grids pad each quarter/pair group to 6 rows; an all-empty row
  renders as 79 spaces.
- `-y -j` pairs months two-per-row (wider julian cells).

## Development

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## License

GPL-3.0-or-later. See `LICENSE`.

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-cal)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
