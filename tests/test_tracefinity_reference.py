"""The point-to-point reference scale: mm per px from two points and their real distance."""
import pytest
from pydantic import ValidationError

from app.models.schemas import ReferenceRequest, ReferenceResponse, ScaleReference, Session
from app.services.image_processor import MIN_REFERENCE_PX, reference_scale_factor


def test_scale_is_the_length_over_the_pixel_distance():
    scale, px = reference_scale_factor((10.0, 20.0), (210.0, 20.0), 100.0)
    assert px == pytest.approx(200.0)
    assert scale == pytest.approx(0.5)


def test_scale_uses_the_diagonal_distance_not_one_axis():
    scale, px = reference_scale_factor((0.0, 0.0), (3.0, 4.0), 10.0)
    assert px == pytest.approx(5.0)
    assert scale == pytest.approx(2.0)


def test_a_pair_at_the_minimum_distance_still_scales():
    scale, px = reference_scale_factor((0.0, 0.0), (MIN_REFERENCE_PX, 0.0), 5.0)
    assert scale == pytest.approx(1.0)


def test_a_pair_closer_than_five_pixels_is_refused():
    with pytest.raises(ValueError, match="too close"):
        reference_scale_factor((0.0, 0.0), (MIN_REFERENCE_PX - 0.1, 0.0), 100.0)
    with pytest.raises(ValueError, match="too close"):
        reference_scale_factor((7.0, 7.0), (7.0, 7.0), 100.0)


def test_a_length_that_is_not_positive_is_refused():
    with pytest.raises(ValueError, match="positive"):
        reference_scale_factor((0.0, 0.0), (100.0, 0.0), 0.0)


def test_request_refuses_a_length_outside_the_bounds():
    with pytest.raises(ValidationError):
        ReferenceRequest(p1={"x": 0, "y": 0}, p2={"x": 100, "y": 0}, length_mm=0)
    with pytest.raises(ValidationError):
        ReferenceRequest(p1={"x": 0, "y": 0}, p2={"x": 100, "y": 0}, length_mm=99999)
    ok = ReferenceRequest(p1={"x": 0, "y": 0}, p2={"x": 100, "y": 0}, length_mm=194.0)
    assert ok.length_mm == 194.0


def test_a_session_keeps_which_scale_was_used():
    ref = ScaleReference(p1={"x": 1, "y": 2}, p2={"x": 101, "y": 2}, length_mm=50.0)
    s = Session(id="s1", scale_factor=0.5, scale_mode="reference", scale_reference=ref)
    dumped = s.model_dump()
    assert dumped["scale_mode"] == "reference"
    assert dumped["scale_reference"]["length_mm"] == 50.0
    back = Session(**dumped)
    assert back.scale_reference.p2.x == 101.0
    resp = ReferenceResponse(
        corrected_image_url="/storage/u/uploads/s1.jpg", scale_factor=0.5, px_distance=100.0, reference=ref
    )
    assert resp.px_distance == 100.0
