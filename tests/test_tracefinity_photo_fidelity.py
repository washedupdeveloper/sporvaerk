"""Photo fidelity on the way in: an untouched upload stays byte-for-byte, a phone photo
keeps its own resolution, a re-encode uses the best JPEG can do (4:4:4, top quality) and
the corrected photo every measurement is taken from is stored lossless (PNG)."""
import io

from PIL import Image, JpegImagePlugin

from app.constants import MAX_UPLOAD_DIM
from app.services.image_ingest import (
    JPEG_REENCODE_QUALITY,
    JPEG_REENCODE_SUBSAMPLING,
    encode_image,
    ingest_image,
)
from app.services.image_processor import ImageProcessor


def _jpeg(size=(640, 480), orientation=1):
    img = Image.new("RGB", size, (210, 190, 170))
    exif = Image.Exif()
    if orientation != 1:
        exif[0x0112] = orientation
    buf = io.BytesIO()
    img.save(buf, format="JPEG", quality=95, exif=exif)
    return buf.getvalue()


def test_an_untouched_upload_is_stored_byte_for_byte():
    content = _jpeg()
    stored, ext, ratio = ingest_image(content, ".jpg", max_dim=MAX_UPLOAD_DIM)
    assert stored == content
    assert ext == ".jpg"
    assert ratio == 1.0


def test_a_phone_photo_keeps_its_own_resolution_on_the_way_in():
    content = _jpeg(size=(4032, 3024))
    stored, ext, ratio = ingest_image(content, ".jpg", max_dim=MAX_UPLOAD_DIM)
    assert ratio == 1.0
    assert stored == content
    assert Image.open(io.BytesIO(stored)).size == (4032, 3024)


def test_the_stored_long_edge_is_at_least_4096_pixels():
    assert MAX_UPLOAD_DIM >= 4096


def test_a_jpeg_re_encode_keeps_full_chroma_and_the_top_quality():
    stored, ext = encode_image(Image.new("RGB", (64, 48), (210, 190, 170)), ".jpg")
    decoded = Image.open(io.BytesIO(stored))
    assert JpegImagePlugin.get_sampling(decoded) == 0  # 4:4:4: no chroma subsampling
    reference = io.BytesIO()
    Image.new("RGB", (64, 48), (210, 190, 170)).save(reference, format="JPEG", quality=95, subsampling=0)
    assert decoded.quantization == Image.open(io.BytesIO(reference.getvalue())).quantization
    assert JPEG_REENCODE_QUALITY >= 95
    assert JPEG_REENCODE_SUBSAMPLING == 0


def test_an_exif_rotated_photo_is_re_encoded_at_that_quality():
    content = _jpeg(size=(64, 48), orientation=6)
    stored, ext, ratio = ingest_image(content, ".jpg", max_dim=MAX_UPLOAD_DIM)
    assert ext == ".jpg"
    decoded = Image.open(io.BytesIO(stored))
    assert decoded.size == (48, 64)  # orientation baked into the pixels
    assert JpegImagePlugin.get_sampling(decoded) == 0


def test_the_corrected_photo_is_stored_lossless_even_from_a_jpeg_upload(tmp_path):
    (tmp_path / "default" / "processed").mkdir(parents=True)
    uploads = tmp_path / "default" / "uploads"
    uploads.mkdir(parents=True)
    image_path = uploads / "session-1.jpg"
    image_path.write_bytes(_jpeg(size=(800, 800)))
    corners = [(100.0, 100.0), (700.0, 100.0), (700.0, 700.0), (100.0, 700.0)]
    # the warp uses no model; skip the __init__ that would load one
    processor = ImageProcessor.__new__(ImageProcessor)

    out_path, scale = processor.apply_perspective_correction(
        str(image_path), corners, "a4", MAX_UPLOAD_DIM
    )

    assert out_path.endswith("_corrected.png")
    corrected = Image.open(out_path)
    assert corrected.format == "PNG"
    assert scale > 0
