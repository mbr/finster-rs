# HBCI 2.2: Erweiterung PIN/TAN

[Original PDF](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf) · [German transcription](HBCI_Schnittstellenspezifikation_22_PINTAN.md)

The cover identifies the publishers as SIZ – Informatikzentrum der Sparkassenorganisation GmbH, Bonn, and GAD – Gesellschaft für automatisierte Datenverarbeitung eG, Münster. It specifies Version 1.01, Stand 08.05.2002, Bezug: HBCI Version 2.2. The version history is on [physical page 3](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=3). This historical extension is not the FinTS 3.0 PIN/TAN specification and is not repository-authored material.

The [DKB document URL](https://dok-cms.dkb.de/pdf/produkte/geschaeftskunden/HBCI_Schnittstellenspezifikation_22_PINTAN.pdf) timed out. The local PDF was obtained unchanged from [the `go-hbci` mirror at revision `61c8b352`](https://github.com/mitch000001/go-hbci/blob/61c8b3522b31b812e6da9efa78d8b0295e4bee6c/doc/HBCI_Schnittstellenspezifikation_22_PINTAN.pdf), not assembled from search results. The mirror copy is 459,081 bytes; SHA-256: `786a3c4e0a656100237edf7895f1ead9bea076dcb6ef49716a56eb4f6f409604`. No byte comparison with the DKB host was possible.

Each `Seite` heading links to its physical PDF page. There are 77, including blank page 8. Chapter VI starts again at printed page 1 on physical page 9 and ends at printed page 69. The transcription retains the German text layer in fixed-width blocks to preserve field columns, line endings and examples. The numbered figures are also included as PDF crops: their arrows and groupings are not represented by plain text. Consult the PDF for color-coded changes, pictograms and typography.

## Segment definitions

Locations below refer to the layout and its continuation, not to occurrences in examples. All sixteen `Kennung` entries specify `Segmentversion: 1`.

| Kennung  | Abschnitt                      | Physical PDF pages                                              |
| -------- | ------------------------------ | --------------------------------------------------------------- |
| `DKPAE`  | VI.6.1.1 a                     | [55](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=55)    |
| `DIPAES` | VI.6.1.1 c                     | [56](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=56)    |
| `DKTLA`  | VI.6.1.2 a                     | [57](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=57)    |
| `DITLAS` | VI.6.1.2 c                     | [57-58](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=57) |
| `DKTLF`  | VI.6.1.3 a                     | [59](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=59)    |
| `DITLFS` | VI.6.1.3 c                     | [60](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=60)    |
| `DKPSP`  | VI.6.2.1 a                     | [62](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=62)    |
| `DIPSPS` | VI.6.2.1 c                     | [62-63](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=62) |
| `DKPSA`  | VI.6.2.2 a                     | [64](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=64)    |
| `DIPSAS` | VI.6.2.2 c                     | [65](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=65)    |
| `DKTSP`  | VI.6.2.3 a                     | [66](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=66)    |
| `DITSPS` | VI.6.2.3 c                     | [67](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=67)    |
| `DKTAZ`  | VI.6.2.4 a                     | [68](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=68)    |
| `DITAZ`  | VI.6.2.4 b; VI.6.2.4.1         | [68-70](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=68) |
| `DITAZS` | VI.6.2.4.1, Bankparameterdaten | [70](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=70)    |
| `DIPINS` | VI.6.3                         | [73-74](HBCI_Schnittstellenspezifikation_22_PINTAN.pdf#page=73) |

The common `Geschäftsvorfallparameter` fields are defined in HBCI 2.2 itself: chapter IV.6, printed pages 11-12 (physical pages 119-120 of `HBCI22 Final.pdf` in `HBCI_V2.x_FV.zip` from the [FinTS archive](https://www.fints.org/de/spezifikation/archiv)). They are not additional rows in the extension's parameter tables.
