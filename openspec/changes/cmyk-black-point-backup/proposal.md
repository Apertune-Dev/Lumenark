# Proposal: CMYK, Black Point Compensation, and ICC Files in Backups

## Why

Three gaps were left after exports got own ICC profiles:

- Printing presses use CMYK. Their profiles were refused.
- No print is as dark as a screen. Without black point compensation, details in very dark shadows
  are lost.
- Backups only contained the paths of ICC files, so exports did not work on a new computer.

## What Changes

- Exports and soft proofs accept CMYK profiles. JPEG and TIFF files can contain CMYK.
- Exports and soft proofs have a switch for black point compensation, which is on at first.
- Soft proofs show the colors that were measured on paper, with its real black. The gamut warning
  does not depend on the intent anymore.
- Backups contain the ICC files that settings and presets use. Restoring adds the missing ones.

## Not Included

- Opening CMYK files with their profile
- Profiles with more inks than four
- Simulating the color of the paper
