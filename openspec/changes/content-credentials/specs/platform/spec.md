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

### Requirement: Update the List of Signers

The application SHALL contain a list of trusted signers. Users SHALL be able to turn on updates for it in the settings. This
SHALL be off by default. Updates SHALL only use an encrypted connection to the place where C2PA publishes the list, SHALL run in the
background, and SHALL NOT depend on which photos are shown. Requests SHALL NOT contain anything about photos or the user.

#### Scenario: Updates are off
- **WHEN** the user did not turn on updates
- **THEN** the application SHALL use the list of its release, and SHALL NOT connect for a newer one

#### Scenario: Turn on updates
- **WHEN** the user looks at the setting
- **THEN** it SHALL say where the list comes from, and that nothing about photos is sent
- **WHEN** the user turns it on
- **THEN** the application SHALL download a list that is older than a week, and SHALL show the date of the one that it uses

#### Scenario: Update now
- **WHEN** updates are on, and the user asks for one
- **THEN** the application SHALL download the list, and say if it worked

#### Scenario: Already newest
- **WHEN** the downloaded list is not newer than the one in use
- **THEN** the application SHALL say that the list in use is already the newest, and SHALL NOT replace it

#### Scenario: Signer was taken off
- **WHEN** a new list does not contain a signer that an earlier one had
- **THEN** photos of this signer SHALL be shown with an unknown signer

#### Scenario: Update fails
- **WHEN** there is no connection, or the new list is damaged or too large
- **THEN** the list that was used before SHALL stay
- **AND** the settings SHALL say what the problem is, and photos SHALL still be checked

#### Scenario: Newer release
- **WHEN** the list of the installed release is newer than the downloaded one
- **THEN** the list of the release SHALL be used

#### Scenario: Turn off updates
- **WHEN** the user turns updates off
- **THEN** the application SHALL use the list of its release again

#### Scenario: Settings profile
- **WHEN** a user loads a settings profile
- **THEN** it SHALL NOT turn on updates

### Requirement: Credentials Are Checked Offline

The application SHALL check Content Credentials without a connection, also if updates of the list of signers are on. It SHALL NOT load anything from an address in a photo, and
SHALL NOT ask whether a certificate was revoked. Time stamps for signatures SHALL only be requested from a service that the
user entered.

#### Scenario: Photo with an address
- **WHEN** a photo names an address on the internet where its credentials are stored
- **THEN** the application SHALL NOT connect to it, and SHALL say that the credentials are stored elsewhere

#### Scenario: Signing without a service
- **WHEN** a user signs an export and entered no service for time stamps
- **THEN** no connection SHALL be made
- **AND** the settings SHALL say that such signatures can only be checked until the certificate ends
