# Delta: Platform

## MODIFIED Requirements

### Requirement: Encrypted Connection

The application SHALL only connect to a Hub with HTTPS, except to one on the same computer. It SHALL accept
certificates that the operating system trusts, and certificates that the user has explicitly trusted for that
server (see "Trusted Certificate of a Hub"). It SHALL NOT follow redirects, and SHALL NOT accept a certificate
silently: a certificate that is trusted neither by the operating system nor by the user SHALL only be accepted
after the user has seen its details and explicitly trusted it.

#### Scenario: Unencrypted server in the network
- **WHEN** a user enters `http://192.168.1.10`
- **THEN** the application SHALL refuse it and explain that the Hub needs a certificate

#### Scenario: Hub on the same computer
- **WHEN** a user enters `http://localhost` with port 8080
- **THEN** the application SHALL connect

## ADDED Requirements

### Requirement: Trusted Certificate of a Hub

When the certificate of a Hub is trusted neither by the operating system nor by the user, the application SHALL
show the offered certificate before connecting: the server, the subject and the issuer, the validity period, and
the SHA-256 fingerprint. Nothing SHALL be sent to the server, including the key of this computer, before the user
decides. The user SHALL be able to trust the certificate or to decline.

Trusting SHALL save the SHA-256 fingerprint of the certificate for that server origin (scheme, host, and port) in
the settings, so that the certificate is accepted after a restart without asking again. Declining SHALL save
nothing, and the connection SHALL fail with the message that this computer does not trust the certificate.

A certificate that the operating system trusts SHALL NOT raise the question. If the server later presents a
different certificate that is trusted neither by the operating system nor saved, the application SHALL say that
the certificate has changed and SHALL ask again; trusting SHALL replace the saved fingerprint, and declining
SHALL keep the old one. Settings profiles SHALL NOT contain or change trusted certificates. A Hub on the same
computer over plain HTTP SHALL NOT raise the question. A frontend without a user interface, such as the MCP
server, SHALL use the operating system trust and the saved fingerprints, and SHALL NOT ask or save.

#### Scenario: Untrusted certificate when connecting
- **WHEN** a user connects to a Hub whose certificate the operating system does not trust and that is not saved
- **THEN** the application SHALL show the server, the subject and issuer, the validity period, and the SHA-256 fingerprint of the certificate
- **AND** it SHALL NOT send the key or any other request before the user decides

#### Scenario: User trusts the certificate
- **WHEN** the user trusts the shown certificate
- **THEN** its fingerprint SHALL be saved for that server origin in the settings
- **AND** the connection SHALL proceed
- **AND** after a restart the certificate SHALL be accepted without asking again

#### Scenario: User declines the certificate
- **WHEN** the user declines the shown certificate
- **THEN** nothing SHALL be saved
- **AND** the connection SHALL fail with the message that this computer does not trust the certificate

#### Scenario: Certificate trusted by the operating system
- **WHEN** the operating system trusts the certificate of the Hub
- **THEN** no question SHALL appear, and the connection SHALL proceed as before

#### Scenario: Certificate has changed
- **WHEN** the server presents a different certificate that is trusted neither by the operating system nor saved
- **THEN** the application SHALL say that the certificate has changed and SHALL show the new certificate
- **AND** trusting SHALL replace the saved fingerprint for that server origin
- **AND** declining SHALL keep the old fingerprint, and the connection SHALL fail

#### Scenario: Settings profile
- **WHEN** a user saves, exports, or switches a settings profile
- **THEN** it SHALL NOT contain or change trusted certificates

#### Scenario: Hub on the same computer over HTTP
- **WHEN** a user connects to a Hub on the same computer over plain HTTP
- **THEN** no certificate question SHALL appear

#### Scenario: Frontend without a user interface
- **WHEN** the MCP server connects to a Hub whose certificate is trusted neither by the operating system nor saved
- **THEN** it SHALL fail with the certificate error, and SHALL NOT ask or save anything
