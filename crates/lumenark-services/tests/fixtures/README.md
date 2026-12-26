# Test fixture provenance

The files in this directory are original synthetic test data created for Lumenark and are
licensed under **Apache License 2.0**, like the project; see the repository root `LICENSE` file.
They may be used, modified, and redistributed with the test suite, including in commercial use.
No Adobe preset, profile, sidecar, third-party photograph, personal data, or other copyrighted
document is included. Fixed UUIDs and values are synthetic, and expected results are calculated
independently in the tests.

## `lightroom-global.xmp`

A hand-written Process-2012-shaped document used to test the versioned global mapping,
compatibility reports, and preservation of unsupported and foreign XML. It is **not** represented
as real Lightroom or Camera Raw output. Property names and namespace URIs are based on public XMP
documentation and the project's existing interoperability tests.

The synthetic fixture must not be used as evidence of pixel-identical rendering or coverage of
geometry, local masks, curves, color grading, or darktable history.

## `custom-metadata.xmp`

A fixture for custom-metadata interchange tests. Its `foreign:` XML namespace and `future-type`
field are deliberately unsupported test data. They verify per-field compatibility reports and
preservation; they are not claimed to be real Lightroom, Camera Raw, or darktable documents.

Real, properly licensed application fixtures and hand testing with current Lightroom/Camera Raw
versions remain separate validation gates before broad compatibility claims. Real third-party
develop-setting fixtures also need separate provenance and license review before they are added.
