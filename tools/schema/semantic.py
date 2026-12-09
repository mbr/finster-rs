"""Identify reviewed business dictionary domains by meaning, not wire shape."""

# Exact DE names and dictionary versions, with source line numbers.
CLOSED_CODES = {
    ("quittierung", "1"): ("ReceiptStatus", "012"),  # 49969
    ("ergebnis_kundeninteraktion", "1"): ("CustomerDecision", "123"),  # 38193
    ("rueckgabegrund", "1"): ("DirectDebitReturnReason", ("MD01", "MD06")),  # 50284
    ("tpprolle", "1"): ("ThirdPartyRole", "1239"),  # 51860
    ("sicherheitsklasse", "1"): ("SecurityClass", "01234"),  # 50844
    ("sicherheitsklasse", None): ("SecurityClass", "01234"),  # 4011, 4184, 4493
    ("sepaccode", "1"): ("SepaCancellation", "123"),  # 50628
    ("sepaccode", "2"): ("SepaCancellation", "1234"),  # 50654
    ("kontoauszugsformat", "3"): ("StatementFormat", "123"),  # 41348
    ("unterstuetzte_kontoauszugsformate", "2"): ("StatementFormat", "123"),  # 52419
    ("zeiteinheit", "2"): ("ScheduleUnit", "MW"),  # 54070
    ("wiederanlagekennzeichen", "2"): ("MaturityInstruction", "123"),  # 53696
    ("wiederanlagekennzeichen_bei_prolongation", "2"): (
        "MaturityInstruction",
        "12",
    ),  # 53733
}
CODE_TYPES = {ty for ty, _ in CLOSED_CODES.values()}

# Exact shared chapter B groups and their corresponding field members.
SHARED_GROUPS = {
    1401: ("btg", "1", "Amount", {"wert": "value", "waehrung": "currency"}),
    1421: (
        "kik",
        "1",
        "BankId",
        {"laenderkennzeichen": "country", "kreditinstitutscode": "code"},
    ),
    1459: (
        "ktv",
        "3",
        "NationalAccount",
        {
            "konto_depotnummer": "number",
            "unterkontomerkmal": "subaccount",
            "kreditinstitutskennung": "bank",
        },
    ),
}
SHARED_TYPES = {ty for _, _, ty, _ in SHARED_GROUPS.values()}
