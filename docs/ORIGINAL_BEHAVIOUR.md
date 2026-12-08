# Behaviour recovered from Remasoft 3.0

Sources: the Remasoft 3.0 manual, the program's strings and forms, AGICO's example files, files written by the
program in a VM, and (for Rema6) the REMA6W and JR-6 manuals.

## Verified

| Item | How it was checked |
|---|---|
| `.rs3` layout and number text | read -> write gives byte-identical files for all 8 AGICO examples |
| JR6 -> specimen file (Make specimen files) | same records as Remasoft's own `.rs3`; 117 of 120 intensities identical to the last digit, 3 differ by one unit in the 7th digit |
| Intensity | float32 of sqrt of the squares of the float32 mantissas times 10^exponent |
| Geographic rotation | `R = Rz((6-P3) 30) Rz(az) Ry(g) Rz((P1-6) 30)`, g = dip (P2 = 0) or 90 - dip (P2 = 90); within 0.094° of the stored GEO columns of all examples |
| P4 | 0 = dip direction / dip, 90 = strike (right-hand rule) / dip |
| PCA (free) | Kirschvink fit centred on the mean, oriented from the last to the first point; MAD = atan(sqrt((e2+e3)/e1)); matches the example component 184.0 / -21.3 / 2.1 |
| Fisher statistics | k = (N-1)/(N-R), a95 with p = 0.05 as in the manual |
| VGP | the manual's worked example (within its rounding) |
| Rema6 direction schemes | REMA6W manual Figure 13 (U, A, B, C, D, P modes) and P-mode JR6 files (labels U1..U18 without U2, U4, U6; remanences follow their field directions) |
| Repeated directions | the last measurement is used |

## Assumed, still to check against the original

* Intensity of a saved PCA component (Remasoft writes 6.59 for the example; ARM Studio writes the length of the
  fitted segment).
* Tilt and full (fold axis) corrections: standard untilting about the strike; the full correction removes the fold
  plunge first.
* Great circles: pole sign (lower hemisphere), MAD definition, intensity weighting when "Normalized" is off.
* Great-circle intersection MAD in Group statistics.
* GED -> specimen mapping (plane 1 as bedding, lineation 1 as fold axis).
* Layouts of `.rsf`, the VGP list, MPS, SpheriStat and ASCII exports; susceptibility import table.
* Step units for AF versus thermal when the `.rs3` does not say; ASD definition; demagnetization parameters
  M(50%), M(10%), Mx(0%).
* How Rema6 itself computes the AMR tensor written to `.are` (ARM Studio's least squares equals the `(M1 - M2) / 2`
  compensation for antipodal pairs).

## Not in Remasoft

The Anisotropy page, PNG export instead of WMF and printing, the dark theme, folder guards for measured data.
