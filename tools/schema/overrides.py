"""Reviewed exceptions keyed by line in the GV companion Markdown.

Page numbers below are physical pages in the corresponding PDF. A blank
cardinality or an unrecognized status in the PDF is not a default value.
"""

import legacy


ROW_PATCHES = {
    # The unversioned Orderanzeige tables retain the formats of rows 9807/9818.
    9954: {"version": "3"},
    9974: {"version": "1"},
    10107: {"version": "3"},
    10117: {"version": "1"},
    # PDF p298: length, status and count are below the baseline of Freitextmeldung.
    15456: dict(format="txt", length="..2048", status="M", cardinality="1"),
    # The rows say DE, but their printed formats are chapter B group formats.
    **{n: {"kind": "DEG"} for n in (15952, 16109, 16285, 16573, 16693, 19411, 19554)},
    16403: dict(kind="DEG", version="1"),
    16406: {"version": "3"},  # Freistellungsbetrag, dictionary line 39098.
    # Both limits wrap in the printed length column (PDF pp363 and 393).
    18594: dict(length="..65535", restrictions="M: wenn DE „Bestätigungscode“ im Bezugs-GV nicht belegt ist. N: sonst"),
    20361: dict(length="..65535", restrictions="M: „Willenserklärung erforderlich“=J O: sonst"),
    # PDF p384 numbers the segment header and the first body row both 1.
    **{n: {"number": i} for i, n in enumerate((19842, 19845, 19846, 19847, 19848, 19849), 2)},
    40021: {"version": "1"},  # Both B.3 and the named D entry (41551) specify v1.
    40567: {"length": "..2"},  # Printed .2; dictionary entry at 40576.
    # Legacy Kann (K) is optional (see change history in FinTS 3.0 Formals).
    44032: {"status": "O"},
    44034: {"status": "O"},
    46202: {"kind": "DE"},  # Named yes/no flag at 41297, also on PDF p827.
}

GROUP_TARGETS = {
    **legacy.GROUP_TARGETS,
    # In Saldenrückmeldung the explicitly printed btg denotes an amount. The
    # separate Überziehung in Kontodetails has a rate table, not a btg format.
    3775: 1401,
    3950: 1401,
    4125: 1401,
    4757: 52193,
    9954: 1459,
    9974: 1639,
    10107: 1459,
    10117: 1639,
    10612: 35742,  # Explicit _V4 suffix on the field name.
    11149: 45284,
    15006: 45309,
    **{n: 1421 for n in (15952, 16109, 16285, 16403, 16573, 16693)},
    16406: 1401,
    18536: 45024,
    19411: 1639,
    19554: 1639,
    # The chapter D headings explicitly identify the corresponding transactions
    # but differ from the field captions in declension or use the verb abrufen.
    24354: 48525,
    24489: 47322,
    25915: 46595,
    26613: 47795,
    26763: 47775,
    30542: 52463,
    32649: 45564,
    34024: 45516,
    34146: 45516,
    35589: 39681,  # Habenszinsatz vs Habenzinsatz.
    35620: 52220,  # Überziehungszinssätze vs Überziehungszinsätze.
    40021: 1493,
    52200: 52220,
}


def repair_definitions(definitions):
    """Restore group boundaries lost or mislabeled in the companion dictionary."""
    legacy.repair_definitions(definitions)
    by_line = {entry["line"]: entry for entry in definitions}
    # Two distinct parameter tables straddle the heading on PDF pp812-813.
    depot = by_line[45284]
    first, second, third = depot["rows"]
    if [r["line"] for r in (first, second, third)] != [45291, 45316, 45320]:
        raise ValueError("unexpected Depotumsätze/Devisenkurse table boundary")
    depot.update(kind="DEG", version="1", rows=[first])
    definitions.append(dict(line=45309, name="Parameter Devisenkurse", kind="DEG",
                            version="1", format=None, length=None, rows=[second, third]))
    # PDF p926 prints Typ: DE, but gives mandatory repeated member rows, no
    # scalar format, and the consuming segment explicitly requires a DEG.
    reports = by_line[52463]
    reports.update(kind="DEG", rows=reports.pop("illustrative_rows"))
    reports.pop("exclusion")
