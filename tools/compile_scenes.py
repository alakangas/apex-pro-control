"""Compile an offline numeric RGB catalogue and model geometry into a local library."""
import argparse
import json
import math
from pathlib import Path
from struct import pack


def rgb(c):
    return bytes(c[k] for k in ("red", "green", "blue"))


def track(t, z, origin, mask=False):
    if t.get("repetitions"):
        raise ValueError("Only continuous foundations are supported")
    offsets = t.get("origin", {})
    x, y = (z["adjusted_" + k] - offsets.get(k, 0)
            - (0 if t.get("is_origin_fixed") else origin.get(k, 0)) for k in "xy")
    distance = {0: abs(x), 1: int(math.hypot(x, y)), 3: abs(y)}[t.get("phase_matrix_shape", 0)]
    grad = t["gradient"]
    if mask:
        m = grad["initial_mask"]
        stops = [(0, bytes([m["opacity"], m["brightness"], 0]))]
        for s in grad.get("sections", []):
            m = s["final_mask"]
            stops.append((stops[-1][0] + s["length"], bytes([m["opacity"], m["brightness"], 0])))
    else:
        stops = sorted(((s["position"], rgb(s["color"])) for s in grad["colors"]), key=lambda p:p[0])
        if len(stops) > 1 and stops[-1][0] < 255:
            stops.append((255, stops[0][1]))
        if stops[0][0]:
            stops.insert(0, (0, stops[0][1]))
    return pack("<HhHB", t.get("duration", 0), t.get("spatial_wavelength", 0),
                min(distance, 65535), len(stops)) + b"".join(bytes([p]) + c for p, c in stops)


def compile_zone(steps, z):
    color = bytes(3)
    foundations = []
    graphics = {}
    provider = 0
    for s in steps:
        graphics.update((g["unique_id"], g) for g in s.get("graphics", []))
        if "per_key_selection_limitation" in s and not any(
            c["x"] == z["bitmap_x"] and c["y"] == z["bitmap_y"]
            for c in s["per_key_selection_limitation"]
        ):
            continue
        if "default_color" in s:
            color = rgb(s["default_color"])
        foundations = s.get("foundations", foundations)
        provider = s.get("unique_effect_type", provider)
    if provider not in (0, 3) or len(foundations) > 1:
        raise ValueError("Unsupported provider or foundation count")
    result = bytes([z["hid_code"]]) + color
    if not foundations:
        return result + bytes([4 if provider else 0])
    f, = foundations
    g = graphics[f["graphic_id"]]
    if not g["has_foreground"] or g.get("type", 0) not in (0, 1):
        raise ValueError("Unsupported graphic")
    kind = 3 if g.get("type", 0) == 1 else 2 if g.get("has_aperture") else 1
    result += bytes([kind, f.get("opacity", 255)])
    for name in ("foreground", "aperture", "background")[:kind]:
        result += track(g[name], z, f.get("origin", {}), name == "aperture")
    return result


def compile_library(catalogue, geometry):
    if catalogue["format"] != "apex-rgb-functional-recipes" or catalogue["format_version"] != 1:
        raise ValueError("Unsupported catalogue")
    presets = catalogue["presets"]
    zones = geometry["zones"]
    result = bytearray(b"APCRGB01")
    result.extend([len(presets), len(zones)])
    for p in presets:
        name = p["key"].encode("ascii")
        result.extend(bytes([len(name)]) + name)
        for z in zones:
            result.extend(compile_zone(p["steps"], z))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("catalogue", "geometry", "destination"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    data = compile_library(*(json.loads(p.read_text(encoding="utf-8")) for p in (args.catalogue, args.geometry)))
    with args.destination.open("xb") as file:
        file.write(data)
