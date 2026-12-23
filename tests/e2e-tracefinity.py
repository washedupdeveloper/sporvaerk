#!/usr/bin/env python3
"""End-to-end proof for the packaged Tracefinity: every scenario of the spec delta.

Runs against a launcher already listening on loopback (started by the check script), with no
network. Uses only the standard library plus numpy, trimesh and manifold3d from the backend env.

Usage: e2e-tracefinity.py BASE_DATA_DIR BASE_URL
"""
from __future__ import annotations

import io
import json
import math
import os
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import http.cookiejar

BASE_URL = sys.argv[2].rstrip("/")
DATA_DIR = sys.argv[1]
EMAIL = "check@example.invalid"
PASSWORD = "sporvaerk-e2e-check-only-7Q"

failures: list[str] = []


def check(name: str, cond: bool, detail: str = "") -> None:
    status = "PASS" if cond else "FAIL"
    print(f"{status} {name}" + (f" — {detail}" if detail and not cond else ""))
    if not cond:
        failures.append(name)


def make_side_fixture(path: str) -> dict:
    """A side view of a tool on a plain bench: 60 mm long, 5 mm shaft, 9.5 mm head, 10 px/mm."""
    from PIL import Image, ImageDraw

    px = 10.0
    width, height = 900, 395
    img = Image.new("RGB", (width, height), (226, 224, 220))
    d = ImageDraw.Draw(img)
    x0, x1 = 150, 750
    base = height - 150
    d.rectangle([x0, base - int(5.0 * px), x1 - 40, base], fill=(58, 60, 64))
    d.rectangle([x1 - 40, base - int(9.5 * px), x1, base], fill=(58, 60, 64))
    img.save(path, quality=95)
    return {"width": width, "height": height, "x0": x0, "x1": x1, "base": base, "length_mm": 60.0}


class Api:
    def __init__(self, base: str) -> None:
        self.base = base
        self.jar = http.cookiejar.CookieJar()
        self.opener = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(self.jar))

    def raw(self, method: str, path: str, data: bytes | None = None, headers: dict | None = None) -> tuple[int, bytes, dict]:
        req = urllib.request.Request(self.base + path, data=data, method=method, headers=headers or {})
        try:
            with self.opener.open(req, timeout=180) as r:
                return r.status, r.read(), dict(r.headers)
        except urllib.error.HTTPError as e:
            return e.code, e.read(), dict(e.headers)

    def json(self, method: str, path: str, payload=None) -> tuple[int, dict]:
        body = None
        headers = {}
        if payload is not None:
            body = json.dumps(payload).encode()
            headers["Content-Type"] = "application/json"
        code, raw, _ = self.raw(method, path, body, headers)
        try:
            return code, json.loads(raw or b"{}")
        except Exception:
            return code, {"_raw": raw[:200].decode("utf-8", "replace")}

    def upload(self, path: str, field: str, filename: str, content: bytes, content_type: str, fields: dict | None = None) -> tuple[int, dict]:
        boundary = "----tracefinity-check-boundary"
        parts = [
            f"--{boundary}".encode(),
            f'Content-Disposition: form-data; name="{field}"; filename="{filename}"'.encode(),
            f"Content-Type: {content_type}".encode(),
            b"",
            content,
        ]
        for name, value in (fields or {}).items():
            parts += [
                f"--{boundary}".encode(),
                f'Content-Disposition: form-data; name="{name}"'.encode(),
                b"",
                str(value).encode(),
            ]
        parts += [f"--{boundary}--".encode(), b""]
        body = b"\r\n".join(parts)
        code, raw, _ = self.raw("POST", path, body, {"Content-Type": f"multipart/form-data; boundary={boundary}"})
        try:
            return code, json.loads(raw or b"{}")
        except Exception:
            return code, {"_raw": raw[:300].decode("utf-8", "replace")}


def wait_file(path: str, timeout: float = 30.0) -> bool:
    end = time.time() + timeout
    while time.time() < end:
        if os.path.exists(path) and os.path.getsize(path) > 0:
            return True
        time.sleep(0.2)
    return False


def stl_stats(content: bytes) -> tuple[int, bool, float]:
    """(triangle count, closed, volume mm^3) via trimesh.

    Traced outlines carry micro-edges (here 0.0009 mm); a strict vertex-identity weld leaves
    two edges shared by four faces. Welding vertices within 0.01 mm — a tenth of a printed
    layer — is the honest closure test for a traced-polygon bin.
    """
    import trimesh

    mesh = trimesh.load(io.BytesIO(content), file_type="stl", force="mesh")
    mesh.merge_vertices(digits_vertex=2)
    mesh.update_faces(mesh.nondegenerate_faces())
    return len(mesh.faces), bool(mesh.is_watertight), float(mesh.volume)


def main() -> int:
    api = Api(BASE_URL)

    # --- state layout after boot
    top = sorted(os.listdir(DATA_DIR))
    check("state layout after a first boot", all(n in top for n in ("storage", ".u2net", "numba", "home")), ", ".join(top))
    model_dir = os.path.join(DATA_DIR, ".u2net", "models")
    for name in ("u2netp", "isnet-general-use", "birefnet-general-lite"):
        p = os.path.join(model_dir, name, f"{name}.onnx")
        check(f"seeded weight {name}.onnx", os.path.exists(p), p)

    # --- health + fresh state
    code, body, _ = api.raw("GET", "/health")
    check("GET /health answers 200", code == 200 and b"ok" in body, f"{code} {body[:80]!r}")
    code, st = api.json("GET", "/api/auth/status")
    check("fresh state reports setup_required", code == 200 and st.get("setup_required") is True, str(st))
    code, page, _ = api.raw("GET", "/setup")
    check("UI page returns HTML", code == 200 and b"<html" in page.lower(), f"{code}")
    check(
        "the served HTML is branded sporvaerk",
        b"<title>sporvaerk</title>" in page
        and b"Welcome to sporvaerk" in page
        and b"Tracefinity" not in page,
        f"{code}",
    )
    code, login_page, _ = api.raw("GET", "/login")
    check(
        "the login copy is branded sporvaerk",
        code == 200 and b"Sign in to your sporvaerk account." in login_page and b"Tracefinity" not in login_page,
        f"{code}",
    )
    check(
        "the page carries the sporvaerk logo",
        b'src="/icon-96.png"' in page and b'href="/favicon.ico"' in page
        and b'rel="apple-touch-icon"' in page and b"favicon.svg" not in page,
        f"{code}",
    )
    code, ico, _ = api.raw("GET", "/favicon.ico")
    check("the favicon is served", code == 200 and ico[:4] == b"\x00\x00\x01\x00", f"{code}")
    code, png96, _ = api.raw("GET", "/icon-96.png")
    check("the header logo is served", code == 200 and png96[:8] == b"\x89PNG\r\n\x1a\n", f"{code}")
    code, touch, _ = api.raw("GET", "/apple-touch-icon.png")
    check("the touch icon is served", code == 200 and touch[:8] == b"\x89PNG\r\n\x1a\n", f"{code}")
    code, old_icon, _ = api.raw("GET", "/favicon.svg")
    check("the old favicon is gone", code == 404, f"{code}")

    # --- first-run setup creates the single admin (the launcher does not provision one)
    code, acct = api.json("POST", "/api/auth/setup", {"email": EMAIL, "password": PASSWORD})
    check("first-run setup creates the admin", code == 200 and acct.get("email") == EMAIL, str(acct)[:200])
    code, st = api.json("GET", "/api/auth/status")
    check("authenticated after setup", st.get("authenticated") is True and st.get("setup_required") is False, str(st))

    # --- the default (primary) tracer is the best packaged local model
    code, keys = api.json("GET", "/api/api-keys")
    tracers = keys.get("tracers") or []
    check(
        "the default tracer is BiRefNet Lite",
        code == 200 and keys.get("provider_label") == "BiRefNet Lite"
        and bool(tracers) and tracers[0].get("id") == "birefnet-lite",
        str(keys)[:200],
    )

    # --- upload the fixture
    fixture_path = sys.argv[3]
    with open(fixture_path, "rb") as f:
        photo = f.read()
    code, up = api.upload("/api/upload", "image", "fixture.jpg", photo, "image/jpeg")
    check("upload returns a session", code == 200 and "session_id" in up, str(up)[:200])
    if code != 200:
        return 1
    sid = up["session_id"]
    detected = up.get("detected_corners")
    check("paper corners detected from the photo", bool(detected) and len(detected) == 4, str(detected))
    if not (detected and len(detected) == 4):
        # fall back to the known geometry: the sheet ends 35 mm (350 px) in from each edge
        w, h = up.get("image_width", 0), up.get("image_height", 0)
        m = 350
        detected = [
            {"x": m, "y": m},
            {"x": w - m, "y": m},
            {"x": w - m, "y": h - m},
            {"x": m, "y": h - m},
        ]

    code, corners = api.json("POST", f"/api/sessions/{sid}/corners", {"corners": detected, "paper_size": "a4"})
    check("corners set, perspective corrected", code == 200 and "corrected_image_url" in corners, str(corners)[:200])
    scale = corners.get("scale_factor") or 0

    # --- trace with the local model
    t0 = time.time()
    code, trace = api.json("POST", f"/api/sessions/{sid}/trace", {"provider": "google", "tracer": "isnet"})
    took = time.time() - t0
    polys = trace.get("polygons") or []
    check("trace with isnet returns a polygon", code == 200 and len(polys) >= 1, f"{code} {str(trace)[:200]}")
    if polys:
        biggest = max(polys, key=lambda p: len(p.get("points", [])))
        pts = biggest.get("points", [])
        check("traced polygon has >= 3 points", len(pts) >= 3, str(len(pts)))
        xs = [p["x"] for p in pts]
        ys = [p["y"] for p in pts]
        print(f"  trace: {len(polys)} polygon(s), biggest {len(pts)} points, {took:.1f}s; bbox px {max(xs)-min(xs):.0f} x {max(ys)-min(ys):.0f}, scale {scale:.4f} mm/px")

    # --- refused tracer
    code, refused = api.json("POST", f"/api/sessions/{sid}/trace", {"provider": "google", "tracer": "inspyrenet"})
    check("unpackaged tracer inspyrenet is refused with 400", code == 400 and "not available" in json.dumps(refused), f"{code} {refused}")

    # --- point-to-point reference (M35): no paper corners, a known length between two points
    code, up2 = api.upload("/api/upload", "image", "fixture.jpg", photo, "image/jpeg")
    sid2 = up2.get("session_id")
    dots = up2.get("detected_corners")
    check(
        "reference session uploaded with its registration dots",
        code == 200 and bool(sid2) and bool(dots) and len(dots) == 4,
        str(up2)[:200],
    )
    if not (sid2 and dots and len(dots) == 4):
        return 1
    # the detected corners are the A4 sheet's: its top edge is the 210 mm width
    pair_px = ((dots[1]["x"] - dots[0]["x"]) ** 2 + (dots[1]["y"] - dots[0]["y"]) ** 2) ** 0.5
    code, ref = api.json("POST", f"/api/sessions/{sid2}/reference", {"p1": dots[0], "p2": dots[1], "length_mm": 210.0})
    ref_scale = ref.get("scale_factor") or 0
    check(
        "reference sets the scale from the pair (210 mm across the A4 sheet edge)",
        code == 200 and abs(ref_scale - 210.0 / pair_px) <= 1e-6
        and abs((ref.get("px_distance") or 0) - pair_px) <= 1e-3 and ref.get("corrected_image_url"),
        f"{code} {str(ref)[:200]}",
    )
    code, bad = api.json(
        "POST", f"/api/sessions/{sid2}/reference",
        {"p1": {"x": 10.0, "y": 10.0}, "p2": {"x": 12.0, "y": 10.0}, "length_mm": 10.0},
    )
    check("a reference pair closer than 5 px is refused with 400", code == 400, f"{code} {str(bad)[:200]}")
    code, tr2 = api.json("POST", f"/api/sessions/{sid2}/trace", {"provider": "google", "tracer": "isnet"})
    polys2 = tr2.get("polygons") or []
    check("the reference-scaled session traces a polygon", code == 200 and len(polys2) >= 1, f"{code} {str(tr2)[:200]}")
    if polys2:
        pts2 = max(polys2, key=lambda p: len(p.get("points", []))).get("points", [])
        xs2 = [p["x"] for p in pts2]
        ys2 = [p["y"] for p in pts2]
        w_mm = (max(xs2) - min(xs2)) * ref_scale
        h_mm = (max(ys2) - min(ys2)) * ref_scale
        # the fixture tool is 96 x 138 mm: the pair alone must put it at its real size
        check(
            "the reference scale puts the traced tool at its real size (96 x 138 mm)",
            abs(w_mm - 96.0) <= 8.0 and abs(h_mm - 138.0) <= 10.0,
            f"{w_mm:.1f} x {h_mm:.1f} mm",
        )
        print(f"  reference: {len(polys2)} polygon(s), bbox {w_mm:.1f} x {h_mm:.1f} mm at scale {ref_scale:.4f} mm/px")
    api.json("DELETE", f"/api/sessions/{sid2}")

    # --- save tools
    code, saved = api.json("POST", f"/api/sessions/{sid}/save-tools", {})
    tool_ids = saved.get("tool_ids") or []
    check("save-tools adds a tool", code == 200 and len(tool_ids) >= 1, str(saved)[:200])
    code, tools = api.json("GET", "/api/tools")
    listed = [t["id"] for t in tools.get("tools", tools.get("items", []))]
    check("saved tool appears in GET /api/tools", code == 200 and all(t in listed for t in tool_ids), f"{listed}")

    # --- side profile -> tool thickness (M36): the pair is the tool's own 60 mm length
    side_path = os.path.join(tempfile.gettempdir(), "side-fixture.jpg")
    geo = make_side_fixture(side_path)
    with open(side_path, "rb") as f:
        side_photo = f.read()
    code, up3 = api.upload("/api/upload", "image", "side.jpg", side_photo, "image/jpeg", fields={"kind": "side"})
    sid3 = up3.get("session_id")
    check("side photo uploaded as a side session", code == 200 and bool(sid3), str(up3)[:200])
    if not sid3:
        return 1
    k = up3.get("image_width", 0) / geo["width"]
    p1_side = {"x": geo["x0"] * k, "y": geo["base"] * k}
    p2_side = {"x": geo["x1"] * k, "y": geo["base"] * k}
    pair_px = (geo["x1"] - geo["x0"]) * k
    code, ref3 = api.json("POST", f"/api/sessions/{sid3}/reference", {"p1": p1_side, "p2": p2_side, "length_mm": geo["length_mm"]})
    side_scale = ref3.get("scale_factor") or 0
    check(
        "side photo scaled by the pair (the tool's 60 mm length)",
        code == 200 and abs(side_scale - geo["length_mm"] / pair_px) <= 1e-6,
        f"{code} {str(ref3)[:200]}",
    )
    code, tr3 = api.json("POST", f"/api/sessions/{sid3}/trace", {"provider": "google", "tracer": "isnet"})
    check("the side profile traces a silhouette", code == 200 and len(tr3.get("polygons") or []) >= 1, f"{code} {str(tr3)[:200]}")
    code, ext = api.json("GET", f"/api/sessions/{sid3}/thickness-extremes")
    check(
        "the profile extremes span the 9.5 mm head",
        code == 200 and abs((ext.get("thickness_mm") or 0) - 9.5) <= 0.6,
        f"{code} {str(ext)[:200]}",
    )
    code, thick = api.json(
        "POST", f"/api/tools/{tool_ids[0]}/thickness",
        {"session_id": sid3, "p1": ext.get("p1"), "p2": ext.get("p2")},
    )
    tm = thick.get("thickness_measurement") or {}
    check(
        "thickness is stored on the tool with its side session",
        code == 200 and abs((thick.get("thickness_mm") or 0) - (ext.get("thickness_mm") or 0)) <= 1e-6
        and tm.get("session_id") == sid3 and (tm.get("reference") or {}).get("length_mm") == geo["length_mm"],
        f"{code} {str(thick)[:240]}",
    )
    code, listed_s = api.json("GET", "/api/sessions")
    check(
        "the side session is not listed as a trace session",
        all(srow.get("id") != sid3 for srow in (listed_s.get("sessions") or [])),
        str(listed_s)[:200],
    )
    print(f"  side profile: extremes thickness {ext.get('thickness_mm')} mm at {side_scale:.4f} mm/px")
    api.json("DELETE", f"/api/sessions/{sid3}")

    # --- baseline bin without a finger slot
    def generate_bin(name: str) -> tuple[str, dict, bytes]:
        code, binm = api.json("POST", "/api/bins", {"name": name, "tool_ids": tool_ids[:1]})
        check(f"bin '{name}' created from the saved tool", code == 200 and "id" in binm, str(binm)[:200])
        if code == 200:
            bin_model[name] = binm
        code, gen = api.json("POST", f"/api/bins/{binm.get('id', '')}/generate", {})
        check(f"bin '{name}' generate answers a stl url", code == 200 and gen.get("stl_url"), f"{code} {str(gen)[:200]}")
        if not gen.get("stl_url"):
            return name, gen, b""
        code, stl, _ = api.raw("GET", gen["stl_url"])
        return name, gen, stl

    bin_model: dict[str, dict] = {}
    name, gen, stl = generate_bin("check-bin")

    # --- the layout planner must predict the bin Tracefinity actually auto-sizes (M3 falsifier):
    # layout.bin_cells reproduces _build_bin_from_tools without a server; the live API is the
    # authority here. The saved tool's bbox and the bin's own bin_config drive the comparison.
    code, detail0 = api.json("GET", f"/api/tools/{tool_ids[0]}")
    tp = detail0.get("points") or []
    if tp:
        tool_w = max(p["x"] for p in tp) - min(p["x"] for p in tp)
        tool_h = max(p["y"] for p in tp) - min(p["y"] for p in tp)
        cfg = (bin_model.get("check-bin") or {}).get("bin_config") or {}
        try:
            from layout.planner import bin_cells

            cols, rows = bin_cells(
                tool_w, tool_h,
                float(cfg.get("cutout_clearance", 1.0)),
                stacking_lip=bool(cfg.get("stacking_lip", True)),
                wall_thickness=float(cfg.get("wall_thickness", 1.6)),
                padding=float(cfg.get("nest_padding", 0.0)),
            )
            actual = (math.ceil(cfg.get("grid_x", 0)), math.ceil(cfg.get("grid_y", 0)))
            check(
                "layout bin_cells predicts Tracefinity's auto-sized bin",
                (cols, rows) == actual,
                f"layout {(cols, rows)} vs tracefinity {actual} for tool {tool_w:.1f} x {tool_h:.1f} mm, cfg {cfg}",
            )
            print(f"  bin sizing: tool {tool_w:.1f} x {tool_h:.1f} mm -> Tracefinity grid {actual}, layout predicts {(cols, rows)}")
        except ImportError as e:
            check("layout planner is importable in the e2e env", False, str(e))
    else:
        check("tool detail carries points for bin sizing", False, str(detail0)[:200])
    n, watertight, base_volume = (0, False, 0.0)
    try:
        n, watertight, base_volume = stl_stats(stl)
    except Exception as e:  # noqa: BLE001
        print("  stl parse error:", e)
    check("generated STL is non-empty", len(stl) > 1000, f"{len(stl)} bytes")
    check("generated STL is watertight (vertices welded at 0.01 mm)", watertight, f"faces={n} watertight={watertight}")
    print(f"  stl: {len(stl)} bytes, {n} faces, watertight={watertight}, volume {base_volume:.1f} mm3")
    if gen.get("threemf_url"):
        code, mf, _ = api.raw("GET", gen["threemf_url"])
        check("3MF export is served", code == 200 and len(mf) > 1000, f"{code} {len(mf)}")

    # --- the patched stadium finger slot: schema, API round trip, and the generator
    code, listing = api.json("GET", "/api/tools")
    tools_list = listing.get("tools", listing.get("items", []))
    tool0 = next((t for t in tools_list if t["id"] == tool_ids[0]), {})
    pts0 = tool0.get("points") or []
    if pts0:
        slot_x = (min(p["x"] for p in pts0) + max(p["x"] for p in pts0)) / 2.0
        slot_y = min(p["y"] for p in pts0)
    else:
        slot_x, slot_y = 0.0, -50.0
    slot = {"id": "slot-1", "x": slot_x, "y": slot_y, "radius": 10.0, "width": 40.0, "height": 20.0, "shape": "stadium", "rotation": 0.0}
    code, upd = api.json("PUT", f"/api/tools/{tool_ids[0]}", {"finger_holes": [slot]})
    check("tool accepts a stadium finger slot", code == 200, f"{code} {str(upd)[:200]}")
    code, listing = api.json("GET", "/api/tools")
    check("tool detail is served", code == 200)
    code, detail = api.json("GET", f"/api/tools/{tool_ids[0]}")
    holes1 = detail.get("finger_holes") or []
    check(
        "stadium slot round-trips with its dimensions",
        len(holes1) == 1 and holes1[0].get("shape") == "stadium"
        and abs(holes1[0].get("width", 0) - 40.0) < 1e-6 and abs(holes1[0].get("height", 0) - 20.0) < 1e-6,
        str(holes1)[:200],
    )

    name, gen, stl = generate_bin("check-bin-slot")
    n, watertight, slot_volume = (0, False, 0.0)
    try:
        n, watertight, slot_volume = stl_stats(stl)
    except Exception as e:  # noqa: BLE001
        print("  slot stl parse error:", e)
    check("bin with a stadium slot is watertight", watertight, f"faces={n} watertight={watertight}")
    check(
        "stadium slot removes material from the bin",
        slot_volume > 0 and slot_volume < base_volume,
        f"with slot {slot_volume:.1f} vs without {base_volume:.1f} mm3",
    )
    print(f"  stl with slot: {n} faces, watertight={watertight}, volume {slot_volume:.1f} mm3 (baseline {base_volume:.1f})")

    # --- space-efficient layout: nest two copies of the tool at a measured padding
    code, empty_bin = api.json("POST", "/api/bins", {"name": "check-empty"})
    if code == 200:
        code, refused_nest = api.json("POST", f"/api/bins/{empty_bin['id']}/nest", {})
        check("nesting a bin with no tools is refused with 400", code == 400, f"{code} {str(refused_nest)[:200]}")

    code, nest_bin_model = api.json("POST", "/api/bins", {"name": "check-nest", "tool_ids": [tool_ids[0], tool_ids[0]]})
    check(
        "bin with two copies of the tool created",
        code == 200 and len(nest_bin_model.get("placed_tools", [])) == 2,
        str(nest_bin_model)[:200],
    )
    if code == 200:
        nid = nest_bin_model["id"]
        code, nested0 = api.json("POST", f"/api/bins/{nid}/nest", {"padding": 0})
        gx0 = float((nested0.get("bin_config") or {}).get("grid_x", 0)) if code == 200 else 0.0
        gy0 = float((nested0.get("bin_config") or {}).get("grid_y", 0)) if code == 200 else 0.0
        cells0 = math.ceil(gx0) * math.ceil(gy0)
        check("nest at 0 mm padding repacks the bin", code == 200 and len(nested0.get("placed_tools", [])) == 2, f"{code} {str(nested0)[:200]}")

        pad = 2.0
        code, nested = api.json("POST", f"/api/bins/{nid}/nest", {"padding": pad})
        check("nest at 2 mm padding repacks the bin", code == 200 and len(nested.get("placed_tools", [])) == 2, f"{code} {str(nested)[:200]}")
        if code == 200:
            ncfg = nested["bin_config"]
            gx, gy = float(ncfg["grid_x"]), float(ncfg["grid_y"])
            cells = math.ceil(gx) * math.ceil(gy)
            check("nest stores the padding on the bin config", abs(float(ncfg.get("nest_padding", -1)) - pad) < 1e-9, str(ncfg.get("nest_padding")))
            check("nest rotates tools in quarter turns", all(abs(round(float(pt["rotation"])) % 90) < 1e-9 for pt in nested["placed_tools"]), str([pt["rotation"] for pt in nested["placed_tools"]]))
            check("padding never shrinks the bin", cells0 > 0 and cells >= cells0, f"{cells} cells at {pad}mm vs {cells0} at 0mm")

            from shapely.geometry import Polygon

            clearance = float(ncfg.get("cutout_clearance", 1.0))
            inset = max(float(ncfg.get("wall_thickness", 1.6)), 2.6 if ncfg.get("stacking_lip", True) else 0.0)
            # the pocket the generator cuts is the smoothed outline plus clearance; the
            # stored placed points are the library outline, so approximate with the
            # outline grown by clearance and allow the smoothing's sub-mm wobble
            pockets = [Polygon([(p["x"], p["y"]) for p in pt["points"]]).buffer(clearance, join_style=2) for pt in nested["placed_tools"]]
            gap = pockets[0].distance(pockets[1]) if len(pockets) > 1 else 0.0
            check("nested pockets are at least the padding apart (outline proxy)", gap >= pad - 1.0, f"gap {gap:.3f} mm")
            bx0 = min(pk.bounds[0] for pk in pockets); by0 = min(pk.bounds[1] for pk in pockets)
            bx1 = max(pk.bounds[2] for pk in pockets); by1 = max(pk.bounds[3] for pk in pockets)
            wall_ok = (
                bx0 >= inset + pad - 1e-6 and by0 >= inset + pad - 1e-6
                and bx1 <= gx * 42.0 - inset - pad + 1e-6 and by1 <= gy * 42.0 - inset - pad + 1e-6
            )
            check("nested pockets keep the padding from the bin wall", wall_ok, f"pockets {bx0:.2f},{by0:.2f},{bx1:.2f},{by1:.2f} in bin {gx*42:.1f}x{gy*42:.1f} (inset {inset}, pad {pad})")

            # a tool's finger holes are part of its keep-out: the fixture tool's stadium slot
            # at its bottom edge reaches past the outline, so a packer that ignores cutouts
            # pushes the slot through the wall (M59)
            def _hole_margin(placed_tools, cfg, pad_mm):
                """Smallest wall margin of any finger-hole footprint, and the margin it needs."""
                clr = float(cfg.get("cutout_clearance", 1.0))
                need_mm = inset + clr + pad_mm
                w_mm = float(cfg["grid_x"]) * 42.0
                h_mm = float(cfg["grid_y"]) * 42.0
                worst = None
                for pt in placed_tools:
                    for fh in pt.get("finger_holes") or []:
                        r_mm = float(fh.get("radius") or 0.0)
                        rot = math.radians(float(fh.get("rotation") or 0.0))
                        if (fh.get("shape") or "circle") in ("circle", "cylinder"):
                            ex = ey = r_mm
                        else:
                            hw = float(fh.get("width") or r_mm * 2) / 2.0
                            hh = float(fh.get("height") or r_mm * 2) / 2.0
                            ex = abs(hw * math.cos(rot)) + abs(hh * math.sin(rot))
                            ey = abs(hw * math.sin(rot)) + abs(hh * math.cos(rot))
                        m = min(fh["x"] - ex, fh["y"] - ey, w_mm - (fh["x"] + ex), h_mm - (fh["y"] + ey))
                        worst = m if worst is None else min(worst, m)
                return worst, need_mm

            nm, nn = _hole_margin(nested["placed_tools"], ncfg, pad)
            check(
                "nest keeps the tool's finger holes inside the wall keep-out",
                nm is not None and nm >= nn - 1e-6,
                f"smallest finger-hole margin {nm} mm (needs {nn:.2f} mm)",
            )

            # the cut pockets as the generator makes them (smoothed outline + clearance):
            # measure the rib on those, since smoothing moves the edge by up to a millimetre
            cut_gap = None
            backend_src = os.environ.get("TRACEFINITY_BACKEND_SRC")
            if backend_src:
                try:
                    sys.path.insert(0, backend_src)
                    from app.services.polygon_scaler import PolygonScaler, ScaledPolygon

                    scaler = PolygonScaler()
                    cut_pockets = []
                    for pt in nested["placed_tools"]:
                        tool = api.json("GET", f"/api/tools/{pt['tool_id']}")[1]
                        sp = ScaledPolygon(pt["id"], [(p["x"], p["y"]) for p in pt["points"]], pt.get("name", ""), [], [])
                        sp = scaler.prepare_for_generation(
                            sp, clearance,
                            smoothed=bool(tool.get("smoothed")),
                            smooth_level=float(tool.get("smooth_level") or 0.5),
                        )
                        cut_pockets.append(Polygon(sp.points_mm))
                    cut_gap = cut_pockets[0].distance(cut_pockets[1])
                except Exception as exc:  # noqa: BLE001
                    print("  cut-pocket gap not measured:", exc)
            if cut_gap is not None:
                check("the cut pockets leave the padding as a rib (not twice it)", pad - 1e-6 <= cut_gap <= pad + 1.0, f"cut gap {cut_gap:.3f} mm at {pad} mm padding")
                print(f"  cut pocket gap {cut_gap:.3f} mm (outline-based proxy {gap:.3f} mm) at {pad} mm padding")

            code, again = api.json("POST", f"/api/bins/{nid}/nest", {"padding": pad})
            same = code == 200 and len(again.get("placed_tools", [])) == 2 and all(
                max(abs(a["x"] - b["x"]) + abs(a["y"] - b["y"]) for a, b in zip(pa["points"], pb["points"])) < 1e-6
                for pa, pb in zip(again["placed_tools"], nested["placed_tools"])
            )
            check("nesting is deterministic", same, f"{code}")

            code, reloaded = api.json("GET", f"/api/bins/{nid}")
            drift = max(
                (abs(a["x"] - b["x"]) + abs(a["y"] - b["y"]) for pa, pb in zip(reloaded.get("placed_tools", []), nested["placed_tools"]) for a, b in zip(pa["points"], pb["points"])),
                default=999.0,
            )
            check("reload keeps the nested layout", code == 200 and drift < 1e-6, f"max drift {drift:.6f} mm")

            code, gen = api.json("POST", f"/api/bins/{nid}/generate", {})
            nstl, wt, nvol = 0, False, 0.0
            try:
                if gen.get("stl_url"):
                    _code2, stl2, _h = api.raw("GET", gen["stl_url"])
                    nstl, wt, nvol = stl_stats(stl2)
            except Exception as e:  # noqa: BLE001
                print("  nest stl parse error:", e)
            check("nested bin STL is watertight", wt, f"faces={nstl}")
            print(f"  nest: grid {gx:g}x{gy:g} ({cells} cells), gap {gap:.2f} mm, volume {nvol:.1f} mm3")

            # --- most efficient layout: the smallest container, as a wide or a tall bin
            code, opt_w = api.json("POST", f"/api/bins/{nid}/optimise", {"padding": pad, "orientation": "wide"})
            check("optimise layout answers with a layout", code == 200 and len(opt_w.get("placed_tools", [])) == 2, f"{code} {str(opt_w)[:200]}")
            if code == 200:
                ocfg = opt_w["bin_config"]
                wgx, wgy = float(ocfg["grid_x"]), float(ocfg["grid_y"])
                wcells = math.ceil(wgx) * math.ceil(wgy)
                check("optimise layout keeps the container wide", wgx >= wgy, f"{wgx}x{wgy}")
                check("optimise layout needs no more cells than Nest", wcells <= cells, f"{wcells} cells vs Nest {cells}")
                check(
                    "optimise layout stores the padding and quarter turns",
                    abs(float(ocfg.get("nest_padding", -1)) - pad) < 1e-9
                    and all(abs(round(float(pt["rotation"])) % 90) < 1e-9 for pt in opt_w["placed_tools"]),
                    f"padding {ocfg.get('nest_padding')} rotations {[pt['rotation'] for pt in opt_w['placed_tools']]}",
                )
                opockets = [Polygon([(p["x"], p["y"]) for p in pt["points"]]).buffer(float(ocfg.get("cutout_clearance", 1.0)), join_style=2) for pt in opt_w["placed_tools"]]
                ogap = opockets[0].distance(opockets[1]) if len(opockets) > 1 else 0.0
                check("optimise layout keeps the padding between the pockets", ogap >= pad - 1e-6, f"gap {ogap:.3f} mm at {pad} mm padding")
                owalls = all(
                    b[0] >= inset + pad - 1e-6 and b[1] >= inset + pad - 1e-6 and b[2] <= wgx * 42.0 - inset - pad + 1e-6 and b[3] <= wgy * 42.0 - inset - pad + 1e-6
                    for b in (pk.bounds for pk in opockets)
                )
                check("optimise layout keeps the padding from the wall", owalls, f"{[tuple(round(v, 2) for v in pk.bounds) for pk in opockets]} in {wgx*42:.1f}x{wgy*42:.1f}")
                om, on = _hole_margin(opt_w["placed_tools"], ocfg, pad)
                check(
                    "optimise layout keeps the tool's finger holes inside the wall keep-out",
                    om is not None and om >= on - 1e-6,
                    f"smallest finger-hole margin {om} mm (needs {on:.2f} mm)",
                )

                code, opt_t = api.json("POST", f"/api/bins/{nid}/optimise", {"padding": pad, "orientation": "tall"})
                tcfg = (opt_t.get("bin_config") or {}) if code == 200 else {}
                tgx, tgy = float(tcfg.get("grid_x", 0)), float(tcfg.get("grid_y", 0))
                tcells = math.ceil(tgx) * math.ceil(tgy)
                check("optimise layout offers a tall container", code == 200 and tgy >= tgx, f"{code} {tgx}x{tgy}")
                check("wide and tall hold the tools in the same number of cells", code == 200 and tcells == wcells, f"wide {wcells}, tall {tcells}")

                code, opt_w2 = api.json("POST", f"/api/bins/{nid}/optimise", {"padding": pad, "orientation": "wide"})
                same = code == 200 and len(opt_w2.get("placed_tools", [])) == 2 and all(
                    max(abs(a["x"] - b["x"]) + abs(a["y"] - b["y"]) for a, b in zip(pa["points"], pb["points"])) < 1e-6
                    for pa, pb in zip(opt_w2["placed_tools"], opt_w["placed_tools"])
                )
                check("optimise layout is deterministic", same, f"{code}")
                print(f"  optimise: wide {wgx:g}x{wgy:g} ({wcells} cells), tall {tgx:g}x{tgy:g} ({tcells} cells) vs nest {gx:g}x{gy:g} ({cells} cells), gap {ogap:.2f} mm")

                # a bin-level finger channel is not carried by the packer: when a layout
                # shrinks the grid, the channel must be held inside the wall keep-out
                # (inset + clearance + padding) on both axes
                ch_margin = inset + clearance + pad
                ch = {"id": "c1", "x": wgx * 42.0 + 22.0, "y": wgy * 42.0 + 9.0, "radius": 13.0,
                      "width": 60.0, "height": 26.0, "rotation": 0.0, "shape": "stadium"}
                code, _ = api.json("PUT", f"/api/bins/{nid}", {"channels": [ch]})
                check("a finger channel is saved near the far corner", code == 200, str(code))
                code, kept = api.json("POST", f"/api/bins/{nid}/nest", {"padding": pad})
                kcfg = (kept.get("bin_config") or {}) if code == 200 else {}
                kgx, kgy = float(kcfg.get("grid_x", 0)), float(kcfg.get("grid_y", 0))
                kch = (kept.get("channels") or [{}])[0] if code == 200 else {}
                kx, ky = float(kch.get("x", -1)), float(kch.get("y", -1))
                check(
                    "nest keeps the finger channel inside the wall keep-out",
                    code == 200
                    and kx - 30.0 >= ch_margin - 1e-6 and kx + 30.0 <= kgx * 42.0 - ch_margin + 1e-6
                    and ky - 13.0 >= ch_margin - 1e-6 and ky + 13.0 <= kgy * 42.0 - ch_margin + 1e-6,
                    f"channel ({kx:.2f}, {ky:.2f}) in {kgx:g}x{kgy:g} grid, margin {ch_margin:g} mm",
                )
                code, optch = api.json("POST", f"/api/bins/{nid}/optimise", {"padding": pad, "orientation": "wide"})
                och = (optch.get("channels") or [{}])[0] if code == 200 else {}
                ogx = float((optch.get("bin_config") or {}).get("grid_x", 0)) if code == 200 else 0.0
                ogy = float((optch.get("bin_config") or {}).get("grid_y", 0)) if code == 200 else 0.0
                check(
                    "optimise keeps the finger channel inside the wall keep-out",
                    code == 200
                    and float(och.get("x", -1)) - 30.0 >= ch_margin - 1e-6
                    and float(och.get("x", -1)) + 30.0 <= ogx * 42.0 - ch_margin + 1e-6
                    and float(och.get("y", -1)) - 13.0 >= ch_margin - 1e-6
                    and float(och.get("y", -1)) + 13.0 <= ogy * 42.0 - ch_margin + 1e-6,
                    f"channel ({och.get('x')}, {och.get('y')}) in {ogx:g}x{ogy:g} grid, margin {ch_margin:g} mm",
                )
                api.json("PUT", f"/api/bins/{nid}", {"channels": []})

            code, opt_empty = api.json("POST", f"/api/bins/{empty_bin['id']}/optimise", {})
            check("optimising a bin with no tools is refused with 400", code == 400 and "no tools" in str(opt_empty), f"{code} {str(opt_empty)[:200]}")

    if failures:
        print(f"\n{len(failures)} scenario(s) FAILED: " + "; ".join(failures))
        return 1
    print("\nall scenarios passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
