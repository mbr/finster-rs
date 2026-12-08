"""Resolve format identifiers and the cross-manual PIN/TAN dictionary reference."""

import hashlib
from pathlib import Path


# Negative keys denote line numbers in the PIN/TAN companion, not in the GV.
GROUP_TARGETS = {20214: -8335}

# FinTS 3.0 Security PIN/TAN, PDF pp156-157, TAN-Medium-Liste #4. The
# version belongs to the field, not necessarily to its underlying format.
_TAN_MEDIA = (
    (8342, "TAN-Medium-Klasse", "3", "code", "1", "M", "A, G, L, M, S"),
    (8344, "Status", "1", "code", "1", "M", "1, 2, 3, 4"),
    (8348, "Kartennummer", "1", "id", "#", "C", None),
    (8351, "Kartenfolgenummer", "1", "id", "#", "C", None),
    (8354, "Kartenart", "1", "num", "..2", "C", None),
    (8360, "Kontoverbindung Auftraggeber", "3", "ktv", "#", "C", None),
    (8363, "gültig ab", "1", "dat", "#", "C", None),
    (8366, "gültig bis", "1", "dat", "#", "C", None),
    (8369, "TAN-Listennummer", "1", "an", "..20", "C", None),
    (8375, "Bezeichnung des TAN-Mediums", "1", "an", "..32", "C", None),
    (8378, "Mobiltelefonnummer verschleiert", "1", "an", "..35", "C", None),
    (8381, "Mobiltelefonnummer", "1", "an", "..35", "C", None),
    (8384, "SMS-Abbuchungskonto", "1", "kti", "#", "C", None),
    (8399, "Anzahl freie TANs", "1", "num", "..3", "O", None),
    (8400, "Letzte Benutzung", "1", "dat", "8", "O", None),
    (8401, "Freigeschaltet am", "1", "dat", "8", "O", None),
)


def repair_definitions(definitions):
    """Restore dictionary format aliases and import the referenced external group."""
    by_line = {d["line"]: d for d in definitions}
    # GV PDF pp652, 684, 755, 759: the dictionary prints Formatkennung,
    # not Format. Chapter B defines the wire layout once per identifier.
    for line, name, fmt in ((34511, "Adresse", "addr"), (36615, "Betrag", "btg"),
                            (41485, "Kontoverbindung", "ktv"), (41742, "Kreditinstitutskennung", "kik")):
        entry = by_line[line]
        if entry["name"] != name or entry["format"] not in (None, fmt) or entry["rows"]:
            raise ValueError(f"unexpected GV dictionary alias at {line}")
        entry["format"] = fmt

    manual = Path(__file__).resolve().parents[2] / "spec/FinTS_3.0_Security_PINTAN.pdf"
    if hashlib.sha256(manual.read_bytes()).hexdigest() != "77bb5724cb391434cd7188924a1ff89bff040bf340dc49a09c92cdeb4ee7dc3a":
        raise ValueError("PIN/TAN manual changed: recheck TAN-Medium-Liste #4")
    rows = [dict(line=-line, number=i, name=name, version=v, format=fmt,
                 kind="DEG" if fmt in {"ktv", "kti"} else "DE", length=length,
                 status=status, cardinality="1", restrictions=codes)
            for i, (line, name, v, fmt, length, status, codes) in enumerate(_TAN_MEDIA, 1)]
    definitions.append(dict(line=-8335, name="TAN-Medium-Liste", version="4", kind="DEG", rows=rows))
