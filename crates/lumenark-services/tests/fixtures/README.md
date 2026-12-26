# Test fixtures

The files in this directory are original synthetic test data created for
Lumenark and are licensed under Apache-2.0, like the project. No Adobe preset,
profile, sidecar, or other copyrighted document is included.

`lightroom-global.xmp` is a hand-written Process-2012-shaped document used to
test the versioned global mapping, compatibility reports, and preservation of
unsupported and foreign XML. It is **not** represented as a real Lightroom or
Camera Raw output file. Property names and namespace URIs are based on public
XMP documentation and the project's existing interoperability tests; expected
adjustment values are calculated independently in the tests.

Real, properly licensed application fixtures and hand testing with current
Lightroom/Camera Raw versions remain a separate validation gate before broad
compatibility claims. The synthetic fixture must not be used as evidence of
pixel-identical rendering or coverage of geometry, local masks, curves, color
grading, or darktable history.
