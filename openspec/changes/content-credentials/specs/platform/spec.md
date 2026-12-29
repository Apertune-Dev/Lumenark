# Delta: Platform

## ADDED Requirements

### Requirement: Certificate for Signing

Users SHALL be able to choose an own certificate for signing exports. Its key SHALL only be stored in the keychain of the operating
system. The key SHALL NOT be in settings, profiles, backups, logs, messages, or shared projects. The application SHALL NOT contain a
key for signing, and SHALL NOT create certificates.

#### Scenario: Choose a certificate
- **WHEN** a user chooses a certificate
- **THEN** the application SHALL show its name, issuer, and end
- **AND** it SHALL say whether checking tools that use the trust list will recognize the signer

#### Scenario: Unsuitable certificate
- **WHEN** a certificate has ended, does not fit its key, or uses a kind of key that is not supported
- **THEN** it SHALL be refused with the reason

#### Scenario: No keychain
- **WHEN** the system has no keychain
- **THEN** the key SHALL only be kept until the application is closed, and the application SHALL say so

### Requirement: Credentials Are Checked Offline

The application SHALL check Content Credentials without a connection. It SHALL NOT load anything from an address in a photo, and
SHALL NOT ask whether a certificate was revoked. Time stamps for signatures SHALL only be requested from a service that the
user entered.

#### Scenario: Photo with an address
- **WHEN** a photo names an address on the internet where its credentials are stored
- **THEN** the application SHALL NOT connect to it, and SHALL say that the credentials are stored elsewhere

#### Scenario: Signing without a service
- **WHEN** a user signs an export and entered no service for time stamps
- **THEN** no connection SHALL be made
- **AND** the settings SHALL say that such signatures can only be checked until the certificate ends
