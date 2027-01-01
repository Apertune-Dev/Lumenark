# Proposal: Tested Cameras

## Why
Whether their camera works is the first thing that somebody who tries Lumenark finds out. So far, only RAW photos of a Sony
A7 V and four photos of Canon and Nikon were tested. The test for real RAW files is off unless somebody has a folder with
them, and it does not look at colors.

There is also no definition of what a beta version needs.

## What Changes
- A check that can be repeated: it downloads public RAW photos of 50 to 100 cameras, with all RAW formats of the spec, and
  compares each one with the finished picture that the camera stored in the file
- Mistakes in the code of Lumenark that it finds are fixed. Those of the RAW library are listed
- A list of the tested cameras for users, in `docs/cameras.md`
- The roadmap says what a beta version needs

## Not Included
- Photos in the repository. Only their addresses, checksums, and licenses are
- Running the check in CI, because it downloads gigabytes
