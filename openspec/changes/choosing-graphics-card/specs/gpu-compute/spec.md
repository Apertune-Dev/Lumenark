# Delta: GPU Compute

## MODIFIED Requirements

### Requirement: Automatic Backend Selection

The system SHALL automatically select the best available GPU backend at
startup, with manual override available in settings. **Automatic** SHALL be the
default, including for settings saved by older versions. The General page of
Settings SHALL offer **Automatic** and the hardware graphics adapters reported
by `wgpu`, with their
names, backends, and available device information so that similar names can be
distinguished. Software CPU adapters SHALL NOT be explicit choices.

A manual choice SHALL identify a card/backend pair and SHALL be saved on this
computer for the next start. Settings profiles and `.lumprofile` files SHALL
NOT contain, import, or apply the choice. Because the desktop window and image
renderer share one device, the choice SHALL apply to both after a restart. A
new choice SHALL NOT replace the device of the running session, and Settings
SHALL say that a restart is required and show which adapter is active.

When multiple GPU backends are available, automatic selection SHALL prefer
backends in this order:
1. Metal (macOS/iOS)
2. Vulkan (Linux, Windows, macOS via MoltenVK)
3. DirectX 12 (Windows)
4. OpenGL ES (fallback)

Automatic selection SHALL prefer discrete GPUs over integrated GPUs. If a saved
card is unavailable, cannot drive the window surface, or matches more than one
adapter because no unique stable identity is exposed, the system SHALL use
automatic selection instead of failing startup or guessing. It SHALL inform the
user and SHALL keep the saved choice so that a later restart can use the card
when it becomes available and identifiable.

#### Scenario: Backend priority
- **WHEN** multiple GPU backends are available and **Automatic** is selected
- **THEN** the system SHALL prefer backends in the order listed above
- **THEN** the system SHALL prefer discrete GPUs over integrated GPUs

#### Scenario: GPU selection in multi-GPU systems
- **WHEN** a system has both integrated and discrete GPUs
- **THEN** the discrete GPU SHALL be preferred for compute workloads in
  **Automatic** mode
- **THEN** the user SHALL be able to select a specific card/backend entry in
  settings
- **WHEN** the user restarts after selecting that entry
- **THEN** the selected adapter SHALL draw the desktop window and perform the
  image rendering that shares its device

#### Scenario: Same card exposed through different backends
- **WHEN** one physical card is reported through more than one backend
- **THEN** Settings SHALL distinguish the entries by backend
- **THEN** choosing an entry SHALL select both that card and that backend

#### Scenario: Similar card names
- **WHEN** adapters have the same or similar names, including on the same
  backend
- **THEN** Settings SHALL use available backend, device type, and PCI bus ID
  information to distinguish them
- **THEN** if no unique stable identity exists, the identical-adapter fallback
  scenario applies

#### Scenario: Choice waits for restart
- **WHEN** a user changes the graphics-card choice while the app is running
- **THEN** the new choice SHALL be saved
- **THEN** the current window and image renderer SHALL keep their current
  adapter
- **THEN** Settings SHALL say that the change applies after a restart and SHALL
  continue to show the active adapter

#### Scenario: Older settings
- **WHEN** settings from an older version contain no graphics-card choice
- **THEN** **Automatic** SHALL be used

#### Scenario: Damaged graphics-card settings
- **WHEN** settings contain a damaged graphics-card section
- **THEN** **Automatic** SHALL be used
- **THEN** unrelated settings SHALL be preserved

#### Scenario: Selected card is unavailable
- **WHEN** the saved card is not present at startup
- **THEN** the system SHALL start with automatic selection
- **THEN** the user SHALL be informed of the fallback
- **THEN** the saved choice SHALL be retained
- **WHEN** the card is connected again and the app restarts
- **THEN** the saved card SHALL be selected if it is uniquely identifiable and
  supports the window surface

#### Scenario: Selected card cannot drive the window
- **WHEN** the saved card is present but does not support the compatible window
  surface
- **THEN** the system SHALL start with automatic selection and inform the user
- **THEN** the saved choice SHALL be retained

#### Scenario: Identical adapters cannot be distinguished
- **WHEN** the saved identity matches more than one usable adapter
- **THEN** the system SHALL NOT guess which physical card was chosen
- **THEN** the system SHALL use automatic selection and inform the user

#### Scenario: Software adapter
- **WHEN** `wgpu` reports only a software CPU adapter, or reports one beside
  hardware adapters
- **THEN** the software adapter SHALL NOT be offered as an explicit
  graphics-card choice
- **THEN** automatic selection and the existing CPU fallback SHALL remain
  unchanged

#### Scenario: Settings profiles
- **WHEN** a user saves, switches, imports, or undoes a settings profile,
  including a legacy or hand-edited profile that contains a graphics-card value
- **THEN** the computer's saved graphics-card choice SHALL NOT change
- **THEN** the running adapter SHALL NOT change
