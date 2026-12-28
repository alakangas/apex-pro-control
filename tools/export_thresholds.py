"""Export just the 68 primary threshold pairs from a read-only Engine database."""
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import sqlite3

USAGES = [*range(4, 41), *range(42, 58), 100, *range(135, 140), *range(224, 232), 240]


def export(database, destination, slot=None):
    conn = sqlite3.connect(database.resolve().as_uri() + "?mode=ro", uri=True)
    try:
        fw = conn.execute("SELECT firmware_version FROM physical_devices WHERE product_id=272111120").fetchall()
        if fw != [("4.16.8/4.16.8",)]:
            raise ValueError("This snapshot format requires firmware 4.16.8")
        rows = list(conn.execute("""
            SELECT c.name, c.settings, c.active FROM configurations c
            JOIN devices d ON d.id = c.device_id
            WHERE d.name = 'apex_pro' AND d.product_id = 272111120
              AND c.is_deleted = 0
        """))
    finally:
        conn.close()
    if slot is None:
        selected = [(name, data) for name, data, active in rows if active == 1]
    else:
        selected = [(name, data) for name, data, _ in rows
                    if json.loads(data)["guid"]["bytes"] == [0] * 15 + [slot]]
    if len(selected) != 1:
        raise ValueError("Expected exactly one cached original Apex Pro config")
    name, settings = selected[0]
    profile = json.loads(settings)
    guid = profile["guid"]["bytes"]
    if len(guid) != 16 or any(guid[:-1]) or guid[-1] not in range(1, 6):
        raise ValueError("Cannot identify a numbered onboard profile")
    def table(key):
        rows = sorted((k["hid"], k["h"], k["l"]) for k in profile[key]["keys"])
        if [v[0] for v in rows] != USAGES or not all(
            type(n) is int and 0 <= n <= 255 for row in rows for n in row
        ):
            raise ValueError(f"Unexpected {key} map")
        return rows
    values = table("hall_thresholds")
    secondary = table("second_actuation_thresholds")
    with destination.open("x", encoding="ascii", newline="") as output:
        output.write("APC1610-GG-PRIMARY-v2\n")
        output.write(f"1038:1610,4.16.8,{guid[-1]},{datetime.now(timezone.utc):%Y-%m-%dT%H:%M:%SZ}\n")
        for (usage, high, low), (_, second_high, second_low) in zip(values, secondary):
            output.write(f"{usage},{high},{low},{second_high},{second_low}\n")
    print(f"Cached profile {name!r} exported. This is not a live hardware reading.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--database", type=Path, default=Path(os.environ.get("PROGRAMDATA", "")) /
                        "SteelSeries/GG/apps/engine/db/database.db")
    parser.add_argument("--slot", type=int, choices=range(1, 6),
                        help="Export this numbered cached config instead of GG's active one")
    args = parser.parse_args()
    export(args.database, args.destination, args.slot)
