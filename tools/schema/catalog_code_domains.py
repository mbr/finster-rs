"""Use-site code domains verified outside the business table's restriction column.

Keys are row lines in the Messages business markdown; pages are physical pages
of the companion PDF. Each set constrains a present value, not its presence.
"""

VERIFIED_CODES: dict[int, list[str]] = {
    # HIKAU v1-v3 field 3 (pp64, 67, 69): Quittierung v1, line 49969, p888.
    3183: ["0", "1", "2"],
    3319: ["0", "1", "2"],
    3447: ["0", "1", "2"],
    # HKWEK v1 field 2 (p363): Ergebnis Kundeninteraktion v1, line 38193, p707.
    18592: ["1", "2", "3"],
    # HKDSW v1 field 11 (p463): Rueckgabegrund v1, line 50284, p893.
    23818: ["MD01", "MD06"],
    # HKPVL v1 field 5 (p620): TPP-Rolle v1, line 51860, p917.
    32583: ["1", "2", "3", "9"],
    # HIFPB v1 field 5 (p629): use-site rule at line 33155, p630, requires 9.
    33132: ["9"],
}
