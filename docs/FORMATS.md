# File formats

## `.jr6` / `.jra` (AGICO JR-6 / JR-5)

Fixed columns, CRLF: name 0..10, step 10..18, X 18..24, Y 24..30, Z 30..36 (mantissas), exponent 36..40 (vector =
(X, Y, Z) x 10^exp A/m), specimen azimuth 40..44 and dip 44..48, bedding 48..52 / 52..56, fold axis 56..60 /
60..64, P1..P4 at 64, 67, 70, 73 (3 columns each), precision 76..80. `.jra` lines end after the fold axis (the
default orientation parameters of the Settings are used).

Steps: `NRM`, `A<field>` (AF, mT), `T<temperature>` (°C); the letters are set in Settings. Anisotropy runs use the
Rema6 direction labels `U1..U18`, `P1..P15`, `A1..A12`, `B1..B6`, `C1..C6`, `D1..D3`.

## `.rs3` (Remasoft specimen file)

Text, CRLF, Windows-1250. Line 1: column header; line 2: name, site, latitude, longitude, height, rock, age,
formation, specimen dec/inc, bedding, fold axis, P1..P4, note in fixed columns (see `crates/arm-core/src/rs3.rs`).
Then a record header and one line per record: type (`N` NRM, `T` step, `C` component, `G` great circle), state, M,
Dspec Ispec, Dgeo Igeo, Dtilt Itilt, Dfull Ifull, precision / MAD, K, limits, note. Numbers are printed as VB6
`Single` values.

## `.ged` (geological data)

As written by AGICO's GED editor: a 62-column header line (count, site, latitude, longitude, rock / stratigraphy /
lithology / region, OP1..OP4) and one 62-column line per specimen (name, sampling direction, codes, two planes and
two lineations).

## `.rsf` (saved means; ARM Studio layout until checked)

Header line then `site state coord dec inc N R k a95 type`, space separated; `type` is `Mean` or `GC`.

## `.ams` (AGICO Safyr / Anisoft)

640-byte records: name at 0 (24 bytes, NUL padded), Km float32 at 180, in-phase tensor K11 K22 K33 K12 K23 K13 as
float32 at 212..236 in specimen coordinates.

## Settings

`settings.txt`, `key=value` lines: projection, Zijderveld orientation, symbols and units, default orientation
parameters, default site, theme, folders, window size.
