# Tracefinity spec delta — m61

## ADDED Requirements

### Requirement: A phone without a live camera takes the photo with its own camera app

Where the browser withholds `getUserMedia` (a phone on plain HTTP) and the pointer is coarse,
the uploader and the capture page MUST offer the phone's camera app through a file input with
`accept="image/*"` and `capture="environment"`, and the picked shot MUST upload by the same
path as a file. A live camera (secure context with `getUserMedia`) or a fine pointer MUST
leave the actions as they were.

#### Scenario: The uploader offers the camera app on a phone

- **WHEN** the pointer is coarse and `navigator.mediaDevices` is missing
- **THEN** the card shows **Take photo** and **Upload photo**; the first opens an input with
  `capture="environment"`, and its file goes to `onUpload`

#### Scenario: The capture page drops Start camera

- **WHEN** the capture page loads on a coarse pointer with no `getUserMedia`
- **THEN** `getUserMedia` is never called, **Start camera** is gone, **Take photo** uploads the
  file with the selected station, and the EXIF note says the camera distance check runs

#### Scenario: Desktop is unchanged

- **WHEN** `getUserMedia` exists in a secure context
- **THEN** no camera-app input is rendered and the capture page starts the camera as before
