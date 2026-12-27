# Platform Delta

## ADDED Requirements

### Requirement: Lumenark Hub Is Optional

The application SHALL be able to connect to a Lumenark Hub that the user names. The connection SHALL be off by default.
While it is off, the application SHALL NOT contact the Hub. Outside of the settings, it SHALL then only show what the user
already published or shared, so that shared projects and galleries can still be found.
Everything except publishing and syncing SHALL work without a Hub and without a network.

#### Scenario: Default settings
- **WHEN** the application runs and the Hub was never turned on
- **THEN** it SHALL NOT make any connection for the Hub
- **AND** the Export module, the Library, and the menus SHALL NOT show functions of the Hub

#### Scenario: Turn the Hub off
- **WHEN** a user turns the Hub off while photos are sent
- **THEN** the transfers SHALL stop
- **AND** shared projects SHALL stay complete and editable on this computer

#### Scenario: Turn the Hub on again
- **WHEN** a user turns the Hub on after editing photos of a shared project while it was off
- **THEN** these changes SHALL be synced

### Requirement: Hub Address

The user SHALL be able to enter the address of the server and, if necessary, a port. Without a port, the usual one SHALL
be used. The application SHALL check the version of the Hub before it sends a key.

#### Scenario: Address without a port
- **WHEN** a user enters `hub.example.com` and leaves the port empty
- **THEN** the application SHALL connect to `https://hub.example.com` with port 443

#### Scenario: Paste a complete address
- **WHEN** a user pastes `https://hub.example.com:8443` as the server
- **THEN** the port SHALL be moved to its own field

#### Scenario: Unknown version
- **WHEN** the Hub uses a version of its interface that the application does not know
- **THEN** the application SHALL say whether Lumenark or the Hub must be updated, and SHALL NOT send a key

#### Scenario: Not a Hub
- **WHEN** another server or no server answers
- **THEN** the application SHALL say so in plain words, and the setting SHALL stay editable

### Requirement: Encrypted Connection

The application SHALL only connect to a Hub with HTTPS, except to one on the same computer. It SHALL accept certificates
that the operating system trusts, SHALL NOT follow redirects, and SHALL NOT offer to ignore invalid certificates.

#### Scenario: Unencrypted server in the network
- **WHEN** a user enters `http://192.168.1.10`
- **THEN** the application SHALL refuse it and explain that the Hub needs a certificate

#### Scenario: Hub on the same computer
- **WHEN** a user enters `http://localhost` with port 8080
- **THEN** the application SHALL connect

### Requirement: Key of the Computer

Each computer SHALL have its own key for the Hub, created on it. The key SHALL only be in the keychain of the operating
system, and SHALL belong to one server. It SHALL NOT be in settings, profiles, backups, logs, or messages.

#### Scenario: First computer
- **WHEN** a user sets up a new Hub
- **THEN** the recovery code SHALL be shown once
- **AND** the user SHALL confirm that they saved it before continuing

#### Scenario: All computers were lost
- **WHEN** a user gets access again with the recovery code
- **THEN** all other computers SHALL lose their access
- **AND** the new recovery code SHALL be shown like the first one

#### Scenario: New recovery code
- **WHEN** the owner of the Hub creates a new recovery code
- **THEN** the application SHALL have said before that the earlier one stops working

#### Scenario: Answer with the recovery code is lost
- **WHEN** the connection is lost before the recovery code arrives
- **THEN** the computer SHALL keep its access
- **AND** the application SHALL say that there is no code that works, and offer to create one

#### Scenario: Another computer of the same person
- **WHEN** a user creates a code on a connected computer and enters it on another
- **THEN** the other one SHALL be connected with its own key
- **AND** the application SHALL have warned that the code gives all rights of the user

#### Scenario: No keychain
- **WHEN** the system has no keychain
- **THEN** the setup SHALL stop before a key is sent, and say why

#### Scenario: Key was revoked
- **WHEN** the Hub refuses the key of this computer
- **THEN** the application SHALL stop syncing, keep all data, and offer to connect again

#### Scenario: Settings profile
- **WHEN** a user saves, exports, or switches a settings profile
- **THEN** it SHALL NOT contain or change the address, the key, or whether the Hub is on

### Requirement: Only Shared Photos Are Sent

The application SHALL only send photos and metadata to a Hub that the user published in a gallery or that are in a
project that they shared or joined. The MCP server SHALL NOT offer to publish or share.

#### Scenario: Photo outside of shared projects
- **WHEN** a user edits a photo that is neither published nor in a shared project
- **THEN** nothing about it SHALL be sent

#### Scenario: Edit by an assistant
- **WHEN** an assistant changes a photo of a shared project
- **THEN** the change SHALL be synced by the application like one of the user
