# SigmaOS-SigmaOS-cal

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
