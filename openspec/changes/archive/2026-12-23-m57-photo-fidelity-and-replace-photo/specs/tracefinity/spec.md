# Tracefinity spec delta — m57

## ADDED Requirements

### Requirement: An uploaded photo keeps its pixels on the way in

The upload MUST send the chosen file untouched, the server MUST store it byte-for-byte when it
needs no normalisation, the stored long edge MUST be at least 4096 px, a re-encode MUST use
JPEG quality 95 with full chroma, and the corrected photo MUST be stored lossless.
#### Scenario: An upright photo within the cap is stored byte-for-byte

- **WHEN** a 4032 × 3024 JPEG with no EXIF rotation is ingested with the stored cap
- **THEN** the stored bytes equal the upload, the ratio is 1.0 and the image stays 4032 × 3024

#### Scenario: The browser sends the File object, not a re-encode

- **WHEN** `uploadImage` is called with a File
- **THEN** the form's `image` field is that very File

#### Scenario: A re-encode keeps full chroma at the top quality

- **WHEN** an image is encoded as JPEG for storage
- **THEN** the decoded JPEG has 4:4:4 sampling and the quantisation tables of a quality-95,
  subsampling-0 save

#### Scenario: An EXIF-rotated upload is re-encoded at that quality

- **WHEN** a 64 × 48 JPEG tagged orientation 6 is ingested
- **THEN** the stored image is 48 × 64 with 4:4:4 sampling

#### Scenario: The corrected photo is lossless even from a JPEG upload

- **WHEN** corners are confirmed on a JPEG upload
- **THEN** the corrected file is a PNG (`_corrected.png`)

### Requirement: A session offers another photo in place of the one chosen

The trace page MUST offer **Choose another photo** at every step; choosing a file MUST upload
it and open the new session carrying the station and the loop; a session with outlines MUST ask
before replacing.
#### Scenario: Another photo opens a fresh session

- **WHEN** **Choose another photo** is clicked on the corners step and `bench.jpg` is picked
- **THEN** `uploadImage` is called with that File and the router opens `/trace/session-2`

#### Scenario: The station and the save-and-new loop carry over

- **WHEN** the session holds station-1 and the address has `loop=1`
- **THEN** the upload names station-1 and the router opens `/trace/session-2?station=station-1&loop=1`

#### Scenario: Outlines on the session make it ask first

- **WHEN** the session already has traced outlines and **Choose another photo** is clicked
- **THEN** a modal titled "Choose another photo?" appears, nothing is uploaded, and **Keep
  this photo** leaves the page as it was

#### Scenario: Confirming replaces the photo

- **WHEN** **Replace photo** is confirmed and a file is picked
- **THEN** `uploadImage` is called with that File and the router opens the new session
