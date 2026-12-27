# Library Delta

## ADDED Requirements

### Requirement: Feedback of Visitors

The Library SHALL show the feedback of galleries that the user brings back, with the name that the visitor entered. It
SHALL NOT change the user's own ratings, labels, or comments, unless the user takes over a value. Feedback that was not
taken over SHALL NOT be written into sidecars or exports.

#### Scenario: Visitor rates a photo
- **WHEN** a visitor gives a photo two stars that the user rated with four
- **THEN** the photo SHALL keep four stars, and the two stars SHALL be shown with the name of the visitor

#### Scenario: Take over a value
- **WHEN** a user takes over the color of a visitor
- **THEN** the label of the photo SHALL change, and the user SHALL be able to undo it

#### Scenario: Comment of a visitor
- **WHEN** a visitor comments a photo
- **THEN** the comment SHALL be in the thread of the photo, marked as coming from the gallery
- **AND** the user SHALL be able to hide it for all visitors

#### Scenario: New feedback
- **WHEN** a visitor adds something while the application is connected to the Hub
- **THEN** it SHALL appear without an action of the user
- **AND** the photos SHALL be marked until the user has seen it

### Requirement: Share a Project

The owner of a Hub SHALL be able to share any project through it. Before, the application SHALL show how many photos
are shared, whether others get the originals or only previews, and that whoever runs the Hub can read everything.
Originals SHALL be the default, and the dialog SHALL name this before anything is sent. Smart folders, watermarks, and presets of the project SHALL NOT be shared.

#### Scenario: Share an existing project
- **WHEN** a user shares a project with 200 photos
- **THEN** its photos, virtual folders, edits, ratings, labels, flags, keywords, descriptions, custom values, and comments
  SHALL be synced in the background

#### Scenario: Previews instead of originals
- **WHEN** a user chooses previews in the dialog
- **THEN** no original of the project SHALL be sent

#### Scenario: Stop sharing
- **WHEN** the owner stops sharing a project
- **THEN** it SHALL become a normal project with all photos and edits
- **AND** no originals SHALL be deleted on any computer

#### Scenario: Photo is in another project
- **WHEN** a photo in a shared project is also in one that is not shared
- **THEN** its edits SHALL be synced, and the other project SHALL NOT be sent

### Requirement: Join a Project

The user SHALL be able to join a project that somebody else shares with an invitation code, and one of their own computers
from a list. Joining SHALL NOT change photos that are already in the library.

#### Scenario: Join with a code
- **WHEN** a user enters a valid invitation code
- **THEN** the project SHALL appear in the Projects section with its photos, and fill while it is synced

#### Scenario: Code is not valid
- **WHEN** a code was used, has ended, or is wrong
- **THEN** the application SHALL say that a new one is needed

#### Scenario: Photo is already in the library
- **WHEN** a joined project has a photo with the same content as one in the library
- **THEN** the project SHALL get a virtual copy, and the photo and its edits SHALL stay as they are

#### Scenario: Leave a project
- **WHEN** a user leaves a project
- **THEN** they SHALL choose whether to keep it as a normal project or to remove what came from others
- **AND** photos that they added themselves SHALL stay in their library

### Requirement: Permissions of Members

The owner SHALL choose "View", "Comment and rate", or "Edit" for each invitation, and SHALL be able to
change it and to remove members. The Hub SHALL enforce this. If it cannot, the application SHALL say before inviting that
members can change everything.

#### Scenario: Member may only comment and rate
- **WHEN** such a member opens a photo of the project in Develop
- **THEN** the tools SHALL be disabled with the reason
- **AND** the member SHALL be able to make a virtual copy outside of the project, if they have the original

#### Scenario: Remove a member
- **WHEN** the owner removes a member
- **THEN** the member SHALL NOT receive or send changes any more
- **AND** the dialog SHALL have said that files they received cannot be taken back

### Requirement: New Photos in Shared Projects

Photos that are added to a shared project SHALL be shared, no matter how they were added.

#### Scenario: Import into a shared project
- **WHEN** a user imports, drags, or captures photos into a shared project, or a watched folder adds them
- **THEN** they SHALL appear in the project on the other computers without a further action

#### Scenario: Remove a photo
- **WHEN** a member removes a photo from the shared project
- **THEN** the other members SHALL keep the photo and its file, and be told who removed it
- **AND** its shared edits and metadata SHALL be reset as a step in the history, which they SHALL be able to take back

#### Scenario: Remove a photo with files for everyone
- **WHEN** "Delete files for everyone" is on, and a member with edit rights removes a photo
- **THEN** the files of it that other members received SHALL be moved to the trash of their system
- **AND** the photo of the member who added it SHALL NOT be deleted from their library or disk

#### Scenario: Remove a photo that somebody else removed
- **WHEN** a photo was removed by another member
- **THEN** the application SHALL offer to remove it here as well

### Requirement: Received Files Are Kept

The application SHALL keep files that it received from others, without an expiration. It SHALL only delete them for a change of
another member if the owner turned on "Delete files for everyone", which SHALL be off by default. Deleting a file on one
computer SHALL otherwise never delete it on another.

#### Scenario: File is deleted on one computer
- **WHEN** a member deletes a received file, and "Delete files for everyone" is off
- **THEN** the file SHALL stay on all other computers

#### Scenario: Setting is turned on later
- **WHEN** the owner turns on "Delete files for everyone" after photos were removed
- **THEN** the files of those photos SHALL be kept

#### Scenario: Access has ended
- **WHEN** the Hub confirms that the user has no access to a project any more
- **THEN** the application SHALL keep the received files and offer to delete them

#### Scenario: Hub cannot be reached
- **WHEN** the Hub does not answer or does not know the project
- **THEN** the application SHALL NOT treat it as the end of access

### Requirement: Originals and Previews

Files of shared photos SHALL come from a member who has them. The application SHALL verify originals with their hash.
Files from others SHALL be in a folder of their own. A photo without its original SHALL be shown with a preview, and its
edits SHALL NOT be changeable.

#### Scenario: Photo without a file
- **WHEN** a photo was added and nobody who has the file is online
- **THEN** it SHALL be shown with its name and that it waits for the file
- **AND** it SHALL be loaded as soon as somebody is online

#### Scenario: Edit with originals
- **WHEN** another member edits a photo whose original is on this computer
- **THEN** it SHALL be rendered here with the new edits

#### Scenario: Edit with previews
- **WHEN** another member edits a photo of which only a preview is on this computer
- **THEN** the application SHALL request a new preview, and mark the present one as old until it arrives

#### Scenario: Damaged file
- **WHEN** the hash of a received original does not match
- **THEN** it SHALL NOT be used, and SHALL be requested again

### Requirement: Sync of Changes

Changes to photos in shared projects SHALL be sent when an edit is finished, and those of others SHALL be shown without
an action of the user. Without a connection, changes SHALL be kept and sent later. The sync SHALL NOT block the user interface.

#### Scenario: Edit on another computer
- **WHEN** both computers are connected, the original is on both, and a photo is edited on one of them
- **THEN** the edit SHALL be shown on the other within 5 seconds, also if the photo is open there

#### Scenario: Slider is dragged
- **WHEN** a user drags a slider
- **THEN** the values in between SHALL NOT be sent one by one

#### Scenario: Large painted mask
- **WHEN** the edits of a photo are larger than the Hub accepts
- **THEN** the project SHALL need attention, and the other changes SHALL still be sent
- **AND** no value SHALL be shortened

#### Scenario: Offline
- **WHEN** a user edits photos without a connection, restarts the application, and is connected again
- **THEN** all changes SHALL be synced

#### Scenario: Go back to the own edit
- **WHEN** an edit of another member was applied
- **THEN** it SHALL be a step in the history with their name, and the user SHALL be able to go back

#### Scenario: Edit of a newer version
- **WHEN** a photo was edited with a newer Lumenark that this one cannot read
- **THEN** the application SHALL say that it must be updated
- **AND** it SHALL NOT replace that edit

### Requirement: Conflicts Are Decided by the User

If the same value of a photo was changed on two computers without knowing of each other, the application SHALL keep both
and ask. It SHALL NOT choose silently. Comments SHALL be merged without a question. For keywords, the folders of a photo, and
the names of folders, the last change SHALL count.

#### Scenario: Two edits of one photo
- **WHEN** two members edit the same photo while one of them is offline
- **THEN** the application SHALL show both versions as pictures with name and time, and ask which one to use
- **AND** the user SHALL be able to decide later

#### Scenario: Different values
- **WHEN** one member changes the rating and another the title of a photo
- **THEN** both SHALL be applied without a question

#### Scenario: Many conflicts
- **WHEN** there are several conflicts
- **THEN** the user SHALL be able to decide each one, or all at once

#### Scenario: Version that was not chosen
- **WHEN** a user takes the edits of the other member
- **THEN** their own SHALL stay in the history of the photo
