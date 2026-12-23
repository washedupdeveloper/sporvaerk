# Tracefinity spec delta — m62

## ADDED Requirements

### Requirement: A photo whose paper was not found says the handles are a guess

When a session holds no detected corners and no station (corner_source none), the corners step
in the paper scale mode MUST NOT present the assumed inset quad as a detection: it shows a
warning that we could not find the paper, that the four handles are a guess to drag onto
paper's corners, or retake with a small gap of table around the sheet. Detected or
station corners MUST stay silent; a successful Redetect MUST drop the notice; the measure
mode MUST NOT show it.

#### Scenario: The phone photo that lost its sheet

- **WHEN** a session loads with `corners: null`, `detected_corners: null` and no station
- **THEN** the corners step shows "We couldn't find the paper in this photo" and says the four
  handles are a guess — drag them onto the paper's corners or retake with a gap around the sheet

#### Scenario: A detected or station-supplied quad stays quiet

- **WHEN** the session holds detected corners, or holds a station's corners with no detection
- **THEN** the notice is absent

#### Scenario: Redetect and the measure mode

- **WHEN** Redetect Corners succeeds, or the scale mode is Measure
- **THEN** the notice is gone

### Requirement: The phone camera-app path asks for a gap around the sheet

Where the phone's own camera app is offered (no live camera, coarse pointer), the capture page
and the uploader MUST show the hint to leave a small gap of table around the sheet before the
photo is taken; a live camera MUST NOT show it.

#### Scenario: The phone capture page

- **WHEN** the capture page loads on a coarse pointer with no `getUserMedia`
- **THEN** it shows "Leave a small gap of table around the sheet — a sheet that touches the edge
  of the picture can't be found"

#### Scenario: A desktop with the live camera

- **WHEN** `getUserMedia` runs
- **THEN** no gap hint is rendered
