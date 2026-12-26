# Platform Spec Changes

## ADDED Requirements

### Requirement: Commercial Use of User Works

Licenses for third-party software libraries and other components that Lumenark
bundles or automatically downloads SHALL allow users to create, edit, export,
and commercially use their own works, including selling photographs and other
images produced with Lumenark. This applies to Rust crates, native libraries,
AI model weights, fonts, and data assets. These licenses SHALL NOT prohibit or
restrict commercial use of the resulting works.

This requirement concerns commercial use of user output. It does not itself
require permission to sell or redistribute Lumenark or the third-party
component; software distribution rights are governed separately by the existing
project policy.

#### Scenario: Commercial-output license review
- **WHEN** a third-party library or bundled component is considered for inclusion
- **THEN** its license review SHALL confirm that resulting works may be used and
  sold commercially
- **THEN** its license and commercial-output permission SHALL be documented in
  `docs/dependencies.md`
- **THEN** the existing software distribution requirements SHALL be satisfied
  separately

#### Scenario: Commercial output is restricted or unclear
- **WHEN** a component's license prohibits or restricts commercial use of works
  produced with it, or commercial-output permission cannot be confirmed
- **THEN** the component SHALL NOT be bundled or automatically downloaded by
  Lumenark
- **THEN** an alternative that permits commercial use of the resulting works
  SHALL be sought

#### Scenario: Software redistribution is reviewed
- **WHEN** a license is reviewed for permission to sell or redistribute Lumenark
  or the component itself
- **THEN** that permission SHALL be evaluated under the existing software
  distribution policy
- **THEN** it SHALL NOT replace the commercial-output review
