## [Seite 1](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=1)

Bundesverband der Deutschen Volksbanken und Raiffeisenbanken e. V.<br>
Bundesverband deutscher Banken e. V.<br>
Bundesverband Öffentlicher Banken Deutschlands e. V.<br>
Deutscher Sparkassen- und Giroverband e. V.<br>
Verband deutscher Pfandbriefbanken e. V.

Die Deutsche Kreditwirtschaft

FinTS<br>
Financial Transaction<br>
Services

Schnittstellenspezifikation

Messages<br>
Belegungsrichtlinien für Finanzdatenformate<br>
der deutschen Kreditwirtschaft

Herausgeber:<br>
Bundesverband deutscher Banken e.V., Berlin<br>
Deutscher Sparkassen- und Giroverband e.V., Bonn/Berlin<br>
Bundesverband der Deutschen Volksbanken und Raiffeisenbanken e.V., Berlin<br>
Bundesverband Öffentlicher Banken Deutschlands e.V., Berlin

```text
Version: 4.1 FV                   Stand: 20.01.2014                  Final Version
```

## [Seite 2](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=2)

Die vorliegende Schnittstellenspezifikation für eine automatisiert nutzbare multibankfähige
Banking-Schnittstelle (im Folgenden: Schnittstellenspezifikation) wurde im Auftrag der Deutschen Kreditwirtschaft entwickelt. Sie wird hiermit zur Implementation in Kunden- und Kreditinstitutssysteme freigegeben.

Die Schnittstellenspezifikation ist urheberrechtlich geschützt. Zur Implementation in Kunden- und Kreditinstitutssysteme wird interessierten Herstellern unentgeltlich ein einfaches Nutzungsrecht eingeräumt. Im Rahmen des genannten Zwecks darf die Schnittstellenspezifikation auch - in unveränderter Form - vervielfältigt und zu den nachstehenden Bedingungen
verbreitet werden.

Umgestaltungen, Bearbeitungen, Übersetzungen und jegliche Änderung der Schnittstellenspezifikation sind untersagt. Kennzeichnungen, Copyright-Vermerke und Eigentumsangaben
dürfen in keinem Fall geändert werden.

Im Hinblick auf die Unentgeltlichkeit des eingeräumten Nutzungsrechts wird keinerlei Gewährleistung oder Haftung für Fehler der Schnittstellenspezifikation oder die ordnungsgemäße Funktion der auf ihr beruhenden Produkte übernommen. Die Hersteller sind aufgefordert, Fehler oder Auslegungsspielräume der Spezifikation, die die ordnungsgemäße Funktion oder Multibankfähigkeit von Kundenprodukten behindern, der Deutschen Kreditwirtschaft
zu melden. Es wird weiterhin ausdrücklich darauf hingewiesen, dass Änderungen der
Schnittstellenspezifikation durch Die Deutsche Kreditwirtschaft jederzeit und ohne vorherige
Ankündigung möglich sind.

Eine Weitergabe der Schnittstellenspezifikation durch den Hersteller an Dritte darf nur unentgeltlich, in unveränderter Form und zu den vorstehenden Bedingungen erfolgen.

Dieses Dokument kann im Internet abgerufen werden unter http://www.hbci.de.

## [Seite 3](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=3)

```text
Financial Transaction Services (FinTS)                                 Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                             4.1 FV
Kapitel:     Versionsführung                                           Stand:                Seite:
                                                                                20.01.2014              1
```

### Versionsführung

```text
In Versionen vor 3.0 war dieses Dokument Bestandteil der HBCI-Spezifikation.
Das vorliegende Dokument wurde von folgenden Personen erstellt bzw. geändert:
Name     Orga-       Datum       Versi-         Dokumente            Anmerkungen
         ni-                      on
         sation
Stein    SIZ        15.11.2002 4.1 FV FinTS 3.0 Messages - Fi- Änderungen ggü. Vor-
                                      nanzdatenformate.doc     version s. nachfolgenden
                                                               Abschnitt
Mindnich SIZ        29.02.2008 3.0 FinTS_3.0_Messages_Fin Einarbeitung aller veröf-
                                      anzdatenformate_2008- fentlichter Änderungen
                                      02-29_final_version.doc  und Korrekturen bis zum
                                                               16.11.2007
Mindnich SIZ        06.08.2010    3.0     FinTS_3.0_Messages_Fin Einarbeitung aller veröf-
                                          anzdatenformate_2010- fentlichter Änderungen
                                          08-06_final_version.doc und Korrekturen bis zum
                                                                  06.08.2010
Mindnich SIZ        20.01.2014   ohne FinTS_Messages_Finanz Einarbeitung aller veröf-
                                      datenformate_2014-01- fentlichter Änderungen
                                      20-FV.doc             und Korrekturen bis zum
                                                            02.08.2013
```

## [Seite 4](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=4)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:                Kapitel:     Änderungen gegenüber der Vorversion:
               2             20.01.2014
```

### Änderungen gegenüber der Vorversion:

```text
Hinzufügungen und Änderungen sind im Dokument in dieser Farbe und zusätzlich
durch Unterstreichung und einen Randbalken markiert. Löschungen sind aufgrund
der besseren Übersichtlichkeit nur durch einen Randbalken markiert. Falls sich die
Kapitelnummerierung geändert hat, bezieht sich die Kapitelangabe auf die neue
Nummerierung. Aufgrund der umfangreichen Textumstellungen wurden nicht alle
Änderungen markiert.
Veränderungen zum Spezifikationsdokument HBCI 2.2 Releasestand 10.05.2000:
                                                          2
lfd. Kapitel                     Kapitel-       Ken- Art Beschreibung
                                                     1
Nr.                              nummer         nung
 1 DTAUS                         A.1             159   Ä Anpassung des DTAUS an das ab
                                                         01.01.2002 gültige Format
    2 DTAZV                      A.2             159   Ä Anpassung des DTAZV an das ab
                                                         01.07.2003 gültige Format (Änderungen
                                                         im einzelnen s. Kap. A.2)
    3 MT 502                     B.1             161     Anpassung des MT 502 an SWIFT SRG
                                                         2002 und deutsche Market Practice:
                                                           - A:23G: Feld gibt an, ob Neueinrei-
                                                             chung einer Order oder Kopie
                                                           - A:22F: Feld gibt an, ob Wertpapier-
                                                             order oder Zeichnung
                                                           - A:98C: Feld „Erstellungsdatum/-
                                                             uhrzeit“ entfernt
                                                           - B:94B: Neues Codewort eingeführt,
                                                             zur Angabe, dass Börsenplatz vom
                                                             Institut bestimmt werden soll
                                                           - B:22F:
                                                           - Qualifier bei Angabe der Kursfest-
                                                             stellung von TOOR in TRSE umbe-
                                                             nannt; Werte: AUCT (Kassa) und
                                                             CONT (variabel) eingeführt
                                                           - Codewort für Kassa (NOHE) ent-
                                                             fernt
                                                           - Codewort für Market-to-Limit-Order
                                                             (MTLO) eingeführt
                                                           - SLOS entfernt (wird durch STOP bei
                                                             Verkäufen ersetzt)
                                                           - Codewort für Iceberg-Order (ICEB)
                                                             eingeführt
                                                          - Codewort für XETRA Best-Order
                                                             (XBST) eingeführt
                                                          - In Zusammenhang mit dem Sender-
                                                             Code „ZEKR“ sind auch instituts-
                                                             individuelle Codes zulässig
                                                          - Qualifier FIKI von TOOR nach TILI
                                                             (Zeitlimit) verschoben
                                                          - B2:95Q: Als Kennzeichner für Bank

1
        nur zur internen Zuordnung
2
        F = Fehler; Ä = Änderung; K = Klarstellung; E = Erweiterung; L = Löschung
```

## [Seite 5](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=5)

```text
Financial Transaction Services (FinTS)                                          Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                        4.1 FV
Kapitel:           Änderungen gegenüber der Vorversion:                         Stand:                  Seite:
                                                                                         20.01.2014                3

                                                                     2
           lfd. Kapitel                    Kapitel-       Ken- Art Beschreibung
                                                               1
           Nr.                             nummer         nung
                                                                        nur noch BLZ zulässig (Qualifier in
                                                                        95R geändert)
                                                                    - B2:70E: Neue Qualifier PACO (Party
                                                                        Contact) für Telefonnummer, SKDE
                                                                        (Safekeeping Details) für Depot-
                                                                        schlüssel und INCE für Incentive-
                                                                        Merkmal eingefügt
                                                                    - B:36B: Feld für Eingabe der Höchst-
                                                                        zahl bei Stückelung (im Falle einer
                                                                        Iceberg-Order) eingefügt
               4 MT 535                    B.4             F34   K Klarstellung bzgl. Feldtrennung im Feld
                                                                   70E eingefügt
               5 MT 571                    B.6             184   L Format wurde gelöscht, da es vom MT
                                                                   535 ersetzt wird
               6 MT 572                    B.7             184   L Format wurde gelöscht, da es vom MT
                                                                   536 ersetzt wird
               7 MT 940                    B.8             183   Ä Anpassung an SRG 2001:
                                                                    - Feld 28C: Blattnummer 5-stellig an-
                                                                      statt 3-stellig
                                                                    - Feld 61: Neue Buchungsschlüssel für
                                                                      Cash-Management und Lastschrift-
                                                                      posten
                                                                    - Info, dass IBAN in Feld 25 eingestellt
                                                                      werden kann
               8                                           141   Ä Feld 65 „Zukünftige Valutensalden“ kann
                                                                   mehrfach eingestellt werden
               9 MT 942                    B.9             183   Ä Anpassung an SRG 2001:
                                                                    - Feld 28C: Blattnummer 5-stellig an-
                                                                      statt 3-stellig
                                                                    - Ersatz von Feld 13 durch 13D zur An-
                                                                      gabe von Datum und Uhrzeit
                                                                    - Feld 61: neue Buchungsschlüssel für
                                                                      Cash-Management und Lastschrift-
                                                                      posten
                                                                    - Info, dass IBAN in Feld 25 eingestellt
                                                                      werden kann

           Veränderungen zum Spezifikationsdokument FinTS 3.0 Messages - Finanzdaten-
           formate Releasestand 15.11.2002:
                                                                     4
           lfd. Kapitel                    Kapitel-       Ken- Art Beschreibung
                                                               3
           Nr.                             nummer         nung
            1 DTAUS                        A.1.1            -    K Tabelle Variabler Teil 3.Satzabschnitt
                                                                   von Aus Tabelle Variabler Teil, noch 2.
                                                                   Satzabschnitt herausgelöst
               2                           A.1.2                   Anpassung des DTAUS an das ab
                                                                   31.10.2009 gültige Format (Änderungen
                                                                   gegenüber Version gültig ab 01.05.2004
                                                                   s. Kap A.1.2)

           3
                   nur zur internen Zuordnung
           4
                   F = Fehler; Ä = Änderung; K = Klarstellung; E = Erweiterung; L = Löschung
```

## [Seite 6](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=6)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:                Kapitel:     Änderungen gegenüber der Vorversion:
               4             20.01.2014

                                                                     4
           lfd. Kapitel                     Kapitel-       Ken- Art Beschreibung
                                                                3
           Nr.                              nummer         nung
            3                               A.1.3                   Anpassung des DTAUS an das ab
                                                                    01.11.2010 gültige Format (Änderungen
                                                                    gegenüber Version gültig ab 31.10.2009
                                                                    s. Kap A.1.3)
               4 DTAZV                      A.2.2            -    Ä Anpassung des DTAZV an das ab
                                                                    01.05.2004 gültige Format (Änderungen
                                                                    im einzelnen s. Kap. A.3)
           Veränderungen zum Spezifikationsdokument FinTS 3.0 Messages - Finanzdaten-
           formate Releasestand 29.02.2008:
                                                                     6
           lfd. Kapitel                     Kapitel-       Ken- Art Beschreibung
                                                                5
           Nr.                              nummer         nung
            1 DTAZV                         A.2.2            -    Ä Anpassung des DTAZV an das ab
                                                                    01.05.2004 gültige Format (Änderungen
                                                                    im einzelnen s. Kap. A.3)
               2 MT 940                     B.8.2            -    Ä Anpassung an die Änderungen aus dem
                                                                    DFÜ-Abkommen 1.1:
                                                                     - Feld 25: Änderung der Belegung: Va-
                                                                       riante BIC/IBAN durch IBAN (ohne
                                                                       BIC) ersetzt. Erläuterung für die Vari-
                                                                       anten BIC/Kontonummer und IBAN in
                                                                       der Fußnote.
                                                                     - Feld 28C: Änderung der Anzahl der
                                                                       Blattnummern in von bis zu 3- auf bis
                                                                       zu 5-stellig.
                                                                     - Feld 61: Streichung überflüssiger
                                                                       Konstante und Ergänzung der Bu-
                                                                       chungsschlüssel
                                                                       CMI,CMN,CMS,CMT,CMZ und DDT
                                                                       ergänzt.
                                                                     - Feld „62a“: Fehlerbehebung in der
                                                                       Belegung der Konstante in Option F
                                                                       und Option M.
                                                                     - "ECMT" durch "OCMT" in der Fußno-
                                                                       te ersetzt.
                                                                     - Feld "60a": In der Option F und Opti-
                                                                       on M Auszugsnummer beim ersten
                                                                       Auszug auf "000000" gesetzt.
                                                                     - Feld 65: "Zukünftige Valutensalden"
                                                                       von Länge 6 auf n geändert.
                                                                     - Überarbeitung Fußnote zum Feld 86
                                                                       "strukturierte Belegung".
               3 MT 940                     B.8.3            -    Ä Änderungen, die sich durch Einführung
                                                                    der SEPA-Zahlungsverkehrsinstrumente
                                                                    ergeben, insbesondere Überarbeitung
                                                                    der Buchungsschlüssel (eigene Tabelle),
                                                                    Neustrukturierung Feld 86:, Ergänzung
                                                                    SEPA-Geschäftsvorfallscodes etc.

           5
                   nur zur internen Zuordnung
           6
                   F = Fehler; Ä = Änderung; K = Klarstellung; E = Erweiterung; L = Löschung
```

## [Seite 7](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=7)

```text
Financial Transaction Services (FinTS)                                       Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                     4.1 FV
Kapitel:        Änderungen gegenüber der Vorversion:                         Stand:                  Seite:
                                                                                      20.01.2014                5

                                                                  6
           lfd. Kapitel                 Kapitel-       Ken- Art Beschreibung
                                                            5
           Nr.                          nummer         nung
            4 MT 942                    B.9.2            -    Ä Anpassung an die Änderungen aus dem
                                                                DFÜ-Abkommen 1.1:
                                                                 - Ersatz von Feld 13 durch 13D in der
                                                                   Übersicht
                                                                 - Feld 25: Änderung der Belegung: Va-
                                                                   riante BIC/IBAN durch IBAN (ohne
                                                                   BIC) ersetzt. Erläuterung für die Vari-
                                                                   anten BIC/Kontonummer und IBAN in
                                                                   der Fußnote.
                                                                 - Feld 28C: Änderung der Anzahl der
                                                                   Blattnummern in von bis zu 3- auf bis
                                                                   zu 5-stellig.
                                                                 - Feld 61: Streichung überflüssiger
                                                                   Konstante und Ergänzung der Bu-
                                                                   chungsschlüssel
                                                                   CMI,CMN,CMS,CMT,CMZ und DDT
                                                                   ergänzt.
               5 MT 942                 B.9.3            -    Ä Änderungen, die sich durch Einführung
                                                                der SEPA-Zahlungsverkehrsinstrumente
                                                                ergeben, insbesondere Überarbeitung
                                                                der Buchungsschlüssel (eigene Tabelle),
                                                                Neustrukturierung Feld 86:, Ergänzung
                                                                SEPA-Geschäftsvorfallscodes etc.

           Veränderungen zum Spezifikationsdokument FinTS 3.0 Messages - Finanzdaten-
           formate Releasestand 06.08.2010:
                                                                  8
           lfd. Kapitel                 Kapitel-       Ken- Art Beschreibung
                                                             7
           Nr.                          nummer         nung
            1 Gesamtdokument                                   Ä Der Band Finanzdatenformate wir versi-
                                                                 onsübergreifend weitergepflegt.
               2 MT 502                 B.1             420,   Ä Anpassung des MT 502 für Ordertypen
                                                        424      „one-Cancels-Other“, „Trailing Stop“ und
                                                                 „Direkthandel“:
                                                                   - Codewort für One-Cancels-Other-
                                                                      Order (OCOO) eingeführt
                                                                   - Codewort für Trailing-Stop-Order
                                                                      (TRST) eingeführt
                                                                   - Codewort für Direkthandel (DIHA)
                                                                      eingeführt
                                                                  - B1:90a: Zweites Preislimit bzw. Trai-
                                                                      lingabstand eingefügt für OCOO
                                                                      bzw. TRST eingefügt
                                                                  - Beispiele für die Ordertypen OCOO
                                                                      und TRST eingefügt

           7
                nur zur internen Zuordnung
           8
                F = Fehler; Ä = Änderung; K = Klarstellung; E = Erweiterung; L = Löschung
```

## [Seite 8](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=8)

```text
Kapitel:        Version:            Financial Transaction Services (FinTS)
                             4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:                Kapitel:     Änderungen gegenüber der Vorversion:
            6            20.01.2014

                                                                 8
           lfd. Kapitel                 Kapitel-       Ken- Art Beschreibung
                                                            7
           Nr.                          nummer         nung
            3 Anlagen                   C.2                     „Berechnung der Prüfziffer für interne
```

### C.3 Zuordnungsdaten (Kunden-

### C.4 Referenznummer)“, „Länderkennzeichen

```text
                        und Währungscodes“, „Europäische
C.5
                        Kontenadressierung“, „Verweise auf
                        verwendete Dokumente“ aufgenommen.
```

## [Seite 9](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=9)

```text
Financial Transaction Services (FinTS)                                               Version:                    Kapitel:
Dokument: Messages - Finanzdatenformate                                                              4.1 FV
Kapitel:     Dokumentenstruktur                                                      Stand:                      Seite:
                                                                                                 20.01.2014                 7
```

### Dokumentenstruktur

```text
           Das vorliegende Dokument steht in folgendem Bezug zu den anderen Bänden der
           FinTS-Spezifikation:

Hauptdokument                 Formals                  XML Syntax

SEPA                          Messages                 Data Dictionary     XML-Schema
Single Euro Payments Area     Finanzdatenformate
Messages Geschäftsvorfälle
IZV Messages Geschäftsvorfälle

Security HBCI                             Security PIN/TAN
DK-Signaturkarte    Secoder               🖩 chipTAN     📱 mobileTAN
                    Haubner ☺
                    xxxxxxxxxx:
                    xxxxxxxx
                    1  2  3  4  5
                    6  7  8  9  0
                    C  R
```

Dokumenteninhalte, Abkürzungen, Definitionen und Literaturhinweise befinden sich
im FinTS Hauptdokument [Master].

## [Seite 10](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=10)

## [Seite 11](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=11)

```text
Financial Transaction Services (FinTS)                                                Version:                 Kapitel:
Dokument: Messages - Finanzdatenformate                                                              4.1 FV
Kapitel:    Inhaltsverzeichnis                                                        Stand:                   Seite:
                                                                                                20.01.2014                     9
```

### Inhaltsverzeichnis

```text
A.   Einleitung ................................................................................................ 11

B.   Nationale Datenformate ......................................................................... 13

     B.1    DTAUS...................................................................................................... 13
     B.2    DTAZV ...................................................................................................... 38

C.   S.W.I.F.T.-Formate ................................................................................ 111

     C.1    MT 502.................................................................................................... 113
     C.2    MT 513.................................................................................................... 136
     C.3    MT 515.................................................................................................... 149
     C.4    MT 535.................................................................................................... 165
     C.5    MT 536.................................................................................................... 178
     C.6    MT 571.................................................................................................... 187
     C.7    MT 572.................................................................................................... 188
     C.8    MT 940.................................................................................................... 189
     C.9    MT 942.................................................................................................... 229

D.   Anlagen.................................................................................................. 245

     D.1    Börsenplatzcodierungen ......................................................................... 245
     D.2    Berechnung der Prüfziffer für interne Zuordnungsdaten (Kunden-
            Referenznummer) ................................................................................... 247
     D.3    Länderkennzeichen und Währungscodes ............................................... 249
     D.4    Europäische Kontenadressierung ........................................................... 250
     D.5    Verweise auf verwendete Dokumente ..................................................... 256
```

## [Seite 12](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=12)

```text
Kapitel:        Version:            Financial Transaction Services (FinTS)
                             4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:                Kapitel:
           10            20.01.2014
```

## [Seite 13](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=13)

```text
Financial Transaction Services (FinTS)                         Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                     4.1 FV
Kapitel:                                                       Stand:                Seite:
                                                                        20.01.2014              11
```

### A. EINLEITUNG

Dieses Dokument enthält Finanzdatenformate, die in multibankfähigen Online-
banking-Verfahren der deutschen Kreditwirtschaft zwischen Kunde und Bank zur
Anwendung kommen können. Dies sind z.Zt.
• das DFÜ-Abkommen [DFÜ]
• das Sicherheitsverfahren Homebanking-Computer-Interface [HBCI]
• und das Sicherheitsverfahren PIN/TAN [PIN/TAN].

```text
Die konkrete Nutzung der jeweiligen Formate ist vom jeweiligen Verfahren abhängig
und dort beschrieben.
```

## [Seite 14](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=14)

## [Seite 15](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=15)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV              A
Kapitel:         Nationale Datenformate                              Stand:                Seite:
Abschnitt:       DTAUS                                                        20.01.2014              13
```

### B. NATIONALE DATENFORMATE

### B.1 DTAUS

### B.1.1 DTAUS (gültig ab 01.01.2002)

```text
Version: gültig ab 01.01.2002
```

### B.1.1.1 Format

### ♦ Zeichencode<sup>1</sup>

```text
Zugelassen sind
    • die numerischen Zeichen 0 bis 9 (X’30’ - X’39’)
    • die Großbuchstaben A - Z (X’41’ - X’5A’)
    • die Sonderzeichen
         Leerzeichen             „„     = X’20’
         Punkt                   „.“    = X’2E’
         Komma                   „,“    = X’2C’
         Kaufmännisch „und“ „&“ = X’26’
         Trennstrich             „-„    = X’2D’
         Plus-Zeichen            „+“ = X’2B’
         Stern                   „*“    = X’2A’
         Prozent-Zeichen         „%“ = X’25’
         Schrägstrich            „/“    = X’2F’
         Dollar                  „$“ = X’24’
    • sowie die Umlaute Ä, Ö, Ü und das ß. Hierfür gelten die Codierungen „Ä“ =
      X’5B’, „Ö“ = X’5C’, „Ü“ = X’5D’, „ß“ = X’7E’.
    Für den richtigen Ausdruck davon abweichender Zeichen übernehmen die Kredit-
    institute keine Haftung.
    Das Kreditinstitut kann Kleinbuchstaben in Datensätzen in Großbuchstaben konver-
    tieren oder diese Datensätze an den Einreicher zurückgeben; unzulässige Sonder-
    zeichen kann es in Leerzeichen (Blanks) konvertieren.
```

### ♦ Dateiaufbau

```text
Die logische Datei ist wie folgt aufzubauen:
    Datensatz A = Datei-Vorsatz
    Datensatz C = Zahlungsaustauschsatz
    Datensatz E = Datei-Nachsatz
```

Eine logische Datei darf nur Gutschriften oder nur Lastschriften enthalten.

```text
1
    Codierungen gemäß DIN 66003 (Ausgabe Juni 1974), Code Tabelle 2, Deutsche Referenz-
    Version.
```

## [Seite 16](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=16)

```text
Kapitel:                Version:              Financial Transaction Services (FinTS)
               A                       4.1 FV Dokument: Messages - Finanzdatenformate
Seite:                  Stand:               Kapitel:     Nationale Datenformate
               14                 20.01.2014 Abschnitt:   DTAUS
```

### ♦ Datensatz A (Datei-Vorsatz)

Der Datensatz A enthält den Dateiabsender und -empfänger, er ist je logische Datei
nur einmal vorhanden. Der Datensatz A ist 128 Byte lang.

```text
    Feld         Länge Daten-            Inhalt             Erläuterung
                                2
                in Bytes format
         1          4    numerisch       Satzlänge          ‘0128’
         2          1    alpha           Satzart            Konstante "A"
         3          2    alpha           Kennzeichen        Hinweis auf Gutschriften (=G) bzw. Last-
                                         "GK" bzw. "LK"     schriften (=L); (K = Kundendatei)
         4             8     numerisch   Bankleitzahl       Bankleitzahl des Kreditinstituts (Datei-
                                                            empfänger)
         5             8     numerisch   X’30’              -
         6            27     alpha       Kundenname         Dateiabsender
         7             6     numerisch   Datum              Dateierstellungsdatum (TTMMJJ)
         8             4     ------      X’20’
         9            10     numerisch   Kontonummer        Empfänger/Absender Kunde, max 10 Stel-
                                                            len. Über dieses Konto wird der Gegenwert
                                                            verrechnet.
     10               10     numerisch   Referenznum-       Angabe freigestellt
                                         mer des Einrei-
                                         chers
     11a              15     alpha       X'20'         Reserve
     11b               8     alpha       Ausführungs-  Angabe freigestellt. Nicht jünger als Datei-
                                         datum         erstellungsdatum (Feld A7), jedoch höchs-
                                         (TTMMJJJJ)    tens 15 Kalendertage über Erstellungsda-
                                                       tum aus Feld A7. Soweit in diesem Daten-
                                                       feld ein Ausführungstermin angegeben wird,
                                                       ist zu beachten, dass der in den Sonderbe-
                                                       dingungen genannte Nachweiszeitraum von
                                                       mindestens 10 Kalendertagen erst ab dem
                                                       genannten Ausführungstermin zu berech-
                                                       nen ist.
     11c              24     alpha       X’20’         Reserve
     12                1     alpha       Währungskenn- 1 = Euro
                                         zeichen
                      128

2
         alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen X'20')
         numerisch = numerische Daten, ungepackt (rechtsbündig mit vorlaufenden Nullen X’30’)
```

## [Seite 17](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=17)

```text
Financial Transaction Services (FinTS)                                        Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                    4.1 FV               A
Kapitel:          Nationale Datenformate                                      Stand:                Seite:
Abschnitt:        DTAUS                                                                20.01.2014              15
```

### ♦ Datensatz C (Zahlungsaustauschsatz)

```text
Der Datensatz C enthält Einzelheiten über die auszuführenden Aufträge (Gutschrif-
ten bzw. Lastschriften). Er gliedert sich in einen konstanten und einen variablen
Teil.

    1. Konstanter Teil, 1. Satzabschnitt
        Feld    Länge Daten-          Inhalt            Erläuterung
               in Bytes format
         1         4    numerisch     Satzlänge         konstanter Teil 187 Bytes + Erweiterungs-
                                                                                           3
                                                        teil(e) zu 29 Bytes, max. ‘0622’
         2        1     alpha         Satzart           Konstante "C"
         3        8     numerisch     Bankleitzahl      erstbeteiligtes Kreditinstitut, freigestellt
         4        8     numerisch     Bankleitzahl      endbegünstigtes Kreditinstitut/Zahlstelle
         5       10     numerisch     Kontonummer       Überweisungsempfänger/Zahlungs-
                                                        pflichtiger, rechtsbündig, nicht belegte Stellen
                                                        Null
         6       13     numerisch     interne Kunden- 1. Byte = 0; 2.-12. Byte = Interne Kunden-
                                      nummer          nummer oder Nullen; 13. Byte = 0
        7a        2     numerisch     Textschlüssel   Kennzeichnung der Zahlungsart und Text-
                                                      schlüsselergänzungen gemäß Anlage
        7b        3     numerisch     Textschlüssel-
                                      ergänzung
         8        1     -             X'20'           bankinternes Feld
                                          4
         9       11     numerisch     Null            Reserve, rechtsbündig
        10        8     numerisch     Bankleitzahl    erstbeauftragtes Institut/erste Inkassostelle
        11       10     numerisch     Kontonummer     Auftraggeber/Zahlungsempfänger, rechts-
                                                      bündig, nicht belegte Stellen Null
        12       11     numerisch     Betrag in Euro   rechtsbündig
                                      einschl. Nach-
                                      kommastellen
         13       3     -             X '20'          Reserve
        14a      27     alpha         Name            Überweisungsempfänger/Zahlungspflich-
                                                      tiger, linksbündig
        14b       8     -             X’20’           Leerzeichen, nur zur Abgrenzung des Satz-
                                                      abschnitts (darf keine Daten enthalten)
                 128

    3
         Die nur zur Abgrenzung des jeweiligen Satzabschnitts dienenden Felder des variablen Teils eines
         Datensatzes (Felder C 23, C 32, C 41, C 50, C 53) sind somit in der Satzlängenangabe nicht zu
         berücksichtigen.
    4
         Feld kann bankseitig mit dem DM-Betrag zur Information belegt sein.
```

## [Seite 18](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=18)

```text
Kapitel:        Version:             Financial Transaction Services (FinTS)
            A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           16            20.01.2014 Abschnitt:   DTAUS

            Feld    Länge Daten-           Inhalt             Erläuterung
                   in Bytes format
             15       27    alpha          Name          Überweisender/Zahlungsempfänger (links-
                                                         bündig), es sind möglichst kurze Bezeich-
                                                         nungen zu verwenden
             16          27    alpha       Verwendungs- Es sind möglichst kurze Angaben zu ma-
                                           zweck         chen. Linksbündig sind solche Angaben un-
                                                         terzubringen, auf die der Begünstigte bei
                                                         Überweisungen möglicherweise zuzugreifen
                                                         beabsichtigt (z.B. Bausparkonto, Versiche-
                                                         rungs-, Rechnungsnummer) oder die der
                                                         Zahlungsempfänger bei Lastschriften benö-
                                                         tigt, falls die Zahlung als unbezahlt bzw. un-
                                                         anbringlich zurückgeleitet wird.
            17a          1     alpha       Währungskenn- 1 = Euro
                                           zeichen
            17b          2     -           X’20’         Reserve
             18          2     numerisch   Erweiterungs-      00 = es folgt kein Erweiterungsteil
                                           zeichen            01-15 = Anzahl der Erweiterungsteile

           2. Variabler Teil, noch 2. Satzabschnitt
           Der variable Teil bildet mit dem konstanten Teil eine Einheit. Er ist nur dann vor-
           handen, wenn die Datenfelder im konstanten Teil für die Aufnahme von Infor-
           mationen nicht ausreichen. Maximal können bis zu 6 Satzabschnitte für den Daten-
           satz C belegt sein. Es können vorkommen: 1 Erweiterungsteil für „Begünstigter“
           bzw. „Zahlungspflichtiger“ (01), 13 Erweiterungsteile für „Verwendungszweck“ (alle
           02) und 1 Erweiterungsteil für „Überweisender“ bzw. „Zahlungsempfänger“ (03). Bei
           Rücküberweisungen und Rücklastschriften wird der Inhalt von Erweiterungsteilen
           nicht angegeben. Alle für die Bearbeitung derartiger Rücküberweisungen und Rück-
           lastschriften erforderlichen Verwendungszweckangaben sind daher vom Zahlungs-
           empfänger bzw. Überweisenden im konstanten Teil des Datensatzes C (Feld C 16)
           unterzubringen.

            Feld    Länge Daten-           Inhalt             Erläuterung
                   in Bytes format
             19        2    numerisch      Kennzeichen        01 = Name des Begünstigten/Zahlungs-
                                           des Erweite-       pflichtigen
                                           rungsteils         02 = Verwendungszweck
                                                              03 = Name des Überweisenden bzw. Zah-
                                                              lungsempfänger
             20          27    alpha       Begünstigter       linksbündig
                                           bzw. Zahlungs-
                                           pflichtiger/Ver-
                                           wendungs-
                                           zweck/Überwei-
                                           sender bzw.
                                           Zahlungsem-
                                           pfänger
             21          2     numerisch   Kennzeichen      (wie Feld 19)
                                           des Erweite-
                                           rungsteils
             22          27    alpha       Daten Erweite- (wie Feld 20)
                                           rungsteil
             23          11    alpha       X’20’            Leerzeichen, nur zur Abgrenzung des Satz-
                                                            abschnitts (darf keine Daten enthalten)
```

## [Seite 19](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=19)

```text
Financial Transaction Services (FinTS)                                 Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                             4.1 FV              A
Kapitel:       Nationale Datenformate                                  Stand:                Seite:
Abschnitt:     DTAUS                                                            20.01.2014              17

              Feld    Länge Daten-        Inhalt            Erläuterung
                     in Bytes format
                        128

              Feld    Länge Daten-        Inhalt            Erläuterung
                     in Bytes format
               24        2    numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               25      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               26       2     numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               27      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               28       2     numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               29      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               30       2     numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               31      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               32      12     alpha       X’20’             nur zur Abgrenzung des Satzabschnitts
                                                            (darf keine Daten enthalten)
                       128
             Für darüber hinaus noch erforderliche Erweiterungsteile stehen der 4. - 6. Satzab-
             schnitt noch zur Verfügung. Der Aufbau des 4. + 5. Satzabschnitts entspricht dem
             des 3. Satzabschnitts, Satzabschnitt 6 enthält nur einen Erweiterungsteil.
```

## [Seite 20](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=20)

```text
Kapitel:             Version:              Financial Transaction Services (FinTS)
             A                      4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:               Kapitel:     Nationale Datenformate
            18                 20.01.2014 Abschnitt:   DTAUS
```

### ♦ Datensatz E (Datei-Nachsatz)

```text
Der Datensatz E dient der Abstimmung; er ist je logische Datei nur einmal vor-
handen.

  Feld        Länge Daten-            Inhalt             Erläuterungen
             in Bytes format
      1          4    numerisch       Satzlänge          ‘0128’
      2          1    alpha           Satzart            Konstante "E"
      3          5    alpha           X'20'              Reserve
      4          7    numerisch       Anzahl der Da- Abstimm-Daten
                                      tensätze C
      5            13     numerisch   Null               Reserve, rechtsbündig
      6            17     numerisch   Summe der          Abstimm-Unterlage
                                      Kontonummern
                                      der Begünstig-
                                      ten/Zahlungs-
                                      pflichti-
                                      gen/Scheck-
                                      aussteller (Feld 5
                                      der Datensätze
                                      C)
      7            17     numerisch   Summe der          Abstimm-Unterlage
                                      Bankleitzahlen
                                      der Kreditinsti-
                                      tute der Begün-
                                      stigten/Zahlstel-
                                      len/bezogenen
                                      Kreditinstitute
                                      (Feld 4 der Da-
                                      tensätze C)
      8            13     numerisch   Summe der Eu- Abstimm-Unterlage
                                      ro-Beträge aus
                                      den Datensätzen
                                      C (Feld 12)
      9            51     alpha       X'20'              Leerzeichen, nur zur Abgrenzung des Satz-
                                                         abschnitts (darf keine Daten enthalten)
                   128
```

### B.1.1.2 Anlage: Erläuterungen für die kundenseitige Belegung der Felder 7a und 7b

```text
des Datensatzes C
           Zur Kennzeichnung der Zahlungsart sind vom Kreditgewerbe einheitliche Text-
           schlüssel festgelegt worden. Soweit für einzelne Gutschriftsarten besondere Text-
           schlüssel vorgesehen wurden, sind diese unbedingt zu verwenden. Dies gilt vor al-
           lem für Lohn-, Gehalts- oder Rentengutschriften (Textschlüssel „53“) und für ver-
           mögenswirksame Leistungen (Textschlüssel „54“). Öffentliche Kassen können die
           von ihnen überwiesenen Löhne und Gehälter mit dem Textschlüssel ‘56’ kenn-
           zeichnen.
           Somit können folgende Belegungen der Datenfelder 7a und 7b vorkommen:
```

## [Seite 21](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=21)

```text
Financial Transaction Services (FinTS)                                            Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                        4.1 FV               A
Kapitel:           Nationale Datenformate                                         Stand:                Seite:
Abschnitt:         DTAUS                                                                   20.01.2014              19

                   Text-   Textschlüssel- Erläuterung                                                Inhalt des
                 schlüssel   ergänzung                                                              Datenfeldes 7
                  Feld 7a      Feld 7b
                                    A
                    04          000       Lastschrift                                                    ‘04000’
                                          (Abbuchungsauftragsverfahren)
                                    A
                    05          000       Lastschrift                                                    ‘05000’
                                          (Einzugsermächtigungsverfahren)
                    05           005      Lastschrift aus POS-Verfügung                                  ‘05005’
                                          electronic cash
                    05           006      Lastschrift POS-Verfügung (mit ausländi-                       ‘05006’
                                          schen Karten)-Maestro
                                    5
                    05          008       Lastschrift aus Kreditkartenumsätzen                           ‘05008’
                                    A
                    05          015       Lastschrift aus POS-Verfügung-POZ                              ‘05015’
                    05           200      Geldkarte-Lastschrift zum Einzug der                           ‘05200’
                                          Geldkarten-Umsätze durch den Händ-
                                          ler/die Händlerbank zu Lasten Händler-
                                          bank/der Verrechnungsbank der Händler-
                                          bank-Evidenzzentrale
                                    A
                    51          000       Überweisungsgutschrift                                         ‘51000’
                                          (z.B. kommerzielle Zahlung)
                                    A
                    53          000       Lohn-, Gehalts-, Renten-Gutschrift                             ‘53000’
                                    C
                    54          XXJ       VL mit Sparzulage                                              ‘54XXJ’
                    56           000      Bezüge öffentlicher Kassen                                     ‘56000’
```

### B.1.1.3 Anlage: Kontrollmaßnahmen (Plausibilitäts- und Feldinhaltsprüfungen)

```text
Die Datensätze C sind wie folgt maschinell zu prüfen:
    Feld                              Inhalt                            Datenformat
    Bankleitzahl des Kreditinsti-     auf Existenz der Bankleitzahl numerisch
    tuts des Begünstig-               lt. Bankleitzahlenverzeichnis
    ten/Zahlstelle (Feld C 4)         der Deutschen Bundesbank,
                                      erste Stelle ungleich 0 oder 9
    Kontonummer des Begün-            Rest ungleich Null             numerisch
    stigten/Zahlungspflichtigen
    (Feld C 5)
    interne Kundennummer (Feld        1. Byte gleich Null               numerisch
    C 6)
                                                         6
    Textschlüssel                     - gleich 04, 05, 09             numerisch
    - Lastschriften                   - gleich 51-54, 56, 59, 65, 67-
    - Gutschriften (Feld C 7a)        69

A
      Sofern es sich bei dem Auftraggeber der Zahlung/Zahlungsempfänger um einen Gebietsfremden
      im Sinne der Außenwirtschaftsverordnung handelt, sollte die Textschlüsselergänzung „000“ durch
      „888“ ersetzt werden.
5
      Nur für Kreditkartenorganisationen zugelassen.
A
      Sofern es sich bei dem Auftraggeber der Zahlung/Zahlungsempfänger um einen Gebietsfremden
      im Sinne der Außenwirtschaftsverordnung handelt, sollte die Textschlüsselergänzung „000“ durch
      „888“ ersetzt werden.
C
      Die Buchstaben „XX“ sind wahlweise durch „00“ oder durch den jeweiligen %-Satz der Sparzulage,
      der Buchstabe „J“ durch die letzte Ziffer des Jahres, für das die Leistung gelten soll, zu ersetzen.
      Beispiel: Bei einer Zahlung für 1997 mit 10%iger Sparzulage lautet die korrekte Belegung des Da-
      tenfeldes 7: „54007“ oder „54107“.
6
      Textschlüssel 09, 59, 67 bis 69 nur bei bankseitig ausgelieferten Dateien.
```

## [Seite 22](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=22)

```text
Kapitel:        Version:            Financial Transaction Services (FinTS)
            A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           20            20.01.2014 Abschnitt:   DTAUS

           Bankleitzahl des überweisen-     1. Stelle ungleich 0 oder 9     numerisch
           den Kreditinstituts/der ersten
           Inkassostelle des Einreichers
           (Feld C 10)
           Kontonummer des Überwei-         ungleich Null                   numerisch
           senden/Zahlungsempfängers
           (Feld C 11)
           Betrag (Feld C 12)               ungleich Null                   numerisch
           Name des Begünstig-              ungleich X’20’                  alpha
           ten/Zahlungspflichtigen/Textk
           onstante (Feld C 14)
           Name des Überweisenden/          ungleich X’20’                  alpha
           Zahlungsempfängers/Text-
           konstante (Feld C 15)
           Währungskennzeichen (Feld        „1“ = Euro                      alpha
           C 17a)
           Erweiterungskennzeichen          gleich 00-15                    numerisch
           (Feld C 18)
           Kennzeichen des Erweite-         gleich 01, 02 oder 03 in auf-   numerisch
           rungsteils (Feld C 19; C 21;     steigender Reihenfolge
           C 24; C 26 usw., variabler
           Teil)
           Zulässige Nutzung der Erwei-     max. 1 mal 01
           terungsteile                     max. 13 mal 02
                                            max. 1 mal 03

           Die Kontrollsummen aus der Addition der Stückzahl der Datensätze C, der Felder
           „Betrag“ (C 12), „Kontonummer des Begünstigten/Zahlungspflichtigen/Scheckaus-
           stellers“ (C 5) und „Bankleitzahl des Kreditinstituts des Begünstigten/Zahlstelle/des
           bezogenen Kreditinstituts“ (C 4) müssen mit den Angaben im Datensatz E überein-
           stimmen.
```

## [Seite 23](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=23)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV              A
Kapitel:         Nationale Datenformate                              Stand:                Seite:
Abschnitt:       DTAUS                                                        20.01.2014              21
```

### B.1.2 DTAUS (gültig ab 31.10.2009)

```text
Version: gültig ab 31.10.2009
Änderungen gegenüber der Vorversion (Stand 1. Januar 2002) :
    •    Einfügen diverser Textschlüssel und Textschlüsselergänzungen in den Fel-
         dern 7a und 7b im Datensatz C
    •    Einfügen der Textschlüssel 53 , und 54 in der Anlage „Kontrollmaßnahmen“
```

### B.1.2.1 Format

### ♦ Zeichencode<sup>7</sup>

```text
Zugelassen sind
    • die numerischen Zeichen 0 bis 9 (X’30’ - X’39’)
    • die Großbuchstaben A - Z (X’41’ - X’5A’)
    • die Sonderzeichen
            Leerzeichen           „„    = X’20’
            Punkt                 „.“   = X’2E’
            Komma                 „,“   = X’2C’
            Kaufmännisch „und“    „&“   = X’26’
            Trennstrich           „-„   = X’2D’
            Schrägstrich          „/“   = X’2F’
            Plus-Zeichen          „+“   = X’2B’
            Stern                 „*“   = X’2A’
            Dollar                „$“   = X’24’
            Prozent-Zeichen       „%“   = X’25’

    • sowie die Umlaute Ä, Ö, Ü und das ß. Hierfür gelten die Codierungen „Ä“ =
      X’5B’, „Ö“ = X’5C’, „Ü“ = X’5D’, „ß“ = X’7E’.
    Für den richtigen Ausdruck davon abweichender Zeichen übernehmen die Kredit-
    institute keine Haftung.
    Das Kreditinstitut kann Kleinbuchstaben in Datensätzen in Großbuchstaben konver-
    tieren oder diese Datensätze an den Einreicher zurückgeben bzw. zurückweisen;
    unzulässige Sonderzeichen kann es in Leerzeichen (Blanks) konvertieren.
```

### ♦ Dateiaufbau

```text
Die logische Datei ist wie folgt aufzubauen:
    Datensatz A = Datei-Vorsatz
    Datensatz C = Zahlungsaustauschsatz
    Datensatz E = Datei-Nachsatz
```

Eine logische Datei darf nur Gutschriften oder nur Lastschriften enthalten.

```text
7
    Codierungen gemäß DIN 66003 (Ausgabe Juni 1974), Code Tabelle 2, Deutsche Referenz-
    Version.
```

## [Seite 24](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=24)

```text
Kapitel:                Version:              Financial Transaction Services (FinTS)
               A                       4.1 FV Dokument: Messages - Finanzdatenformate
Seite:                  Stand:               Kapitel:     Nationale Datenformate
               22                 20.01.2014 Abschnitt:   DTAUS
```

### ♦ Datensatz A (Datei-Vorsatz)

Der Datensatz A enthält den Dateiabsender und -empfänger, er ist je logische Datei
nur einmal vorhanden. Der Datensatz A ist 128 Byte lang.

```text
    Feld         Länge Daten-            Inhalt             Erläuterung
                                8
                in Bytes format
         1          4    numerisch       Satzlänge          ‘0128’
         2          1    alpha           Satzart            Konstante "A"
         3          2    alpha           Kennzeichen        Hinweis auf Gutschriften (=G) bzw. Last-
                                         "GK" bzw. "LK"     schriften (=L); (K = Kundendatei)
         4             8     numerisch   Bankleitzahl       Bankleitzahl des Kreditinstituts (Datei-
                                                            empfänger)
         5             8     numerisch   X’30’              -
         6            27     alpha       Kundenname         Dateiabsender
         7             6     numerisch   Datum              Dateierstellungsdatum (TTMMJJ)
         8             4     ------      X’20’
         9            10     numerisch   Kontonummer        Empfänger/Absender Kunde, max 10 Stel-
                                                            len. Über dieses Konto wird der Gegenwert
                                                            verrechnet.
     10               10     numerisch   Referenznum-       Angabe freigestellt
                                         mer des Einrei-
                                         chers
     11a              15     alpha       X'20'         Reserve
     11b               8     alpha       Ausführungs-  Angabe freigestellt. Nicht jünger als Datei-
                                         datum         erstellungsdatum (Feld A7), jedoch höchs-
                                         (TTMMJJJJ)    tens 15 Kalendertage über Erstellungsda-
                                                       tum aus Feld A7. Soweit in diesem Daten-
                                                       feld ein Ausführungstermin angegeben wird,
                                                       ist zu beachten, dass der in den Sonderbe-
                                                       dingungen genannte Nachweiszeitraum von
                                                       mindestens 10 Kalendertagen erst ab dem
                                                       genannten Ausführungstermin zu berech-
                                                       nen ist.
     11c              24     alpha       X’20’         Reserve
     12                1     alpha       Währungskenn- 1 = Euro
                                         zeichen
                      128

8
         alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen X'20')
         numerisch = numerische Daten, ungepackt (rechtsbündig mit vorlaufenden Nullen X’30’)
```

## [Seite 25](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=25)

```text
Financial Transaction Services (FinTS)                                         Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                     4.1 FV              A
Kapitel:           Nationale Datenformate                                      Stand:                Seite:
Abschnitt:         DTAUS                                                                20.01.2014              23
```

### ♦ Datensatz C (Zahlungsaustauschsatz)

```text
Der Datensatz C enthält Einzelheiten über die auszuführenden Aufträge (Gutschrif-
ten bzw. Lastschriften). Er gliedert sich in einen konstanten und einen variablen
Teil.

    1. Konstanter Teil, 1. Satzabschnitt
         Feld    Länge Daten-          Inhalt            Erläuterung
                in Bytes format
          1         4    numerisch     Satzlänge       konstanter Teil 187 Bytes + Erweiterungs-
                                                                                          9
                                                       teil(e) zu 29 Bytes, max. ‘0622’
          2        1     alpha         Satzart         Konstante "C"
          3        8     numerisch     Bankleitzahl    erstbeteiligtes Kreditinstitut, freigestellt
          4        8     numerisch     Bankleitzahl    Kreditinstitut des Begünstigten/Zahlstelle
          5       10     numerisch     Kontonummer     Begünstigter/Zahlungspflichtiger, rechts-
                                                       bündig, nicht belegte Stellen Null
          6       13     numerisch     interne Kunden- 1. Byte = 0; 2.-12. Byte = Interne Kunden-
                                       nummer          nummer oder Nullen; 13. Byte = 0
         7a        2     numerisch     Textschlüssel   Kennzeichnung der Zahlungsart und Text-
                                                       schlüsselergänzungen gemäß Anlage
         7b        3     numerisch     Textschlüssel-
                                       ergänzung
          8        1     -             X'20'           bankinternes Feld
                                           10
          9       11     numerisch     Null            Reserve, rechtsbündig
         10        8     numerisch     Bankleitzahl    überweisendes Kreditinstitut//erste Inkasso-
                                                       stelle
         11       10     numerisch     Kontonummer     Überweisender/Zahlungsempfänger,,
                                                       rechtsbündig, nicht belegte Stellen Null
         12       11     numerisch     Betrag in Euro   rechtsbündig
                                       einschl. Nach-
                                       kommastellen
          13       3     -             X '20'          Reserve
         14a      27     alpha         Name            Begünstigter/Zahlungspflichtiger, linksbün-
                                                       dig
         14b       8     -             X’20’           Leerzeichen, nur zur Abgrenzung des Satz-
                                                       abschnitts (darf keine Daten ent/halten)
                  128

    9
          Die nur zur Abgrenzung des jeweiligen Satzabschnitts dienenden Felder des variablen Teils eines
          Datensatzes (Felder C 23, C 32, C 41, C 50, C 53) sind somit in der Satzlängenangabe nicht zu
          berücksichtigen.
    10
          Feld kann bankseitig mit dem DM-Betrag zur Information belegt sein.
```

## [Seite 26](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=26)

```text
Kapitel:        Version:             Financial Transaction Services (FinTS)
            A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           24            20.01.2014 Abschnitt:   DTAUS

            Feld    Länge Daten-           Inhalt             Erläuterung
                   in Bytes format
             15       27    alpha          Name          Überweisender/Zahlungsempfänger (links-
                                                         bündig), es sind möglichst kurze Bezeich-
                                                         nungen zu verwenden
             16          27    alpha       Verwendungs- Es sind möglichst kurze Angaben zu ma-
                                           zweck         chen. Die Angaben haben sich ausschließ-
                                                         lich auf den jeweiligen Zahlungsverkehrs-
                                                         vorgang zu beziehen. Am Anfang dieses
                                                         Feldes sind linksbündig solche Angaben un-
                                                         terzubringen, auf die der Überweisungs-
                                                         empfänger/ Zahlungspflichtige möglicher-
                                                         weise maschinell zuzugreifen beabsichtigt
                                                         oder die der Zahlungsempfänger bei Last-
                                                         schriften benötigt, falls die Zahlung als un-
                                                         bezahlt bzw. unanbringlich an ihn zurückge-
                                                         leitet wird.
            17a          1     alpha       Währungskenn- 1 = Euro
                                           zeichen
            17b          2     -           X’20’         Reserve
             18          2     numerisch   Erweiterungs-      00 = es folgt kein Erweiterungsteil
                                           zeichen            01-15 = Anzahl der Erweiterungsteile

           2. Variabler Teil, noch 2. Satzabschnitt
           Der variable Teil bildet mit dem konstanten Teil eine Einheit. Er ist nur dann vor-
           handen, wenn die Datenfelder im konstanten Teil für die Aufnahme von Infor-
           mationen nicht ausreichen. Maximal können bis zu 6 Satzabschnitte für den Daten-
           satz C belegt sein. Es können vorkommen: 1 Erweiterungsteil für „Begünstigter“
           bzw. „Zahlungspflichtiger“ (01), 13 Erweiterungsteile für „Verwendungszweck“ (alle
           02) und 1 Erweiterungsteil für „Überweisender“ bzw. „Zahlungsempfänger“ (03).

            Feld    Länge Daten-           Inhalt             Erläuterung
                   in Bytes format
             19        2    numerisch      Kennzeichen      01 = Name des Begünstigten/Zahlungs-
                                           des Erweite-     pflichtigen
                                           rungsteils       02 = Verwendungszweck
                                                            03 = Name des Überweisenden bzw. Zah-
                                                            lungsempfänger
             20          27    alpha       Begünstigter     Linksbündig. Bei Rücküberweisungen und
                                           bzw. Zahlungs- Rücklastschriften kann der Inhalt von Erwei-
                                           pflichtiger/Ver- terungsteilen von den Banken auf dem Be-
                                           wendungs-        leg unter "Verwendungszweck" grundsätz-
                                           zweck/Überwei- lich nicht angegeben werden. Alle
                                           sender bzw.      für die Bearbeitung derartiger Rückbelege
                                           Zahlungsem-      erforderlichen Verwendungszweckangaben
                                           pfänger          sind daher vom Zahlungsempfänger bzw.
                                                            Überweisenden im konstanten Teil des Da-
                                                            tensatzes C unterzubringen (siehe
                                                            Erläuterungen zu Feld C 16).
             21          2     numerisch   Kennzeichen      (wie Feld 19)
                                           des Erweite-
                                           rungsteils
             22          27    alpha       Daten Erweite- (wie Feld 20)
                                           rungsteil
```

## [Seite 27](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=27)

```text
Financial Transaction Services (FinTS)                                 Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                             4.1 FV              A
Kapitel:       Nationale Datenformate                                  Stand:                Seite:
Abschnitt:     DTAUS                                                            20.01.2014              25

              Feld    Länge Daten-        Inhalt            Erläuterung
                     in Bytes format
               23       11    alpha       X’20’             Leerzeichen, nur zur Abgrenzung des Satz-
                                                            abschnitts (darf keine Daten enthalten)
                       128

Variabler Teil, 3. Satzabschnitt:
              Feld    Länge Daten-        Inhalt            Erläuterung
                     in Bytes format
               24        2    numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               25      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               26       2     numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               27      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               28       2     numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               29      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               30       2     numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               31      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               32      12     alpha       X’20’             nur zur Abgrenzung des Satzabschnitts
                                                            (darf keine Daten enthalten)
                       128
             Für darüber hinaus noch erforderliche Erweiterungsteile stehen der 4. - 6. Satzab-
             schnitt noch zur Verfügung. Der Aufbau des 4. + 5. Satzabschnitts entspricht dem
             des 3. Satzabschnitts, Satzabschnitt 6 enthält nur einen Erweiterungsteil.
```

## [Seite 28](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=28)

```text
Kapitel:             Version:              Financial Transaction Services (FinTS)
             A                      4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:               Kapitel:     Nationale Datenformate
            26                 20.01.2014 Abschnitt:   DTAUS
```

### ♦ Datensatz E (Datei-Nachsatz)

```text
Der Datensatz E dient der Abstimmung; er ist je logische Datei nur einmal vor-
handen.

  Feld        Länge Daten-            Inhalt             Erläuterungen
             in Bytes format
      1          4    numerisch       Satzlänge          ‘0128’
      2          1    alpha           Satzart            Konstante "E"
      3          5    alpha           X'20'              Reserve
      4          7    numerisch       Anzahl der Da- Abstimm-Daten
                                      tensätze C
      5            13     numerisch   Null               Reserve, rechtsbündig
      6            17     numerisch   Summe der          Abstimm-Unterlage
                                      Kontonummern
                                      der Begünstig-
                                      ten/Zahlungs-
                                      pflichti-
                                      gen/Scheck-
                                      aussteller (Feld 5
                                      der Datensätze
                                      C)
      7            17     numerisch   Summe der          Abstimm-Unterlage
                                      Bankleitzahlen
                                      der Kreditinsti-
                                      tute der Begün-
                                      stigten/Zahlstel-
                                      len/bezogenen
                                      Kreditinstitute
                                      (Feld 4 der Da-
                                      tensätze C)
      8            13     numerisch   Summe der Eu- Abstimm-Unterlage
                                      ro-Beträge aus
                                      den Datensätzen
                                      C (Feld 12)
      9            51     alpha       X'20'              Leerzeichen, nur zur Abgrenzung des Satz-
                                                         abschnitts (darf keine Daten enthalten)
                   128
```

### B.1.2.2 Anlage: Erläuterungen für die kundenseitige Belegung der Felder 7a und 7b

```text
des Datensatzes C
           Zur Kennzeichnung der Zahlungsart sind vom Kreditgewerbe einheitliche Text-
           schlüssel festgelegt worden. Soweit für einzelne Gutschriftsarten besondere Text-
           schlüssel vorgesehen wurden, sind diese unbedingt zu verwenden. Dies gilt vor al-
           lem für Lohn-, Gehalts- oder Rentengutschriften (Textschlüssel „53“) und für ver-
           mögenswirksame Leistungen (Textschlüssel „54“). Öffentliche Kassen können die
           von ihnen überwiesenen Löhne und Gehälter mit dem Textschlüssel ‘56’ kenn-
           zeichnen.
           Somit können folgende Belegungen der Datenfelder 7a und 7b vorkommen:
```

## [Seite 29](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=29)

```text
Financial Transaction Services (FinTS)                                           Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                       4.1 FV               A
Kapitel:          Nationale Datenformate                                         Stand:                Seite:
Abschnitt:        DTAUS                                                                   20.01.2014              27

                   Text-   Textschlüssel- Erläuterung                                               Inhalt des
                 schlüssel   ergänzung                                                             Datenfeldes 7
                  Feld 7a      Feld 7b
                                    A
                    04          000       Lastschrift                                                   ‘04000’
                                          (Abbuchungsauftragsverfahren)
                                    A
                    05          000       Lastschrift                                                   ‘05000’
                                          (Einzugsermächtigungsverfahren)
                                    11
                    05          005       Lastschrift aus POS-Verfügung                                 ‘05005’
                                          electronic cash
                                   11
                    05          006       Lastschrift POS-Verfügung (mit ausländi-                      ‘05006’
                                          schen Karten)-Maestro
                                    12
                    05          008       Lastschrift aus Kreditkartenumsätzen                          ‘05008’
                                    11
                    05          010       Lastschrift aus POS-Verfügung (mit                            ‘05010’
                                          ausländischer Karte) – Maestro/EMV
                    05          011
                                   11
                                          Lastschrift aus POS-Verfügung –                               ‘05011’
                                          electronic cash, Magnetstreifen Spur
                                          2, EMV
                                   11
                    05          015       Lastschrift aus POS-Verfügung-POZ                             ‘05015’
                    05           019      Lastschrift aus POS-Verfügung –                               ‘05019’
                                          ELV
                    05          021
                                   11
                                          Lastschrift aus POS-Verfügung – (mit                          ‘05021’
                                          ausländischer Karte) EAPS/EMV und
                                          Magnetstreifen
                                    A
                    51          000       Überweisungsgutschrift                                        ‘51000’
                                          (z.B. kommerzielle Zahlung)
                    51          505
                                   11
                                          Korrektur – Lastschrift aus POS-Verfügung                     ‘51505’
                                          – electronic cash
                    51          506
                                    11
                                          Korrektur – Lastschrift aus POS-Verfügung                     ‘51506’
                                          (mit ausländischer Karte) Maest-
                                          ro/Magnetstreifen
                    51          510
                                   11
                                          Korrektur – Lastschrift aus POS-Verfügung                     ‘51510’
                                          (mit ausländischer Karte) Maestro/EMV
                                   11
                    51          511       Korrektur - Lastschrift aus POS-Verfügung                     ‘51511’
                                          - electronic cash, Magnetstreifen Spur 2,
                                          EMV
                                   11
                    51          521       Korrektur - Lastschrift aus POSVerfügung                      ‘51521’
                                          – (mit ausländischer Karte) EAPS/EMV
                                          und Magnetstreifen
                                    A
                    53          000       Lohn-, Gehalts-, Renten-Gutschrift                            ‘53000’
                                     C
                    54          XXJ       VL mit Sparzulage                                             ‘54XXJ’
                    56           000      Bezüge öffentlicher Kassen                                    ‘56000’
                                    A
                    67          000       Überweisungsgutschrift mit prüfziffergesi-                    ‘67000’
                                          cherten Zuordnungsdaten

             A
                  Sofern es sich bei dem Auftraggeber der Zahlung/Zahlungsempfänger um einen Gebietsfremden
                  im Sinne der Außenwirtschaftsverordnung handelt, sollte die Textschlüsselergänzung „000“ durch
                  „888“ ersetzt werden.
             11
                  Verwendung nur durch Netzbetreiber zugelassen.
             12
                  Nur für Kreditkartenorganisationen zugelassen.
             C
                  Die Buchstaben „XX“ sind wahlweise durch „00“ oder durch den jeweiligen %-Satz der Sparzulage,
                  der Buchstabe „J“ durch die letzte Ziffer des Jahres, für das die Leistung gelten soll, zu ersetzen.
                  Beispiel: Bei einer Zahlung für 2001 mit 10%iger Sparzulage lautet die korrekte Belegung des Da-
                  tenfeldes 7: „54001“ oder „54101“.
```

## [Seite 30](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=30)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     Nationale Datenformate
            28               20.01.2014 Abschnitt:   DTAUS

                                       A
                    68              000         Gutschrift aus neutralem Überweisungs-/          ‘68000’
                                                Zahlschein
                                       A
                    69              000         Gutschrift einer Spendenüberweisung              ‘69000’
```

### B.1.2.3 Anlage: Kontrollmaßnahmen (Plausibilitäts- und Feldinhaltsprüfungen)

```text
Die Datensätze C sind wie folgt maschinell zu prüfen:
 Feld                                 Inhalt                            Datenformat
 Bankleitzahl des Kreditinsti-        auf Existenz der Bankleitzahl numerisch
 tuts des Begünstig-                  lt. Bankleitzahlenverzeichnis
 ten/Zahlstelle (Feld C 4)            der Deutschen Bundesbank,
                                      erste Stelle ungleich 0 oder 9
 Kontonummer des Begün-               Rest ungleich Null             numerisch
 stigten/Zahlungspflichtigen
 (Feld C 5)
 interne Kundennummer (Feld           1. Byte gleich Null               numerisch
 C 6)
                                                          13
 Textschlüssel                        - gleich 04, 05, 09               numerisch
 - Lastschriften                      - gleich 51, 53, 54, 56, 59,
 - Gutschriften (Feld C 7a)           67-69
 Bankleitzahl des überweisen-         1. Stelle ungleich 0 oder 9       numerisch
 den Kreditinstituts/der ersten
 Inkassostelle des Einreichers
 (Feld C 10)
 Kontonummer des Überwei-             ungleich Null                     numerisch
 senden/Zahlungsempfängers
 (Feld C 11)
 Betrag (Feld C 12)                   ungleich Null                     numerisch
 Name des Begünstig-                  ungleich X’20’                    alpha
 ten/Zahlungspflichtigen/Textk
 onstante (Feld C 14)
 Name des Überweisenden/              ungleich X’20’                    alpha
 Zahlungsempfängers/Text-
 konstante (Feld C 15)
 Währungskennzeichen (Feld            „1“ = Euro                        alpha
 C 17a)
 Erweiterungskennzeichen              gleich 00-15                      numerisch
 (Feld C 18)
 Kennzeichen des Erweite-             gleich 01, 02 oder 03 in auf-     numerisch
 rungsteils (Feld C 19; C 21;         steigender Reihenfolge
 C 24; C 26 usw., variabler
 Teil)
 Zulässige Nutzung der Erwei-         max. 1 mal 01
 terungsteile                         max. 13 mal 02
                                      max. 1 mal 03

Die Kontrollsummen aus der Addition der Stückzahl der Datensätze C, der Felder
„Betrag“ (C 12), „Kontonummer des Begünstigten/Zahlungspflichtigen/Scheckaus-
stellers“ (C 5) und „Bankleitzahl des Kreditinstituts des Begünstigten/Zahlstelle/des
bezogenen Kreditinstituts“ (C 4) müssen mit den Angaben im Datensatz E überein-
stimmen.

13
      Textschlüssel 09, 59, 67 bis 69 nur bei bankseitig ausgelieferten Dateien.
```

## [Seite 31](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=31)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV              A
Kapitel:          Nationale Datenformate                              Stand:                Seite:
Abschnitt:        DTAUS                                                        20.01.2014              29
```

### B.1.3 DTAUS (gültig ab 01.11.2010)

```text
Version: gültig ab 01.11.2010
Änderungen gegenüber der Vorversion (Stand 31. Oktober 2010)
     •    Anpassung an die Begrifflichkeit der PSD (orientiert an den DTA-
          Bedingungen)
     •    Neue Fußnote für Textschlüsselergänzung 67
```

### B.1.3.1 Format

### ♦ Zeichencode<sup>14</sup>

```text
Zugelassen sind
    • die numerischen Zeichen 0 bis 9 (X’30’ - X’39’)
    • die Großbuchstaben A - Z (X’41’ - X’5A’)
    • die Sonderzeichen
             Leerzeichen           „„    = X’20’
             Punkt                 „.“   = X’2E’
             Komma                 „,“   = X’2C’
             Kaufmännisch „und“    „&“   = X’26’
             Trennstrich           „-„   = X’2D’
             Schrägstrich          „/“   = X’2F’
             Plus-Zeichen          „+“   = X’2B’
             Stern                 „*“   = X’2A’
             Dollar                „$“   = X’24’
             Prozent-Zeichen       „%“   = X’25’

    • sowie die Umlaute Ä, Ö, Ü und das ß. Hierfür gelten die Codierungen „Ä“ =
      X’5B’, „Ö“ = X’5C’, „Ü“ = X’5D’, „ß“ = X’7E’.
    Für den richtigen Ausdruck davon abweichender Zeichen übernehmen die Kredit-
    institute keine Haftung.
    Das Kreditinstitut kann Kleinbuchstaben in Datensätzen in Großbuchstaben konver-
    tieren oder diese Datensätze an den Einreicher zurückgeben bzw. zurückweisen;
    unzulässige Sonderzeichen kann es in Leerzeichen (Blanks) konvertieren.
```

### ♦ Dateiaufbau

```text
Die logische Datei ist wie folgt aufzubauen:
    Datensatz A = Datei-Vorsatz
    Datensatz C = Zahlungsaustauschsatz
    Datensatz E = Datei-Nachsatz
```

Eine logische Datei darf nur Gutschriften oder nur Lastschriften enthalten.

```text
14
     Codierungen gemäß DIN 66003 (Ausgabe Juni 1974), Code Tabelle 2, Deutsche Referenz-
     Version.
```

## [Seite 32](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=32)

```text
Kapitel:                Version:              Financial Transaction Services (FinTS)
                A                      4.1 FV Dokument: Messages - Finanzdatenformate
Seite:                  Stand:               Kapitel:     Nationale Datenformate
            30                    20.01.2014 Abschnitt:   DTAUS
```

### ♦ Datensatz A (Datei-Vorsatz)

Der Datensatz A enthält den Dateiabsender und -empfänger, er ist je logische Datei
nur einmal vorhanden. Der Datensatz A ist 128 Byte lang.

```text
     Feld        Länge Daten-            Inhalt             Erläuterung
                                15
                in Bytes format
         1          4    numerisch       Satzlänge          ‘0128’
         2          1    alpha           Satzart            Konstante "A"
         3          2    alpha           Kennzeichen        Hinweis auf Gutschriften (=G) bzw. Last-
                                         "GK" bzw. "LK"     schriften (=L); (K = Kundendatei)
         4             8     numerisch   Bankleitzahl       Bankleitzahl des Kreditinstituts (Datei-
                                                            empfänger)
         5             8     numerisch   X’30’              -
         6            27     alpha       Kundenname         Dateiabsender
         7             6     numerisch   Datum              Dateierstellungsdatum (TTMMJJ)
         8             4     ------      X’20’
         9            10     numerisch   Kontonummer        Empfänger/Absender Kunde, max 10 Stel-
                                                            len. Über dieses Konto wird der Gegenwert
                                                            verrechnet.
     10               10     numerisch   Referenznum-       Angabe freigestellt
                                         mer des Einrei-
                                         chers
     11a              15     alpha       X'20'         Reserve
     11b               8     alpha       Ausführungs-  Angabe freigestellt. Nicht jünger als Datei-
                                         datum         erstellungsdatum (Feld A7), jedoch höchs-
                                         (TTMMJJJJ)    tens 15 Kalendertage über Erstellungsda-
                                                       tum aus Feld A7. Soweit in diesem Daten-
                                                       feld ein Ausführungstermin angegeben wird,
                                                       ist zu beachten, dass der in den Sonderbe-
                                                       dingungen genannte Nachweiszeitraum von
                                                       mindestens 10 Kalendertagen erst ab dem
                                                       genannten Ausführungstermin zu berech-
                                                       nen ist.
     11c              24     alpha       X’20’         Reserve
     12                1     alpha       Währungskenn- 1 = Euro
                                         zeichen
                      128

15
      alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen X'20')
      numerisch = numerische Daten, ungepackt (rechtsbündig mit vorlaufenden Nullen X’30’)
```

## [Seite 33](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=33)

```text
Financial Transaction Services (FinTS)                                         Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                     4.1 FV              A
Kapitel:           Nationale Datenformate                                      Stand:                Seite:
Abschnitt:         DTAUS                                                                20.01.2014              31
```

### ♦ Datensatz C (Zahlungsaustauschsatz)

```text
Der Datensatz C enthält Einzelheiten über die auszuführenden Aufträge (Gutschrif-
ten bzw. Lastschriften). Er gliedert sich in einen konstanten und einen variablen
Teil.

    1. Konstanter Teil, 1. Satzabschnitt
         Feld    Länge Daten-          Inhalt            Erläuterung
                in Bytes format
          1         4    numerisch     Satzlänge       konstanter Teil 187 Bytes + Erweiterungs-
                                                                                          16
                                                       teil(e) zu 29 Bytes, max. ‘0622’
          2        1     alpha         Satzart         Konstante "C"
          3        8     numerisch     Bankleitzahl    erstbeteiligtes Kreditinstitut, freigestellt
          4        8     numerisch     Bankleitzahl    Kreditinstitut des Begünstigten/Zahlstelle
          5       10     numerisch     Kontonummer     Begünstigter/Zahlungspflichtiger, rechts-
                                                       bündig, nicht belegte Stellen Null
          6       13     numerisch     interne Kunden- 1. Byte = 0; 2.-12. Byte = Interne Kunden-
                                       nummer          nummer oder Nullen; 13. Byte = 0
         7a        2     numerisch     Textschlüssel   Kennzeichnung der Zahlungsart und Text-
                                                       schlüsselergänzungen gemäß Anlage
         7b        3     numerisch     Textschlüssel-
                                       ergänzung
          8        1     -             X'20'           bankinternes Feld
                                           17
          9       11     numerisch     Null            Reserve, rechtsbündig
         10        8     numerisch     Bankleitzahl    überweisendes Kreditinstitut//erste Inkasso-
                                                       stelle
         11       10     numerisch     Kontonummer     Überweisender/Zahlungsempfänger,,
                                                       rechtsbündig, nicht belegte Stellen Null
         12       11     numerisch     Betrag in Euro   rechtsbündig
                                       einschl. Nach-
                                       kommastellen
          13       3     -             X '20'          Reserve
         14a      27     alpha         Name            Begünstigter/Zahlungspflichtiger, linksbün-
                                                       dig
         14b       8     -             X’20’           Leerzeichen, nur zur Abgrenzung des Satz-
                                                       abschnitts (darf keine Daten ent/halten)
                  128

    16
          Die nur zur Abgrenzung des jeweiligen Satzabschnitts dienenden Felder des variablen Teils eines
          Datensatzes (Felder C 23, C 32, C 41, C 50, C 53) sind somit in der Satzlängenangabe nicht zu
          berücksichtigen.
    17
          Feld kann bankseitig mit dem DM-Betrag zur Information belegt sein.
```

## [Seite 34](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=34)

```text
Kapitel:        Version:             Financial Transaction Services (FinTS)
            A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           32            20.01.2014 Abschnitt:   DTAUS

            Feld    Länge Daten-           Inhalt             Erläuterung
                   in Bytes format
             15       27    alpha          Name          Überweisender/Zahlungsempfänger (links-
                                                         bündig), es sind möglichst kurze Bezeich-
                                                         nungen zu verwenden
             16          27    alpha       Verwendungs- Es sind möglichst kurze Angaben zu ma-
                                           zweck         chen. Die Angaben haben sich ausschließ-
                                                         lich auf den jeweiligen Zahlungsverkehrs-
                                                         vorgang zu beziehen. Am Anfang dieses
                                                         Feldes sind linksbündig solche Angaben un-
                                                         terzubringen, auf die der Begünstigte einer
                                                         Überweisung bzw. Zahlungspflichtige einer
                                                         Lastschrift möglicherweise maschinell zu-
                                                         zugreifen beabsichtigt oder die der Zah-
                                                         lungsempfänger bei Lastschriften benötigt,
                                                         falls die Zahlung als unbezahlt bzw. unan-
                                                         bringlich an ihn zurückgeleitet wird.
            17a          1     alpha       Währungskenn- 1 = Euro
                                           zeichen
            17b          2     -           X’20’         Reserve
             18          2     numerisch   Erweiterungs-      00 = es folgt kein Erweiterungsteil
                                           zeichen            01-15 = Anzahl der Erweiterungsteile

           2. Variabler Teil, noch 2. Satzabschnitt
           Der variable Teil bildet mit dem konstanten Teil eine Einheit. Er ist nur dann vor-
           handen, wenn die Datenfelder im konstanten Teil für die Aufnahme von Infor-
           mationen nicht ausreichen. Maximal können bis zu 6 Satzabschnitte für den Daten-
           satz C belegt sein. Es können vorkommen: 1 Erweiterungsteil für „Begünstigter“
           bzw. „Zahlungspflichtiger“ (01), 13 Erweiterungsteile für „Verwendungszweck“ (alle
           02) und 1 Erweiterungsteil für „Überweisender“ bzw. „Zahlungsempfänger“ (03).

            Feld    Länge Daten-           Inhalt             Erläuterung
                   in Bytes format
             19        2    numerisch      Kennzeichen      01 = Name des Begünstigten/Zahlungs-
                                           des Erweite-     pflichtigen
                                           rungsteils       02 = Verwendungszweck
                                                            03 = Name des Überweisenden bzw. Zah-
                                                            lungsempfänger
             20          27    alpha       Begünstigter     Linksbündig. Bei Rücküberweisungen und
                                           bzw. Zahlungs- Rücklastschriften kann der Inhalt von Erwei-
                                           pflichtiger/Ver- terungsteilen von den Banken auf dem Be-
                                           wendungs-        leg unter "Verwendungszweck" grundsätz-
                                           zweck/Überwei- lich nicht angegeben werden. Alle
                                           sender bzw.      für die Bearbeitung derartiger Rückbelege
                                           Zahlungsem-      erforderlichen Verwendungszweckangaben
                                           pfänger          sind daher vom Zahlungsempfänger bzw.
                                                            Überweisenden im konstanten Teil des Da-
                                                            tensatzes C unterzubringen (siehe
                                                            Erläuterungen zu Feld C 16).
             21          2     numerisch   Kennzeichen      (wie Feld 19)
                                           des Erweite-
                                           rungsteils
             22          27    alpha       Daten Erweite- (wie Feld 20)
                                           rungsteil
```

## [Seite 35](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=35)

```text
Financial Transaction Services (FinTS)                                 Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                             4.1 FV              A
Kapitel:       Nationale Datenformate                                  Stand:                Seite:
Abschnitt:     DTAUS                                                            20.01.2014              33

              Feld    Länge Daten-        Inhalt            Erläuterung
                     in Bytes format
               23       11    alpha       X’20’             Leerzeichen, nur zur Abgrenzung des Satz-
                                                            abschnitts (darf keine Daten enthalten)
                       128

Variabler Teil, 3. Satzabschnitt:
              Feld    Länge Daten-        Inhalt            Erläuterung
                     in Bytes format
               24        2    numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               25      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               26       2     numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               27      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               28       2     numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               29      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               30       2     numerisch   Kennzeichen       (wie Feld 19)
                                          des Erweite-
                                          rungsteils
               31      27     alpha       Daten des Er-     (wie Feld 20)
                                          weiterungsteils
               32      12     alpha       X’20’             nur zur Abgrenzung des Satzabschnitts
                                                            (darf keine Daten enthalten)
                       128
             Für darüber hinaus noch erforderliche Erweiterungsteile stehen der 4. - 6. Satzab-
             schnitt noch zur Verfügung. Der Aufbau des 4. + 5. Satzabschnitts entspricht dem
             des 3. Satzabschnitts, Satzabschnitt 6 enthält nur einen Erweiterungsteil.
```

## [Seite 36](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=36)

```text
Kapitel:             Version:              Financial Transaction Services (FinTS)
             A                      4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:               Kapitel:     Nationale Datenformate
            34                 20.01.2014 Abschnitt:   DTAUS
```

### ♦ Datensatz E (Datei-Nachsatz)

```text
Der Datensatz E dient der Abstimmung; er ist je logische Datei nur einmal vor-
handen.

  Feld        Länge Daten-            Inhalt             Erläuterungen
             in Bytes format
      1          4    numerisch       Satzlänge          ‘0128’
      2          1    alpha           Satzart            Konstante "E"
      3          5    alpha           X'20'              Reserve
      4          7    numerisch       Anzahl der Da- Abstimm-Daten
                                      tensätze C
      5            13     numerisch   Null               Reserve, rechtsbündig
      6            17     numerisch   Summe der          Abstimm-Unterlage
                                      Kontonummern
                                      der Begünstig-
                                      ten/Zahlungs-
                                      pflichti-
                                      gen/Scheck-
                                      aussteller (Feld 5
                                      der Datensätze
                                      C)
      7            17     numerisch   Summe der          Abstimm-Unterlage
                                      Bankleitzahlen
                                      der Kreditinsti-
                                      tute der Begün-
                                      stigten/Zahlstel-
                                      len/bezogenen
                                      Kreditinstitute
                                      (Feld 4 der Da-
                                      tensätze C)
      8            13     numerisch   Summe der Eu- Abstimm-Unterlage
                                      ro-Beträge aus
                                      den Datensätzen
                                      C (Feld 12)
      9            51     alpha       X'20'              Leerzeichen, nur zur Abgrenzung des Satz-
                                                         abschnitts (darf keine Daten enthalten)
                   128
```

### B.1.3.2 Anlage: Erläuterungen für die kundenseitige Belegung der Felder 7a und 7b

```text
des Datensatzes C
           Zur Kennzeichnung der Zahlungsart sind vom Kreditgewerbe einheitliche Text-
           schlüssel festgelegt worden. Soweit für einzelne Gutschriftsarten besondere Text-
           schlüssel vorgesehen wurden, sind diese unbedingt zu verwenden. Dies gilt vor al-
           lem für Lohn-, Gehalts- oder Rentengutschriften (Textschlüssel „53“) und für ver-
           mögenswirksame Leistungen (Textschlüssel „54“). Öffentliche Kassen können die
           von ihnen überwiesenen Löhne und Gehälter mit dem Textschlüssel ‘56’ kenn-
           zeichnen.
           Somit können folgende Belegungen der Datenfelder 7a und 7b vorkommen:
```

## [Seite 37](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=37)

```text
Financial Transaction Services (FinTS)                                           Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                       4.1 FV               A
Kapitel:          Nationale Datenformate                                         Stand:                Seite:
Abschnitt:        DTAUS                                                                   20.01.2014              35

                   Text-   Textschlüssel- Erläuterung                                               Inhalt des
                 schlüssel   ergänzung                                                             Datenfeldes 7
                  Feld 7a      Feld 7b
                                    A
                    04          000       Lastschrift                                                   ‘04000’
                                          (Abbuchungsauftragsverfahren)
                                    A
                    05          000       Lastschrift                                                   ‘05000’
                                          (Einzugsermächtigungsverfahren)
                                    18
                    05          005       Lastschrift aus POS-Verfügung                                 ‘05005’
                                          electronic cash
                                   11
                    05          006       Lastschrift POS-Verfügung (mit ausländi-                      ‘05006’
                                          schen Karten)-Maestro
                                    19
                    05          008       Lastschrift aus Kreditkartenumsätzen                          ‘05008’
                                    11
                    05          010       Lastschrift aus POS-Verfügung (mit                            ‘05010’
                                          ausländischer Karte) – Maestro/EMV
                    05          011
                                   11
                                          Lastschrift aus POS-Verfügung –                               ‘05011’
                                          electronic cash, Magnetstreifen Spur
                                          2, EMV
                                   11
                    05          015       Lastschrift aus POS-Verfügung-POZ                             ‘05015’
                    05           019      Lastschrift aus POS-Verfügung –                               ‘05019’
                                          ELV
                    05          021
                                   11
                                          Lastschrift aus POS-Verfügung – (mit                          ‘05021’
                                          ausländischer Karte) EAPS/EMV und
                                          Magnetstreifen
                                    A
                    51          000       Überweisungsgutschrift                                        ‘51000’
                                          (z.B. kommerzielle Zahlung)
                    51          505
                                   11
                                          Korrektur – Lastschrift aus POS-Verfügung                     ‘51505’
                                          – electronic cash
                    51          506
                                    11
                                          Korrektur – Lastschrift aus POS-Verfügung                     ‘51506’
                                          (mit ausländischer Karte) Maest-
                                          ro/Magnetstreifen
                    51          510
                                   11
                                          Korrektur – Lastschrift aus POS-Verfügung                     ‘51510’
                                          (mit ausländischer Karte) Maestro/EMV
                                   11
                    51          511       Korrektur - Lastschrift aus POS-Verfügung                     ‘51511’
                                          - electronic cash, Magnetstreifen Spur 2,
                                          EMV
                                   11
                    51          521       Korrektur - Lastschrift aus POSVerfügung                      ‘51521’
                                          – (mit ausländischer Karte) EAPS/EMV
                                          und Magnetstreifen
                                    A
                    53          000       Lohn-, Gehalts-, Renten-Gutschrift                            ‘53000’
                                     C
                    54          XXJ       VL mit Sparzulage                                             ‘54XXJ’
                    56           000      Bezüge öffentlicher Kassen                                    ‘56000’

             A
                  Sofern es sich bei dem Auftraggeber der Zahlung/Zahlungsempfänger um einen Gebietsfremden
                  im Sinne der Außenwirtschaftsverordnung handelt, sollte die Textschlüsselergänzung „000“ durch
                  „888“ ersetzt werden.
             18
                  Verwendung nur durch Netzbetreiber zugelassen.
             19
                  Nur für Kreditkartenorganisationen zugelassen.
             C
                  Die Buchstaben „XX“ sind wahlweise durch „00“ oder durch den jeweiligen %-Satz der Sparzulage,
                  der Buchstabe „J“ durch die letzte Ziffer des Jahres, für das die Leistung gelten soll, zu ersetzen.
                  Beispiel: Bei einer Zahlung für 2001 mit 10%iger Sparzulage lautet die korrekte Belegung des Da-
                  tenfeldes 7: „54001“ oder „54101“.
```

## [Seite 38](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=38)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     Nationale Datenformate
            36               20.01.2014 Abschnitt:   DTAUS

                      20               A
                    67              000         Überweisungsgutschrift mit prüfziffergesi-      ‘67000’
                                                cherten Zuordnungsdaten
                                       A
                    68              000         Gutschrift aus neutralem Überweisungs-/         ‘68000’
                                                Zahlschein
                                       A
                    69              000         Gutschrift einer Spendenüberweisung             ‘69000’
```

### B.1.3.3 Anlage: Kontrollmaßnahmen (Plausibilitäts- und Feldinhaltsprüfungen)

```text
Die Datensätze C sind wie folgt maschinell zu prüfen:
 Feld                                Inhalt                          Datenformat
 Bankleitzahl des Kreditinsti-       auf Existenz der Bankleitzahl numerisch
 tuts des Begünstig-                 lt. Bankleitzahlenverzeichnis
 ten/Zahlstelle (Feld C 4)           der Deutschen Bundesbank,
                                     erste Stelle ungleich 0 oder 9
 Kontonummer des Begün-              Rest ungleich Null             numerisch
 stigten/Zahlungspflichtigen
 (Feld C 5)
 interne Kundennummer (Feld          1. Byte gleich Null             numerisch
 C 6)
                                                        21
 Textschlüssel                       - gleich 04, 05, 09             numerisch
 - Lastschriften                     - gleich 51, 53, 54, 56, 59,
 - Gutschriften (Feld C 7a)          67-69
 Bankleitzahl des überweisen-        1. Stelle ungleich 0 oder 9     numerisch
 den Kreditinstituts/der ersten
 Inkassostelle des Einreichers
 (Feld C 10)
 Kontonummer des Überwei-            ungleich Null                   numerisch
 senden/Zahlungsempfängers
 (Feld C 11)
 Betrag (Feld C 12)                  ungleich Null                   numerisch
 Name des Begünstig-                 ungleich X’20’                  alpha
 ten/Zahlungspflichtigen/Textk
 onstante (Feld C 14)
 Name des Überweisenden/             ungleich X’20’                  alpha
 Zahlungsempfängers/Text-
 konstante (Feld C 15)
 Währungskennzeichen (Feld           „1“ = Euro                      alpha
 C 17a)
 Erweiterungskennzeichen             gleich 00-15                    numerisch
 (Feld C 18)
 Kennzeichen des Erweite-            gleich 01, 02 oder 03 in auf-   numerisch
 rungsteils (Feld C 19; C 21;        steigender Reihenfolge
 C 24; C 26 usw., variabler
 Teil)
 Zulässige Nutzung der Erwei-        max. 1 mal 01
 terungsteile                        max. 13 mal 02
                                     max. 1 mal 03

20
   ISO 7064, MOD 11, 10) kann den Richtlinien für einheitliche Zahlungsverkehrsvordrucke, Anlage 2
    zu Anhang 1 entnommen werden.
21
    Textschlüssel 09, 59, 67 bis 69 nur bei bankseitig ausgelieferten Dateien.
```

## [Seite 39](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=39)

```text
Financial Transaction Services (FinTS)                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                         4.1 FV              A
Kapitel:       Nationale Datenformate                              Stand:                Seite:
Abschnitt:     DTAUS                                                        20.01.2014              37

             Die Kontrollsummen aus der Addition der Stückzahl der Datensätze C, der Felder
             „Betrag“ (C 12), „Kontonummer des Begünstigten/Zahlungspflichtigen/Scheckaus-
             stellers“ (C 5) und „Bankleitzahl des Kreditinstituts des Begünstigten/Zahlstelle/des
             bezogenen Kreditinstituts“ (C 4) müssen mit den Angaben im Datensatz E überein-
             stimmen.
```

## [Seite 40](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=40)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     Nationale Datenformate
            38            20.01.2014 Abschnitt:   DTAZV
```

### B.2 DTAZV

### B.2.1 DTAZV Handbuch 2003

```text
Version: gültig ab 01.07.2003
Änderungen gegenüber dem Handbuch für 2002 (Stand 14. Mai 2001) :
• Es wurden gesonderte Belegungsvorschriften für den Datensatz T im Falle von
  EU-Standardüberweisungen und im Falle von taggleichen Eilüberweisungen in
  Euro (EUE-Überweisungen) aufgenommen.
• Für EU-Standardüberweisungen wurde der Zahlungsartschlüssel ‚13‘ eingeführt.
  Die Bedeutung des Zahlungsartschlüssels ‚15‘ hat sich geändert; der Zahlungs-
  artschlüssel ‚16‘ entfällt.
• Die Bedingungen für die beleglose Erteilung von Auslandszahlungsaufträgen
  wurden überarbeitet. Insbesondere wurde unter „3. Meldepflicht“ - und auch im
  Anhang 3 unter Abschnitt „A“ - ein Hinweis über die Aufbewahrungsfrist für die
  AWV-Meldungen aufgenommen. Abschnitt A in Anhang 3 wurde deswegen um-
  benannt.
• Die Ländercodes in den Datenfeldern T9a, T10a, V6, V16, W6 und W8 müssen
  im 2-stelligen ISO-alpha-Code linksbündig angegeben werden; die 3.Stelle muss
  mit einem Leerzeichen belegt werden. Die 3-stelligen numerischen Schlüssel
  sind ab 1.7.2003 nicht mehr zugelassen.
  Bis zum 30. Juni 2003 können sowohl die 3-stelligen numerischen Ländercodes
  als auch die 2-stelligen alpha-ISO-Codes verwendet werden.
• Da die Zahlungen, die nur Wareneinfuhren betreffen, seit 2001 nicht mehr mel-
  depflichtig sind, wurde die Beschreibung der Datensätze U nicht mehr in die
  neue Version des Handbuches aufgenommen.
  Das Feld V10 kann nicht mehr belegt werden; die Kennzeichnung „Transithan-
  delsware unverkauft auf Lager im Inland“ wird nicht mehr benötigt.
• Die Meldebeträge in den Datenfeldern V7, V17 und W9 müssen in der in T13
  genannten Auftragswährung angegeben werden, wenn die Überweisung nicht als
  Euro-Gegenwertzahlung deklariert ist.
  Der Weisungsschlüssel ‚95‘ im Datenfeld T18 entfällt ab 1.7.2003.
  Die bisherige Regelung, dass die Meldebeträge sowohl in Euro als auch in Auf-
  tragswährung angegegeben werden können und dass die Verwendung der Auf-
  tragswährung mit ‚95‘ in Felde T19 zu kennzeichnen ist, bleibt noch bis zum 30.
  Juni 2003 in Kraft.
• Die genaue Definition von Euro-Gegenwertzahlungen ist jetzt in Anhang 2a zu
  finden.
• Magnetbandrollen, 8- und 5-Zoll-Disketten wurden aus dem Handbuch als mögli-
  che Datenträger herausgenommen, da sie nicht mehr gebräuchlich sind.
• Außerdem verschiedene redaktionelle Anpassungen.
```

### B.2.1.1 Bedingungen für Datenfernübertragung

```text
Eine Datenübertragung darf nur eine physische Datei mit Zahlungsverkehrsdaten
enthalten.
```

## [Seite 41](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=41)

```text
Financial Transaction Services (FinTS)                                   Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                               4.1 FV              A
Kapitel:          Nationale Datenformate                                 Stand:                Seite:
Abschnitt:        DTAZV                                                           20.01.2014              39
```

### ♦ Zeichencode

```text
                     22

Zugelassen sind
    • die numerischen Zeichen 0 bis 9 (X’30’ - X’39’)
    • die Großbuchstaben A - Z (X’41’ - X’5A’)
    • die Sonderzeichen
            Leerzeichen             „„     = X’20’
            Punkt                   „.“    = X’2E’
            Komma                   „,“    = X’2C’
            kaufmännisch „und“      „&“    = X’26’*
            Trennstrich             „-„    = X’2D’
            Schrägstrich            „/“    = X’2F’
            Plus-Zeichen            „+“    = X’2B’
            Stern                   „*“    = X’2A’*
            Dollar-Zeichen          „$“    = X’24’*
            Prozent-Zeichen         „%“    = X’25’*
    Die Umlaute Ä, Ö, Ü sind wie AE, OE, UE aufzuzeichnen, das ß wie SS.
    Für den richtigen Ausdruck davon abweichender Zeichen übernehmen die Kredit-
    institute keine Haftung.
```

### ♦ Dateiaufbau

```text
Die logische Datei ist wie folgt aufzubauen:
    • Datensatz Q = Daten-Vorsatz mit 256 Byte
    • Datensatz T         = Einzelzahlungsauftrag mit 768 Byte
    • Datensatz V = Meldedatensatz zum Transithandel mit 256 Byte
    • Datensatz W = Meldedatensatz für Dienstleistungs-, Kapitalverkehr und
                    Sonstiges mit 256 Byte
    • Datensatz Z         = Daten-Nachsatz mit 256 Byte
```

Die Datensätze Q und Z gibt es nur einmal. Die restlichen Datensätze können be-
liebig oft vorkommen, ihre Reihenfolge ist lediglich durch ihren logischen Zusam-
menhang bestimmt und wird in der folgenden Abbildung schematisch dargestellt.

```text
Q-Satz

T-Satz
```

V- oder W-Satz ( max. 8)

```text
22
     Codierungen gemäß DIN 66003 (Ausgabe Juni 1974), Code Tabelle 2, Deutsche Referenz-Ver-
     sion.
*
     z.Zt. nicht zugelassen
```

## [Seite 42](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=42)

```text
Kapitel:        Version:            Financial Transaction Services (FinTS)
            A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           40            20.01.2014 Abschnitt:   DTAZV

                           Z-Satz
```

Es ist nicht zulässig, eine Datei auf mehrere Übertragungen aufzuteilen.
Abweichungen von dem Aufbau und den Spezifikationen bedürfen besonderer Ab-
sprachen. Bei Verstößen, die zu einem Programmabbruch führen, insbesondere bei
falscher Satzlänge und falschem Datenformat, ist der Empfänger berechtigt, die
gesamte Datei unbearbeitet zurückzusenden.

## [Seite 43](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=43)

```text
Financial Transaction Services (FinTS)                                                                                               Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                             4.1 FV              A
Kapitel:       Nationale Datenformate                                                                                                Stand:                  Seite:
Abschnitt:     DTAZV                                                                                                                            20.01.2014              41
```

### B.2.1.2 Aufbau der Datensätze

Aufbau und Erläuterungen der Datei

Datensatz Q (Datei-Vorsatz)
Dieser Satz enthält kundenbezogene Informationen, die in der gesamten Datei Gültigkeit haben. Der Vorsatz ist nur einmal pro Datei enthalten.

```text
           Länge
Feld         in    1. Stelle   Feld-     Daten-               Inhalt                                          Erläuterungen
                                   1)          2)
           Bytes   im Satz     art      format
 1          4         1          P       binär/     Satzlänge             Längenangabe des Satzes nach den Konventionen für variable Satzlänge
                                          num                             (binär bei Bändern, numerisch bei Disketten und DFÜ)
 2          1         5          P       alpha      Satzart               Konstante "Q"
 3          8         6          P       num        BLZ                   Dateiempfangendes Geldinstitut
 4          10        14         P       num        Kundennummer          Ordnungsnummer gemäß Vereinbarung mit dem dateiempfangenden Institut
                                                                          (ggf. Kontonummer)
 5         4x35       24         P       alpha      Auftraggeberdaten     Zeile 1 und 2 :Name
                                                                          Zeile 3       :Straße / Postfach
                                                                          Zeile 4       :Ort
 6          6        164         P       num        Erstellungsdatum      Format: JJMMTT
 7          2        170         P       num        laufende Nummer       Laufende Tagesnummer
 8          6        172         P       num        (erster) Ausführungs- Format: JJMMTT;
                                                    termin Datei          gleich oder bis zu höchstens 15 Kalendertage nach dem Datum aus Feld Q6
 9          1        178         P       alpha      Weiterleitung an die Soll das dateiempfangende Institut Meldedaten zu den nachfolgenden Zahlungsaufträ-
                                                    Meldebehörde         gen an die Bundesbank weiterleiten ? (siehe Erläuterungen im Anhang 3)
                                                                         'J'        Ja
                                                                         'N'        Nein
 10         2        179       K/P       num        Bundeslandschlüssel   Zwingend belegt, wenn Meldedaten zu den Zahlungsaufträgen an die Bundesbank wei-
                                                                          tergeleitet werden sollen. ('J' in Feld Q9)
 11         8        181       K/P       num        Firmennummer / BLZ    Siehe Erläuterungen Feld Q10
                                                    des Auftraggebers
 12         68       189         N       alpha                            Reserve
```

## [Seite 44](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=44)

```text
Kapitel:        Version:              Financial Transaction Services (FinTS)
            A                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:         Nationale Datenformate
           42            20.01.2014 Abschnitt:       DTAZV

           Länge
  Feld       in    1. Stelle    Feld-     Daten-             Inhalt                                         Erläuterungen
                                    1)          2)
           Bytes   im Satz      art      format
           256
1) K = Kannfeld;     P = Pflichtfeld;   K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien    N = nicht belegbares Feld
2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)        num = numerische Daten (rechtsbündig, nicht belegte Stellen: Nul-
len)
```

## [Seite 45](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=45)

```text
Financial Transaction Services (FinTS)                                                                                                   Version:                    Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                   4.1 FV                  A
Kapitel:         Nationale Datenformate                                                                                                  Stand:                      Seite:
Abschnitt:       DTAZV                                                                                                                              20.01.2014                   43
```

Aufbau und Erläuterungen der Datei
Datensatz T (Einzeldatensatz)
Der Einzeldatensatz enthält Informationen über den auszuführenden Transferauftrag.

```text
                                                                                                                                                                                        5
                                                                                                                      1)            EU-Standard-              EUE- Überweisungen
                                                      Inhalt               Erläuterungen allgemein             Feldart                            4
         Länge                                                                                                                      überweisungen
                  1. Stelle    Daten-                                                                          allgemei-
Feld       in                        2)
                  im Satz     format                                                                            ne Zah-
         Bytes                                                                                                         3
                                                                                                                           Feld-      Besondere Bele-       Feld-        Besondere Bele-
                                                                                                               lungen          1)                               1)
                                                                                                                           art        gungsvorschriften     art          gungsvorschriften
    1      4         1        binär /     Satzlänge             Längenangabe des Satzes nach den Kon-             P          P                                P
                               num                              ventionen für variable Satzlänge
                                                                (binär bei Bändern, numerisch bei Dis-
                                                                ketten und DFÜ)
    2      1         5         alpha      Satzart               Konstante "T"                                     P          P                                P
    3      8         6         num        BLZ                   BLZ der kontoführenden Stelle des mit dem         P          P                                P
                                                                Auftragswert zu belastenden Kontos
                                                                (Feld T4b)
    4a     3         14        alpha      ISO-Währungscode      Für mit Auftragswert zu belastendes Konto.        P          P        Nur 'EUR' zuläs-        P        Nur 'EUR' zulässig
                                                                                                                                      sig
    4b    10         17        num        Kontonummer           Mit Auftragswert zu belastendes Konto             P          P                                P
    5      6         27        num        Ausführungstermin     Format: JJMMTT;                                   K          K                                K
                                          Einzelzahlung,        gleich oder nach dem Datum aus Feld Q8,
                                          wenn abweichend von   jedoch bis zu höchstens 15 Kalendertage
                                          Feld Q8               nach dem Datum aus Feld Q6;
                                                                fehlt der Termin in T5, so wird das Datum in

3
  d.h. alle Zahlungen außer EU-Standardüberweisungen und EUE-Überweisungen
4
  Eine „EU-Standardüberweisung“ ist eine grenzüberschreitende Überweisung gemäß Artikel 2 a) i) der Verordnung Nr. 2560/2001 des Europäischen Parlaments und
  des Rates der Europäischen
  Union über grenzüberschreitende Überweisungen in Euro, die in Euro bis zu einem Betrag von 12.500 Euro lautet und bei der laut Artikel 5 (2) die IBAN des Be-
  günstigten und der BIC des Kreditinstitutes des Begünstigten anzugeben ist.
5
  Taggleiche Eilüberweisung in Euro. Bitte beachten Sie die institutsindividuellen Cut-Off-Zeiten für EUE-Zahlungen.
```

## [Seite 46](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=46)

```text
Kapitel:             Version:            Financial Transaction Services (FinTS)
                A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:              Kapitel:       Nationale Datenformate
                44            20.01.2014 Abschnitt:     DTAZV

                                                                                                                                                                                              5
                                                                                                                               1)            EU-Standard-            EUE- Überweisungen
                                                        Inhalt                     Erläuterungen allgemein             Feldart                             4
         Länge                                                                                                                               überweisungen
                     1. Stelle    Daten-                                                                               allgemei-
Feld       in                           2)
                     im Satz     format                                                                                 ne Zah-
         Bytes                                                                                                                 3
                                                                                                                                    Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                       lungen           1)                             1)
                                                                                                                                    art        gungsvorschriften   art       gungsvorschriften
                                                                        Q8 als Ausführungstermin angenommen.
 6         8            33        num        BLZ                        BLZ der kontoführenden Stelle des mit Ent-       K/P          N                            K/P
                                                                        gelten und Auslagen zu belastenden Kon-
                                                                        tos.
                                                                        (belegt, wenn dieses Konto abweicht von
                                                                        Auftragswertkonto)
 7a        3            41        alpha      ISO-Währungscode           Währungscode des mit Entgelten und Aus-          K/P          N                            K/P      Nur 'EUR' zulässig
                                                                        lagen zu belastenden Kontos.
                                                                        (belegt, wenn dieses Konto abweicht von
                                                                        Auftragswertkonto)

 7b        10           44        num        Kontonummer                Kontonummer des mit Entgelten und Aus-           K/P          N                            K/P
                                                                        lagen zu belastenden Kontos.
                                                                        (belegt, wenn dieses Konto abweicht von
                                                                        Auftragswertkonto)

 8         11           54        alpha      Bank Identifier Code       Sofern die Zahlung an ein deutsches Kre-         K/P          P       Bank Identifier        P      Bank Identifier
                                             (BIC) der Bank des         ditinstitut erfolgt, alternativ auch die BLZ                          Code (BIC) ist                Code (BIC) ist
                                             Begünstigten oder          des Begünstigten, wobei dieser drei
                                                                                                                                              Pflicht. Institut             Pflicht.
                                             sonstige Identifikation,   Schrägstriche voranzustellen sind.
                                                                                                                                              muss in einem
                                             z.B. CHIPS-ID              (Nicht zu belegen bei Scheckziehungen,                                der Länder ge-
                                                                        d.h. bei den Zahlungsartschlüsseln 20-23                              mäß Anhang 4
                                                                        und 30-33 in Feld T22)                                                ansässig sein.

 9a        3            65        alpha      Ländercode für Bank        2-stelliger ISO-alpha-Ländercode gemäß           K/P          N                              N
                                             des Begünstigten           Länderverzeichnis für die Zahlungsbilanz-
                                                                        statistik; linksbündig zu belegen;
                                                                        3. Stelle Leerzeichen
                                                                        (nur belegt, wenn Feld T8 nicht belegt;
                                                                        nicht zu belegen bei Scheckziehungen, d.h.
                                                                        bei den Zahlungsartschlüsseln 20-23 und
                                                                        30-33 in Feld T22)
```

## [Seite 47](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=47)

```text
Financial Transaction Services (FinTS)                                                                                                   Version:                    Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                   4.1 FV                  A
Kapitel:       Nationale Datenformate                                                                                                    Stand:                      Seite:
Abschnitt:     DTAZV                                                                                                                                20.01.2014                   45

                                                                                                                                                                                        5
                                                                                                                      1)            EU-Standard-              EUE- Überweisungen
                                                  Inhalt                    Erläuterungen allgemein           Feldart                             4
       Länge                                                                                                                        überweisungen
                1. Stelle    Daten-                                                                           allgemei-
Feld     in                        2)
                im Satz     format                                                                             ne Zah-
       Bytes                                                                                                          3
                                                                                                                           Feld-      Besondere Bele-       Feld-        Besondere Bele-
                                                                                                              lungen           1)                               1)
                                                                                                                           art        gungsvorschriften     art          gungsvorschriften
 9b    4X35        68        alpha      Anschrift der Bank des   Nur zu belegen, wenn Feld T8 nicht mit         K/P          N                                N
                                        Begünstigten             BIC-Adresse belegt, bzw. bei Zahlungen an
                                                                 ein deutsches Kreditinstitut - mit BLZ be-
                                                                 legt; sofern nicht bekannt, "Konstante un-
                                                                 bekannt"            Zeile 1 und 2: Name
                                                                         Zeile 3       : Straße
                                                                         Zeile 4       : Ort
                                                                 (Nicht zu belegen bei Scheckziehungen,
                                                                 d.h. bei den Zahlungsartschlüsseln 20-23
                                                                 und 30-33 in Feld T22)
10a      3        208        alpha      Ländercode für Land      2-stelliger ISO-alpha-Ländercode gemäß          P           P                                P
                                        des Begünstigten bzw.    Länderverzeichnis für die Zahlungsbilanz-
                                        Scheckempfängers         statistik; linksbündig zu belegen;
                                                                 3. Stelle Leerzeichen
10b    4X35       211        alpha      Begünstigter bzw.        Bei Zahlungsauftrag: Begünstigter               P           P       Angabe eines             P        Angabe eines
                                        Scheckempfänger          Bei Scheckziehung: Scheckempfänger                                  Scheckempfän-                     Scheckempfänger
                                                                        Zeile 1 und 2: Name                                          ger nicht möglich                 nicht möglich
                                                                        Zeile 3      : Straße
                                                                        Zeile 4      : Ort/Land.
 11    2X35       351        alpha      Ordervermerk             Nur belegt bei Scheckziehung (d.h. bei den     K/P          N                                N
                                                                 Zahlungsartschlüsseln 20-23 und 30-33 in
                                                                 Feld T22) und Abweichung vom Inhalt der
                                                                 Zeilen 1 und 2 des Feldes T10b
 12      35       421        alpha      IBAN bzw. Konto-         IBAN oder Begünstigtenkonto, linksbündig,      K/P          P       Nur IBAN zuläs-          P        Nur IBAN zulässig;
                                        nummer des Begüns-       mit Schrägstrich beginnend.                                         sig;
                                        tigten                   (Nicht zu belegen bei Scheckziehungen,                                                                Linksbündig, mit
                                                                 d.h. bei den Zahlungsartschlüsseln 20-23                            Linksbündig, mit                  Schrägstrich begin-
                                                                 und 30-33 in Feld T22)                                              Schrägstrich be-                  nend
                                                                                                                                     ginnend.
 13      3        456        alpha      Auftragswährung          ISO-Code der zu zahlenden Währung               P           P       Nur ‚EUR‘ zuläs-         P        Nur ‚EUR‘ zulässig
                                                                                                                                     sig
```

## [Seite 48](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=48)

```text
Kapitel:             Version:            Financial Transaction Services (FinTS)
                 A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:              Kapitel:     Nationale Datenformate
                46            20.01.2014 Abschnitt:   DTAZV

                                                                                                                                                                                      5
                                                                                                                        1)            EU-Standard-            EUE- Überweisungen
                                                      Inhalt                   Erläuterungen allgemein          Feldart                             4
         Länge                                                                                                                        überweisungen
                     1. Stelle    Daten-                                                                        allgemei-
Feld       in                           2)
                     im Satz     format                                                                          ne Zah-
         Bytes                                                                                                          3
                                                                                                                             Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                lungen           1)                             1)
                                                                                                                             art        gungsvorschriften   art       gungsvorschriften
14a         14         459        num        Betrag                Rechtsbündig                                    P           P       Nur Beträge bis        P
                                             (Vorkommastellen)                                                                         maximal 12.500
                                                                                                                                       EUR
                                                                                                                                       zulässig;
14b         3          473        num        Betrag                Linksbündig                                     P           P                              P
                                             (Nachkommastellen)
 15        4X35        476        alpha      Verwendungszweck                                                      K           K                              K
 16         2          616        num        Weisungsschlüssel 1                                                   K           N                              K
                                             (gem. Anhang 2)
                                                                   Nicht zu belegen bei Scheckziehungen,
 17         2          618        num        Weisungsschlüssel 2                                                   K           N                              K
                                                                   (d.h. bei den Zahlungsartschlüsseln 20-23
                                             (gem. Anhang 2)
                                                                   und 30-33 in Feld T22)
 18         2          620        num        Weisungsschlüssel 3                                                   K           N                              K      Nur Weisungs-
                                             (gem. Anhang 2)                                                                                                         schlüssel ‚10‘, ‚11‘
                                                                                                                                                                     und ‚12‘ aus An-
 19         2          622        num        Weisungsschlüssel 4   Mit      ‘91‘     zu belegen im Falle von      K/P          N                              K      hang 2 zulässig
                                             (gem. Anhang 2 und    "Euro-Gegenwertzahlungen“ (vgl. Anhang
                                             2a)                   2a)
                                                                   Bei Scheckziehungen , d.h. bei den Zah-
                                                                   lungsartschlüsseln 20-23 und 30-33 in Feld
                                                                   T22 nur '91' möglich.
 20         25         624        alpha      Zusatzinformationen   Z. B. Telex, Tel.-Nr., Kabelanschrift           K           N                              K      Nur bei Weisungs-
                                             zum Weisungsschlüs-   (Nicht zu belegen bei Scheckziehungen,                                                            schlüssel ‚10‘ aus
                                             sel                   d.h. bei den Zahlungsartschlüsseln 20-23                                                          Anhang 2 zulässig
                                                                   und 30-33 in Feld T22)
```

## [Seite 49](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=49)

```text
Financial Transaction Services (FinTS)                                                                                                      Version:                    Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                      4.1 FV                  A
Kapitel:       Nationale Datenformate                                                                                                       Stand:                      Seite:
Abschnitt:     DTAZV                                                                                                                                   20.01.2014                   47

                                                                                                                                                                                           5
                                                                                                                         1)            EU-Standard-              EUE- Überweisungen
                                                   Inhalt                   Erläuterungen allgemein              Feldart                             4
       Länge                                                                                                                           überweisungen
                1. Stelle    Daten-                                                                              allgemei-
Feld     in                        2)
                im Satz     format                                                                                ne Zah-
       Bytes                                                                                                             3
                                                                                                                              Feld-      Besondere Bele-       Feld-        Besondere Bele-
                                                                                                                 lungen           1)                               1)
                                                                                                                              art        gungsvorschriften     art          gungsvorschriften
 21      2        649        num        Entgeltregelung          00 = Entgelte zu Lasten Auftraggeber /            K/P          P       Nur '00' zugelas-       K/P
                                                                      fremde Entgelte und Auslagen zu                                   sen
                                                                      Lasten Begünstigter
                                                                 01 = alle Entgelte und Auslagen zu Lasten
                                                                      Auftraggeber
                                                                 02 = alle Entgelte und Auslagen zu Lasten
                                                                      Empfänger
                                                                 (Bei Scheckziehung, d.h. bei Zahlungsart-
                                                                 schlüssel 20-23 und 30-33 in Feld T22 nur
                                                                 ‚00‘ möglich)
 22      2        651        num        Kennzeichnung der        Gemäß Anhang 1;                                    P           P       Nur Zahlungsart-         P        Nur Zahlungsart-
                                        Zahlungsart              Zahlungen, die weder '11' noch '13' als                                schlüssel ‚13‘                    schlüssel ‚11‘ aus
                                                                 Zahlungsartschlüssel enthalten, gelten als                             aus                               Anhang 1 zulässig
                                                                 allgemeine Zahlungen.                                                  Anhang 1 zuläs-
                                                                                                                                        sig
 23      27       653        alpha      Variabler Text nur für   Vom Auftraggeber frei belegbar (z.B. Refe-         K           N                                K
                                        Auftraggeber-            renz-Nr.); wird nicht weitergeleitet; weiter-
                                        abrechnung               zuleitende Informationen in Feld T15 ange-
                                                                 ben.
 24      35       680        alpha      Name und Telefon-        Ansprechpartner beim Auftraggeber für             K/P          N                               K/P
                                        nummer sowie ggf.        eventuelle Rückfragen der beauftragten
                                        Stellvertretungsmel-     Bank oder der Meldebehörde.
                                        dung                     Dahinter, wenn Auftraggeber nicht Zah-
                                                                 lungspflichtiger ist:    ‘INVF’ , ohne
                                                                 Leerstellen gefolgt von:
                                                                     Bundesland-Nummer (2-stellig) und:
                                                                     Firmennummer bzw. BLZ (8-stellig)
                                                                     des Zahlungspflichtigen
```

## [Seite 50](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=50)

```text
Kapitel:             Version:            Financial Transaction Services (FinTS)
                 A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:              Kapitel:     Nationale Datenformate
                48            20.01.2014 Abschnitt:   DTAZV

                                                                                                                                                                                       5
                                                                                                                           1)            EU-Standard-            EUE- Überweisungen
                                                      Inhalt                   Erläuterungen allgemein             Feldart                             4
         Länge                                                                                                                           überweisungen
                     1. Stelle    Daten-                                                                           allgemei-
Feld       in                           2)
                     im Satz     format                                                                             ne Zah-
         Bytes                                                                                                             3
                                                                                                                                Feld-      Besondere Bele-     Feld-    Besondere Bele-
                                                                                                                   lungen           1)                             1)
                                                                                                                                art        gungsvorschriften   art      gungsvorschriften
 25         1          715        num        Meldeschlüssel        Nur belegt, wenn die Weiterleitung des              K          N                              K
                                                                   Zahlungsauftrages an die Bundesbank auf
                                                                   die statistischen Angaben beschränkt wer-
                                                                   den soll;
                                                                   (dies sind die Datensätze V, W und Q (oh-
                                                                   ne Feld Q4) und die Felder 3, 5, 8, 9a, 9b,
                                                                   10a, 10b, 13, 14a, 14b, 15, 16, 17, 18, 19
                                                                   und 24 - 27 des Datensatzes T).
                                                                   Belegung in diesem Falle : ‘1’
 26        51          716        alpha                            Reserve                                             N          N                              N
 27         2          767        num        Erweiterungskenn-     00 = es folgt kein Meldeteil                        P          N                              P
                                             zeichen               01 – 08 = Anzahl der Meldeteile à 256
                                                                   Bytes
           768
1) K = Kannfeld;    P = Pflichtfeld;   K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien                N = nicht belegbares Feld
2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)              num =           numerische Daten (rechtsbündig, nicht belegte Stellen: Nullen)
```

## [Seite 51](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=51)

```text
Financial Transaction Services (FinTS)                                                                                                    Version:                 Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                  4.1 FV               A
Kapitel:         Nationale Datenformate                                                                                                   Stand:                   Seite:
Abschnitt:       DTAZV                                                                                                                               20.01.2014               49

Aufbau und Erläuterungen der Datei
Datensatz V (Meldedatensatz für Transithandel)
       Länge
Feld     in        1. Stelle   Feld-      Daten-                    Inhalt                                              Erläuterungen
                                   1)           2)
       Bytes       im Satz     art       format
 1           4        1          P      binär/       Satzlänge                           Längenangabe des Satzes nach den Konventionen für variable Satzlängen
                                        num                                              (binär bei Bändern, numerisch bei Disketten und DFÜ)
 2           1        5          P      alpha        Satzart                             Konstante "V“
 3       27           6          P      alpha        Warenbezeichnung der eingekauf-
                                                     ten Transithandelsware
 4a          2        33         P      num          Kapitel-Nr. des Warenverzeich-      Gemäß Warenverzeichnis für die Außenhandelsstatistik.
                                                     nisses für die eingekaufte Tran-
                                                     sithandelsware
 4b          7        35         P      num          "0000000“                           Konstante "0000000“
 5           7        42         P      alpha        Einkaufsland Transithandel          Kurzbezeichnung gemäß Länderverzeichnis für die Zahlungsbilanzstatistik
 6           3        49         P      alpha        Ländercode für Einkaufsland         2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                     Transithandel                       lungsbilanzstatistik; linksbündig zu belegen; 3. Stelle Leerzeichen
 7       12           52         P      num          Einkaufspreis Transithandel (Vor-   Angabe in Auftragswährung (siehe Feld T13),
                                                     kommastellen)                       bei Euro-Gegenwertzahlungen : Angabe in Euro und Feld T19 mit ‚91‘ bele-
                                                                                         gen
 8           1        64         P      alpha        Verkauf der Transithandelsware an   Ja (= J) bzw. Nein (= N)
                                                     Gebietsfremde
                                                     (durchgehandeltes Transithandels-
                                                     geschäft)
 9           1        65         P      alpha        Kennzeichnung Verkauf der Tran-     Ja (= J) bzw. Nein (= N)
                                                     sithandelsware an Gebiets-
                                                     ansässige
                                                     (gebrochenes Transithandelsge-
                                                     schäft)
 10          1        66         N      alpha                                            Reserve
 11          1        67         P      alpha        Kennzeichnung Transithandels-       Ja (= J) bzw. Nein (= N)
                                                     ware unverkauft auf Lager im Aus-
                                                     land
```

## [Seite 52](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=52)

```text
Kapitel:              Version:            Financial Transaction Services (FinTS)
                  A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:                Stand:              Kapitel:         Nationale Datenformate
                 50            20.01.2014 Abschnitt:       DTAZV

           Länge
Feld         in       1. Stelle   Feld-      Daten-                    Inhalt                                              Erläuterungen
                                      1)           2)
           Bytes      im Satz     art       format
 12         27           68       K/P      alpha        Warenbezeichnung der verkauften     Nur belegt, wenn durchgehandelter Transithandel
                                                        Transithandelsware                  (J in Feld V8) und nicht identisch mit Feld V3
13a          2           95       K/P      num          Kapitel-Nr. des Warenverzeich-      Gemäß Warenverzeichnis für die Außenhandelsstatistik; nur belegt, wenn
                                                        nisses für die verkaufte Tran-      durchgehandelter Transithandel (J in Feld V8) und wenn Feld V13a nicht
                                                        sithandelsware                      identisch mit Feld V4a;
13b          7           97         P      num          "0000000“                           Konstante "0000000“
 14          4          104       K/P      alpha        Fälligkeit Verkaufserlös Transit-   Nur belegt, wenn durchgehandelter Transithandel
                                                        handel                              (J in Feld V8), Format: JJMM
 15          7          108       K/P      alpha        Käuferland Transithandel            Kurzbezeichnung gemäß Länderverzeichnis für die Zahlungsbilanzstatistik;
                                                                                            nur belegt, wenn durchgehandelter Transithandel (J in Feld V8)
 16          3          115       K/P      alpha        Ländercode für                      2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                        Käuferland                          lungsbilanzstatistik; linksbündig zu belegen; 3. Stelle Leerzeichen;
                                                                                            nur belegt, wenn durchgehandelter Transithandel (J in Feld V8)
 17         12          118       K/P      num          Verkaufspreis Transithandel (Vor-   Nur belegt, wenn durchgehandelter Transithandel (J in Feld V8);
                                                        kommastellen)                       Angabe in Auftragswährung (siehe Feld T13),
                                                                                            bei Euro-Gegenwertzahlungen : Angabe in Euro und Feld T19 mit ‚91‘ bele-
                                                                                            gen
 18         40          130       K/P      alpha        Ergänzungsangaben Transithandel Name und Sitz des Nachkäufers bei gebrochenem Transithandel (J in Feld
                                                                                        V9)
 19         87          170         N      alpha                                            Reserve
            256
1) K = Kannfeld; P = Pflichtfeld; K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien               N = nicht belegbares Feld
2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)     num =              numerische Daten (rechtsbündig, nicht belegte Stellen: Nul-
len)
```

## [Seite 53](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=53)

```text
Financial Transaction Services (FinTS)                                                                                                     Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                   4.1 FV              A
Kapitel:          Nationale Datenformate                                                                                                   Stand:                  Seite:
Abschnitt:        DTAZV                                                                                                                               20.01.2014              51

Aufbau und Erläuterungen der Datei
Datensatz W (Meldedatensatz für Dienstleistungen, Übertragungen und Kapitaltransaktionen)
       Länge
Feld     in          1. Stelle   Feld-      Daten-                   Inhalt                                            Erläuterungen
                                     1)           2)
       Bytes         im Satz     art       format
 1           4          1          P      binär/       Satzlänge                      Längenangabe des Satzes nach den Konventionen für variable Satzlängen
                                          num                                         (binär bei Bändern, numerisch bei Disketten und DFÜ)
 2           1          5          P      alpha        Satzart                        Konstante "W“
 3           1          6          P      num          Belegart                       Dienstleistungen, Übertragungen            = ‘2’
                                                                                      Kapitaltransaktionen und Kapitalerträge    = ‘4’
 4           3          7          P      num          Kennzahl                       Gemäß Leistungsverzeichnis (Anlage LV zur AWV)
 5           7          10         P      alpha        Land                           Kurzbezeichnung gemäß Länderverzeichnis
                                                                                      für die Zahlungsbilanzstatistik (siehe Anhang 3, Abschnitt E)
 6           3          17         P      alpha        Ländercode                     2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                                                      lungsbilanzstatistik (siehe Anhang 3, Abschnitt E) ;
                                                                                      linksbündig zu belegen; 3. Stelle Leerzeichen
                                                                                                                                                                   3
 7           7          20       K/P      alpha        Anlageland bei                 Kurzbezeichnung gemäß Länderverzeichnis für die Zahlungsbilanzstatistik
                                                       Kapitalverkehr
 8           3          27       K/P      alpha        Ländercode für                 2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                                                                          3
                                                       Anlageland                     lungsbilanzstatistik ; linksbündig zu belegen; 3. Stelle Leerzeichen
 9       12             30         P      num          Betrag für Dienstleistungen,   Angabe in Auftragswährung (siehe Feld T13),
                                                       Kapitalverkehr, Sonstiges      bei Euro-Gegenwertzahlungen: Angabe in Euro und Feld T19 mit ‚91‘ bele-
                                                       (Vorkommastellen)              gen
 10     140             42         P      alpha        nähere Angaben zur zugrunde    Wichtige Einzelheiten des Grundgeschäfts
                                                       liegenden Leistung
 11      75            182         N      alpha                                       Reserve
        256

             3
                 Kann leer gelassen werden, wenn die Felder 5 und 6 gemäß Anhang 3, Abschnitt E, belegt sind.
```

## [Seite 54](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=54)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
             A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     Nationale Datenformate
            52            20.01.2014 Abschnitt:   DTAZV

         Länge
Feld       in    1. Stelle   Feld-     Daten-               Inhalt                                              Erläuterungen
                                 1)          2)
         Bytes   im Satz     art      format
1) K = Kannfeld; P = Pflichtfeld; K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien    N = nicht belegbares Feld
2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)     num =   numerische Daten (rechtsbündig, nicht belegte Stellen: Nul-
len)
```

## [Seite 55](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=55)

```text
Financial Transaction Services (FinTS)                                                                                            Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                          4.1 FV              A
Kapitel:         Nationale Datenformate                                                                                           Stand:                  Seite:
Abschnitt:       DTAZV                                                                                                                       20.01.2014              53
```

Aufbau und Erläuterungen der Datei

Datensatz Z (Datei-Nachsatz)
Der Datei-Nachsatz dient der Abstimmung. Er ist pro Datei nur einmal vorhanden.

```text
       Länge
Feld     in        1. Stelle   Feld-     Daten-                    Inhalt                                         Erläuterungen
                                   1)          2)
       Bytes       im Satz     art      format
 1           4        1          P      binär /     Satzlänge                     Längenangabe des Satzes nach den Konventionen für variable Satzlänge
                                         num                                      (binär bei Bändern, numerisch bei Disketten und DFÜ)
 2           1        5          P       alpha      Satzart                       Konstante "Z"
 3       15           6          P       num        Summe aller Beträge           Summe der Betragsangabe in Feld T14a (über alle Währungen)
                                                    (nur Vorkommastellen)
 4       15           21         P       num        Anzahl der
                                                    Datensätze T
 5      221           36         N       alpha                                    Reserve
        256
1) K = Kannfeld; P = Pflichtfeld; K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien      N = nicht belegbares Feld
2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)
   num = numerische Daten (rechtsbündig, nicht belegte Stellen: Nullen)
```

## [Seite 56](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=56)

```text
Kapitel:        Version:             Financial Transaction Services (FinTS)
            A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           54            20.01.2014 Abschnitt:   DTAZV
```

### B.2.1.3 Anhang 1: Schlüssel zur Kennzeichnung der Zahlungsart

```text
zwischenbetrieblich 00 =       Standardübermittlung (z. B. briefliche, SWIFT-Normal)
festgelegt          10 =       Telex-Zahlung oder SWIFT-Eilig
                                                                                        1
                    11 =       Taggleiche Eilüberweisung in Euro (EUE-Überweisung)
                    13 =       EU-Standardüberweisung, d.h. eine grenzüberschreitende
                               Überweisung gemäß Artikel 2 a) i) der Verordnung Nr.
                               2560/2001 des Europäischen Parlaments und des Rates der
                               Europäischen Union über grenzüberschreitende Überweisun-
                               gen in Euro, die in Euro bis zu einem Betrag von 12.500 Euro
                               lautet und bei der laut Artikel 5 (2) die IBAN des Begünstigten
                               und der BIC des Kreditinstitutes des Begünstigten anzugeben
                               ist.
                        15 =   Grenzüberschreitende Überweisung gemäß bilateraler Abspra-
                               che mit dem Kreditinstitut
                        20 =   Scheckziehung, Versandform freigestellt
                        21 =   Scheckziehung, Versandform per Einschreiben
                        22 =   Scheckziehung, Versandform per Eilboten
                        23 =   Scheckziehung, Versandform per Einschreiben/Eilboten
                        30 =   Scheckziehung an Auftraggeber, Versandform freigestellt
                        31 =   Scheckziehung an Auftraggeber, Versandform Einschreiben
                        32 =   Scheckziehung an Auftraggeber, Versandform Eilboten
                        33 =   Scheckziehung an Auftraggeber, Versandform Einschrei-
                               ben/Eilboten
zwischenbetrieblich      34                                     42
reserviert               35                                     43
                         36                                     44
                         37                                     45
                         38                                     46        zunächst frei
                         39                                     47
                         40                                     48
                         41                                     49

innerbetrieblich         50                                    62
                         51                                    63
                         52                                    64
                         53                                    65
                         54                                    66
                         55                                    67
                         56                                    68
                         57                                    69
                         58                                    70
                         59                                    bis
                         60                                    99
                         61

1 Bitte beachten Sie die besonderen Cut-off–Zeiten für EUE-Zahlungen.
```

## [Seite 57](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=57)

```text
Financial Transaction Services (FinTS)                                           Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                       4.1 FV              A
Kapitel:          Nationale Datenformate                                         Stand:                Seite:
Abschnitt:        DTAZV                                                                   20.01.2014              55
```

### B.2.1.4 Anhang 2: Weisungsschlüssel Zahlungen

```text
Ausprägung
  Schl.          Abk.                                        Klartext
 DTAZV          SWIFT-
                MT103

      01         BONL       Payment is to be made to the beneficiary customer only.
                            Nur an Begünstigten zahlen.

      02        CHQB        Pay beneficiary customer only by cheque. The optional account number.
                            line in field 59 (MT103) must not be used
                            Nur mittels Scheck zahlen.

      04         HOLD       Beneficiary customer/claimant will call; pay upon identification.
                            Nur nach Identifikation zahlen.

      06        PHON        Please advise account with institution by phone.
                            Bank des Begünstigten per Telefon avisieren.

      07         TELE       Please advise account with institution by the most efficient means of tele-
                            communication.
                            Bank des Begünstigten auf effektivste Weise per Telekommunikation avi-
                            sieren.

      09         PHOB       Please advise/contact beneficiary/claimant by phone.
                            Begünstigten per Telefon avisieren.

      10         TELB       Please advise/contact beneficiary/claimant by the most efficient means of
                            telecommunication
                            Begünstigten auf effektivste Weise per Telekommunikation avisieren.

      11         CORT       Payment is made in settlement of a trade, eg, foreign exchange deal, se-
                            curities transaction.
                            Deckung z.B. für Devisen- oder Wertpapier-Geschäft.

      12         INTC       The payment is an intra-company payment, ie, a payment between two
                            companies belonging to the same group.
                            Konzern-interne Zahlung.

      91                    Euro - Gegenwertzahlung:
                            (Verwendung ist nur in Feld T 19 zugelassen,
                            siehe Anhang 1a)
```

### B.2.1.5 Anhang 2a Weisungsschlüssel für "Euro-Gegenwertzahlungen"

```text
(Nicht erlaubt bei EU-Standardüberweisungen und taggleichen Eilüberweisungen in
Euro (EUE-Überweisungen),
 d.h.: bei Zahlungsartschlüssel ‚13‘ oder ‚11‘ in Feld T22)
Die Weisung "Euro-Gegenwertzahlung" kann nur im Feld T19 erteilt werden.
                  T19 = 91 = Euro-Gegenwertzahlung
Der in den Feldern T14a und T14b angegebene Betrag ist der Euro-Betrag, der in
die in Feld T13 angegebene Währung konvertiert und in dieser Währung an den
Begünstigten bzw. Scheckempfänger gezahlt wird.
Eine Euro-Gegenwertzahlung kann nur zu Lasten eines Euro-Kontos erfolgen.
```

## [Seite 58](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=58)

```text
Kapitel:        Version:            Financial Transaction Services (FinTS)
            A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           56            20.01.2014 Abschnitt:   DTAZV
```

### B.2.1.6 Anhang 3 Erläuterungen der Deutschen Bundesbank zu beleglos erteilten

Zahlungsaufträgen im Außenwirtschaftsverkehr

```text
Zu Zahlungsaufträgen im Außenwirtschaftsverkehr sind statistische Angaben nach §§ 59 ff. AWV ab-
zugeben. Die statistischen Angaben, für die eine gesetzliche Auskunftspflicht besteht, sind zur Erstel-
lung der deutschen Zahlungsbilanz durch die Bundesbank erforderlich. Diese Angaben unterliegen der
Geheimhaltung und werden nicht an andere Stellen weitergegeben.
Rechtsgrundlagen: Außenwirtschaftsgesetz (AWG), Außenwirtschaftsverordnung (AWV), Bundessta-
tistikgesetz (BStatG).
```

### A. Meldepflicht, Meldefreigrenze und Aufbewahrungsfrist

```text
1. Zu melden sind Zahlungen von Gebietsansässigen über gebietsansässige Geldinstitute:
     • an Gebietsfremde auf Auslandskonten;
     • an Gebietsfremde auf Inlandskonten;
• für Rechnung von Gebietsfremden an Gebietsansässige;
• auf eigene Konten oder auf Konten anderer Gebietsansässiger im Ausland, soweit die vereinbarte
  Einlagedauer mehr als 12 Monate beträgt.

2. Nicht zu melden sind:
• Zahlungen bis zum Betrage von 12.500 Euro oder Gegenwert;
• Zahlungen, die nur Wareneinfuhren betreffen;
• Auszahlungen oder Rückzahlungen von Krediten und Einlagen mit einer vereinbarten Laufzeit bis
zu 12 Monaten.
   Zinsen aus diesen Geschäften sind meldepflichtig;
• Zahlungen zwischen Gebietsfremden und deren Weiterleitung durch Gebietsansässige.

                    1
3. Die Meldungen sind 3 Jahre lang in einer vom Meldepflichtigen wählbaren Form aufzubewahren.
    Die aufbewahrten Daten müssen ggf. in eine lesbare Darstellung überführt werden können.
```

### B. Abgabe der Meldung (Feld 9 des Datensatzes Q)

Bei meldepflichtigen Zahlungen für Dienstleistungen, Übertragungen, Kapitalverkehrstransaktionen
sind grundsätzlich sowohl bei Datenträgeraustausch als auch bei Datenfernübertragung Datensätze W
zu belegen und zusammen mit dem Zahlungsauftrag (Datensätze Q und T) beim beauftragten Geldin-
stitut einzureichen. Zahlungen im Transithandel sollen gesammelt mit Vordruck Z4 bzw. mit entspre-
chenden Datensätzen gemeldet werden. Sie können auch einzeln mit dem Datensatz V in diesem Da-
tenträgeraustausch oder dieser Datenfernübertragung gemeldet werden.

```text
Meldung in anderer Form:
     Sachverhalt                                                    AWV-Vordruck

1
 Dies ist der Inhalt der Datensätze V, W und Q (ohne Feld Q4) sowie der Felder 3, 5, 8, 9a, 9b, 10a, 10b, 13,
14a, 14b, 15, 16, 17, 18, 19 und 24 - 27 des Datensatzes T
```

## [Seite 59](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=59)

```text
Financial Transaction Services (FinTS)                              Version:                 Kapitel:
Dokument: Messages - Finanzdatenformate                                             4.1 FV              A
Kapitel:     Nationale Datenformate                                 Stand:                   Seite:
Abschnitt:   DTAZV                                                           20.01.2014                 57

       Transithandel                                          Z4 (vorzugsweise)
       Ausnahmegenehmigungen                                  Z4 (wie vereinbart)
       Ausgleich von Salden aus Verrechnungskonten            Z4 (Meldung von Bruttozahlungen
                                                              obligatorisch)
       Zahlungen im Zusammenhang mit dem Betrieb              Z8 (obligatorisch)
       der Seeschifffahrt
```

Das Feld 9 des Datensatzes Q muss mit ‘J’ belegt werden, wenn die Datei mindestens einen Meldeda-
tensatz (V oder W) enthält.

### C. Angaben zum Zahlungspflichtigen (Feld 24 des Datensatzes T)

Falls der im Datensatz Q genannte Auftraggeber Zahlungen für Dritte (z.B. Konzerntöchter) in Auftrag
gibt, sind im Feld 24 des Datensatzes T das Kennzeichen ‘INVF’, die Bundesland-Nummer und die
Firmennummer bzw. Bankleitzahl des Zahlungspflichtigen einzufügen.

### D. Meldewährung (Feld 18 des Datensatzes T)

```text
Die Beträge in den Meldedatensätzen V und W müssen ab 1.7.2003 in der in Feld T13 ge-
nannten Auftragswährung angegeben werden. Die Verwendung der Auftragswährung er-
spart dem Meldepflichtigen die Umrechnung in Euro.
Bei Euro-Gegenwertzahlungen sind die Beträge in den Meldedatensätzen prinzipiell in Euro
anzugeben.
Die Möglichkeiten für die Währung in den Meldedatensätzen und deren Kennzeichnung sind
in folgender Tabelle zusammengestellt:

                 Zahlungstyp                  Meldewährung             Spezielle
                                                                       Belegung
                                                                       von T19
                 Euro-Gegenwertzahlung        Euro                           ‘91’
                 Sonstige Zahlung             Auftragswährung T13
```

E. Erläuterungen zu einzelnen Positionen

Transithandel (Datensatz V) siehe B.
Mit dem Kaufpreis sollte gleichzeitig der Eingang bzw. der voraussichtliche Eingang der
Zahlung angezeigt werden.

Zahlungen für Dienstleistungen, Übertragungen, Kapitaltransaktionen und den Sons-
tigen Warenverkehr (Datensatz W)

## [Seite 60](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=60)

```text
Kapitel:        Version:            Financial Transaction Services (FinTS)
           A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           58            20.01.2014 Abschnitt:   DTAZV

Die Leistungen, die der Zahlung zugrunde liegen, sind in Feld 10 des Datensatzes W aus-
führlich und aussagefähig zu beschreiben.
Bei Wertpapiergeschäften ist die genaue Wertpapierbezeichnung, möglichst mit der Wert-
papier-Kenn-Nummer oder ISIN (laut Verlag Wertpapier-Mitteilungen), anzugeben.
Kennzahl (Feld 4 des Datensatzes W)
Für die Kennzahl gilt das Leistungsverzeichnis (Anlage LV zur AWV) sowie das Verzeichnis über die
erweiterten Kennzahlen. Hinweise finden Sie in der Homepage der Deutschen Bundesbank
(www.Bundesbank.DE -> Meldewesen -> Außenwirtschaft -> Schlüsselverzeichnisse → Spezielles
Verzeichnis ausgewählter Kennzahlen für die Statistik des Zahlungsverkehrs mit fremden Wirtschafts-
gebieten für ausgehende Zahlungen im DTAZV).
Falls Sie keine zutreffende Kennzahl (Leistungsart) finden, setzen Sie bitte die Sammel-
kennzahl 900 ein; beschreiben Sie die zugrunde liegende Leistung in Feld 10 des Datensat-
zes W so detailliert, dass sie innerhalb der Zahlungsbilanz zuzuordnen ist.

Land (Felder 5 und 6 des Datensatzes W)
In der Regel ist hier anzugeben:
   Land, in dem der Gläubiger der Zahlung ansässig ist;
davon abweichend gilt:
-   bei ausländischen Wertpapieren:                 Land des Emittenten;
-   bei ausländischen Finanzderivaten:              Land des Börsensitzes bzw. des Stillhalters;
-   bei Darlehensauszahlung und Ankauf
    von Auslandsforderungen:                        Land des Schuldners;
-   bei Direktinvestitionen im Ausland:             Land, in dem sich das Investitionsobjekt befindet;
-   bei Grundstücken im Ausland:                    Land, in dem sich das Grundstück befindet;
-   bei Zahlungen für Baustellen im Ausland:        Land der Baustelle
-   bei unentgeltlichen Zuwendungen
    (Schenkungen):                                  Land des Begünstigten.

Gegebenenfalls ist anstelle des Landes der Name der Internationalen Organisation in Abkürzung ein-
zusetzen.
```

F. Zahlungen für Wareneinfuhren
Zahlungen, die nur Wareneinfuhren betreffen, sind nicht meldepflichtig.
Sofern Zahlungen außer Wareneinfuhren jedoch auch meldepflichtige Sachverhalte be-
treffen, gilt Abschnitt B.
Zu beachten ist, dass Nebenleistungen im Warenverkehr, wie z. B. Rabatte bei Exporten,
Kennzahl 600, auch weiterhin meldepflichtig sind.

```text
G. Telefon/Durchwahl (Feld 24 des Datensatzes T)
Mit der Angabe der Telefon-Nummer ermöglichen Sie der Bundesbank, Rückfragen schnell
mit Ihnen zu klären.
```

## [Seite 61](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=61)

```text
Financial Transaction Services (FinTS)                                       Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                   4.1 FV              A
Kapitel:           Nationale Datenformate                                    Stand:                Seite:
Abschnitt:         DTAZV                                                              20.01.2014              59

H. Auskünfte, Informationsmaterial und Vordrucke
Informationsmaterial finden Sie in der Homepage der Deutschen Bundesbank (www.Bundesbank.DE
-> Meldewesen -> Außenwirtschaft -> Meldungen Z1, Z4). Außerdem erhalten Sie Auskünfte und In-
formationsmaterial bei der Deutschen Bundesbank unter ☎ 0800-1234 111 (entgeltfrei)
```

### B.2.1.7 Anhang 4: Zulässige Länder für EU-Standardüberweisungen 1

```text
Land                                    ISO-Ländercode Land                               ISO-Ländercode
Österreich                                     AT            Griechenland                         GR
Belgien                                        BE            Irland                               IE
Dänemark                                       DK            Italien                               IT
Spanien                                        ES            Luxemburg                            LU
Finnland                                        FI           Martinique                           MQ
Frankreich                                     FR            Niederlande                          NL
Großbritannien                                 GB            Portugal                             PT
Französisch Guyana                             GF            Réunion                              RE
Guadeloupe                                     GP            Schweden                             SE
```

Der BIC der Bank des Begünstigten enthält an den Stellen 5-6 einen der vorstehenden ISO-Ländercodes

```text
1
    Die Liste der Länder wird ggf. erweitert werden.
```

## [Seite 62](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=62)

```text
Kapitel:             Version:            Financial Transaction Services (FinTS)
               A                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:              Kapitel:     Nationale Datenformate
               60             20.01.2014 Abschnitt:   DTAZV
```

### B.2.2 DTAZV Handbuch 2004

```text
Version: gültig ab 1. 5. 2004
Änderungen gegenüber dem Handbuch für 2003 (Stand 3. Februar 2003) :
• Die Liste der zulässigen Länder für EU-Standardüberweisungen in Anhang 4
  wurde um die am 1. 5. 2004 der EU beitretenden Länder erweitert.
• Bei EUE-Zahlungen ist in Feld T18 auch der Weisungsschlüssel ‚95‘ erlaubt.
• Liegen einer meldepflichtigen Zahlung Wertpapiergeschäfte zu Grunde, so sind
  in Feld W10 die internationalen Wertpapierkennnummern (ISIN) statt der deut-
  schen Wertpapierkennnummern (WKN) anzugeben. (vgl. Anhang 3 E)
```

### B.2.2.1 Bedingungen für Datenfernübertragung

```text
Eine Datenübertragung darf nur eine physische Datei mit Zahlungsverkehrsdaten
enthalten.
```

### ♦ Zeichencode<sup>1</sup>

```text
Zugelassen sind
• die numerischen Zeichen 0 bis 9 (X’30’ - X’39’)
• die Großbuchstaben A - Z (X’41’ - X’5A’)
• die Sonderzeichen
            Leerzeichen                „„     = X’20’
            Punkt                      „.“    = X’2E’
            Komma                      „,“    = X’2C’
            kaufmännisch „und“         „&“    = X’26’*
            Trennstrich                „-„    = X’2D’
            Schrägstrich               „/“    = X’2F’
            Plus-Zeichen               „+“    = X’2B’
            Stern                      „*“    = X’2A’*
            Dollar-Zeichen             „$“    = X’24’*
                                                     *
            Prozent-Zeichen            „%“    = X’25’
Die Umlaute Ä, Ö, Ü sind wie AE, OE, UE aufzuzeichnen, das ß wie SS.
Für den richtigen Ausdruck davon abweichender Zeichen übernehmen die Kredit-
institute keine Haftung.
```

### ♦ Dateiaufbau

```text
Die logische Datei ist wie folgt aufzubauen:
• Datensatz Q = Daten-Vorsatz mit 256 Byte
• Datensatz T             = Einzelzahlungsauftrag mit 768 Byte
• Datensatz V = Meldedatensatz zum Transithandel mit 256 Byte

1
         Codierungen gemäß DIN 66003 (Ausgabe Juni 1974), Code Tabelle 2, Deutsche Referenz-Ver-
         sion.
*
         z.Zt. nicht zugelassen
```

## [Seite 63](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=63)

```text
Financial Transaction Services (FinTS)                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                         4.1 FV              A
Kapitel:       Nationale Datenformate                              Stand:                Seite:
Abschnitt:     DTAZV                                                        20.01.2014              61

             • Datensatz W = Meldedatensatz für Dienstleistungs-, Kapitalverkehr und
                             Sonstiges mit 256 Byte
             • Datensatz Z     = Daten-Nachsatz mit 256 Byte
```

Die Datensätze Q und Z gibt es nur einmal. Die restlichen Datensätze können be-
liebig oft vorkommen, ihre Reihenfolge ist lediglich durch ihren logischen Zusam-
menhang bestimmt und wird in der folgenden Abbildung schematisch dargestellt.

```text
Q-Satz

T-Satz
```

V- oder W-Satz ( max. 8)

```text
Z-Satz
```

Es ist nicht zulässig, eine Datei auf mehrere Übertragungen aufzuteilen.
Abweichungen von dem Aufbau und den Spezifikationen bedürfen besonderer Ab-
sprachen. Bei Verstößen, die zu einem Programmabbruch führen, insbesondere bei
falscher Satzlänge und falschem Datenformat, ist der Empfänger berechtigt, die
gesamte Datei unbearbeitet zurückzusenden.

## [Seite 64](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=64)

```text
Kapitel:         Version:               Financial Transaction Services (FinTS)
            A                    4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:               Kapitel:          Nationale Datenformate
           62              20.01.2014 Abschnitt:        DTAZV
```

### B.2.2.2 Aufbau der Datensätze

Aufbau und Erläuterungen der Datei

Datensatz Q (Datei-Vorsatz)
Dieser Satz enthält kundenbezogene Informationen, die in der gesamten Datei Gültigkeit haben. Der Vorsatz ist nur einmal pro Datei enthalten.

```text
             Länge
Feld           in     1. Stelle   Feld-     Daten-               Inhalt                                          Erläuterungen
                                      1)          2)
             Bytes    im Satz     art      format
   1           4         1          P       binär/     Satzlänge             Längenangabe des Satzes nach den Konventionen für variable Satzlänge
                                             num                             (binär bei Magnetbandkassetten, numerisch bei Disketten)
   2           1         5          P       alpha      Satzart               Konstante "Q"
   3           8         6          P        num       BLZ                   Dateiempfangendes Kreditinstitut
   4           10        14         P        num       Kundennummer          Ordnungsnummer gemäß Vereinbarung mit dem dateiempfangenden Kreditinstitut
                                                                             (ggf. Kontonummer)
   5         4x35        24         P       alpha      Auftraggeberdaten     Zeile 1 und 2 :Name
                                                                             Zeile 3       :Straße / Postfach
                                                                             Zeile 4       :Ort
   6           6        164         P        num       Erstellungsdatum      Format: JJMMTT
   7           2        170         P        num       laufende Nummer       Laufende Tagesnummer
   8           6        172         P        num       (erster) Ausführungs- Format: JJMMTT;
                                                       termin Datei          gleich oder bis zu höchstens 15 Kalendertage nach dem Datum aus Feld Q6
   9           1        178         P       alpha      Weiterleitung an die Soll das dateiempfangende Kreditinstitut Meldedaten zu den nachfolgenden Zahlungen
                                                       Meldebehörde         an die Bundesbank weiterleiten ?      (siehe Erläuterungen im Anhang 3)
                                                                            'J'        Ja
                                                                            'N'        Nein
   10          2        179       K/P        num       Bundeslandschlüssel   Zwingend belegt, wenn Meldedaten zu den Zahlungen an die Bundesbank weitergelei-
                                                                             tet werden sollen. ('J' in Feld Q9)
```

## [Seite 65](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=65)

```text
Financial Transaction Services (FinTS)                                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                            4.1 FV          A
Kapitel:       Nationale Datenformate                                                 Stand:                Seite:
Abschnitt:     DTAZV                                                                           20.01.2014            63

                       Länge
               Feld      in     1. Stelle   Feld-     Daten-            Inhalt                                            Erläuterungen
                                                1)          2)
                       Bytes    im Satz     art      format
                11       8        181       K/P       num        Firmennummer / BLZ    Siehe Erläuterungen Feld Q10
                                                                 des Auftraggebers
                12       68       189         N       alpha                            Reserve
                        256
             1) K = Kannfeld;     P = Pflichtfeld;   K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien    N = nicht belegbares Feld
             2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)        num = numerische Daten (rechtsbündig, nicht belegte Stellen: Nul-
             len)
```

## [Seite 66](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=66)

```text
Kapitel:              Version:               Financial Transaction Services (FinTS)
             A                        4.1 FV Dokument: Messages - Finanzdatenformate
Seite:                Stand:              Kapitel:        Nationale Datenformate
             64                20.01.2014 Abschnitt:      DTAZV
```

Aufbau und Erläuterungen der Datei
Datensatz T (Einzeldatensatz)
Der Einzeldatensatz enthält Informationen über den auszuführenden Transferauftrag.

```text
                                                                                                                                                                                            5
                                                                                                                               1)            EU-Standard-            EUE- Überweisungen
                                                                Inhalt                Erläuterungen allgemein           Feldart                            4
             Länge                                                                                                                           überweisungen
                          1. Stelle      Daten-                                                                         allgemei-
    Feld       in                              2)
                          im Satz       format                                                                           ne Zah-
             Bytes                                                                                                              3
                                                                                                                                    Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                        lungen          1)                             1)
                                                                                                                                    art        gungsvorschriften   art       gungsvorschriften
         1        4            1         binär /    Satzlänge              Längenangabe des Satzes nach den Kon-           P          P                              P
                                          num                              ventionen für variable Satzlänge
                                                                           (binär bei Magnetbandkassetten,
                                                                           numerisch bei Disketten)
         2        1            5         alpha      Satzart                Konstante "T"                                   P          P                              P
         3        8            6          num       BLZ                    BLZ der kontoführenden Stelle des mit dem       P          P                              P
                                                                           Auftragswert zu belastenden Kontos
                                                                           (Feld T4b)
     4a           3            14        alpha      ISO-Währungscode       Für mit Auftragswert zu belastendes Konto.      P          P        Nur 'EUR' zuläs-      P      Nur 'EUR' zulässig
                                                                                                                                               sig
     4b       10               17         num       Kontonummer            Mit Auftragswert zu belastendes Konto           P          P                              P

3
  d.h. alle Zahlungen außer EU-Standardüberweisungen und EUE-Überweisungen
4
  Eine „EU-Standardüberweisung“ ist eine grenzüberschreitende Überweisung gemäß Artikel 2 a) i) der Verordnung Nr. 2560/2001 des Europäischen Parlaments und
  des Rates der Europäischen
  Union über grenzüberschreitende Überweisungen in Euro, die in Euro bis zu einem Betrag von 12.500 Euro lautet und bei der laut Artikel 5 (2) die IBAN des Begünstig-
  ten und der BIC des Kreditinstitutes des Begünstigten anzugeben ist.
5
  Taggleiche Eilüberweisung in Euro. Bitte beachten Sie die institutsindividuellen Cut-Off-Zeiten für EUE-Zahlungen.
```

## [Seite 67](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=67)

```text
Financial Transaction Services (FinTS)                                                  Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                              4.1 FV          A
Kapitel:      Nationale Datenformate                                                    Stand:                Seite:
Abschnitt:    DTAZV                                                                              20.01.2014            65

                                                                                                                                                                                                   5
                                                                                                                                    1)            EU-Standard-            EUE- Überweisungen
                                                        Inhalt                     Erläuterungen allgemein                  Feldart                             4
             Länge                                                                                                                                überweisungen
                     1. Stelle    Daten-                                                                                    allgemei-
    Feld       in                       2)
                     im Satz     format                                                                                      ne Zah-
             Bytes                                                                                                                  3
                                                                                                                                         Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                            lungen           1)                             1)
                                                                                                                                         art        gungsvorschriften   art       gungsvorschriften
      5        6        27        num        Ausführungstermin          Format: JJMMTT;                                        K           K                              K
                                             Einzelzahlung,             gleich oder nach dem Datum aus Feld Q8,
                                             wenn abweichend von        jedoch bis zu höchstens 15 Kalendertage
                                             Feld Q8                    nach dem Datum aus Feld Q6;
                                                                        fehlt der Termin in T5, so wird das Datum in
                                                                        Q8 als Ausführungstermin angenommen.
      6        8        33        num        BLZ                        BLZ der kontoführenden Stelle des mit Ent-            K/P          N                            K/P
                                                                        gelten und Auslagen zu belastenden Kon-
                                                                        tos.
                                                                        (belegt, wenn dieses Konto abweicht von
                                                                        Auftragswertkonto)
     7a        3        41        alpha      ISO-Währungscode           Währungscode des mit Entgelten und Aus-               K/P          N                            K/P      Nur 'EUR' zulässig
                                                                        lagen zu belastenden Kontos.
                                                                        (belegt, wenn dieses Konto abweicht von
                                                                        Auftragswertkonto)

     7b       10        44        num        Kontonummer                Kontonummer des mit Entgelten und Aus-                K/P          N                            K/P
                                                                        lagen zu belastenden Kontos.
                                                                        (belegt, wenn dieses Konto abweicht von
                                                                        Auftragswertkonto)

      8       11        54        alpha      Bank Identifier Code       Sofern die Zahlung an ein deutsches Kre-              K/P          P       Bank Identifier        P      Bank Identifier
                                             (BIC) der Bank des         ditinstitut erfolgt, alternativ auch die BLZ                               Code (BIC) ist                Code (BIC) ist
                                             Begünstigten oder          des Begünstigten, wobei dieser drei
                                                                                                                                                   Pflicht. Institut             Pflicht.
                                             sonstige Identifikation,   Schrägstriche voranzustellen sind.
                                                                                                                                                   muss in einem
                                             z.B. CHIPS-ID              (Nicht zu belegen bei Scheckziehungen,                                     der Länder ge-
                                                                        d.h. bei den Zahlungsartschlüsseln 20-23                                   mäß Anhang 4
                                                                        und 30-33 in Feld T22)                                                     ansässig sein.
```

## [Seite 68](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=68)

```text
Kapitel:            Version:               Financial Transaction Services (FinTS)
           A                        4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:               Kapitel:       Nationale Datenformate
           66                 20.01.2014 Abschnitt:     DTAZV

                                                                                                                                                                                               5
                                                                                                                                  1)            EU-Standard-            EUE- Überweisungen
                                                            Inhalt                    Erläuterungen allgemein             Feldart                             4
           Länge                                                                                                                                überweisungen
                        1. Stelle      Daten-                                                                             allgemei-
    Feld     in                              2)
                        im Satz       format                                                                               ne Zah-
           Bytes                                                                                                                  3
                                                                                                                                       Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                          lungen           1)                             1)
                                                                                                                                       art        gungsvorschriften   art       gungsvorschriften
     9a         3            65        alpha      Ländercode für Bank      2-stelliger ISO-alpha-Ländercode gemäß           K/P          N                              N
                                                  des Begünstigten         Länderverzeichnis für die Zahlungsbilanz-
                                                                           statistik; linksbündig zu belegen;
                                                                           3. Stelle Leerzeichen
                                                                           (Pflichtfeld, wenn Feld T8 nicht belegt;
                                                                           nicht zu belegen bei Scheckziehungen, d.h.
                                                                           bei den Zahlungsartschlüsseln 20-23 und
                                                                           30-33 in Feld T22)

     9b    4X35              68        alpha      Anschrift der Bank des   Pflichtfeld, wenn Feld T8 nicht mit BIC-         K/P          N                              N
                                                  Begünstigten             Adresse bzw. - bei Zahlungen an ein deut-
                                                                           sches Kreditinstitut - nicht mit BLZ belegt;
                                                                           sofern Anschrift nicht bekannt, Konstante
                                                                           „UNBEKANNT"
                                                                                    Zeile 1 und 2: Name
                                                                                    Zeile 3      : Straße
                                                                                    Zeile 4      : Ort
                                                                           (Nicht zu belegen bei Scheckziehungen,
                                                                           d.h. bei den Zahlungsartschlüsseln 20-23
                                                                           und 30-33 in Feld T22)

     10a        3            208       alpha      Ländercode für Land      2-stelliger ISO-alpha-Ländercode gemäß            P           P                              P
                                                  des Begünstigten bzw.    Länderverzeichnis für die Zahlungsbilanz-
                                                  Scheckempfängers         statistik; linksbündig zu belegen;
                                                                           3. Stelle Leerzeichen

     10b   4X35              211       alpha      Begünstigter bzw.        Bei Zahlungsauftrag: Begünstigter                 P           P       Angabe eines           P      Angabe eines
                                                  Scheckempfänger          Bei Scheckziehung: Scheckempfänger                                    Scheckempfän-                 Scheckempfängers
                                                                                  Zeile 1 und 2: Name                                            gers nicht mög-               nicht möglich
                                                                                  Zeile 3      : Straße                                          lich
                                                                                  Zeile 4      : Ort/Land.
```

## [Seite 69](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=69)

```text
Financial Transaction Services (FinTS)                                            Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                        4.1 FV          A
Kapitel:      Nationale Datenformate                                              Stand:                Seite:
Abschnitt:    DTAZV                                                                        20.01.2014            67

                                                                                                                                                                                            5
                                                                                                                              1)            EU-Standard-            EUE- Überweisungen
                                                      Inhalt                  Erläuterungen allgemein                 Feldart                             4
             Länge                                                                                                                          überweisungen
                     1. Stelle    Daten-                                                                              allgemei-
    Feld       in                       2)
                     im Satz     format                                                                                ne Zah-
             Bytes                                                                                                            3
                                                                                                                                   Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                      lungen           1)                             1)
                                                                                                                                   art        gungsvorschriften   art       gungsvorschriften
     11      2X35      351        alpha      Ordervermerk          Nur belegt bei Scheckziehung (d.h. bei den           K/P          N                              N
                                                                   Zahlungsartschlüsseln 20-23 und 30-33 in
                                                                   Feld T22) und Abweichung vom Inhalt der
                                                                   Zeilen 1 und 2 des Feldes T10b
     12       35       421        alpha      IBAN bzw. Konto-      IBAN oder Begünstigtenkonto, linksbündig,            K/P          P       Nur IBAN zuläs-        P      Nur IBAN zulässig;
                                             nummer des Begüns-    mit Schrägstrich beginnend.                                               sig;
                                             tigten                (Nicht zu belegen bei Scheckziehungen,                                                                  Linksbündig, mit
                                                                   d.h. bei den Zahlungsartschlüsseln 20-23                                  Linksbündig, mit              Schrägstrich begin-
                                                                   und 30-33 in Feld T22)                                                    Schrägstrich be-              nend.
                                                                                                                                             ginnend.
     13        3       456        alpha      Auftragswährung       ISO-Code der zu zahlenden Währung                     P           P       Nur ‚EUR‘ zuläs-       P      Nur ‚EUR‘ zulässig
                                                                                                                                             sig

     14a      14       459        num        Betrag                Rechtsbündig                                          P           P       Nur Beträge bis        P
                                             (Vorkommastellen)                                                                               maximal 12.500
                                                                                                                                             EUR
                                                                                                                                             zulässig
     14b       3       473        num        Betrag                Linksbündig                                           P           P                              P
                                             (Nachkommastellen)
     15      4X35      476        alpha      Verwendungszweck                                                            K           K                              K
     16        2       616        num        Weisungsschlüssel 1   Nicht zu belegen bei Scheckziehungen,                 K           N                              K      Nur Weisungs-
                                             (gem. Anhang 2)       (d.h. bei den Zahlungsartschlüsseln 20-23                                                               schlüssel ‚10‘, ‚11‘
                                                                   und 30-33 in Feld T22)                                                                                  und ‚12‘ aus An-
     17        2       618        num        Weisungsschlüssel 2                                                         K           N                              K
                                             (gem. Anhang 2)       Nicht zu belegen bei Scheckziehungen,                                                                   hang 2 zulässig
```

## [Seite 70](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=70)

```text
Kapitel:                Version:               Financial Transaction Services (FinTS)
               A                        4.1 FV Dokument: Messages - Finanzdatenformate
Seite:                  Stand:               Kapitel:      Nationale Datenformate
               68                 20.01.2014 Abschnitt:    DTAZV

                                                                                                                                                                                               5
                                                                                                                                 1)            EU-Standard-            EUE- Überweisungen
                                                               Inhalt                  Erläuterungen allgemein           Feldart                             4
               Länge                                                                                                                           überweisungen
                            1. Stelle      Daten-                                                                        allgemei-
    Feld         in                              2)
                            im Satz       format                                                                          ne Zah-
               Bytes                                                                                                             3
                                                                                                                                      Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                         lungen           1)                             1)
                                                                                                                                      art        gungsvorschriften   art       gungsvorschriften
     18             2            620        num       Weisungsschlüssel 3   (d.h. bei den Zahlungsartschlüsseln 20-23      K/P          N                              K      Nur Weisungs-
                                                      (gem. Anhang 2)       und 30-33 in Feld T22)                                                                            schlüssel ‚10‘, ‚11‘
                                                                            Mit ‚95‘ zu belegen, falls Meldedatensätze                                                        und ‚12‘ aus An-
                                                                            V bzw. W folgen und falls die Zahlung kei-                                                        hang 2 zulässig
                                                                            ne Euro-Gegenwertzahlung ist (vgl. Feld
                                                                                  3                                                                                           Nur Weisungs-
                                                                            T19).                                                                                             schlüssel ‚10‘, ‚11‘,
                                                                            Bei Scheckziehungen , d.h. bei den Zah-                                                           ‚12‘ und ‚95‘ aus
                                                                            lungsartschlüsseln 20-23 und 30-33 in Feld
                                                                                                                                                                              Anhang 2 zulässig
                                                                            T22 nur '95' möglich.
                                                                                                                                                                              Nur Weisungs-
     19             2            622        num       Weisungsschlüssel 4   Mit      ‘91‘     zu belegen im Falle von      K/P          N                              K
                                                                                                                                                                              schlüssel ‚10‘, ‚11‘
                                                      (gem. Anhang 2 und    "Euro-Gegenwertzahlungen“ (vgl. Anhang
                                                      2a)                   2a)                                                                                               und ‚12‘ aus An-
                                                                            Bei Scheckziehungen , d.h. bei den Zah-                                                           hang 2 zulässig
                                                                            lungsartschlüsseln 20-23 und 30-33 in Feld
                                                                            T22 nur '91' möglich.
     20         25               624       alpha      Zusatzinformationen   Z. B. Telex, Tel.-Nr., Kabelanschrift           K           N                              K      Nur bei Weisungs-
                                                      zum Weisungsschlüs-   (Nicht zu belegen bei Scheckziehungen,                                                            schlüssel ‚10‘ aus
                                                      sel                   d.h. bei den Zahlungsartschlüsseln 20-23                                                          Anhang 2 zulässig
                                                                            und 30-33 in Feld T22)

           3
               Die Kennzeichnung ‚95‘ entfällt ab 1.1.2005.
```

## [Seite 71](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=71)

```text
Financial Transaction Services (FinTS)                                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                            4.1 FV          A
Kapitel:      Nationale Datenformate                                                  Stand:                Seite:
Abschnitt:    DTAZV                                                                            20.01.2014            69

                                                                                                                                                                                               5
                                                                                                                                  1)            EU-Standard-            EUE- Überweisungen
                                                        Inhalt                   Erläuterungen allgemein                  Feldart                             4
             Länge                                                                                                                              überweisungen
                     1. Stelle    Daten-                                                                                  allgemei-
    Feld       in                       2)
                     im Satz     format                                                                                    ne Zah-
             Bytes                                                                                                                3
                                                                                                                                       Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                          lungen           1)                             1)
                                                                                                                                       art        gungsvorschriften   art       gungsvorschriften
     21        2       649        num        Entgeltregelung          00 = Entgelte zu Lasten Auftraggeber /                K/P          P       Nur '00' zugelas-    K/P
                                                                                fremde Entgelte und Auslagen zu                                  sen
                                                                                Lasten Begünstigter
                                                                      01 = alle Entgelte und Auslagen zu Lasten
                                                                                Auftraggeber
                                                                      02 = alle Entgelte und Auslagen zu Lasten
                                                                                Begünstigter
                                                                      (Bei Scheckziehung, d.h. bei Zahlungsart-
                                                                      schlüssel 20-23 und 30-33 in Feld T22 nur
                                                                      ‚00‘ möglich)
     22        2       651        num        Kennzeichnung der        Gemäß Anhang 1;                                        P           P       Nur Zahlungsart-       P      Nur Zahlungsart-
                                             Zahlungsart              Zahlungen, die weder '11' noch '13' als                                    schlüssel ‚13‘                schlüssel ‚11‘ aus
                                                                      Zahlungsartschlüssel enthalten, gelten als                                 aus                           Anhang 1 zulässig
                                                                      allgemeine Zahlungen.                                                      Anhang 1 zuläs-
                                                                                                                                                 sig
     23       27       653        alpha      Variabler Text nur für   Vom Auftraggeber frei belegbar (z.B. Refe-             K           K                              K
                                             Auftraggeber-            renz-Nr.); wird nicht weitergeleitet; weiter-
                                             abrechnung               zuleitende Informationen in Feld T15 ange-
                                                                      ben.
                                                                      (nur nach Absprache mit dem Kreditinstitut)
     24       35       680        alpha      Name und Telefon-        Ansprechpartner beim Auftraggeber für                 K/P          K       Ansprechpartner      K/P
                                             nummer sowie ggf.        eventuelle Rückfragen der beauftragten                                     beim Auftragge-
                                             Stellvertretungs-        Bank oder der Meldebehörde.                                                ber für eventuelle
                                             meldung                  Dahinter, wenn Auftraggeber nicht Zah-                                     Rückfragen der
                                                                      lungspflichtiger ist:    ‘INVF’ , ohne                                     beauftragten
                                                                      Leerstellen gefolgt von:                                                   Bank
                                                                          Bundesland-Nummer (2-stellig) und:
                                                                          Firmennummer bzw. BLZ (8-stellig)
                                                                          des Zahlungspflichtigen
```

## [Seite 72](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=72)

```text
Kapitel:            Version:               Financial Transaction Services (FinTS)
           A                        4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:               Kapitel:      Nationale Datenformate
           70                 20.01.2014 Abschnitt:    DTAZV

                                                                                                                                                                                            5
                                                                                                                                1)            EU-Standard-            EUE- Überweisungen
                                                           Inhalt                  Erläuterungen allgemein              Feldart                             4
           Länge                                                                                                                              überweisungen
                        1. Stelle      Daten-                                                                           allgemei-
    Feld     in                              2)
                        im Satz       format                                                                             ne Zah-
           Bytes                                                                                                                3
                                                                                                                                     Feld-      Besondere Bele-     Feld-    Besondere Bele-
                                                                                                                        lungen           1)                             1)
                                                                                                                                     art        gungsvorschriften   art      gungsvorschriften
     25         1            715        num       Meldeschlüssel        Nur belegt, wenn die Weiterleitung des              K          N                              K
                                                                        Zahlungsauftrages an die Bundesbank auf
                                                                        die statistischen Angaben beschränkt wer-
                                                                        den soll;
                                                                        (dies sind die Datensätze V, W und Q (oh-
                                                                        ne Feld Q4) und die Felder 3, 5, 8, 9a, 9b,
                                                                        10a, 10b, 13, 14a, 14b, 15, 16, 17, 18, 19
                                                                        und 24 - 27 des Datensatzes T).
                                                                        Belegung in diesem Falle : ‘1’
     26     51               716       alpha                            Reserve                                             N          N                              N
     27         2            767        num       Erweiterungskenn-     00 = es folgt kein Meldeteil                        P          N                              P
                                                  zeichen               01 – 08 = Anzahl der Meldeteile à 256
                                                                                Bytes
            768
    1) K = Kannfeld;    P = Pflichtfeld;   K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien                 N = nicht belegbares Feld
    2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)              num =            numerische Daten (rechtsbündig, nicht belegte Stellen: Nullen)
```

## [Seite 73](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=73)

```text
Financial Transaction Services (FinTS)                                                       Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                                   4.1 FV          A
Kapitel:           Nationale Datenformate                                                    Stand:                Seite:
Abschnitt:         DTAZV                                                                              20.01.2014            71
```

Aufbau und Erläuterungen der Datei
Datensatz V (Meldedatensatz für Transithandel)

```text
              Länge
       Feld     in     1. Stelle   Feld-      Daten-                   Inhalt                                                Erläuterungen
                                       1)           2)
              Bytes    im Satz     art       format
        1       4         1          P      binär/       Satzlänge                            Längenangabe des Satzes nach den Konventionen für variable Satzlängen
                                            num                                               (binär bei Magnetbandkassetten, numerisch bei Disketten)
        2       1         5          P      alpha        Satzart                              Konstante "V“
        3       27        6          P      alpha        Warenbezeichnung der eingekauf-
                                                         ten Transithandelsware
        4a      2         33         P      num          Kapitel-Nummer des Warenver-         Gemäß Warenverzeichnis für die Außenhandelsstatistik.
                                                         zeichnisses für die eingekaufte
                                                         Transithandelsware
        4b      7         35         P      num          "0000000“                            Konstante "0000000“
        5       7         42         P      alpha        Einkaufsland Transithandel           Kurzbezeichnung gemäß Länderverzeichnis für die Zahlungsbilanzstatistik
        6       3         49         P      alpha        Ländercode für Einkaufsland          2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                         Transithandel                        lungsbilanzstatistik; linksbündig zu belegen; 3. Stelle Leerzeichen
                                                                                                                                                                      3
        7       12        52         P      num          Einkaufspreis Transithandel          Angabe in Auftragswährung (siehe Feld T13); Feld T18 mit ’95‘ belegen.
                                                         (Vorkommastellen)                    Bei Euro-Gegenwertzahlungen : Angabe in Euro und Feld T19 mit ’91‘ be-
                                                                                              legen
        8       1         64         P      alpha        Verkauf der Transithandelsware an    Ja (= J) bzw. Nein (= N)
                                                         Gebietsfremde
                                                         (durchgehandeltes Transithandels-
                                                         geschäft)

3
    Die Kennzeichnung ‚95‘ in Feld T18 entfällt ab 1.1.2005.
```

## [Seite 74](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=74)

```text
Kapitel:            Version:               Financial Transaction Services (FinTS)
               A                    4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:               Kapitel:          Nationale Datenformate
               72             20.01.2014 Abschnitt:        DTAZV

                             Länge
                    Feld       in     1. Stelle   Feld-      Daten-                    Inhalt                                              Erläuterungen
                                                      1)           2)
                             Bytes    im Satz     art       format
                     9         1         65         P      alpha        Kennzeichnung Verkauf der Tran-     Ja (= J) bzw. Nein (= N)
                                                                        sithandelsware an Gebiets-
                                                                        ansässige
                                                                        (gebrochenes Transithandels-
                                                                        geschäft)
                    10         1         66         N      alpha                                            Reserve
                    11         1         67         P      alpha        Kennzeichnung Transithandels-       Ja (= J) bzw. Nein (= N)
                                                                        ware unverkauft auf Lager im Aus-
                                                                        land
                    12         27        68       K/P      alpha        Warenbezeichnung der verkauften     Nur belegt, wenn durchgehandelter Transithandel
                                                                        Transithandelsware                  (J in Feld V8) und nicht identisch mit Feld V3
                    13a        2         95       K/P      num          Kapitel-Nummer des Warenver-        Gemäß Warenverzeichnis für die Außenhandelsstatistik; nur belegt, wenn
                                                                        zeichnisses für die verkaufte       durchgehandelter Transithandel (J in Feld V8) und wenn Feld V13a nicht
                                                                        Transithandelsware                  identisch mit Feld V4a
                    13b        7         97         P      num          "0000000“                           Konstante "0000000“
                    14         4        104       K/P      alpha        Fälligkeit Verkaufserlös Transit-   Nur belegt, wenn durchgehandelter Transithandel
                                                                        handel                              (J in Feld V8), Format: JJMM
                    15         7        108       K/P      alpha        Käuferland Transithandel            Kurzbezeichnung gemäß Länderverzeichnis für die Zahlungsbilanzstatistik;
                                                                                                            nur belegt, wenn durchgehandelter Transithandel (J in Feld V8)
                    16         3        115       K/P      alpha        Ländercode für                      2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                                        Käuferland                          lungsbilanzstatistik; linksbündig zu belegen; 3. Stelle Leerzeichen;
                                                                                                            nur belegt, wenn durchgehandelter Transithandel (J in Feld V8)
                    17         12       118       K/P      num          Verkaufspreis Transithandel         Nur belegt, wenn durchgehandelter Transithandel (J in Feld V8);
                                                                                                                                                                                   3
                                                                        (Vorkommastellen)                   Angabe in Auftragswährung (siehe Feld T13); Feld T18 mit ’95‘ belegen.
                                                                                                            Bei Euro-Gegenwertzahlungen : Angabe in Euro und Feld T19 mit ’91‘ be-
                                                                                                            legen

           3
               Die Kennzeichnung ‚95‘ in Feld T18 entfällt ab 1.1.2005.
```

## [Seite 75](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=75)

```text
Financial Transaction Services (FinTS)                                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                           4.1 FV          A
Kapitel:     Nationale Datenformate                                                  Stand:                Seite:
Abschnitt:   DTAZV                                                                            20.01.2014            73

                     Länge
              Feld     in    1. Stelle   Feld-      Daten-                  Inhalt                                                       Erläuterungen
                                             1)           2)
                     Bytes   im Satz     art       format
               18     40       130       K/P      alpha        Ergänzungsangaben Transithandel Name und Sitz des Nachkäufers bei gebrochenem Transithandel (J in Feld
                                                                                               V9)
               19     87       170         N      alpha                                            Reserve
                      256
             1) K = Kannfeld; P = Pflichtfeld; K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien                N = nicht belegbares Feld
             2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)     num =               numerische Daten (rechtsbündig, nicht belegte Stellen: Nul-
             len)
```

## [Seite 76](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=76)

```text
Kapitel:            Version:               Financial Transaction Services (FinTS)
               A                    4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:               Kapitel:          Nationale Datenformate
               74             20.01.2014 Abschnitt:
```

Aufbau und Erläuterungen der Datei
Datensatz W (Meldedatensatz für Dienstleistungen, Übertragungen und Kapitaltransaktionen)

```text
                  Länge
         Feld       in     1. Stelle   Feld-      Daten-                   Inhalt                                            Erläuterungen
                                           1)           2)
                  Bytes    im Satz     art       format
          1         4         1          P      binär/       Satzlänge                      Längenangabe des Satzes nach den Konventionen für variable Satzlängen
                                                num                                         (binär bei Magnetbandkassetten, numerisch bei Disketten)
          2         1         5          P      alpha        Satzart                        Konstante "W“
          3         1         6          P      num          Belegart                       Dienstleistungen, Übertragungen            = ‘2’
                                                                                            Kapitaltransaktionen und Kapitalerträge    = ‘4’
          4         3         7          P      num          Kennzahl                       Gemäß Leistungsverzeichnis (Anlage LV zur AWV)
          5         7         10         P      alpha        Land                           Kurzbezeichnung gemäß Länderverzeichnis
                                                                                            für die Zahlungsbilanzstatistik (siehe Anhang 3, Abschnitt E)
          6         3         17         P      alpha        Ländercode                     2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                                                            lungsbilanzstatistik (siehe Anhang 3, Abschnitt E) ;
                                                                                            linksbündig zu belegen; 3. Stelle Leerzeichen
                                                                                                                                                                      3
          7         7         20       K/P      alpha        Anlageland bei                 Kurzbezeichnung gemäß Länderverzeichnis für die Zahlungsbilanzstatistik
                                                             Kapitalverkehr
          8         3         27       K/P      alpha        Ländercode für                 2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                                                                                3
                                                             Anlageland                     lungsbilanzstatistik ; linksbündig zu belegen; 3. Stelle Leerzeichen
          9         12        30         P      num          Betrag für Dienstleistungen,                                                                        4
                                                                                            Angabe in Auftragswährung (siehe Feld T13); Feld T18 mit ’95‘ belegen.
                                                             Kapitalverkehr, Sonstiges      Bei Euro-Gegenwertzahlungen : Angabe in Euro und Feld T19 mit ’91‘ bele-
                                                             (Vorkommastellen)              gen

3
    Kann leer gelassen werden, wenn die Felder 5 und 6 gemäß Anhang 3, Abschnitt E, belegt sind.
4
    Die Kennzeichnung ‚95‘ in Feld T18 entfällt ab 1.1.2005.
```

## [Seite 77](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=77)

```text
Financial Transaction Services (FinTS)                                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                           4.1 FV          A
Kapitel:     Nationale Datenformate                                                  Stand:                Seite:
Abschnitt:                                                                                    20.01.2014            75

                     Länge
              Feld     in    1. Stelle   Feld-      Daten-                  Inhalt                                                       Erläuterungen
                                             1)           2)
                     Bytes   im Satz     art       format
               10     140       42         P      alpha        nähere Angaben zur zugrunde         Wichtige Einzelheiten des Grundgeschäfts
                                                               liegenden Leistung
               11     75       182         N      alpha                                            Reserve
                      256
             1) K = Kannfeld; P = Pflichtfeld; K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien                N = nicht belegbares Feld
             2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)     num =               numerische Daten (rechtsbündig, nicht belegte Stellen: Nul-
             len)
```

## [Seite 78](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=78)

```text
Kapitel:        Version:               Financial Transaction Services (FinTS)
           A                    4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:               Kapitel:          Nationale Datenformate
           76             20.01.2014 Abschnitt:
```

Aufbau und Erläuterungen der Datei

Datensatz Z (Datei-Nachsatz)
Der Datei-Nachsatz dient der Abstimmung. Er ist pro Datei nur einmal vorhanden.

```text
         Länge
Feld       in     1. Stelle   Feld-     Daten-                    Inhalt                                          Erläuterungen
                                  1)          2)
         Bytes    im Satz     art      format
 1         4         1          P       binär /    Satzlänge                      Längenangabe des Satzes nach den Konventionen für variable Satzlänge
                                         num                                      (binär bei Magnetbandkassetten, numerisch bei Disketten)
 2         1         5          P       alpha      Satzart                        Konstante "Z"
 3         15        6          P        num       Summe aller Beträge            Summe der Betragsangabe in Feld T14a (über alle Währungen)
                                                   (nur Vorkommastellen)
 4         15        21         P        num       Anzahl der
                                                   Datensätze T
 5        221        36         N       alpha                                     Reserve
          256
1) K = Kannfeld; P = Pflichtfeld; K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien      N = nicht belegbares Feld
2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)
   num = numerische Daten (rechtsbündig, nicht belegte Stellen: Nullen)
```

## [Seite 79](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=79)

```text
Financial Transaction Services (FinTS)    Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                4.1 FV          A
Kapitel:     Nationale Datenformate       Stand:                Seite:
Abschnitt:                                         20.01.2014            77
```

## [Seite 80](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=80)

```text
Kapitel:            Version:             Financial Transaction Services (FinTS)
                A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     Nationale Datenformate
               78            20.01.2014 Abschnitt:
```

### B.2.2.3 Anhang 1: Schlüssel zur Kennzeichnung der Zahlungsart

```text
    zwischenbetrieblich 00 = Standardübermittlung (z. B. briefliche, SWIFT-Normal)
    festgelegt          10 = Telex-Zahlung oder SWIFT-Eilig
                                                                                    1
                        11 = Taggleiche Eilüberweisung in Euro (EUE-Überweisung)
                        13 = EU-Standardüberweisung, d.h. eine grenzüberschreitende
                             Überweisung gemäß Artikel 2 a) i) der Verordnung Nr.
                             2560/2001 des Europäischen Par-laments und des Rates der
                             Europäischen Union über grenzüberschreitende Überweisun-
                             gen in Euro, die in Euro bis zu einem Betrag von 12.500 Euro
                             lautet und bei der laut Artikel 5 (2) die IBAN des Begünstigten
                             und der BIC des Kreditinstitutes des Begünstigten anzugeben
                             sind.
                        15 = Grenzüberschreitende Überweisung gemäß bilateraler Abspra-
                             che mit dem Kreditinstitut
                        20 = Scheckziehung, Versandform freigestellt
                        21 = Scheckziehung, Versandform per Einschreiben
                        22 = Scheckziehung, Versandform per Eilboten
                        23 = Scheckziehung, Versandform per Einschreiben/Eilboten
                        30 = Scheckziehung an Auftraggeber, Versandform freigestellt
                        31 = Scheckziehung an Auftraggeber, Versandform Einschreiben
                        32 = Scheckziehung an Auftraggeber, Versandform Eilboten
                        33 = Scheckziehung an Auftraggeber, Versandform Einschrei-
                             ben/Eilboten
    zwischenbetrieblich 34                                  42
    reserviert           35                                 43
                         36                                 44
                         37                                 45
                         38                                 46        zunächst frei
                         39                                 47
                         40                                 48
                         41                                 49

    innerbetrieblich         50                                    62
                             51                                    63
                             52                                    64
                             53                                    65
                             54                                    66
                             55                                    67
                             56                                    68
                             57                                    69
                             58                                    70
                             59                                    bis
                             60                                    99
                             61

1
    Bitte beachten Sie die besonderen Cut-off–Zeiten für EUE-Zahlungen.
```

## [Seite 81](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=81)

```text
Financial Transaction Services (FinTS)                                                Version:               Kapitel:
Dokument: Messages - Finanzdatenformate                                                             4.1 FV          A
Kapitel:          Nationale Datenformate                                              Stand:                 Seite:
Abschnitt:                                                                                     20.01.2014             79
```

### B.2.2.4 Anhang 2: Weisungsschlüssel Zahlungen

```text
Ausprägung
  Schl.          Abk.                             Klartext                            Nicht kombinier-
 DTAZV          SWIFT-                                                                    bar mit
                MT103                                                                  den folgenden
                                                                                      Weisungschlüs-
                                                                                            seln

      01         BONL       Payment is to be made to the beneficiary customer           11, 12
                            only.
                            Nur an Begünstigten zahlen.

      02        CHQB        Pay beneficiary customer only by cheque. The option-        04, 11, 12
                            al account number. line in field 59 (MT103) must not
                            be used
                            Nur mittels Scheck zahlen.

      04         HOLD       Beneficiary customer/claimant will call; pay upon iden-     02, 11, 12
                            tification.
                            Nur nach Identifikation zahlen.

      06        PHON        Please advise account with institution by phone.            07
                            Bank des Begünstigten per Telefon avisieren.

      07         TELE       Please advise account with institution by the most ef-      06
                            ficient means of telecommunication.
                            Bank des Begünstigten auf effektivste Weise per Te-
                            lekommunikation avisieren.

      09         PHOB       Please advise/contact beneficiary/claimant by phone.        10
                            Begünstigten per Telefon avisieren.

      10         TELB       Please advise/contact beneficiary/claimant by the           09
                            most efficient means of telecommunication
                            Begünstigten auf effektivste Weise per Telekommu-
                            nikation avisieren.

      11         CORT       Payment is made in settlement of a trade, eg, foreign       01, 02, 04
                            exchange deal, securities transaction.
                            Deckung z.B. für Devisen- oder Wertpapier-Geschäft.

      12         INTC       The payment is an intra-company payment, ie, a              01, 02, 04
                            payment between two companies belonging to the
                            same group.
                            Konzern-interne Zahlung.

      91                    Euro - Gegenwertzahlung
                            (Verwendung ist nur in Feld T 19 zugelassen, siehe
                            Anhang 2a)

      95                    Beträge in den Datensätzen V bzw. W in Auftragswäh-
                            rung;
                            (Dies ist Pflicht, wenn zu einer Zahlung Meldedaten-
                            sätze V bzw. W erstellt werden und die Zahlung keine
                            Euro-Gegenwertzahlung ist.
                            Verwendung ist nur in Feld T 18 zugelassen, siehe
                            Anhang 3,
                            Abschnitt D; Weisungsschlüssel entfällt ab 1.1.2005)
```

## [Seite 82](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=82)

```text
Kapitel:        Version:            Financial Transaction Services (FinTS)
            A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           80            20.01.2014 Abschnitt:
```

### B.2.2.5 Anhang 2a Weisungsschlüssel für "Euro-Gegenwertzahlungen"

```text
(Nicht erlaubt bei EU-Standardüberweisungen und taggleichen Eilüberweisungen in
Euro (EUE-Überweisungen),
d.h.: bei Zahlungsartschlüssel ‚13‘ oder ‚11‘ in Feld T22)
```

Die Weisung "Euro-Gegenwertzahlung" kann nur im Feld T19 erteilt werden.

T19 = 91 = Euro-Gegenwertzahlung

Der in den Feldern T14a und T14b angegebene Betrag ist der Euro-Betrag, der in
die in Feld T13 angege-
bene Währung konvertiert und in dieser Währung an den Begünstigten bzw. Sche-
ckempfänger gezahlt wird.

Eine Euro-Gegenwertzahlung kann nur zu Lasten eines Euro-Kontos erfolgen.

### B.2.2.6 Anhang 3 Erläuterungen der Deutschen Bundesbank zu beleglos erteilten

Zahlungsaufträgen im Außenwirtschaftsverkehr

```text
Zu Zahlungsaufträgen im Außenwirtschaftsverkehr sind statistische Angaben nach §§ 59 ff. AWV ab-
zugeben. Die statistischen Angaben, für die eine gesetzliche Auskunftspflicht besteht, sind zur Erstel-
lung der deutschen Zahlungsbilanz durch die Bundesbank erforderlich. Diese Angaben unterliegen der
Geheimhaltung und werden nicht an andere Stellen weitergegeben.
Rechtsgrundlagen: Außenwirtschaftsgesetz (AWG), Außenwirtschaftsverordnung (AWV), Bundessta-
tistikgesetz (BStatG).
```

### A. Meldepflicht, Meldefreigrenze und Aufbewahrungsfrist

```text
1. Zu melden sind Zahlungen von Gebietsansässigen über gebietsansässige Kreditinstitute:
     • an Gebietsfremde auf Auslandskonten;
     • an Gebietsfremde auf Inlandskonten; (Meldung auch auf AWV-Vordruck Z4 möglich)
• für Rechnung von Gebietsfremden an Gebietsansässige; (Meldung auch auf AWV-Vordruck Z4
  möglich)
• auf eigene Konten oder auf Konten anderer Gebietsansässiger im Ausland, soweit die vereinbarte
  Einlagedauer mehr als 12 Monate beträgt.

2. Nicht zu melden sind:
• Zahlungen bis zum Betrage von 12.500 Euro oder Gegenwert;
• Zahlungen, die nur Wareneinfuhren betreffen;
• Auszahlungen oder Rückzahlungen von Krediten und Einlagen mit einer vereinbarten Laufzeit bis
zu 12 Monaten.
   Zinsen aus diesen Geschäften sind meldepflichtig;
```

## [Seite 83](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=83)

```text
Financial Transaction Services (FinTS)                                                   Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                               4.1 FV          A
Kapitel:           Nationale Datenformate                                                Stand:                Seite:
Abschnitt:                                                                                        20.01.2014            81
```

• Zahlungen zwischen Gebietsfremden und deren Weiterleitung durch Gebietsansässige.

```text
                         2
3. Die Meldungen sind 3 Jahre lang in einer vom Meldepflichtigen wählbaren Form aufzubewahren.
Die aufbewahrten Daten müssen ggf. in eine lesbare Darstellung überführt werden können.
```

### B. Abgabe der Meldung (Feld 9 des Datensatzes Q)

Bei meldepflichtigen Zahlungen für Dienstleistungen, Übertragungen, Kapitalverkehrstransaktionen
sind grundsätzlich sowohl bei Datenträgeraustausch als auch bei Datenfernübertragung Datensätze W
zu belegen und zusammen mit dem Zahlungsauftrag (Datensätze Q und T) beim beauftragten Kredit-
institut einzureichen. Zahlungen im Transithandel sollen gesammelt mit Vordruck Z4 bzw. mit entspre-
chenden Datensätzen gemeldet werden. Sie können auch einzeln mit dem Datensatz V in diesem Da-
tenträgeraustausch oder dieser Datenfernübertragung gemeldet werden.

```text
Meldung in anderer Form:
     Sachverhalt                                                           AWV-Vordruck
        Transithandel                                                      Z4 (vorzugsweise)
        Ausnahmegenehmigungen                                              Z4 (wie vereinbart)
        Ausgleich von Salden aus Verrechnungskonten                        Z4 (Meldung von Bruttozahlungen ob-
ligatorisch)
        Zahlungen im Zusammenhang mit dem Betrieb                          Z8 (obligatorisch)
        der Seeschifffahrt
        Zahlungen an Gebietsfremde auf Inlandskonten                       Z4 (wahlweise)
        Zahlungen für Rechnung von Gebietsfremden                          Z4 (wahlweise)
        an Gebietsansässige
```

Das Feld 9 des Datensatzes Q muss mit ‘J’ belegt werden, wenn die Datei mindestens einen Meldeda-
tensatz (V oder W) enthält.

### C. Angaben zum Zahlungspflichtigen (Feld 24 des Datensatzes T)

Falls der im Datensatz Q genannte Auftraggeber Zahlungen für Dritte (z.B. Konzerntöchter) in Auftrag
gibt, sind im Feld 24 des Datensatzes T das Kennzeichen ‘INVF’, die Bundesland-Nummer und die
Firmennummer bzw. Bankleitzahl des Zahlungspflichtigen einzufügen.

### D. Meldewährung (Feld 18 des Datensatzes T)

```text
Die Beträge in den Meldedatensätzen V und W müssen seit 1.7.2003 in der in Feld T13 ge-
nannten Auftragswährung angegeben werden; zugleich muss in Feld T18 bis zum
31.12.2004 die Kennzeichnung ‚95‘ eingetragen werden.
Bei Euro-Gegenwertzahlungen sind die Beträge in den Meldedatensätzen prinzipiell in Euro
anzugeben.

             2 1
                   Dies ist der Inhalt der Datensätze V, W und Q (ohne Feld Q4) sowie der Felder 3, 5, 8, 9a, 9b, 10a,
                   10b, 13, 14a, 14b, 15, 16, 17, 18, 19 und 24 - 27 des Datensatzes T
```

## [Seite 84](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=84)

```text
Kapitel:          Version:            Financial Transaction Services (FinTS)
             A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:            Stand:              Kapitel:     Nationale Datenformate
             82            20.01.2014 Abschnitt:
```

Die Möglichkeiten für die Währung in den Meldedatensätzen und deren Kennzeichnung sind
in folgender Tabelle zusammengestellt:

```text
Zahlungstyp                      Meldewährung               Spezielle        Spezielle
                                                            Belegung         Belegung
                                                            von T18          von T19
Euro-Gegenwertzahlung            Euro                                          ‘91’
                                                                        1)
Sonstige Zahlung                 Auftragswährung T13             ‘95’

                1) bis zum 31.12.2004
```

E. Erläuterungen zu einzelnen Positionen

Transithandel (Datensatz V) siehe B.

Mit dem Kaufpreis sollte gleichzeitig der Eingang bzw. der voraussichtliche Eingang der
Zahlung angezeigt werden.

Zahlungen für Dienstleistungen, Übertragungen, Kapitaltransaktionen und den Sons-
tigen Warenverkehr (Datensatz W)

Die Leistungen, die der Zahlung zugrunde liegen, sind in Feld 10 des Datensatzes W aus-
führlich und aussagefähig zu beschreiben.
Bei Wertpapiergeschäften sind die Internationale Wertpapierkennnummer (ISIN), die ge-
naue Wertpapierbezeichnung sowie der Nennwert bzw. die Stückzahl anzugeben.

```text
Kennzahl (Feld 4 des Datensatzes W)
Für die Kennzahl gilt das Leistungsverzeichnis (Anlage LV zur AWV) sowie das Verzeichnis über die
erweiterten Kennzahlen. Hinweise finden Sie in der Homepage der Deutschen Bundesbank
(www.Bundesbank.DE ->Meldewesen -> Außenwirtschaft -> Schlüsselverzeichnisse → Spezielles Ver-
zeichnis ausgewählter Kennzahlen für die Statistik des Zahlungsverkehrs mit fremden Wirtschaftsge-
bieten für ausgehende Zahlungen im DTAZV).
            Falls Sie keine zutreffende Kennzahl (Leistungsart) finden, setzen Sie bitte die Sammel-
            kennzahl 900 ein und beschreiben Sie die zugrunde liegende Leistung in Feld 10 des Da-
            tensatzes W detailliert.
```

## [Seite 85](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=85)

```text
Financial Transaction Services (FinTS)                                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                            4.1 FV          A
Kapitel:           Nationale Datenformate                                             Stand:                Seite:
Abschnitt:                                                                                     20.01.2014            83

Land (Felder 5 und 6 des Datensatzes W)
In der Regel ist hier anzugeben:
   Land, in dem der Gläubiger der Zahlung ansässig ist;
davon abweichend gilt:
-   bei ausländischen Wertpapieren:                       Land des Emittenten;
-   bei ausländischen Finanzderivaten:                    Land des Börsensitzes bzw. des Stillhalters;
-   bei Darlehensauszahlung und Ankauf
    von Auslandsforderungen:                              Land des Schuldners;
-   bei Direktinvestitionen im Ausland:                   Land, in dem sich das Investitionsobjekt befindet;
-   bei Grundstücken im Ausland:                          Land, in dem sich das Grundstück befindet;
-   bei Zahlungen für Baustellen im Ausland:              Land der Baustelle
-   bei unentgeltlichen Zuwendungen
    (Schenkungen):                                        Land des Begünstigten.

Gegebenenfalls ist anstelle des Landes der Name der Internationalen Organisation in Abkürzung ein-
zusetzen.

F. Zahlungen für Wareneinfuhren
Zahlungen, die nur Wareneinfuhren betreffen, sind nicht meldepflichtig.
Sofern Zahlungen außer Wareneinfuhren jedoch auch melde¬pflichtige Sachverhalte betref-
fen, gilt Abschnitt B.
Zu beachten ist, dass Nebenleistungen im Warenverkehr, wie z. B. Rabatte bei Exporten,
Kennzahl 600, auch wei-terhin meldepflichtig sind.

G. Telefon/Durchwahl (Feld 24 des Datensatzes T)
Mit der Angabe der Telefon-Nummer ermöglichen Sie der Bundesbank, Rück¬fragen schnell
mit Ihnen zu klären.

H. Auskünfte, Informationsmaterial und Vordrucke
Informationsmaterial finden Sie in der Homepage der Deutschen Bundesbank (www.Bundesbank.DE -
>Meldewesen -> Außenwirtschaft -> Meldungen Z1, Z4). Außerdem erhalten Sie Auskünfte und Infor-
mationsmaterial bei der Deutschen Bundesbank unter ☎ 0800-1234 111 (entgeltfrei)
```

### B.2.2.7 Anhang 4: Zulässige Länder für EU-Standardüberweisungen 1

```text
Land                                        ISO-    Land                                        ISO-
                                         Ländercode                                          Ländercode
Belgien                                       BE          Martinique                             MQ
Dänemark                                      DK          Niederlande                            NL

         1
             Die Liste der Länder wird ggf. erweitert werden.
```

## [Seite 86](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=86)

```text
Kapitel:          Version:            Financial Transaction Services (FinTS)
              A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:            Stand:              Kapitel:      Nationale Datenformate
             84            20.01.2014 Abschnitt:

    Estland                                   EE           Österreich                        AT
    Finnland                                   FI          Polen                             PL
    Frankreich                                FR           Portugal                          PT
                                                           einschließlich Azoren
                                                           und Madeira
    Französisch Guyana                        GF           Réunion                           RE
    Gibraltar                                 GI           Schweden                          SE
    Griechenland                              GR           Slowakei                          SK
    Guadeloupe                                GP           Slowenien                          SI
    Irland                                    IE           Spanien                           ES
                                                           einschließlich    Kanarische
                                                           Inseln
    Italien                                   IT           Tschechische Republik             CZ
    Lettland                                  LV           Ungarn                            HU
    Litauen                                   LT           Vereinigtes Königreich von        GB
                                                           Großbritannien und Nordir-
                                                           land
    Luxemburg                                 LU           Zypern                            CY
    Malta                                     MT
```

Der BIC der Bank des Begünstigten enthält an den Stellen 5-6 einen der vorstehenden ISO-Ländercodes

## [Seite 87](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=87)

```text
Financial Transaction Services (FinTS)                                        Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                    4.1 FV          A
Kapitel:         Nationale Datenformate                                       Stand:                Seite:
Abschnitt:                                                                             20.01.2014            85
```

### B.2.3 DTAZV Handbuch 2009

```text
Version: gültig ab 31. Oktober 2009/Stand 15. Juli 2009
Änderungen gegenüber dem Handbuch für 2004 (Stand 1. Mai 2004) :
• Anhebung der Betragsgrenze für EU-Standardüberweisungen von 12.500 Euro
  auf 50.000 Euro.
• Änderung des Meldeverfahrens für EU-Standardüberweisungen (siehe Anhang 3
  Abschnitt B).
• Erweiterung der Liste der zulässigen Länder für EU-Standardüberweisungen in
  Anhang 4 um Bulgarien, Island, Liechtenstein, Norwegen und Rumänien
• Anpassung an die neuen nationalen Regelungen zur Umsetzung der EU-
  Richtlinie 2007/64/EG über Zahlungsdienste im Binnenmarkt.
             o       Anpassungen erfolgten bei den Bedingungstexten der Bedingungen
                     für beleglose Zahlungen im Außenwirtschaftsverkehr.
             o       Anpassungen erfolgten u. a. in der technischen Beschreibung in der
                     Anlage 1 im Feld T21 „Entgeltregelung“ bezüglich der Möglichkeiten
                     der Nutzung der jeweiligen Entgeltregelungen.
• Redaktionelle Änderungen
```

### B.2.3.1 Bedingungen für Datenfernübertragung

```text
Eine Datenübertragung darf nur eine physische Datei mit Zahlungsverkehrsdaten
enthalten.
```

### ♦ Zeichencode

```text
                     3

Zugelassen sind
    • die numerischen Zeichen 0 bis 9 (X’30’ - X’39’)
    • die Großbuchstaben A - Z (X’41’ - X’5A’)
    • die Sonderzeichen
           Leerzeichen                „„    = X’20’
           Punkt                      „.“   = X’2E’
           Komma                      „,“   = X’2C’
           kaufmännisch „und“         „&“   = X’26’*
           Trennstrich                „-„   = X’2D’
           Schrägstrich               „/“   = X’2F’
           Plus-Zeichen               „+“   = X’2B’
           Stern                      „*“   = X’2A’*
           Dollar-Zeichen             „$“   = X’24’*
           Prozent-Zeichen            „%“   = X’25’*
    Die Umlaute Ä, Ö, Ü sind wie AE, OE, UE aufzuzeichnen, das ß wie SS.

    3
        Codierungen gemäß DIN 66003 (Ausgabe Juni 1974), Code Tabelle 2, Deutsche Referenz-Ver-
        sion.
    *
        z.Zt. nicht zugelassen
```

## [Seite 88](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=88)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     Nationale Datenformate
            86            20.01.2014 Abschnitt:
```

Für den richtigen Ausdruck davon abweichender Zeichen übernehmen die Kredit-
institute keine Haftung.

### ♦ Dateiaufbau

```text
Die logische Datei ist wie folgt aufzubauen:
• Datensatz Q = Daten-Vorsatz mit 256 Byte
• Datensatz T         = Einzelzahlungsauftrag mit 768 Byte
• Datensatz V = Meldedatensatz zum Transithandel mit 256 Byte
• Datensatz W = Meldedatensatz für Dienstleistungs-, Kapitalverkehr und
                Sonstiges mit 256 Byte
• Datensatz Z         = Daten-Nachsatz mit 256 Byte
```

Die Datensätze Q und Z gibt es nur einmal. Die restlichen Datensätze können
mehrmals vorkommen, ihre Reihenfolge ist lediglich durch ihren logischen Zusam-
menhang bestimmt und wird in der folgenden Abbildung schematisch dargestellt.

```text
Q-Satz

T-Satz
```

V- oder W-Satz ( max. 8)

```text
Z-Satz
```

Es ist nicht zulässig, eine Datei auf mehrere Übertragungen aufzuteilen.
Abweichungen von dem Aufbau und den Spezifikationen bedürfen besonderer Ab-
sprachen. Bei Verstößen, die zu einem Programmabbruch führen, insbesondere bei
falscher Satzlänge und falschem Datenformat, ist die Bank berechtigt, die gesamte
Datei unbearbeitet zurückzusenden.

## [Seite 89](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=89)

```text
Financial Transaction Services (FinTS)                                                                                                        Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                      4.1 FV              A
Kapitel:       Nationale Datenformate                                                                                                         Stand:                  Seite:
Abschnitt:                                                                                                                                             20.01.2014                87
```

### B.2.3.2 Aufbau der Datensätze

Aufbau und Erläuterungen der Datei

Datensatz Q (Datei-Vorsatz)
Dieser Satz enthält kundenbezogene Informationen, die in der gesamten Datei Gültigkeit haben. Der Vorsatz ist nur einmal pro Datei enthalten.

```text
        Länge
Feld      in     1. Stelle   Feld-     Daten-               Inhalt                                           Erläuterungen
                                 1)          2)
        Bytes    im Satz     art      format
 1         4        1          P       binär/     Satzlänge             Längenangabe des Satzes nach den Konventionen für variable Satzlänge
                                        num                             (binär bei Magnetbandkassetten, numerisch bei Disketten)
 2         1        5          P       alpha      Satzart               Konstante "Q"
 3         8        6          P       num        BLZ                   Dateiempfangende Bank
 4        10        14         P       num        Kundennummer          Ordnungsnummer gemäß Vereinbarung mit dem dateiempfangende Bank
                                                                        (ggf. Kontonummer)
 5       4x35       24         P       alpha      Auftraggeberdaten     Zeile 1 und 2 :Name
                                                                        Zeile 3       :Straße / Postfach
                                                                        Zeile 4       :Ort
 6         6       164         P       num        Erstellungsdatum      Format: JJMMTT
 7         2       170         P       num        laufende Nummer       Laufende Tagesnummer
 8         6       172         P       num        (erster) Ausführungs- Format: JJMMTT;
                                                  termin Datei          gleich oder bis zu höchstens 15 Kalendertage nach dem Datum aus Feld Q6
 9         1       178         P       alpha      Weiterleitung an die Soll das dateiempfangende Bank Meldedaten zu den nachfolgenden Zahlungen an die
                                                  Meldebehörde         Bundesbank weiterleiten ?          (siehe Erläuterungen im Anhang 3)
                                                                       'J'        Ja
                                                                       'N'        Nein
 10        2       179       K/P       num        Bundeslandschlüssel   Zwingend belegt, wenn Meldedaten zu den Zahlungen an die Bundesbank weitergelei-
                                                                        tet werden sollen. ('J' in Feld Q9)
```

## [Seite 90](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=90)

```text
Kapitel:         Version:               Financial Transaction Services (FinTS)
            A                    4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:               Kapitel:          Nationale Datenformate
           88              20.01.2014 Abschnitt:

                          Länge
             Feld           in     1. Stelle   Feld-     Daten-            Inhalt                                       Erläuterungen
                                                   1)          2)
                          Bytes    im Satz     art      format
                11          8        181       K/P        num       Firmennummer / BLZ   Siehe Erläuterungen Feld Q10
                                                                    des Auftraggebers
                12          68       189         N       alpha                           Reserve
                          256
           1) K = Kannfeld;     P = Pflichtfeld;   K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien    N = nicht belegbares Feld
           2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)        num = numerische Daten (rechtsbündig, nicht belegte Stellen: Nul-
           len)
```

## [Seite 91](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=91)

```text
Financial Transaction Services (FinTS)                                                                                                        Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                     4.1 FV               A
Kapitel:      Nationale Datenformate                                                                                                          Stand:                  Seite:
Abschnitt:                                                                                                                                             20.01.2014                89
```

Aufbau und Erläuterungen der Datei
Datensatz T (Einzeldatensatz)
Der Einzeldatensatz enthält Informationen über den auszuführenden Transferauftrag.

```text
                                                                                                                                                                                       5
                                                                                                                        1)            EU-Standard-             EUE- Überweisungen
                                                         Inhalt               Erläuterungen allgemein           Feldart                             4
             Länge                                                                                                                    überweisungen
                     1. Stelle    Daten-                                                                        allgemei-
    Feld       in                       2)
                     im Satz     format                                                                          ne Zah-
             Bytes                                                                                                      3
                                                                                                                             Feld-      Besondere Bele-      Feld-      Besondere Bele-
                                                                                                                lungen           1)                              1)
                                                                                                                             art        gungsvorschriften    art        gungsvorschriften
      1        4        1        binär /     Satzlänge             Längenangabe des Satzes nach den Kon-            P          P                               P
                                  num                              ventionen für variable Satzlänge
                                                                   (binär bei Magnetbandkassetten,
                                                                   numerisch bei Disketten)
      2        1        5         alpha      Satzart               Konstante "T"                                    P          P                               P
      3        8        6         num        BLZ                   BLZ der kontoführenden Stelle des mit dem        P          P                               P
                                                                   Auftragswert zu belastenden Kontos
                                                                   (Feld T4b)
     4a        3        14        alpha      ISO-Währungscode      Für mit Auftragswert zu belastendes Konto.       P          P        Nur 'EUR' zuläs-       P       Nur 'EUR' zulässig
                                                                                                                                        sig
     4b       10        17        num        Kontonummer           Mit Auftragswert zu belastendes Konto            P          P                               P

3
  d.h. alle Zahlungen außer EU-Standardüberweisungen und EUE-Überweisungen
4
  Eine „EU-Standardüberweisung“ ist eine grenzüberschreitende Überweisung gemäß Artikel 2 a) i) der Verordnung Nr. 2560/2001 des Europäischen Parlaments und
  des Rates der Europäischen
  Union über grenzüberschreitende Überweisungen in Euro, die in Euro bis zu einem Betrag von 12.500 Euro lautet und bei der laut Artikel 5 (2) die IBAN des Begünstig-
  ten und der BIC des Kreditinstitutes des Begünstigten anzugeben ist.
5
  Taggleiche Eilüberweisung in Euro. Bitte beachten Sie die institutsindividuellen Cut-Off-Zeiten für EUE-Zahlungen.
```

## [Seite 92](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=92)

```text
Kapitel:              Version:               Financial Transaction Services (FinTS)
             A                        4.1 FV Dokument: Messages - Finanzdatenformate
Seite:                Stand:              Kapitel:        Nationale Datenformate
             90                20.01.2014 Abschnitt:

                                                                                                                                                                                                     5
                                                                                                                                      1)            EU-Standard-            EUE- Überweisungen
                                                               Inhalt                     Erläuterungen allgemein             Feldart                             4
             Länge                                                                                                                                  überweisungen
                          1. Stelle      Daten-                                                                               allgemei-
    Feld       in                              2)
                          im Satz       format                                                                                 ne Zah-
             Bytes                                                                                                                    3
                                                                                                                                           Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                              lungen           1)                             1)
                                                                                                                                           art        gungsvorschriften   art       gungsvorschriften
         5        6            27         num       Ausführungstermin          Format: JJMMTT;                                   K           K                              K
                                                    Einzelzahlung,             gleich oder nach dem Datum aus Feld Q8,
                                                    wenn abweichend von        jedoch bis zu höchstens 15 Kalendertage
                                                    Feld Q8                    nach dem Datum aus Feld Q6;
                                                                               fehlt der Termin in T5, so wird das Datum in
                                                                               Q8 als Ausführungstermin angenommen.
         6        8            33         num       BLZ                        BLZ der kontoführenden Stelle des mit Ent-       K/P          N                            K/P
                                                                               gelten und Auslagen zu belastenden Kon-
                                                                               tos.
                                                                               (belegt, wenn dieses Konto abweicht von
                                                                               Auftragswertkonto)
     7a           3            41        alpha      ISO-Währungscode           Währungscode des mit Entgelten und Aus-          K/P          N                            K/P      Nur 'EUR' zulässig
                                                                               lagen zu belastenden Kontos.
                                                                               (belegt, wenn dieses Konto abweicht von
                                                                               Auftragswertkonto)

     7b       10               44         num       Kontonummer                Kontonummer des mit Entgelten und Aus-           K/P          N                            K/P
                                                                               lagen zu belastenden Kontos.
                                                                               (belegt, wenn dieses Konto abweicht von
                                                                               Auftragswertkonto)

         8    11               54        alpha      Bank Identifier Code       Sofern die Zahlung an ein deutschen Zah-         K/P          P       Bank Identifier        P      Bank Identifier
                                                    (BIC) der Zahlungs-        lungsdienstleister erfolgt, alternativ auch                           Code (BIC) ist                Code (BIC) ist
                                                    dienstleisters des Zah-    die BLZ des Zahlungsdienstleisters
                                                                                                                                                     Pflicht. Zah-                 Pflicht.
                                                    lungsempfängers oder       des Zahlungsempfänger, wobei dieser drei
                                                                                                                                                     lungsdienstleis-
                                                    sonstige Identifikation,   Schrägstriche voranzustellen sind.
                                                                               (Nicht zu belegen bei Scheckziehungen,                                ter des Zah-
                                                    z.B. CHIPS-ID                                                                                    lungsempfängers
                                                                               d.h. bei den Zahlungsartschlüsseln 20-23
                                                                               und 30-33 in Feld T22)                                                muss in einem
                                                                                                                                                     der Länder ge-
                                                                                                                                                     mäß Anhang 4
                                                                                                                                                     ansässig sein.
```

## [Seite 93](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=93)

```text
Financial Transaction Services (FinTS)                                                                                                             Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                          4.1 FV               A
Kapitel:      Nationale Datenformate                                                                                                               Stand:                  Seite:
Abschnitt:                                                                                                                                                  20.01.2014                91

                                                                                                                                                                                            5
                                                                                                                             1)            EU-Standard-             EUE- Überweisungen
                                                       Inhalt                    Erläuterungen allgemein             Feldart                             4
             Länge                                                                                                                         überweisungen
                     1. Stelle    Daten-                                                                             allgemei-
    Feld       in                       2)
                     im Satz     format                                                                               ne Zah-
             Bytes                                                                                                           3
                                                                                                                                  Feld-      Besondere Bele-      Feld-      Besondere Bele-
                                                                                                                     lungen           1)                              1)
                                                                                                                                  art        gungsvorschriften    art        gungsvorschriften
     9a        3        65        alpha      Ländercode für den       2-stelliger ISO-alpha-Ländercode gemäß           K/P          N                               N
                                             Zahlungsdienstleister    Länderverzeichnis für die Zahlungsbilanz-
                                             des Zahlungsempfän-      statistik; linksbündig zu belegen;
                                             gers                     3. Stelle Leerzeichen
                                                                      (Pflichtfeld, wenn Feld T8 nicht belegt;
                                                                      nicht zu belegen bei Scheckziehungen, d.h.
                                                                      bei den Zahlungsartschlüsseln 20-23 und
                                                                      30-33 in Feld T22)

     9b      4X35       68        alpha      Anschrift des Zah-       Pflichtfeld, wenn Feld T8 nicht mit BIC-         K/P          N                               N
                                             lungsdienstleistersdes   Adresse bzw. - bei Zahlungen an ein deut-
                                             Zahlungsempfängers       schen Zahlungsdienstleister - nicht mit BLZ
                                                                      belegt; sofern Anschrift nicht bekannt, Kon-
                                                                      stante „UNBEKANNT"
                                                                               Zeile 1 und 2: Name
                                                                               Zeile 3      : Straße
                                                                               Zeile 4      : Ort
                                                                      (Nicht zu belegen bei Scheckziehungen,
                                                                      d.h. bei den Zahlungsartschlüsseln 20-23
                                                                      und 30-33 in Feld T22)

     10a       3       208        alpha      Ländercode für Land      2-stelliger ISO-alpha-Ländercode gemäß            P           P                               P
                                             des Zahlungsempfän-      Länderverzeichnis für die Zahlungsbilanz-
                                             gers bzw. Scheckemp-     statistik; linksbündig zu belegen;
                                             fängers                  3. Stelle Leerzeichen

     10b     4X35      211        alpha      Zahlungsempfängers       Bei Zahlungsauftrag: Zahlungsempfängers           P           P       Angabe eines            P       Angabe eines
                                             bzw.                     Bei Scheckziehung: Scheckempfänger                                    Scheckempfän-                   Scheckempfängers
                                             Scheckempfänger                 Zeile 1 und 2: Name                                            gers nicht mög-                 nicht möglich
                                                                             Zeile 3      : Straße                                          lich
                                                                             Zeile 4      : Ort/Land.
```

## [Seite 94](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=94)

```text
Kapitel:            Version:               Financial Transaction Services (FinTS)
           A                        4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:               Kapitel:      Nationale Datenformate
           92                 20.01.2014 Abschnitt:

                                                                                                                                                                                           5
                                                                                                                             1)            EU-Standard-            EUE- Überweisungen
                                                           Inhalt                  Erläuterungen allgemein           Feldart                             4
           Länge                                                                                                                           überweisungen
                        1. Stelle      Daten-                                                                        allgemei-
    Feld     in                              2)
                        im Satz       format                                                                          ne Zah-
           Bytes                                                                                                             3
                                                                                                                                  Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                     lungen           1)                             1)
                                                                                                                                  art        gungsvorschriften   art       gungsvorschriften
      11   2X35              351       alpha      Ordervermerk          Nur belegt bei Scheckziehung (d.h. bei den     K/P          N                              N
                                                                        Zahlungsartschlüsseln 20-23 und 30-33 in
                                                                        Feld T22) und Abweichung vom Inhalt der
                                                                        Zeilen 1 und 2 des Feldes T10b
     12     35               421       alpha      IBAN bzw. Konto-      IBAN oder Kontonummer des Zahlungs-            K/P          P       Nur IBAN zuläs-        P      Nur IBAN zulässig;
                                                  nummer des Begüns-    empfängers, linksbündig, mit Schrägstrich                           sig;
                                                  tigten                beginnend.                                                                                        Linksbündig, mit
                                                                        (Nicht zu belegen bei Scheckziehungen,                              Linksbündig, mit              Schrägstrich begin-
                                                                        d.h. bei den Zahlungsartschlüsseln 20-23                            Schrägstrich be-              nend.
                                                                        und 30-33 in Feld T22)                                              ginnend.

     13         3            456       alpha      Auftragswährung       ISO-Code der zu zahlenden Währung               P           P       Nur ‚EUR‘ zuläs-       P      Nur ‚EUR‘ zulässig
                                                                                                                                            sig

     14a    14               459        num       Betrag                Rechtsbündig                                    P           P       Nur Beträge bis        P
                                                  (Vorkommastellen)                                                                         maximal 50.000
                                                                                                                                            EUR
                                                                                                                                            zulässig
     14b        3            473        num       Betrag                Linksbündig                                     P           P                              P
                                                  (Nachkommastellen)
     15    4X35              476       alpha      Verwendungszweck                                                      K           K                              K
     16         2            616        num       Weisungsschlüssel 1   Nicht zu belegen bei Scheckziehungen,           K           N                              K      Nur Weisungs-
                                                  (gem. Anhang 2)       (d.h. bei den Zahlungsartschlüsseln 20-23                                                         schlüssel ‚10‘, ‚11‘
                                                                        und 30-33 in Feld T22)                                                                            und ‚12‘ aus An-
                                                                                                                                                                          hang 2 zulässig
```

## [Seite 95](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=95)

```text
Financial Transaction Services (FinTS)                                                                                                        Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                     4.1 FV                 A
Kapitel:      Nationale Datenformate                                                                                                          Stand:                  Seite:
Abschnitt:                                                                                                                                             20.01.2014                 93

                                                                                                                                                                                        5
                                                                                                                        1)            EU-Standard-             EUE- Überweisungen
                                                       Inhalt                 Erläuterungen allgemein           Feldart                             4
             Länge                                                                                                                    überweisungen
                     1. Stelle    Daten-                                                                        allgemei-
    Feld       in                       2)
                     im Satz     format                                                                          ne Zah-
             Bytes                                                                                                      3
                                                                                                                             Feld-      Besondere Bele-      Feld-      Besondere Bele-
                                                                                                                lungen           1)                              1)
                                                                                                                             art        gungsvorschriften    art        gungsvorschriften
     17        2       618        num        Weisungsschlüssel 2   Nicht zu belegen bei Scheckziehungen,           K           N                               K       Nur Weisungs-
                                             (gem. Anhang 2)       (d.h. bei den Zahlungsartschlüsseln 20-23                                                           schlüssel ‚10‘, ‚11‘
                                                                   und 30-33 in Feld T22)                                                                              und ‚12‘ aus An-
                                                                                                                                                                       hang 2 zulässig

     18        2       620        num        Weisungsschlüssel 3   Nicht zu belegen bei Scheckziehungen,           K           N                               K       Nur Weisungs-
                                             (gem. Anhang 2)       (d.h. bei den Zahlungsartschlüsseln 20-23                                                           schlüssel ‚10‘, ‚11‘
                                                                   und 30-33 in Feld T22)                                                                              und ‚12‘ aus An-
                                                                                                                                                                       hang 2 zulässig

     19        2       622        num        Weisungsschlüssel 4   Mit      ‘91‘     zu belegen im Falle von      K/P          N                               K       Nur Weisungs-
                                             (gem. Anhang 2 und    "Euro-Gegenwertzahlungen“ (vgl. Anhang                                                                 schlüssel ‚10‘,
                                             2a)                   2a)                                                                                                    ‚11‘ und ‚12‘ aus
                                                                   Bei Scheckziehungen , d.h. bei den Zah-                                                                Anhang 2 zu-
                                                                   lungsartschlüsseln 20-23 und 30-33 in Feld                                                             lässig
                                                                   T22 nur '91' möglich.
     20       25       624        alpha      Zusatzinformationen   Z. B. Telex, Tel.-Nr., Kabelanschrift           K           N                               K       Nur bei Weisungs-
                                             zum Weisungsschlüs-   (Nicht zu belegen bei Scheckziehungen,                                                              schlüssel ‚10‘ aus
                                             sel                   d.h. bei den Zahlungsartschlüsseln 20-23                                                            Anhang 2 zulässig
                                                                   und 30-33 in Feld T22)
     21        2       649        num        Entgeltregelung       00 = Entgelte zu Lasten Auftraggeber /         K/P          P       Nur '00' zugelas-      K/P
                                                                             fremde Entgelte und Auslagen zu                           sen
                                                                             Lasten Zahlungsempfänger
                                                                   01 = alle Entgelte und Auslagen zu Lasten
                                                                             Auftraggeber
                                                                   02 = alle Entgelte und Auslagen zu Lasten
                                                                             Zahlungsempfänger
                                                                   (Bei Scheckziehung, d.h. bei Zahlungsart-
                                                                   schlüssel 20-23 und 30-33 in Feld T22 nur
                                                                   ‚00‘ möglich)
```

## [Seite 96](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=96)

```text
Kapitel:            Version:               Financial Transaction Services (FinTS)
           A                        4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:               Kapitel:       Nationale Datenformate
           94                 20.01.2014 Abschnitt:

                                                                                                                                                                                                5
                                                                                                                                   1)            EU-Standard-            EUE- Überweisungen
                                                             Inhalt                   Erläuterungen allgemein              Feldart                             4
           Länge                                                                                                                                 überweisungen
                        1. Stelle      Daten-                                                                              allgemei-
    Feld     in                              2)
                        im Satz       format                                                                                ne Zah-
           Bytes                                                                                                                   3
                                                                                                                                        Feld-      Besondere Bele-     Feld-     Besondere Bele-
                                                                                                                           lungen           1)                             1)
                                                                                                                                        art        gungsvorschriften   art       gungsvorschriften
     22         2            651        num       Kennzeichnung der        Gemäß Anhang 1;                                    P           P       Nur Zahlungsart-       P      Nur Zahlungsart-
                                                  Zahlungsart              Zahlungen, die weder '11' noch '13' als                                schlüssel ‚13‘                schlüssel ‚11‘ aus
                                                                           Zahlungsartschlüssel enthalten, gelten als                             aus                           Anhang 1 zulässig
                                                                           allgemeine Zahlungen.                                                  Anhang 1 zuläs-
                                                                                                                                                  sig
     23     27               653       alpha      Variabler Text nur für   Vom Auftraggeber frei belegbar (z.B. Refe-         K           K                              K
                                                  Auftraggeber-            renz-Nr.); wird nicht weitergeleitet; weiter-
                                                  abrechnung               zuleitende Informationen in Feld T15 ange-
                                                                           ben; maximal 16 Stellen werden in den
                                                                           elektronischen Kontoauszug übernommen.
                                                                           (nur nach Absprache mit dem Kreditinstitut)
     24     35               680       alpha      Name und Telefon-        Ansprechpartner beim Auftraggeber für             K/P          K       Ansprechpartner      K/P
                                                  nummer sowie ggf.        eventuelle Rückfragen der beauftragten                                 beim Auftragge-
                                                  Stellvertretungs-        Bank oder der Meldebehörde.                                            ber für eventuelle
                                                  meldung                  Dahinter, wenn Auftraggeber nicht Zah-                                 Rückfragen der
                                                                           lungspflichtiger ist:    ‘INVF’ , ohne                                 beauftragten
                                                                           Leerstellen gefolgt von:                                               Bank
                                                                               Bundesland-Nummer (2-stellig) und:
                                                                               Firmennummer bzw. BLZ (8-stellig)
                                                                               des Zahlungspflichtigen
     25         1            715        num       Meldeschlüssel           Nur belegt, wenn die Weiterleitung des             K           N                              K
                                                                           Zahlungsauftrages an die Bundesbank auf
                                                                           die statistischen Angaben beschränkt wer-
                                                                           den soll;
                                                                           (dies sind die Datensätze V, W und Q (oh-
                                                                           ne Feld Q4) und die Felder 3, 5, 8, 9a, 9b,
                                                                           10a, 10b, 13, 14a, 14b, 15, 16, 17, 18, 19
                                                                           und 24 - 27 des Datensatzes T).
                                                                           Belegung in diesem Falle : ‘1’
     26     51               716       alpha                               Reserve                                            N           N                              N
```

## [Seite 97](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=97)

```text
Financial Transaction Services (FinTS)                                                                                                       Version:                Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                    4.1 FV               A
Kapitel:      Nationale Datenformate                                                                                                         Stand:                  Seite:
Abschnitt:                                                                                                                                            20.01.2014                95

                                                                                                                                                                                      5
                                                                                                                       1)            EU-Standard-             EUE- Überweisungen
                                                      Inhalt                Erläuterungen allgemein            Feldart                             4
             Länge                                                                                                                   überweisungen
                     1. Stelle    Daten-                                                                       allgemei-
    Feld       in                       2)
                     im Satz     format                                                                         ne Zah-
             Bytes                                                                                                     3
                                                                                                                            Feld-      Besondere Bele-      Feld-      Besondere Bele-
                                                                                                               lungen           1)                              1)
                                                                                                                            art        gungsvorschriften    art        gungsvorschriften
     27        2       767        num        Erweiterungskenn-   00 = es folgt kein Meldeteil                      P          N                               P
                                             zeichen             01 – 08 = Anzahl der Meldeteile à 256
                                                                         Bytes
              768
    1) K = Kannfeld;    P = Pflichtfeld;   K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien        N = nicht belegbares Feld
    2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)              num =   numerische Daten (rechtsbündig, nicht belegte Stellen: Nullen)
```

## [Seite 98](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=98)

```text
Kapitel:        Version:               Financial Transaction Services (FinTS)
           A                    4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:               Kapitel:          Nationale Datenformate
           96             20.01.2014 Abschnitt:
```

Aufbau und Erläuterungen der Datei
Datensatz V (Meldedatensatz für Transithandel)

```text
         Länge
Feld       in     1. Stelle   Feld-      Daten-                   Inhalt                                               Erläuterungen
                                  1)           2)
         Bytes    im Satz     art       format
 1         4         1          P      binär/       Satzlänge                           Längenangabe des Satzes nach den Konventionen für variable Satzlängen
                                       num                                              (binär bei Magnetbandkassetten, numerisch bei Disketten)
 2         1         5          P      alpha        Satzart                             Konstante "V“
 3         27        6          P      alpha        Warenbezeichnung der eingekauf-
                                                    ten Transithandelsware
 4a        2         33         P      num          Kapitel-Nummer des Warenver-        Gemäß Warenverzeichnis für die Außenhandelsstatistik.
                                                    zeichnisses für die eingekaufte
                                                    Transithandelsware
 4b        7         35         P      num          "0000000“                           Konstante "0000000“
 5         7         42         P      alpha        Einkaufsland Transithandel          Kurzbezeichnung gemäß Länderverzeichnis für die Zahlungsbilanzstatistik
 6         3         49         P      alpha        Ländercode für Einkaufsland         2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                    Transithandel                       lungsbilanzstatistik; linksbündig zu belegen; 3. Stelle Leerzeichen
 7         12        52         P      num          Einkaufspreis Transithandel         Angabe in Auftragswährung (siehe Feld T13);
                                                    (Vorkommastellen)                   Bei Euro-Gegenwertzahlungen : Angabe in Euro und Feld T19 mit ’91‘ be-
                                                                                        legen
 8         1         64         P      alpha        Verkauf der Transithandelsware an   Ja (= J) bzw. Nein (= N)
                                                    Gebietsfremde
                                                    (durchgehandeltes Transithandels-
                                                    geschäft)
 9         1         65         P      alpha        Kennzeichnung Verkauf der Tran-     Ja (= J) bzw. Nein (= N)
                                                    sithandelsware an Gebiets-
                                                    ansässige
                                                    (gebrochenes Transithandels-
                                                    geschäft)
 10        1         66         N      alpha                                            Reserve
```

## [Seite 99](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=99)

```text
Financial Transaction Services (FinTS)                                                                                                        Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                    4.1 FV               A
Kapitel:     Nationale Datenformate                                                                                                           Stand:                Seite:
Abschnitt:                                                                                                                                             20.01.2014               97

                     Länge
              Feld     in    1. Stelle   Feld-      Daten-                    Inhalt                                              Erläuterungen
                                             1)           2)
                     Bytes   im Satz     art       format
               11      1        67         P      alpha        Kennzeichnung Transithandels-       Ja (= J) bzw. Nein (= N)
                                                               ware unverkauft auf Lager im Aus-
                                                               land
               12     27        68       K/P      alpha        Warenbezeichnung der verkauften     Nur belegt, wenn durchgehandelter Transithandel
                                                               Transithandelsware                  (J in Feld V8) und nicht identisch mit Feld V3
              13a      2        95       K/P      num          Kapitel-Nummer des Warenver-        Gemäß Warenverzeichnis für die Außenhandelsstatistik; nur belegt, wenn
                                                               zeichnisses für die verkaufte       durchgehandelter Transithandel (J in Feld V8) und wenn Feld V13a nicht
                                                               Transithandelsware                  identisch mit Feld V4a
              13b      7        97         P      num          "0000000“                           Konstante "0000000“
               14      4       104       K/P      alpha        Fälligkeit Verkaufserlös Transit-   Nur belegt, wenn durchgehandelter Transithandel
                                                               handel                              (J in Feld V8), Format: JJMM
               15      7       108       K/P      alpha        Käuferland Transithandel            Kurzbezeichnung gemäß Länderverzeichnis für die Zahlungsbilanzstatistik;
                                                                                                   nur belegt, wenn durchgehandelter Transithandel (J in Feld V8)
               16      3       115       K/P      alpha        Ländercode für                      2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                               Käuferland                          lungsbilanzstatistik; linksbündig zu belegen; 3. Stelle Leerzeichen;
                                                                                                   nur belegt, wenn durchgehandelter Transithandel (J in Feld V8)
               17     12       118       K/P      num          Verkaufspreis Transithandel         Nur belegt, wenn durchgehandelter Transithandel (J in Feld V8);
                                                               (Vorkommastellen)                   Angabe in Auftragswährung (siehe Feld T13);
                                                                                                   Bei Euro-Gegenwertzahlungen : Angabe in Euro und Feld T19 mit ’91‘ be-
                                                                                                   legen
               18     40       130       K/P      alpha        Ergänzungsangaben Transithandel Name und Sitz des Nachkäufers bei gebrochenem Transithandel (J in Feld
                                                                                               V9)
               19     87       170         N      alpha                                            Reserve
                      256
             1) K = Kannfeld; P = Pflichtfeld; K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien         N = nicht belegbares Feld
             2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)     num =        numerische Daten (rechtsbündig, nicht belegte Stellen: Nul-
             len)
```

## [Seite 100](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=100)

```text
Kapitel:        Version:            Financial Transaction Services (FinTS)
           A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:          Stand:              Kapitel:     Nationale Datenformate
           98            20.01.2014 Abschnitt:
```

## [Seite 101](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=101)

```text
Financial Transaction Services (FinTS)                                                                                                           Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                       4.1 FV                  A
Kapitel:          Nationale Datenformate                                                                                                         Stand:                Seite:
Abschnitt:                                                                                                                                                20.01.2014                  99
```

Aufbau und Erläuterungen der Datei
Datensatz W (Meldedatensatz für Dienstleistungen, Übertragungen und Kapitaltransaktionen)

```text
              Länge
       Feld     in    1. Stelle   Feld-      Daten-                   Inhalt                                            Erläuterungen
                                      1)           2)
              Bytes   im Satz     art       format
        1       4        1          P      binär/       Satzlänge                      Längenangabe des Satzes nach den Konventionen für variable Satzlängen
                                           num                                         (binär bei Magnetbandkassetten, numerisch bei Disketten)
        2       1        5          P      alpha        Satzart                        Konstante "W“
        3       1        6          P      num          Belegart                       Dienstleistungen, Übertragungen            = ‘2’
                                                                                       Kapitaltransaktionen und Kapitalerträge    = ‘4’
        4       3        7          P      num          Kennzahl                       Gemäß Leistungsverzeichnis (Anlage LV zur AWV)
        5       7        10         P      alpha        Land                           Kurzbezeichnung gemäß Länderverzeichnis
                                                                                       für die Zahlungsbilanzstatistik (siehe Anhang 3, Abschnitt E)
        6       3        17         P      alpha        Ländercode                     2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                                                       lungsbilanzstatistik (siehe Anhang 3, Abschnitt E) ;
                                                                                       linksbündig zu belegen; 3. Stelle Leerzeichen
                                                                                                                                                                     3
        7       7        20       K/P      alpha        Anlageland bei                 Kurzbezeichnung gemäß Länderverzeichnis für die Zahlungsbilanzstatistik
                                                        Kapitalverkehr
        8       3        27       K/P      alpha        Ländercode für                 2-stelliger ISO-alpha-Ländercode gemäß Länderverzeichnis für die Zah-
                                                                                                           3
                                                        Anlageland                     lungsbilanzstatistik ; linksbündig zu belegen; 3. Stelle Leerzeichen
        9      12        30         P      num          Betrag für Dienstleistungen,   Angabe in Auftragswährung (siehe Feld T13);
                                                        Kapitalverkehr, Sonstiges      Bei Euro-Gegenwertzahlungen : Angabe in Euro und Feld T19 mit ’91‘ bele-
                                                        (Vorkommastellen)              gen

3
    Kann leer gelassen werden, wenn die Felder 5 und 6 gemäß Anhang 3, Abschnitt E, belegt sind.
```

## [Seite 102](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=102)

```text
Kapitel:         Version:               Financial Transaction Services (FinTS)
            A                    4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:               Kapitel:          Nationale Datenformate
           100             20.01.2014 Abschnitt:

                          Länge
                 Feld       in     1. Stelle   Feld-      Daten-                  Inhalt                                         Erläuterungen
                                                   1)           2)
                          Bytes    im Satz     art       format
                  10       140        42         P      alpha        nähere Angaben zur zugrunde   Wichtige Einzelheiten des Grundgeschäfts
                                                                     liegenden Leistung
                  11        75       182         N      alpha                                      Reserve
                           256
                 1) K = Kannfeld; P = Pflichtfeld; K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien    N = nicht belegbares Feld
                 2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)     num =   numerische Daten (rechtsbündig, nicht belegte Stellen: Nul-
                 len)
```

## [Seite 103](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=103)

```text
Financial Transaction Services (FinTS)                                                                                                     Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                                                                                 4.1 FV               A
Kapitel:     Nationale Datenformate                                                                                                        Stand:                Seite:
Abschnitt:                                                                                                                                          20.01.2014              101
```

Aufbau und Erläuterungen der Datei

Datensatz Z (Datei-Nachsatz)
Der Datei-Nachsatz dient der Abstimmung. Er ist pro Datei nur einmal vorhanden.

```text
        Länge
 Feld     in    1. Stelle   Feld-     Daten-                    Inhalt                                            Erläuterungen
                                1)          2)
        Bytes   im Satz     art      format
  1       4        1          P      binär /     Satzlänge                        Längenangabe des Satzes nach den Konventionen für variable Satzlänge
                                      num                                         (binär bei Magnetbandkassetten, numerisch bei Disketten)
  2       1        5          P       alpha      Satzart                          Konstante "Z"
  3      15        6          P       num        Summe aller Beträge              Summe der Betragsangabe in Feld T14a (über alle Währungen)
                                                 (nur Vorkommastellen)
  4      15        21         P       num        Anzahl der
                                                 Datensätze T
  5      221       36         N       alpha                                       Reserve
         256
1) K = Kannfeld; P = Pflichtfeld; K/P = Pflichtfeld in Abhängigkeit von bestimmten Kriterien      N = nicht belegbares Feld
2) alpha = alpha-numerische Daten (linksbündig, nicht belegte Stellen: Leerzeichen)
   num = numerische Daten (rechtsbündig, nicht belegte Stellen: Nullen)
```

## [Seite 104](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=104)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            A                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     Nationale Datenformate
           102            20.01.2014 Abschnitt:
```

## [Seite 105](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=105)

```text
Financial Transaction Services (FinTS)                                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                         4.1 FV               A
Kapitel:           Nationale Datenformate                                          Stand:                Seite:
Abschnitt:                                                                                  20.01.2014              103
```

### B.2.3.3 Anhang 1: Schlüssel zur Kennzeichnung der Zahlungsart

```text
zwischenbetrieblich 00 = Standardübermittlung (z. B. briefliche, SWIFT-Normal)
festgelegt          10 = Telex-Zahlung oder SWIFT-Eilig
                                                                               1
                    11 = Taggleiche Eilüberweisung in Euro (EUE-Überweisung)
                    13 = EU-Standardüberweisung, ist eine grenzüberschreitende
                         Überweisungen in andere EU-/EWR-Staaten in Euro, die in Eu-
                         ro bis zu einem Betrag von 50.000 Euro bei der die IBAN des
                         Zahlungsempfängers und der BIC des Zahlungsdienstleisters
                         des Zahlungsempfängers anzugeben sind.
                    15 = Grenzüberschreitende Überweisung gemäß bilateraler Abspra-
                         che mit dem Kreditinstitut
                    20 = Scheckziehung, Versandform freigestellt
                    21 = Scheckziehung, Versandform per Einschreiben
                    22 = Scheckziehung, Versandform per Eilboten
                    23 = Scheckziehung, Versandform per Einschreiben/Eilboten
                    30 = Scheckziehung an Auftraggeber, Versandform freigestellt
                    31 = Scheckziehung an Auftraggeber, Versandform Einschreiben
                    32 = Scheckziehung an Auftraggeber, Versandform Eilboten
                    33 = Scheckziehung an Auftraggeber, Versandform Einschrei-
                         ben/Eilboten
zwischenbetrieblich 34                                 42
reserviert           35                                43
                     36                                44
                     37                                45
                     38                                46        zunächst frei
                     39                                47
                     40                                48
                     41                                49

innerbetrieblich       50                                   62
                       51                                   63
                       52                                   64
                       53                                   65
                       54                                   66
                       55                                   67
                       56                                   68
                       57                                   69
                       58                                   70
                       59                                   bis
                       60                                   99
                       61
```

### B.2.3.4 Anhang 2: Weisungsschlüssel Zahlungen

```text
1
    Bitte beachten Sie die besonderen Cut-off–Zeiten für EUE-Zahlungen.
```

## [Seite 106](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=106)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
              A                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     Nationale Datenformate
            104              20.01.2014 Abschnitt:

           Ausprägung
            Schl.       Abk.                               Klartext                            Nicht kombinier-
           DTAZV       SWIFT-                                                                      bar mit
                       MT103                                                                    den folgenden
                                                                                               Weisungschlüs-
                                                                                                     seln

            02          CHQB         Pay beneficiary customer only by cheque. The option-       04, 11, 12
                                     al account number. line in field 59 (MT103) must not
                                     be used
                                     Nur mittels Scheck zahlen.

            04          HOLD         Beneficiary customer/claimant will call; pay upon iden-    02, 11, 12
                                     tification.
                                     Nur nach Identifikation zahlen.

            06          PHON         Please advise account with institution by phone.           07
                                     Zahlungsdienstleister des Zahlungsempfängers per
                                     Telefon avisieren.

            07          TELE         Please advise account with institution by the most ef-     06
                                     ficient means of telecommunication.
                                     Zahlungsdienstleister des Zahlungsempfängers auf
                                     effektivste Weise per Telekommunikation avisieren.

            09          PHOB         Please advise/contact beneficiary/claimant by phone.       10
                                     Zahlungsempfänger per Telefon avisieren.

            10          TELB         Please advise/contact beneficiary/claimant by the          09
                                     most efficient means of telecommunication
                                     Zahlungsempfänger auf effektivste Weise per Tele-
                                     kommunikation avisieren.

             11         CORT         Payment is made in settlement of a trade, eg, foreign      02, 04
                                     exchange deal, securities transaction.
                                     Deckung z.B. für Devisen- oder Wertpapier-Geschäft.

            12           INTC        The payment is an intra-company payment, ie, a             02, 04
                                     payment between two companies belonging to the
                                     same group.
                                     Konzern-interne Zahlung.

            91                       Euro - Gegenwertzahlung
                                     (Verwendung ist nur in Feld T 19 zugelassen, siehe
                                     Anhang 2a)
```

### B.2.3.5 Anhang 2a Weisungsschlüssel für "Euro-Gegenwertzahlungen"

```text
(Nicht erlaubt bei EU-Standardüberweisungen und taggleichen Eilüberweisungen in
Euro (EUE-Überweisungen),
d.h.: bei Zahlungsartschlüssel ‚13‘ oder ‚11‘ in Feld T22)
```

Die Weisung "Euro-Gegenwertzahlung" kann nur im Feld T19 erteilt werden.

T19 = 91 = Euro-Gegenwertzahlung

Der in den Feldern T14a und T14b angegebene Betrag ist der Euro-Betrag, der in
die in Feld T13 angegebene Währung konvertiert und in dieser Währung an den
Zahlungsempfänger bzw. Scheckempfänger gezahlt wird.

## [Seite 107](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=107)

```text
Financial Transaction Services (FinTS)                                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                           4.1 FV               A
Kapitel:           Nationale Datenformate                                            Stand:                Seite:
Abschnitt:                                                                                    20.01.2014              105
```

Eine Euro-Gegenwertzahlung kann nur zu Lasten eines Euro-Kontos erfolgen.

### B.2.3.6 Anhang 3 Erläuterungen der Deutschen Bundesbank zu beleglos erteilten

Zahlungsaufträgen im Außenwirtschaftsverkehr

```text
Zu Zahlungsaufträgen im Außenwirtschaftsverkehr sind statistische Angaben nach §§ 59 ff. AWV ab-
zugeben. Die statistischen Angaben, für die eine gesetzliche Auskunftspflicht besteht, sind zur Erstel-
lung der deutschen Zahlungsbilanz durch die Bundesbank erforderlich. Diese Angaben unterliegen der
Geheimhaltung und werden nicht an andere Stellen weitergegeben.
Rechtsgrundlagen: Außenwirtschaftsgesetz (AWG), Außenwirtschaftsverordnung (AWV), Bundessta-
tistikgesetz (BStatG).
```

### A. Meldepflicht, Meldefreigrenze und Aufbewahrungsfrist

```text
1. Zu melden sind Zahlungen von Gebietsansässigen über gebietsansässige Kreditinstitute:
     • an Gebietsfremde auf Auslandskonten;
     • an Gebietsfremde auf Inlandskonten; (Meldung auch auf AWV-Vordruck Z4 möglich)
• für Rechnung von Gebietsfremden an Gebietsansässige; (Meldung auch auf AWV-Vordruck Z4
  möglich)
• auf eigene Konten oder auf Konten anderer Gebietsansässiger im Ausland, soweit die vereinbarte
  Einlagedauer mehr als 12 Monate beträgt.

2. Nicht zu melden sind:
• Zahlungen bis zum Betrage von 12.500 Euro oder Gegenwert;
• Zahlungen, die nur Wareneinfuhren betreffen;
• Auszahlungen oder Rückzahlungen von Krediten und Einlagen mit einer vereinbarten Laufzeit bis
zu 12 Monaten.
   Zinsen aus diesen Geschäften sind meldepflichtig;
• Zahlungen zwischen Gebietsfremden und deren Weiterleitung durch Gebietsansässige.

                         2
3. Die Meldungen sind 3 Jahre lang in einer vom Meldepflichtigen wählbaren Form aufzubewahren.
Die aufbewahrten Daten müssen ggf. in eine lesbare Darstellung überführt werden können.
```

### B. Abgabe der Meldung (Feld 9 des Datensatzes Q)

Bei meldepflichtigen Zahlungen für Dienstleistungen, Übertragungen, Kapitalverkehrstransaktionen
sind grundsätzlich sowohl bei Datenträgeraustausch als auch bei Datenfernübertragung Datensätze W
zu belegen und zusammen mit dem Zahlungsauftrag (Datensätze Q und T) bei der beauftragten Bank
einzureichen. Zahlungen im Transithandel sollen gesammelt mit Vordruck Z4 bzw. mit entsprechen-

```text
2 1
      Dies ist der Inhalt der Datensätze V, W und Q (ohne Feld Q4) sowie der Felder 3, 5, 8, 9a, 9b, 10a,
      10b, 13, 14a, 14b, 15, 16, 17, 18, 19 und 24 - 27 des Datensatzes T
```

## [Seite 108](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=108)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     Nationale Datenformate
           106               20.01.2014 Abschnitt:
```

den Datensätzen gemeldet werden. Sie können auch einzeln mit dem Datensatz V in diesem Daten-
trägeraustausch oder dieser Datenfernübertragung gemeldet werden.

```text
Meldung in anderer Form:
     Sachverhalt                                                        AWV-Vordruck
                                                          3
         EU-Standardüberweisungen ab 12.500 EUR                         Z 4 (obligatorisch)
         Wertpapiergeschäfte                                            Z10 (obligatorisch)
         Transithandel                                                  Z4 (vorzugsweise)
         Ausnahmegenehmigungen                                          Z4 (wie vereinbart)
         Ausgleich von Salden aus Verrechnungskonten                    Z4 (Meldung von Bruttozahlungen ob
                                                                        ligatorisch)
         Zahlungen im Zusammenhang mit dem Betrieb                      Z8 (obligatorisch)
         der Seeschifffahrt
         Zahlungen an Gebietsfremde auf Inlandskonten                   Z4 (wahlweise)
         Zahlungen für Rechnung von Gebietsfremden                      Z4 (wahlweise)
         an Gebietsansässige
```

Das Feld 9 des Datensatzes Q muss mit ‘J’ belegt werden, wenn die Datei mindestens einen Meldeda-
tensatz (V oder W) enthält.

### C. Angaben zum Zahlungspflichtigen (Feld 24 des Datensatzes T)

Falls der im Datensatz Q genannte Auftraggeber Zahlungen für Dritte (z.B. Konzerntöchter) in Auftrag
gibt, sind im Feld 24 des Datensatzes T das Kennzeichen ‘INVF’, die Bundesland-Nummer und die
Firmennummer bzw. Bankleitzahl des Zahlungspflichtigen einzufügen.

### D. Meldewährung

Die Beträge in den Meldedatensätzen V und W müssen in der in Feld T13 genannten Auf-
tragswährung angegeben werden; bei Euro-Gegenwertzahlungen sind die Beträge in den
Meldedatensätzen prinzipiell in Euro anzugeben.
Die Möglichkeiten für die Währung in den Meldedatensätzen und deren Kennzeichnung sind
in folgender Tabelle zusammengestellt:

```text
Zahlungstyp                        Meldewährung               Spezielle
                                                              Belegung
                                                              von T19
Euro-Gegenwertzahlung              Euro                            ‘91’
Sonstige Zahlung                   Auftragswährung T13
```

E. Erläuterungen zu einzelnen Positionen

```text
3
    Soweit die Bank bereit ist, für EU-Standardüberweisungen bis zu 50.000 EUR den statistischen Mel-
    deteil entgegenzunehmen und an die Bundesbank weiterzuleiten, ist dies im Rahmen einer Aus-
    nahmegenehmigung (§ 64 AWV i. V. mit § 58 c AWV) möglich.
```

## [Seite 109](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=109)

```text
Financial Transaction Services (FinTS)                                   Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                               4.1 FV               A
Kapitel:        Nationale Datenformate                                   Stand:                Seite:
Abschnitt:                                                                        20.01.2014              107
```

Transithandel (Datensatz V) siehe B.

Mit dem Kaufpreis sollte gleichzeitig der Eingang bzw. der voraussichtliche Eingang der
Zahlung angezeigt werden.

Zahlungen für Dienstleistungen, Übertragungen, Kapitaltransaktionen und den Sons-
tigen Warenverkehr (Datensatz W)

Die Leistungen, die der Zahlung zugrunde liegen, sind in Feld 10 des Datensatzes W ausführlich und
aussagefähig zu beschreiben.

```text
Kennzahl (Feld 4 des Datensatzes W)
Für die Kennzahl gilt das Leistungsverzeichnis (Anlage LV zur AWV) sowie das Verzeichnis über die
erweiterten Kennzahlen. Hinweise finden Sie in der Homepage der Deutschen Bundesbank
(www.bundesbank.de Statistik -> Meldewesen -> Außenwirtschaft -> Schlüsselverzeichnisse → Spezi-
elles Verzeichnis ausgewählter Kennzahlen für die Statistik des Zahlungsverkehrs mit fremden Wirt-
schaftsgebieten für ausgehende Zahlungen im DTAZV).
Falls Sie keine zutreffende Kennzahl (Leistungsart) finden, setzen Sie bitte die Sammelkennzahl 900
ein und beschreiben Sie die zugrunde liegende Leistung in Feld 10 des Datensatzes W detailliert.
```

## [Seite 110](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=110)

```text
Kapitel:           Version:            Financial Transaction Services (FinTS)
               A                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:             Stand:              Kapitel:      Nationale Datenformate
           108              20.01.2014 Abschnitt:

Land (Felder 5 und 6 des Datensatzes W)
In der Regel ist hier anzugeben:
   Land, in dem der Gläubiger der Zahlung ansässig ist;
davon abweichend gilt:
-   bei Darlehensauszahlung und Ankauf
    von Auslandsforderungen:                            Land des Schuldners;
-   bei Direktinvestitionen im Ausland:                 Land, in dem sich das Investitionsobjekt befindet;
-   bei Grundstücken im Ausland:                        Land, in dem sich das Grundstück befindet;
-   bei Zahlungen für Baustellen im Ausland:            Land der Baustelle
-   bei unentgeltlichen Zuwendungen
    (Schenkungen):                                      Land des Begünstigten.

Gegebenenfalls ist anstelle des Landes der Name der Internationalen Organisation in Abkürzung ein-
zusetzen.

F. Zahlungen für Wareneinfuhren
Zahlungen, die nur Wareneinfuhren betreffen, sind nicht meldepflichtig.
Sofern Zahlungen außer Wareneinfuhren jedoch auch melde¬pflichtige Sachverhalte betref-
fen, gilt Abschnitt B.
Zu beachten ist, dass Nebenleistungen im Warenverkehr, wie z. B. Rabatte bei Exporten,
Kennzahl 600, meldepflichtig sind.

G. Telefon/Durchwahl (Feld 24 des Datensatzes T)
Mit der Angabe der Telefon-Nummer ermöglichen Sie der Bundesbank, Rück¬fragen schnell
mit Ihnen zu klären.

H. Auskünfte, Informationsmaterial und Vordrucke
Informationsmaterial finden Sie in der Homepage der Deutschen Bundesbank (www.bundesbank.de
unter Statistik ->Meldewesen -> Außenwirtschaft). Außerdem erhalten Sie Auskünfte und Informati-
onsmaterial bei der Deutschen Bundesbank unter ☎ 0800-1234 111 (entgeltfrei)
```

### B.2.3.7 Anhang 4: Zulässige Länder für EU-Standardüberweisungen 1

```text
Land                                      ISO-    Land                                      ISO-
                                       Ländercode                                        Ländercode
Belgien                                     BE          Malta                                 MT
Bulgarien                                   BG          Martinique                            MQ
Dänemark                                    DK          Niederlande                           NL

       1
           Die Liste der Länder wird ggf. erweitert werden.
```

## [Seite 111](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=111)

```text
Financial Transaction Services (FinTS)                                      Version:               Kapitel:
Dokument: Messages - Finanzdatenformate                                                  4.1 FV                A
Kapitel:      Nationale Datenformate                                        Stand:                 Seite:
Abschnitt:                                                                           20.01.2014               109

    Estland                                EE         Norwegen                                NO
    Finnland                               FI         Österreich                              AT
    Frankreich                             FR         Polen                                   PL
    Französisch Guyana                    GF          Portugal                                PT
                                                      einschließlich Azoren
                                                      und Madeira
    Gibraltar                              GI         Réunion                                 RE
    Griechenland                          GR          Rumänien                                RO
    Guadeloupe                            GP          Schweden                                SE
    Irland                                 IE         Slowakei                                SK
    Island                                 IS         Slowenien                                   SI
    Italien                                IT         Spanien                                 ES
                                                      einschließlich     Kanarische
                                                      Inseln
    Lettland                               LV         Tschechische Republik                   CZ
    Liechtenstein                          LI         Ungarn                                  HU
    Litauen                                LT         Vereinigtes Königreich von              GB
                                                      Großbritannien und Nordir-
                                                      land
    Luxemburg                              LU         Zypern                                  CY
```

Der BIC der Bank des Begünstigten enthält an den Stellen 5-6 einen der vorstehenden ISO-Ländercodes. Der
Ländercode des BIC kann vom Ländercode der IBAN abweichen.

## [Seite 112](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=112)

## [Seite 113](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=113)

```text
Financial Transaction Services (FinTS)                            Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                        4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                 Stand:                Seite:
Abschnitt:                                                                 20.01.2014              111
```

### C. S.W.I.F.T.-FORMATE

Da für Homebanking nicht die kompletten S.W.I.F.T.-Fomate erforderlich sind, han-
delt es sich bei den nachfolgenden Formaten nicht um die Originalbeschreibung
von S.W.I.F.T., sondern um modifizierte Belegungsrichtlinien. Es werden nur die
notwendigen Felder belegt. Nicht benötigte Felder werden entweder konstant belegt
oder ausgelassen. Gleichwohl stellen alle anhand dieser Vorschriften erzeugten Da-
tensätze gültige S.W.I.F.T-Formate dar.

### ♦ Allgemeine Syntaxvereinbarungen

```text
• Es ist zu beachten, dass die Datentypen in der Spalte ‘Format’ von den HBCI-
  Datentypen abweichen. Die Angaben in den Spalten ‘Länge’, ‘Status’ und ‘An-
  zahl’ entsprechen den Vereinbarungen zur HBCI-Syntax [HBCI].
• Grau schraffierte Zeilen markieren den Beginn eines Feldes bzw. einer Folge.
  Die zugehörige Angabe zu Status und Anzahl bezieht sich daher jeweils auf das
  gesamte Feld bzw. die Folge.
• Bei Nichtbelegung von optionalen Feldern bzw. Folgen entfällt stets das kom-
  plette Feld bzw. die Sequenz.
• Falls mehrere Optionen eines Feldes möglich sind, ersetzt der Kennbuchstabe
  der jeweiligen Option den Kleinbuchstaben in der Feldnummer (z.B. wird Feld
  :90a: bei Nutzung der Option C zu „:90C:“).
• Die Tags werden mit <CR><LF> (ASCII: X’0D0A’) voneinander getrennt.
• Eine Nachricht bzw. Teilnachricht wird mit <CR><LF><–-> (ASCII: X’0D0A2D’)
  abgeschlossen.
• Der Datensatz beginnt mit einem führenden <CR><LF> vor dem Tag des ersten
  Feldes (i.d.R. „:16R:“).
• Der Inhalt eines Feldes darf am Anfang einer Zeile nicht mit einem Doppelpunkt
  oder einem Bindestrich beginnen.
• Die von S.W.I.F.T. vorgegebenen Längenbegrenzungen für S.W.I.F.T.-Nachrich-
  ten sollten nicht geprüft werden.
• Der S.W.I.F.T.-Zeichensatz (s.u.) sollte eingehalten werden. Um Probleme mit
  Fremddaten zu vermeiden, die in die S.W.I.F.T.-Formate eingestellt werden und
  einen anderen Zeichensatz verwenden (z.B. WM-Gattungsbezeichnungen in
  Feld :35B:), sollte das empfangende System aber bis auf weiteres keine Aufträ-
  ge ablehnen, die gegen diese Vorgaben verstoßen.
• Bei 6-stelligen Datumsangaben (d.h. JJMMTT) wird gemäß S.W.I.F.T. zwischen
  dem 20. und 21. Jahrhundert wie folgt unterschieden:
  Ist das Jahr (d.h. JJ) größer als 79, bezieht sich das Datum auf das 20. Jahrhun-
  dert. Ist das Jahr 79 oder kleiner, bezieht sich das Datum auf das 21. Jahrhun-
  dert.
        Ist JJ < 79: JJMMTT = 19JJMMTT
        sonst:         JJMMTT = 20JJMMTT
  Damit reicht die Spanne des sechsstelligen Datums von 1980 bis 2079.
```

## [Seite 114](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=114)

```text
Kapitel:             Version:              Financial Transaction Services (FinTS)
            B                       4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:               Kapitel:     S.W.I.F.T.-Formate
           112                 20.01.2014 Abschnitt:
```

### ♦ Formate

```text
Code            Name           Definition
 a              alpha          erlaubt sind die Zeichen „A“ bis „Z“
 c              character      erlaubt sind die Zeichen „A“ bis „Z“ und „0“ bis „9“
 d              dezimal        Fließkommazahl. Der Vorkomma-Anteil muss wenigstens ein Zei-
                               chen enthalten. Ein Dezimalkomma ist Pflicht und in der maxima-
                               len Länge enthalten.
     n          numerisch      erlaubt sind die Ziffern „0“ bis „9“
     x          alphanumerisch erlaubt sind alle Zeichen aus dem S.W.I.F.T.-Zeichensatz (s.u.)
```

### ♦ Zeichensatz

```text
🖧                 Kreditinstitutseitig muss vor der Weiterverarbeitung ggf. eine ASCII-
                  EBCDIC- Konvertierung erfolgen.

Der S.W.I.F.T.-Zeichensatz ist ein Subset von ISO 8859:
            0        1       2   3   4      5    6    7     8    9   A    B   C    D   E    F
  0                                                                  LF           CR
  1
  2        SP        !       "   #   $      %   &     '     (    )   *    +   ,   -    .    /
  3         0        1       2   3   4      5   6     7     8    9   :    ;   <   =    >    ?
  4         @        A    B      C   D      E   F     G    H     I   J    K   L   M    N    O
  5         P        Q    R      S   T      U   V    W     X     Y   Z    [   \   ]    ^    _
  6          `       a       b   c   d      e    f    g     h    i   j    k   l   m    n    o
  7         p        q       r   s   t      u   v     w     x    y   z    {   |   }    ~
 8
 9
 A                   ¡    ¢      £   ¤      ¥   ¦     §     ¨    ©   ª    «   ¬   -    ®    ¯
 B          °        ±    ²      ³   ´      µ   ¶     ·     ¸    ¹   º    »   ¼   ½    ¾    ¿
 C          À        Á    Â      Ã   Ä      Å   Æ     Ç     È    É   Ê    Ë   Ì   Í    Î    Ï
 D          Ð        Ñ    Ò      Ó   Ô      Õ   Ö     ×     Ø    Ù   Ú    Û   Ü   Ý    Þ    ß
 E          à        á    â      ã   ä      å   æ     ç     è    é   ê    ë   ì   í    î    ï
 F          ð        ñ    ò      ó   ô      õ   ö     ÷     ø    ù   ú    û   ü   ý    þ    ÿ
```

Die geschweiften Klammern gehören zwar zum Zeichensatz und sind als Feldbe-
grenzungen zulässig, dürfen aber nicht im Text einer Nachricht von Benutzer zu
Benutzer verwendet werden.

## [Seite 115](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=115)

```text
Financial Transaction Services (FinTS)                              Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                          4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                   Stand:                Seite:
Abschnitt:     MT 502                                                        20.01.2014              113
```

### C.1 MT 502

### C.1.1 MT 502

```text
Version: SRG 2002
„Order to Buy or Sell“; ; entspricht der Market Practice Deutschland auf Basis des
S.W.I.F.T. Standards Release Guide 2002.
```

### ♦ Übersicht

```text
(ohne konstante Felder)
    Folge Sub- Tag Sta- Inhalt
          folge       tus
      A                M Allgemeine Information
                :23G: M Funktion der Nachricht (Neue Nachricht bzw. Kopie)
                :22F: M Transaktionstyp (Order bzw. Zeichnung)
      B                M Einzelheiten über die Order
                :94B: M Börsenplatz, an dem die Order gehandelt werden soll
           B1          C Preis
                :90a: M Limit bzw. Abschlusspreis
           B1          C Preis
                :90a: M Stop-Preis
                :22H: M Indikator für Kauf/Verkauf
                :22F: M Art der Kursfeststellung
                :22F: M Art des Limits
                :22F: O Sonderbedingungen
                :22F: O Limitgültigkeit (Zeitlimit)
                :98A: C Verfallsdatum der Order
           B2          M Handelsparteien
                :95R: M Bankleitzahl des kontoführenden Kreditinstituts
                :97A: M Depotkonto für Wertpapiere
                :97A: O Verrechnungskonto (Konto für die Geldzahlung)
                :70C: O • Telefonnummer für Rückfragen
                :70C: O Depotschlüssel (nur bei Verkäufen)
                :70C: O Incentive-Merkmal (nur bei Zeichnungen)
                :36B: M Stückzahl des georderten Wertpapiers
                :36B: C Höchstzahl bei Stückelung
                :35B: M Referenznummer des georderten Wertpapiers
```

## [Seite 116](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=116)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           114            20.01.2014 Abschnitt:   MT 502
```

### ♦ Belegungsrichtlinien

```text
Folge Sub- Tag Name                     For- Län Sta- An- Inhalt/Bemerkungen
      folge                             mat ge tus zahl
  A               Allgemeine Informa-             M 1
                  tion
  A         :16R: Blockanfang                     M 1
                  Konstante                       M 1 „:16R:GENL“
  A         :20C: Referenzbegriff des             M 1
                  Senders
                  Konstante                       M 1 „:20C::SEME//NONREF“
  A         :23G: Funktion der Nach-              M 1
                  richt
                  Konstante                       M 1 „:23G:NEWM“
                  Konstante                       C 1 „/COPY“ (nur in den Ge-
                                                          schäftsvorfällen „Orderanzeige“
                                                          und „Orderhistorie“)
  A         :22F: Indikator                       M 1 Transaktionstyp
                  Konstante                       M 1 „:22F::TRTR/“
                  Sender-Code                     C 1 „ZEKR“ (nur bei SUBS)
                  Konstante                       M 1 „/“
                  Transaktionstyp                 M 1 „TRAD“ = Wertpapierkauf/-ver-
                                                          kauf
                                                          „SUBS“ = Zeichnung Neuemis-
                                                          sion
  A         :16S: Blockende                       M 1
                  Konstante                       M 1 „:16S:GENL“
  B               Einzelheiten über die           M 1
                  Order
  B         :16R: Blockanfang                     M 1
                  Konstante                       M 1 „:16R:ORDRDET“
  B         :94B: Ort des Handels                 M 1 Börsenplatz
                  Konstante                       M 1 „:94B::TRAD/“
                  Sender-Code                     C 1 „ZEKR“ (nur bei FREE)
                  Konstante                       M 1 „/“
                  Ort                    c    4 M 1 „EXCH“ = Börse (bei börslich
                                                          gehandelten Wertpapieren)
                                                          “OTCO“ = außerbörslich (z.B.
                                                          bei Investmentfonds, Zeich-
                                                          nung oder Festpreisgeschäft)
                                                          „FREE“ = Börsenplatz soll vom
                                                          ausführenden Institut bestimmt
                                                          werden (im Heimatmarkt)
                  Konstante                       C 1 „/“ (nur, wenn Freier Text be-
                                                          legt)
                  Freier Text            x ..30 C 1 Bei EXCH: Kennungscode der
                                                          Börse (codiert als MIC) (ver-
                                                          pflichtend) (Zulässige Codes
                                                          werden in den BPD mitgeteilt)
                                                          Bei OTCO: Name des Systems
                                                          (optional)
                                                          Bei FREE wird das Feld nicht
                                                          belegt.
```

## [Seite 117](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=117)

```text
Financial Transaction Services (FinTS)                         Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                     4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                              Stand:                Seite:
Abschnitt:     MT 502                                                   20.01.2014              115

             Folge Sub- Tag Name             For- Län Sta- An- Inhalt/Bemerkungen
                   folge                     mat ge tus zahl
                    B1      Preis                      C 1 Der Status wird durch den
                                                               Qualifier in B:22F: (Indikator für
                                                               Art des Limits) festgelegt:
                                                               „MAKT“: Die Subfolge B1 darf
                                                               nicht belegt werden.
                                                               „LMTO“, „STOP“, „MTLO“: Die
                                                               Subfolge B1 muss mit dem Li-
                                                               mitpreis (LIMI) bzw. dem Ab-
                                                               schlusskurs (DEAL) belegt
                                                               werden.
                                                               „STLI“: Die Subfolge B1 muss
                                                               mit dem Limitpreis (LIMI) be-
                                                               legt werden.
                    B1   :16R: Blockanfang             M 1
                               Konstante               M 1 „:16R:PRIC“
                    B1   :90a: Preis                   M 1
                               Option A:               C       falls der Preis ein Prozentsatz
                                                               ist
                               Konstante               M 1 „:90A::“
                               Qualifier      c    4 M 1 „DEAL“ = Abschlusskurs (z.B.
                                                               bei Festpreisgeschäft)
                                                               „LIMI“ = Limitpreis
                               Konstante               M 1 „//PRCT/“
                               Preis          d ..15 M 1
                               Option B:               C       falls der Preis ein Betrag ist
                               Konstante               M 1 „:90B:“
                               Konstante               M 1 „:“
                               Qualifier      c    4 M 1 „DEAL“ = Abschlusskurs (z.B.
                                                               bei Festpreisgeschäft)
                                                               „LIMI“ = Limitpreis
                                                               „STOP“ = Stop-Preis
                               Konstante               M 1 „//ACTU/“
                               Währung        a    3 M 1 ISO 4217-Währungscode
                               Preis          d ..15 M 1
                    B1   :16S: Blockende               M 1
                               Konstante               M 1 „:16S:PRIC“
                    B1         Preis                   C 1 Stop-Preis
                                                               Folge B1 darf nur belegt wer-
                                                               den, wenn B:22F: (Indikator für
                                                               Art des Limits) = „STLI“
                    B1   :16R: Blockanfang             M 1
                               Konstante               M 1 „:16R:PRIC“
                    B1   :90a: Preis                   M 1 Stop-Preis
                               Option A:               C       falls der Preis ein Prozentsatz
                                                               ist
                               Konstante               M 1 „:90A::STOP//PRCT/“
                               Preis          d ..15 M 1
                               Option B:               C       falls der Preis ein Betrag ist
                               Konstante               M 1 „:90B::STOP//ACTU/“
                               Währung        a    3 M 1 ISO 4217
```

## [Seite 118](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=118)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           116            20.01.2014 Abschnitt:   MT 502

           Folge Sub- Tag Name                          For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                  mat ge tus zahl
                             Preis                       d ..15 M 1
                  B1 :16S: Blockende                              M 1
                             Konstante                            M 1 „:16S:PRIC“
             B         :22H: Indikator                            M 1 Indikator für Kauf/Verkauf
                             Konstante                            M 1 „:22H::BUSE//“
                             Indikator                   c    4 M 1 „BUYI“ = Kauf
                                                                          „SELL“ = Verkauf
             B              :22F: Indikator                       M 1 Art der Kursfeststellung
                                  Konstante                       M 1 „:22F::TRSE//“
                                  Indikator                       M 1 „AUCT“ = Handel zum Kassa-
                                                                          kurs (Präsenzbörse) bzw.
                                                                          nächste Auktion (XETRA)
                                                                          „CONT“ = Variabler Handel
                                                                          (Präsenzbörse) bzw. Continu-
                                                                          ous Trading (XETRA)
             B              :22F: Indikator                       M 1 Art des Limits (Zulässige
                                                                          Codes werden in den BPD mit-
                                                                          geteilt)
                                  Konstante                       M 1 „:22F::TOOR/“
                                  Sender-Code                     C 1 „ZEKR“ (nur bei MTLO und in-
                                                                          stitutsindividuellen Codes)
                                  Konstante                       M 1 „/“
                                  Indikator              c    4 M 1 „MAKT“ = billigst (bei Kauf)
                                                                          bzw. bestens (bei Verkauf)
                                                                          „LMTO“ = Limitierte Order
                                                                          „STOP“ = Stop Buy-Order (bei
                                                                          Kauf) bzw. Stop Loss-Order
                                                                          (bei Verkauf)
                                                                          „STLI“ = Stop-Limit
                                                                          „MTLO“ = Market-to-Limit-
                                                                          Order (Teil der Order wird aus-
                                                                          geführt und der Rest limitiert)
                                                                          (nur XETRA)
                                                                          oder ein institutsindividueller
                                                                          Code im Format a4, sofern
                                                                          sich dieser nicht mit den oben
                                                                          genannten Codes abbilden
                                                                          lässt
             B              :22F: Indikator                       O 1 Sonderbedingungen (Zulässige
                                                                          Codes werden in den BPD mit-
                                                                          geteilt)
                                  Konstante                       M 1 „:22F::TOOR/“
                                  Sender-Code                     C 1 „ZEKR“ (nur bei ICEB, XBST
                                                                          und institutsindividuellen
                                                                          Codes)
                                  Konstante                       M 1 „/“
```

## [Seite 119](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=119)

```text
Financial Transaction Services (FinTS)                                       Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                   4.1 FV               B
Kapitel:         S.W.I.F.T.-Formate                                          Stand:                Seite:
Abschnitt:       MT 502                                                               20.01.2014              117

             Folge Sub- Tag Name                          For- Län Sta- An- Inhalt/Bemerkungen
                   folge                                  mat ge tus zahl
                                                                                     1
                            Indikator                      c    4 M 1 „ALNO“ = All or None (Auftrag
                                                                            muss als Ganzes ausgeführt
                                                                            werden, keine Teilausführung,
                                                                            bei Nichtausführung am Ein-
                                                                            gangstag bleibt die Order be-
                                                                            stehen)
                                                                            „CARE“ = Carefully (interesse-
                                                                            wahrend)
                                                                            “ICEB” = Iceberg (stückweiser
                                                                            Kauf bzw. Verkauf) (nur
                                                                            XETRA)
                                                                            „XBST“ = XETRA Best-Order
                                                                            oder ein institutsindividueller
                                                                            Code im Format a4, sofern
                                                                            sich dieser nicht mit den oben
                                                                            genannten Codes abbilden
                                                                            lässt
                 B         :22F: Indikator                          O 1 Limitgültigkeit (Zulässige
                                                                            Codes werden in den BPD mit-
                                                                            geteilt)
                                  Konstante                         M 1 „:22F::TILI/“
                                  Sender-Code                       C 1 „ZEKR“ (nur bei institutsindivi-
                                                                            duellen Codes)
                                  Konstante                         M 1 „/“
                                  Indikator                c    4 M 1 „GTMO“ = Good for the month
                                                                            (gültig bis Ultimo)
                                                                            „GDAY“ = Good for the day
                                                                            (tagesgültig)
                                                                                     2
                                                                            „GTCA“ = Good until canceled
                                                                            (gültig bis Ausführung bzw.
                                                                            Stornierung)
                                                                            „GTHD“ = Good through date
                                                                            (gültig bis zum Ende des in
                                                                            Feld B:98A: angegebenen Ta-
                                                                            ges)
                                                                            „OPEN“ = Handel zum Eröff-
                                                                            nungskurs (Präsenzbörse)
                                                                            bzw. in Opening Auction
                                                                            (XETRA)
                                                                            „CLOS“ = Handel zum
                                                                            Schlusskurs (Präsenzbörse)
                                                                            bzw. Closing Auction (XETRA)
                                                                            „FIKI“ = Fill or Kill (sofortige
                                                                            Ausführung als Ganzes) (nur
                                                                            XETRA)
                                                                            „IOCA“ = Immediate or Cancel
                                                                            (sofortige Ausführung auch in
                                                                            Teilen)

             1
                 Dieser Code entspricht nicht der deutschen Market Practice und ist daher nur im Zusammenhang
                 mit ausländischen Börsenplätzen sinnvoll.
             2
                 In Deutschland sind Aufträge i.d.R. maximal gültig bis Jahresende (Präsenzbörse) bzw. 90 Kalen-
                 dertage (XETRA).
```

## [Seite 120](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=120)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           118            20.01.2014 Abschnitt:   MT 502

           Folge Sub- Tag Name                          For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                  mat ge tus zahl
                                                                          oder ein institutsindividueller
                                                                          Code im Format a4, sofern
                                                                          sich dieser nicht mit den oben
                                                                          genannten Codes abbilden
                                                                          lässt
             B              :22H: Indikator                       M 1
                                  Konstante                       M 1 „:22H::PAYM//APMT“
             B              :98A: Datum/Uhrzeit                   C 1 Verfallsdatum der Order
                                                                          Feld darf nur belegt werden,
                                                                          wenn auch B:22F:TILI belegt
                                                                          ist
                                                                          Feld muss belegt werden,
                                                                          wenn B:22F:TILI = „GTHD“
                                                                          Ansonsten kann das Feld be-
                                                                          legt werden, um den Kunden-
                                                                          wunsch eindeutig darzustellen.
                                  Konstante                       M 1 „:98A:“
                                  Konstante                       M 1 „:“
                                  Qualifier              c    4 M 1 „EXPI“
                                  Konstante                       M 1 „//“
                                  Datum                  n    8 M 1 JJJJMMTT
                    B2            Handelsparteien                 M 1
                    B2      :16R: Blockanfang                     M 1
                                  Konstante                       M 1 „:16R:“
                                  Code                   c ..16 M 1 „TRADPRTY“
                    B2      :95R: Partei                          M 1
                                  Konstante                       M 1 „:95R::INVE/DEBL/“
                                  BLZ                    x ..34 M 1 BLZ des kontoführenden Kre-
                                                                          ditinstituts
                    B2      :97A: Konto                           M 1 Depotkonto
                                  Konstante                       M 1 „:97A::SAFE//“
                                  Konto                  x ..35 M 1 BLZ gefolgt von „/“ und der
                                                                          Kontonummer
                    B2      :97A: Konto                           O 1 Konto für die Geldzahlung
                                  Konstante                       M 1 „:97A::CASH//“
                                  Konto                  x ..35 M 1 BLZ gefolgt von „/“ und der
                                                                          Kontonummer
                    B2      :70C: Freier Text                     C 1 Kontaktpartei (Angabe ver-
                                                                          pflichtend, falls in BPD gefor-
                                                                          dert)
                                  Konstante                       M 1 „:70C::PACO//“
                                  Freier Text            x ..35 M 1 Telefonnummer für Rückfragen
                    B2      :70C: Freier Text                     O 1 Depotdetails
                                  Konstante                       M 1 „:70C::SKDE//“
                                  Freier Text            x ..35 M 1 Depotschlüssel des zu verkau-
                                                                          fenden Wertpapiers (nur bei
                                                                          Verkäufen) Dieser ist z.B. bei
                                                                          gesperrten Depotpositionen
                                                                          notwendig.
                                                                          Wenn in der Depotanzeige im
                                                                          MT 535 ein Depotschlüssel
```

## [Seite 121](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=121)

```text
Financial Transaction Services (FinTS)                                       Version:             Kapitel:
Dokument:     Messages - Finanzdatenformate                                               4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                                             Stand:               Seite:
Abschnitt:    MT 502                                                                 20.01.2014              119

           Folge   Sub-   Tag   Name                     For- Län Sta-   An-  Inhalt/Bemerkungen
                  folge                                  mat   ge   tus  zahl
                                                                              mitgeliefert wird, sollte dieser
                                                                              bei einer Verkauforder einge-
                                                                              stellt werden.
                    B2   :70C: Freier Text                           O    1   Incentive-Merkmal
                                Konstante                            M    1   „:70C::INCE//“
                                Freier Text               x   ..35   M    1   z.B. AIF-Kennzeichen
                                                                              Feld darf nur bei Zeichnungen
                                                                              belegt werden
                    B2   :16S: Blockende                             M    1
                                Konstante                            M    1   „:16S:TRADPRTY“
             B           :36B: Stückzahl des Finan-                  M    1
                                zinstruments
                                Konstante                            M    1   „:36B::ORDR//“
                                Typ                                  M    1   „FAMT“ = Die Stückzahl wird
                                                                              als Nennbetrag ausgedrückt
                                                                              „UNIT“ = Die Stückzahl wird als
                                                                              Zahl (Zähler) ausgedrückt
                                Konstante                            M    1   „/“
                                Stückzahl                 d   ..15   M    1
             B           :36B: Stückzahl des Finan-                  C    1   Höchstzahl bei Stückelung
                                zinstruments                                  Feld darf nur bei Iceberg-Order
                                                                              (B:22F:TOOR = ICEB) belegt
                                                                              werden.
                                Konstante                            M    1   „:36B::MAXF//“
                                Typ                                  M    1   „FAMT“ = Die Stückzahl wird
                                                                              als Nennbetrag ausgedrückt
                                                                              „UNIT“ = Die Stückzahl wird als
                                                                              Zahl (Zähler) ausgedrückt
                                Konstante                            M    1   „/“
                                Stückzahl                 d   ..15   M    1
             B           :35B: Kennung des Finanz-                   M    1
                                instruments
                                Konstante                            M    1   „:35B:“
                                Konstante                            C    1   „ISIN“ (nur, wenn ISIN ange-
                                                                              geben wird)
                                Konstante                            C    1   „ „ (Leerzeichen; nur, wenn
                                                                              ISIN angegeben wird)
                                ISIN-Kennung              x   ..12   O    1
                                Konstante                            C    1   <CR><LF> (nur, wenn ISIN
                                                                              angegeben wird)
                                Freier Text               x   ..35   C    4   Wird keine ISIN angegeben, so
                                                                              ist in der ersten Zeile „/DE/“ ge-
                                                                              folgt von der deutschen Wert-
                                                                              papierkennnummer (WKN) an-
                                                                              zugeben.
                                                                              In den nicht belegten Zeilen
                                                                              kann die Wertpapierbezeich-
                                                                              nung angegeben werden.
                                                                              Bei der Ordereinreichung darf
                                                                              im Gegensatz zur Orderan-
                                                                              zeige keine Bezeichnung an-
                                                                              gegeben werden.
```

## [Seite 122](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=122)

```text
Kapitel:          Version:            Financial Transaction Services (FinTS)
             B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:            Stand:              Kapitel:     S.W.I.F.T.-Formate
           120             20.01.2014 Abschnitt:   MT 502

            Folge Sub- Tag Name                          For- Län Sta- An- Inhalt/Bemerkungen
                  folge                                  mat ge tus zahl
                                                                           Bei der Ordereinreichung darf
                                                                           im Gegensatz zur Orderan-
                                                                           zeige nur entweder ISIN oder
                                                                           WKN angegeben werden.
                                                                           Falls ISIN und WKN gemein-
                                                                           sam angegeben werden, ist die
                                                                           WKN in die erste Zeile und die
                                                                           Bezeichnung in die Zeilen 2-4
                                                                           einzustellen.
                                                                           Die Zeilen werden mit
                                                                           <CR><LF> getrennt.
              B              :16S: Blockende                       M 1
                                   Konstante                       M 1 „:16S:ORDRDET“
```

### ♦ Beispiel

```text
Einfaches Beispiel für Kauf eines Aktienpapiers:
 Folge Sub- Beispiel
       folge
   A         :16R:GENL
                  :20C::SEME//NONREF
                  :23G:NEWM
                  :22F::TRTR//TRAD
                  :16S:GENL
   B              :16R:ORDRDET
                  :94B::TRAD//EXCH/XFRA
                  :22H::BUSE//BUYI
                  :22F::TRSE//AUCT
                  :22F::TOOR//MAKT
                  :22H::PAYM//APMT
          B2      :16R:TRADPRTY
                  :95R::INVE/DEBL/10020030
                  :97A::SAFE//10020030/1234567
                  :70C::PACO//030/1234567
                  :16S:TRADPRTY
                  :36B::ORDR//UNIT/100,
                  :35B:ISIN DE0123456789
                  :16S:ORDRDET
                  -
```

## [Seite 123](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=123)

```text
Financial Transaction Services (FinTS)                     Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                 4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                           Stand:                Seite:
Abschnitt:    MT 502                                                20.01.2014              121
```

### ♦ Beispiel

```text
Beispiel für Verkauf eines Rentenpapiers mit Angabe von Stop-Limit und Sonder-
bedingungen:
    Folge Sub- Beispiel
          folge
      A         :16R:GENL
               :20C::SEME//NONREF
               :23G:NEWM
               :22F::TRTR//TRAD
               :16S:GENL
     B         :16R:ORDRDET
               :94B::TRAD//EXCH/XFRA
          B1   :16R:PRIC
               :90A::LIMI//PRCT/99,75
               :16S:PRIC
          B1   :16R:PRIC
               :90A::STOP//PRCT/97,25
               :16S:PRIC
               :22H::BUSE//SELL
               :22F::TRSE//CONT
               :22F::TOOR//STLI
               :22F::TOOR//CARE
               :22F::TILI//GTHD
               :22H::PAYM//APMT
               :98A::EXPI//19990331
          B2   :16R:TRADPRTY
               :95R::INVE/DEBL/10020030
               :97A::SAFE//10020030/1234567
               :97A::CASH//10020030/987654321
               :70C::PACO//030/1234567
               :70C::SKDE//9876543210
               :16S:TRADPRTY
               :36B::ORDR//FAMT/50000,
               :35B:/DE/987654
```

## [Seite 124](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=124)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           122            20.01.2014 Abschnitt:   MT 502

            Folge Sub- Beispiel
                  folge
                            :16S:ORDRDET
                            -
```

### ♦ Beispiel

```text
Beispiel für Zeichnung einer Neuemission:
 Folge Sub- Beispiel
       folge
   A         :16R:GENL
                 :20C::SEME//NONREF
                 :23G:NEWM
                 :22F::TRTR//SUBS
                 :16S:GENL
  B              :16R:ORDRDET
                 :94B::TRAD//OTCO
         B1      :16R:PRIC
                 :90B::LIMI//ACTU/EUR52,7
                 :16S:PRIC
                 :22H::BUSE//BUYI
                 :22F::TRSE//AUCT
                 :22F::TOOR//LMTO
                 :22H::PAYM//APMT
         B2      :16R:TRADPRTY
                 :95R::INVE/DEBL/10020030
                 :97A::SAFE//10020030/1234567
                 :70C::INCE//12345678901234567890
                 :16S:TRADPRTY
                 :36B::ORDR//UNIT/100,
                 :35B:ISIN DE9876543210
                 :16S:ORDRDET
                 -
```

## [Seite 125](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=125)

```text
Financial Transaction Services (FinTS)                              Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                          4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                   Stand:                Seite:
Abschnitt:     MT 502                                                        20.01.2014              123
```

### C.1.2 MT 502 (erweitert)

```text
Version: SRG 2002
„Order to Buy or Sell“; ; entspricht der Market Practice Deutschland auf Basis des
S.W.I.F.T. Standards Release Guide 2002.
```

### ♦ Übersicht

```text
(ohne konstante Felder)
    Folge Sub- Tag Sta- Inhalt
          folge       tus
      A                M Allgemeine Information
                :23G: M Funktion der Nachricht (Neue Nachricht bzw. Kopie)
                :22F: M Transaktionstyp (Order bzw. Zeichnung)
      B                M Einzelheiten über die Order
                :94B: M Börsenplatz, an dem die Order gehandelt werden soll
           B1          C Preis
                :90a: M Limit bzw. Abschlusspreis
           B1          C Preis
                :90a: M Stop-Preis
           B1          C Preis
                :90a: M Zweites Preislimit bzw. Trailingabstand
                :22H: M Indikator für Kauf/Verkauf
                :22F: M Art der Kursfeststellung
                :22F: M Art des Limits
                :22F: O Sonderbedingungen
                :22F: O Limitgültigkeit (Zeitlimit)
                :98A: C Verfallsdatum der Order
           B2          M Handelsparteien
                :95R: M Bankleitzahl des kontoführenden Kreditinstituts
                :97A: M Depotkonto für Wertpapiere
                :97A: O Verrechnungskonto (Konto für die Geldzahlung)
                :70C: O Telefonnummer für Rückfragen
                :70C: O Depotschlüssel (nur bei Verkäufen)
                :70C: O Incentive-Merkmal (nur bei Zeichnungen)
                :36B: M Stückzahl des georderten Wertpapiers
                :36B: C Höchstzahl bei Stückelung
                :35B: M Referenznummer des georderten Wertpapiers
```

## [Seite 126](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=126)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           124            20.01.2014 Abschnitt:   MT 502
```

### ♦ Belegungsrichtlinien

```text
Folge Sub- Tag Name                     For- Län Sta- An- Inhalt/Bemerkungen
      folge                             mat ge tus zahl
  A               Allgemeine Informa-             M 1
                  tion
  A         :16R: Blockanfang                     M 1
                  Konstante                       M 1 „:16R:GENL“
  A         :20C: Referenzbegriff des             M 1
                  Senders
                  Konstante                       M 1 „:20C::SEME//NONREF“
  A         :23G: Funktion der Nach-              M 1
                  richt
                  Konstante                       M 1 „:23G:NEWM“
                  Konstante                       C 1 „/COPY“ (nur in den Ge-
                                                          schäftsvorfällen „Orderanzeige“
                                                          und „Orderhistorie“)
  A         :22F: Indikator                       M 1 Transaktionstyp
                  Konstante                       M 1 „:22F::TRTR/“
                  Sender-Code                     C 1 „ZEKR“ (nur bei SUBS)
                  Konstante                       M 1 „/“
                  Transaktionstyp                 M 1 „TRAD“ = Wertpapierkauf/-ver-
                                                          kauf
                                                          „SUBS“ = Zeichnung Neuemis-
                                                          sion
  A         :16S: Blockende                       M 1
                  Konstante                       M 1 „:16S:GENL“
  B               Einzelheiten über die           M 1
                  Order
  B         :16R: Blockanfang                     M 1
                  Konstante                       M 1 „:16R:ORDRDET“
  B         :94B: Ort des Handels                 M 1 Börsenplatz
                  Konstante                       M 1 „:94B::TRAD/“
                  Sender-Code                     C 1 „ZEKR“ (nur bei FREE)
                  Konstante                       M 1 „/“
                  Ort                    c    4 M 1 „EXCH“ = Börse (bei börslich
                                                          gehandelten Wertpapieren)
                                                          “OTCO“ = außerbörslich (z.B.
                                                          bei Investmentfonds, Zeich-
                                                          nung oder Festpreisgeschäft)
                                                          „FREE“ = Börsenplatz soll vom
                                                          ausführenden Institut bestimmt
                                                          werden (im Heimatmarkt)
                  Konstante                       C 1 „/“ (nur, wenn Freier Text be-
                                                          legt)
                  Freier Text            x ..30 C 1 Bei EXCH: Kennungscode der
                                                          Börse (codiert als MIC) (ver-
                                                          pflichtend) (Zulässige Codes
                                                          werden in den BPD mitgeteilt)
                                                          Bei OTCO: Name des Systems
                                                          (optional)
                                                          Bei FREE wird das Feld nicht
                                                          belegt.
```

## [Seite 127](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=127)

```text
Financial Transaction Services (FinTS)                         Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                     4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                              Stand:                Seite:
Abschnitt:     MT 502                                                   20.01.2014              125

             Folge Sub- Tag Name             For- Län Sta- An- Inhalt/Bemerkungen
                   folge                     mat ge tus zahl
                    B1      Preis                      C 1 Der Status wird durch den
                                                               Qualifier in B:22F: (Indikator für
                                                               Art des Limits) festgelegt:
                                                               „MAKT“: Die Subfolge B1 darf
                                                               nicht belegt werden.
                                                               „LMTO“, „STOP“, „MTLO“: Die
                                                               Subfolge B1 muss mit dem Li-
                                                               mitpreis (LIMI) bzw. dem Ab-
                                                               schlusskurs (DEAL) belegt
                                                               werden.
                                                               „STLI“: Die Subfolge B1 muss
                                                               mit dem Limitpreis (LIMI) be-
                                                               legt werden.
                                                               „OCOO“, „TRST“: Die Subfolge
                                                               B1 kann mit einem Limitpreis
                                                               (LIMI) belegt werden.
                    B1   :16R: Blockanfang             M 1
                               Konstante               M 1 „:16R:PRIC“
                    B1   :90a: Preis                   M 1
                               Option A:               C       falls der Preis ein Prozentsatz
                                                               ist
                               Konstante               M 1 „:90A::“
                               Qualifier      c    4 M 1 „DEAL“ = Abschlusskurs (z.B.
                                                               bei Festpreisgeschäft)
                                                               „LIMI“ = Limitpreis
                               Konstante               M 1 „//PRCT/“
                               Preis          d ..15 M 1
                               Option B:               C       falls der Preis ein Betrag ist
                               Konstante               M 1 „:90B:“
                               Konstante               M 1 „:“
                               Qualifier      c    4 M 1 „DEAL“ = Abschlusskurs (z.B.
                                                               bei Festpreisgeschäft)
                                                               „LIMI“ = Limitpreis
                               Konstante               M 1 „//ACTU/“
                               Währung        a    3 M 1 ISO 4217-Währungscode
                               Preis          d ..15 M 1
                    B1   :16S: Blockende               M 1
                               Konstante               M 1 „:16S:PRIC“
                    B1         Preis                   C 1 Stop-Preis
                                                               Folge B1 darf nur belegt wer-
                                                               den, wenn B:22F: (Indikator für
                                                               Art des Limits) = „STLI“,
                                                               „OCOO“, „TRST“
                    B1   :16R: Blockanfang             M 1
                               Konstante               M 1 „:16R:PRIC“
                    B1   :90a: Preis                   M 1 Stop-Preis
                               Option A:               C       falls der Preis ein Prozentsatz
                                                               ist
                               Konstante               M 1 „:90A::STOP//PRCT/“
                               Preis          d ..15 M 1
                               Option B:               C       falls der Preis ein Betrag ist
```

## [Seite 128](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=128)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           126            20.01.2014 Abschnitt:   MT 502

           Folge Sub- Tag Name                          For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                  mat ge tus zahl
                           Konstante                              M 1 „:90B::STOP//ACTU/“
                           Währung                       a    3 M 1 ISO 4217
                           Preis                         d ..15 M 1
                  B1 :16S: Blockende                              M 1
                           Konstante                              M 1 „:16S:PRIC“
                  B1       Preis                                  C 1 Zweites Preislimit bzw. Trailin-
                                                                          gabstand
                                                                          Folge B1 darf nur belegt wer-
                                                                          den, wenn B:22F: (Indikator für
                                                                          Art des Limits) = „OCOO“,
                                                                          „TRST“
                    B1      :16R: Blockanfang                     M 1
                                  Konstante                       M 1 „:16R:PRIC“
                    B1      :90a: Preis                           M 1
                                  Option A:                       C       falls der Preis ein Prozentsatz
                                                                          ist
                                  Konstante                       M 1 „:90A::LIMI//PRCT/“
                                  Preis                  d ..15 M 1
                                  Option B:                       C       falls der Preis ein Betrag ist
                                  Konstante                       M 1 „:90B::LIMI//ACTU/“
                                  Währung                a    3 M 1 ISO 4217
                                  Preis                  d ..15 M 1
                    B1      :16S: Blockende                       M 1
                                  Konstante                       M 1 „:16S:PRIC“
             B              :22H: Indikator                       M 1 Indikator für Kauf/Verkauf
                                  Konstante                       M 1 „:22H::BUSE//“
                                  Indikator              c    4 M 1 „BUYI“ = Kauf
                                                                          „SELL“ = Verkauf
             B              :22F: Indikator                       M 1 Art der Kursfeststellung
                                  Konstante                       M 1 „:22F::TRSE//“
                                  Indikator                       M 1 „AUCT“ = Handel zum Kassa-
                                                                          kurs (Präsenzbörse) bzw.
                                                                          nächste Auktion (XETRA)
                                                                          „CONT“ = Variabler Handel
                                                                          (Präsenzbörse) bzw. Continu-
                                                                          ous Trading (XETRA)
                                                                          “DIHA” = Direkthandel
             B              :22F: Indikator                       M 1 Art des Limits (Zulässige
                                                                          Codes werden in den BPD mit-
                                                                          geteilt)
                                  Konstante                       M 1 „:22F::TOOR/“
                                  Sender-Code                     C 1 „ZEKR“ (nur bei MTLO,
                                                                          OCOO, TRST und institutsindi-
                                                                          viduellen Codes)
                                  Konstante                       M 1 „/“
                                  Indikator              c    4 M 1 „MAKT“ = billigst (bei Kauf)
                                                                          bzw. bestens (bei Verkauf)
                                                                          „LMTO“ = Limitierte Order
                                                                          „STOP“ = Stop Buy-Order (bei
                                                                          Kauf) bzw. Stop Loss-Order
```

## [Seite 129](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=129)

```text
Financial Transaction Services (FinTS)                                     Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                 4.1 FV               B
Kapitel:         S.W.I.F.T.-Formate                                        Stand:                Seite:
Abschnitt:       MT 502                                                             20.01.2014              127

             Folge Sub- Tag Name                        For- Län Sta- An- Inhalt/Bemerkungen
                   folge                                mat ge tus zahl
                                                                          (bei Verkauf)
                                                                          „STLI“ = Stop-Limit
                                                                          „MTLO“ = Market-to-Limit-
                                                                          Order (Teil der Order wird aus-
                                                                          geführt und der Rest limitiert)
                                                                          (nur XETRA)
                                                                          „OCOO“=
                                                                           One Cancels Other-Order
                                                                          „TRST“ = Trailing Stop-Order
                                                                          (siehe Belegungsrichtlinien für
                                                                          die verschiedenen Ausprägun-
                                                                          gen von OCOO und TRST)
                                                                          oder ein institutsindividueller
                                                                          Code im Format a4, sofern
                                                                          sich dieser nicht mit den oben
                                                                          genannten Codes abbilden
                                                                          lässt.
                 B         :22F: Indikator                        O 1 Sonderbedingungen (Zulässige
                                                                          Codes werden in den BPD mit-
                                                                          geteilt)
                                 Konstante                        M 1 „:22F::TOOR/“
                                 Sender-Code                      C 1 „ZEKR“ (nur bei ICEB, XBST
                                                                          und institutsindividuellen
                                                                          Codes)
                                 Konstante                        M 1 „/“
                                                                                   3
                                 Indikator               c    4 M 1 „ALNO“ = All or None (Auftrag
                                                                          muss als Ganzes ausgeführt
                                                                          werden, keine Teilausführung,
                                                                          bei Nichtausführung am Ein-
                                                                          gangstag bleibt die Order be-
                                                                          stehen)
                                                                          „CARE“ = Carefully (interesse-
                                                                          wahrend)
                                                                          “ICEB” = Iceberg (stückweiser
                                                                          Kauf bzw. Verkauf) (nur
                                                                          XETRA)
                                                                          „XBST“ = XETRA Best-Order
                                                                          oder ein institutsindividueller
                                                                          Code im Format a4, sofern
                                                                          sich dieser nicht mit den oben
                                                                          genannten Codes abbilden
                                                                          lässt
                 B         :22F: Indikator                        O 1 Limitgültigkeit (Zulässige
                                                                          Codes werden in den BPD mit-
                                                                          geteilt)
                                 Konstante                        M 1 „:22F::TILI/“
                                 Sender-Code                      C 1 „ZEKR“ (nur bei institutsindivi-
                                                                          duellen Codes)
                                 Konstante                        M 1 „/“

             3
                 Dieser Code entspricht nicht der deutschen Market Practice und ist daher nur im Zusammenhang
                 mit ausländischen Börsenplätzen sinnvoll.
```

## [Seite 130](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=130)

```text
Kapitel:           Version:            Financial Transaction Services (FinTS)
               B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:             Stand:              Kapitel:     S.W.I.F.T.-Formate
           128              20.01.2014 Abschnitt:   MT 502

           Folge Sub- Tag Name                            For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                    mat ge tus zahl
                          Indikator                        c    4 M 1 „GTMO“ = Good for the month
                                                                            (gültig bis Ultimo)
                                                                            „GDAY“ = Good for the day
                                                                            (tagesgültig)
                                                                                     4
                                                                            „GTCA“ = Good until canceled
                                                                            (gültig bis Ausführung bzw.
                                                                            Stornierung)
                                                                            „GTHD“ = Good through date
                                                                            (gültig bis zum Ende des in
                                                                            Feld B:98A: angegebenen Ta-
                                                                            ges)
                                                                            „OPEN“ = Handel zum Eröff-
                                                                            nungskurs (Präsenzbörse)
                                                                            bzw. in Opening Auction
                                                                            (XETRA)
                                                                            „CLOS“ = Handel zum
                                                                            Schlusskurs (Präsenzbörse)
                                                                            bzw. Closing Auction (XETRA)
                                                                            „FIKI“ = Fill or Kill (sofortige
                                                                            Ausführung als Ganzes) (nur
                                                                            XETRA)
                                                                            „IOCA“ = Immediate or Cancel
                                                                            (sofortige Ausführung auch in
                                                                            Teilen)
                                                                            oder ein institutsindividueller
                                                                            Code im Format a4, sofern
                                                                            sich dieser nicht mit den oben
                                                                            genannten Codes abbilden
                                                                            lässt
               B              :22H: Indikator                       M 1
                                    Konstante                       M 1 „:22H::PAYM//APMT“
               B              :98A: Datum/Uhrzeit                   C 1 Verfallsdatum der Order
                                                                            Feld darf nur belegt werden,
                                                                            wenn auch B:22F:TILI belegt
                                                                            ist
                                                                            Feld muss belegt werden,
                                                                            wenn B:22F:TILI = „GTHD“
                                                                            Ansonsten kann das Feld be-
                                                                            legt werden, um den Kunden-
                                                                            wunsch eindeutig darzustellen.
                                    Konstante                       M 1 „:98A:“
                                    Konstante                       M 1 „:“
                                    Qualifier              c    4 M 1 „EXPI“
                                    Konstante                       M 1 „//“
                                    Datum                  n    8 M 1 JJJJMMTT
                      B2            Handelsparteien                 M 1
                      B2      :16R: Blockanfang                     M 1
                                    Konstante                       M 1 „:16R:“

           4
                 In Deutschland sind Aufträge i.d.R. maximal gültig bis Jahresende (Präsenzbörse) bzw. 90 Kalen-
                 dertage (XETRA).
```

## [Seite 131](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=131)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:     MT 502                                                          20.01.2014              129

             Folge Sub- Tag Name                    For- Län Sta- An- Inhalt/Bemerkungen
                   folge                            mat ge tus zahl
                             Code                    c ..16 M 1 „TRADPRTY“
                    B2 :95R: Partei                           M 1
                             Konstante                        M 1 „:95R::INVE/DEBL/“
                             BLZ                     x ..34 M 1 BLZ des kontoführenden Kre-
                                                                      ditinstituts
                    B2   :97A: Konto                          M 1 Depotkonto
                               Konstante                      M 1 „:97A::SAFE//“
                               Konto                 x ..35 M 1 BLZ gefolgt von „/“ und der
                                                                      Kontonummer
                    B2   :97A: Konto                          O 1 Konto für die Geldzahlung
                               Konstante                      M 1 „:97A::CASH//“
                               Konto                 x ..35 M 1 BLZ gefolgt von „/“ und der
                                                                      Kontonummer
                    B2   :70C: Freier Text                    C 1 Kontaktpartei (Angabe ver-
                                                                      pflichtend, falls in BPD gefor-
                                                                      dert)
                               Konstante                      M 1 „:70C::PACO//“
                               Freier Text           x ..35 M 1 Telefonnummer für Rückfragen
                    B2   :70C: Freier Text                    O 1 Depotdetails
                               Konstante                      M 1 „:70C::SKDE//“
                               Freier Text           x ..35 M 1 Depotschlüssel des zu verkau-
                                                                      fenden Wertpapiers (nur bei
                                                                      Verkäufen) Dieser ist z.B. bei
                                                                      gesperrten Depotpositionen
                                                                      notwendig.
                                                                      Wenn in der Depotanzeige im
                                                                      MT 535 ein Depotschlüssel
                                                                      mitgeliefert wird, sollte dieser
                                                                      bei einer Verkauforder einge-
                                                                      stellt werden.
                    B2   :70C: Freier Text                    O 1 Incentive-Merkmal
                               Konstante                      M 1 „:70C::INCE//“
                               Freier Text           x ..35 M 1 z.B. AIF-Kennzeichen
                                                                      Feld darf nur bei Zeichnungen
                                                                      belegt werden
                    B2   :16S: Blockende                      M 1
                               Konstante                      M 1 „:16S:TRADPRTY“
              B          :36B: Stückzahl des Finan-           M 1
                               zinstruments
                               Konstante                      M 1 „:36B::ORDR//“
                               Typ                            M 1 „FAMT“ = Die Stückzahl wird
                                                                      als Nennbetrag ausgedrückt
                                                                      „UNIT“ = Die Stückzahl wird als
                                                                      Zahl (Zähler) ausgedrückt
                               Konstante                      M 1 „/“
                               Stückzahl             d ..15 M 1
              B          :36B: Stückzahl des Finan-           C 1
                               zinstruments
                               Konstante                      M 1 „:36B:“
                               Konstante                      M 1 „:“
```

## [Seite 132](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=132)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           130            20.01.2014 Abschnitt:   MT 502

           Folge Sub- Tag Name                        For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                mat ge tus zahl
                          Qualifier                    c    4 M 1 „MAXF“: Höchstzahl bei Stü-
                                                                        ckelung darf nur bei Iceberg-
                                                                        Order (B:22F:TOOR = ICEB)
                                                                        belegt werden.
                                                                        „ORDU“: Ursprungsmenge der
                                                                        Order
                                  Konstante                     M 1 „//“
                                  Typ                           M 1 „FAMT“ = Die Stückzahl wird
                                                                        als Nennbetrag ausgedrückt
                                                                        „UNIT“ = Die Stückzahl wird als
                                                                        Zahl (Zähler) ausgedrückt
                                  Konstante                     M 1 „/“
                                  Stückzahl            d ..15 M 1
             B              :35B: Kennung des Finanz-           M 1
                                  instruments
                                  Konstante                     M 1 „:35B:“
                                  Konstante                     C 1 „ISIN“ (nur, wenn ISIN ange-
                                                                        geben wird)
                                  Konstante                     C 1 „ „ (Leerzeichen; nur, wenn
                                                                        ISIN angegeben wird)
                                  ISIN-Kennung         x ..12 O 1
                                  Konstante                     C 1 <CR><LF> (nur, wenn ISIN
                                                                        angegeben wird)
                                  Freier Text          x ..35 C 4 Wird keine ISIN angegeben, so
                                                                        ist in der ersten Zeile „/DE/“ ge-
                                                                        folgt von der deutschen Wert-
                                                                        papierkennnummer (WKN) an-
                                                                        zugeben.
                                                                        In den nicht belegten Zeilen
                                                                        kann die Wertpapierbezeich-
                                                                        nung angegeben werden.
                                                                        Bei der Ordereinreichung darf
                                                                        im Gegensatz zur Orderan-
                                                                        zeige keine Bezeichnung an-
                                                                        gegeben werden.
                                                                        Bei der Ordereinreichung darf
                                                                        im Gegensatz zur Orderan-
                                                                        zeige nur entweder ISIN oder
                                                                        WKN angegeben werden.
                                                                        Falls ISIN und WKN gemein-
                                                                        sam angegeben werden, ist die
                                                                        WKN in die erste Zeile und die
                                                                        Bezeichnung in die Zeilen 2-4
                                                                        einzustellen.
                                                                        Die Zeilen werden mit
                                                                        <CR><LF> getrennt.
             B              :16S: Blockende                     M 1
                                  Konstante                     M 1 „:16S:ORDRDET“
```

## [Seite 133](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=133)

```text
Financial Transaction Services (FinTS)                              Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                          4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                   Stand:                Seite:
Abschnitt:     MT 502                                                        20.01.2014              131
```

### ♦ Belegung der Preise in Subfolge B1 für OCOO und TRST

```text
▪     Ordertyp „One-Cancels-Other”
    Folge B :22F: (Art des Limits): „:22F::TOOR/ZEKR/OCOO”

      •     OCO mit Limit Verkauf und Stop-Loss-Market
    Subfolge B1 :90A: bzw. :90B: (Limit)
     Position 1               Position 2                      Position 3

     leer                     Stop-Loss (Aktivierungsli-      Limit als Prozentsatz o-
                              mit) als Prozentsatz oder       der Betrag (Limitorder)
                              Betrag (Stop-Loss-Order)

      •     OCO mit Limit Verkauf und Stop-Loss-Limit
    Subfolge B1 :90A: bzw. :90B: (Limit)
     Position 1               Position 2                      Position 3

     Limit als Prozentsatz    Stop-Loss (Aktivierungsli-      Limit als Prozentsatz o-
     oder Betrag (Stop-       mit) als Prozentsatz oder       der Betrag (Limitorder)
     Limit-Order)             Betrag (Stop-Limit-Order)

      •     OCO mit Limit Kauf und Stop-Buy-Market
    Subfolge B1 :90A: bzw. :90B: (Limit)
     Position 1               Position 2                      Position 3

     leer                     Stop-Buy (Aktivierungslimit)    Limit als Prozentsatz o-
                              als Prozentsatz oder Betrag     der Betrag (Limitorder)
                              (Stop-Buy-Order)

      •     OCO mit Limit Kauf und Stop-Buy-Limit
    Subfolge B1 :90A: bzw. :90B: (Limit)
     Position 1               Position 2                      Position 3

     Limit als Prozentsatz    Stop-Buy (Aktivierungslimit)    Limit als Prozentsatz o-
     oder Betrag (Stop-       als Prozentsatz oder Betrag     der Betrag (Limitorder)
     Limit-Order)             (Stop-Limit-Order)
```

## [Seite 134](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=134)

```text
Kapitel:             Version:            Financial Transaction Services (FinTS)
                B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:              Kapitel:     S.W.I.F.T.-Formate
               132            20.01.2014 Abschnitt:   MT 502

           ▪     Ordertyp „Trailing-Stop”
               Folge B :22F: (Art des Limits): „:22F::TOOR/ZEKR/TRST“

                 •     Trailing Stop bei einer Stop-Market-Order
               Subfolge B1 :90A: bzw. :90B: (Limit)
                Position 1                      Position 2                     Position 3

                leer                            Stop-Limit (Aktivierungsli-    Trailingabstand als Pro-
                                                mit) als Prozentsatz oder      zentsatz oder Betrag
                                                Betrag

                 •     Trailing Stop bei einer Stop-Limit-Order
               Subfolge B1 :90A: bzw. :90B: (Limit)
                Position 1                      Position 2                     Position 3

                Limitaufschlag/-                Stop-Limit (Aktivierungsli-    Trailingabstand als Pro-
                abschlag als Prozent-           mit) als Prozentsatz oder      zentsatz oder Betrag
                satz oder Betrag                Betrag
```

### ♦ Beispiel

```text
Einfaches Beispiel für Kauf eines Aktienpapiers:
    Folge Sub- Beispiel
          folge
      A         :16R:GENL
                     :20C::SEME//NONREF
                     :23G:NEWM
                     :22F::TRTR//TRAD
                     :16S:GENL
      B              :16R:ORDRDET
                     :94B::TRAD//EXCH/XFRA
                     :22H::BUSE//BUYI
                     :22F::TRSE//AUCT
                     :22F::TOOR//MAKT
                     :22H::PAYM//APMT
             B2      :16R:TRADPRTY
```

## [Seite 135](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=135)

```text
Financial Transaction Services (FinTS)                     Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                 4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                          Stand:                Seite:
Abschnitt:     MT 502                                               20.01.2014              133

             Folge Sub- Beispiel
                   folge
                         :95R::INVE/DEBL/10020030
                         :97A::SAFE//10020030/1234567
                         :70C::PACO//030/1234567
                         :16S:TRADPRTY
                         :36B::ORDR//UNIT/100,
                         :35B:ISIN DE0123456789
                         :16S:ORDRDET
                         -
```

### ♦ Beispiel

```text
Beispiel für Verkauf eines Rentenpapiers mit Angabe von Stop-Limit und Sonder-
bedingungen:
    Folge Sub- Beispiel
          folge
      A         :16R:GENL
                :20C::SEME//NONREF
                :23G:NEWM
                :22F::TRTR//TRAD
                :16S:GENL
     B          :16R:ORDRDET
                :94B::TRAD//EXCH/XFRA
           B1   :16R:PRIC
                :90A::LIMI//PRCT/99,75
                :16S:PRIC
           B1   :16R:PRIC
                :90A::STOP//PRCT/97,25
                :16S:PRIC
                :22H::BUSE//SELL
                :22F::TRSE//CONT
                :22F::TOOR//STLI
                :22F::TOOR//CARE
                :22F::TILI//GTHD
                :22H::PAYM//APMT
```

## [Seite 136](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=136)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           134            20.01.2014 Abschnitt:   MT 502

            Folge Sub- Beispiel
                  folge
                            :98A::EXPI//19990331
                    B2      :16R:TRADPRTY
                            :95R::INVE/DEBL/10020030
                            :97A::SAFE//10020030/1234567
                            :97A::CASH//10020030/987654321
                            :70C::PACO//030/1234567
                            :70C::SKDE//9876543210
                            :16S:TRADPRTY
                            :36B::ORDR//FAMT/50000,
                            :35B:/DE/987654
                            :16S:ORDRDET
                            -
```

### ♦ Beispiel

```text
Beispiel für Zeichnung einer Neuemission:
 Folge Sub- Beispiel
       folge
   A         :16R:GENL
                 :20C::SEME//NONREF
                 :23G:NEWM
                 :22F::TRTR//SUBS
                 :16S:GENL
  B              :16R:ORDRDET
                 :94B::TRAD//OTCO
         B1      :16R:PRIC
                 :90B::LIMI//ACTU/EUR52,7
                 :16S:PRIC
                 :22H::BUSE//BUYI
                 :22F::TRSE//AUCT
                 :22F::TOOR//LMTO
                 :22H::PAYM//APMT
         B2      :16R:TRADPRTY
                 :95R::INVE/DEBL/10020030
```

## [Seite 137](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=137)

```text
Financial Transaction Services (FinTS)            Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                        4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                 Stand:                Seite:
Abschnitt:     MT 502                                      20.01.2014              135

             Folge Sub- Beispiel
                   folge
                         :97A::SAFE//10020030/1234567
                         :70C::INCE//12345678901234567890
                         :16S:TRADPRTY
                         :36B::ORDR//UNIT/100,
                         :35B:ISIN DE9876543210
                         :16S:ORDRDET
                         -
```

## [Seite 138](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=138)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           136            20.01.2014 Abschnitt:   MT 513
```

### C.2 MT 513

```text
Version: SRG 1998
„Client Advice of Execution“; basiert auf S.W.I.F.T. Standards Release Guide 1998
```

### ♦ Übersicht

```text
(ohne konstante Felder)
 Folge Sub- Tag Sta- Inhalt
       folge       tus
   A                M Allgemeine Information
             :98C: O Datum/Uhrzeit zu dem die Nachricht erstellt wurde
   B                O Teilerfüllung und/oder Einzelheiten über Recap
        B1          O Einzelheiten über Teilerfüllung
             :36B: M Stückzahl des Wertpapiers, bei dem ein Teilkauf oder Teilverkauf
                       bestätigt wird
             :90a: M Abschlusskurs/Handelspreis des Teilgeschäfts (angegeben als Be-
                       trag oder Prozentsatz)
             :22F: O Art des Preises, die im Abschlusskurs bezeichnet wird
             :98C: O Datum/Uhrzeit des Handels
             :94B: O Börsenplatz, an dem der Teilhandel ausgeführt werden soll bzw.
                       ausgeführt wurde
             :36B: M Gesamte georderte Stückzahl
             :36B: M Stückzahl, die bereits vorher ausgeführt wurde
             :36B: M Stückzahl, die als Auftrag übrig bleibt
  C                 M Einzelheiten über die Order
             :98a: M Datum/Uhrzeit des Handels
             :90a: M Abschlusskurs/Handelspreis (angegeben als Betrag oder Prozent-
                       satz)
             :99A: O Anzahl der aufgelaufenen Tage, die für die Berechnung des Betra-
                       ges der aufgelaufenen Zinsen benutzt wird
             :94B: O Börsenplatz, an dem die Order gehandelt wurde
             :22H: M Kauf/Verkauf
             :22F: O Art des Preises
             :22F: O Bedingungen der Handelstransaktion
        C1          M Parteien bei der Bestätigung
             :95R: M Bankleitzahl des ausführenden Instituts
             :97A: O Depotkonto des Kunden
             :97A: O Geld-/Verrechnungskonto des Kunden
             :70E: O Zusätzliche Informationen über die Ausführung
             :36B: M Stückzahl des Wertpapiers
             :35B: M Referenznummer (ISIN bzw. WKN) und Gattungsbezeichnung des
                       Wertpapiers
        C2          O Attribute für das Finanzinstrument
             :22F: O Methode der Zinsberechnung
             :22F: O Art der Wertpapiere
             :22F: O Häufigkeit der Zahlung
             :22F: O Vorzüge bei den Erträgen
             :22F: O Status der Zahlung
             :22F: O Beschränkungen
```

## [Seite 139](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=139)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                    Stand:                Seite:
Abschnitt:     MT 513                                                         20.01.2014              137

             Folge Sub- Tag Sta- Inhalt
                   folge       tus
                         :11A: O Währung des Nennwertes (Währung, in der die Stückzahl des
                                   Wertpapiers als Nennbetrag in C1, Feld :36B: angegeben wird)
                         :98A: O Termine:
                                   • Nächster Kupontermin
                                   • Verfallsdatum
                                   • Reset-Datum für eine Floating Rate Note
                                   • Fälligkeitstermin
                                   • Ausgabedatum (Emissionsdatum des Wertpapiers)
                                   • Kündigungstermin
                                   • Umtauschdatum
                                   • Put-Datum
                                   • Termin, von dem ab ein festverzinsliches Papier Zinsen trägt)
                         :92A: O Faktoren und Zinssätze bei verzinslichen Wertpapieren
                         :13B: O • Kuponnummer
                                   • Pool-Nummer
                                   • Anteil-Nummer
                                   • Versions-Nummer des Options-Kontraktes oder der Tranche
                         :70E: O Zusätzliche Informationen zum Wertpapier (z.B. Depotart, Verwah-
                                   rungsart, Depotschlüssel)
                         :13B: O Stückenummer des Wertpapiers
```

### ♦ Belegungsrichtlinien

```text
Folge Sub- Tag Name                     For- Län Sta- An- Inhalt/Bemerkungen
      folge                             mat ge tus zahl
  A               Allgemeine Informa-             M 1
                  tion
  A         :16R: Blockanfang                     M 1
                  Konstante                       M 1 „:16R:GENL“
  A         :20C: Referenz des Sen-               M 1
                  ders
                  Konstante                       M 1 „:20C::SEME//NONREF“
  A         :23G: Funktion der Nach-              M 1
                  richt
                  Konstante                       M 1 „:23G:NEWM“
  A         :98C: Erstellungsdatum/-              O 1
                  uhrzeit
                  Konstante                       M 1 „:98C::PREP//“
                  Datum                  n    8 M 1 JJJJMMTT
                  Uhrzeit                n    6 M 1 hhmmss
  A         :22F: Indikator: Transakti-           M 1
                  onstyp eines Handels
                  Konstante                       M 1 „:22F::TRTR//TRAD“
       A1         Verknüpfungen                   O 1
       A1 :16R: Blockanfang                       M 1
                  Konstante                       M 1 „:16R:LINK“
       A1 :20C: Referenz des Sen-                 M 1
                  ders
                  Konstante                       M 1 „:20C::RELA//“
```

## [Seite 140](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=140)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           138            20.01.2014 Abschnitt:   MT 513

           Folge Sub- Tag Name                      For- Län Sta- An- Inhalt/Bemerkungen
                 folge                              mat ge tus zahl
                             Konstante               x ..16 M 1 „0000000000000000“
                  A1 :16S: Blockende                          M 1
                             Konstante                        M 1 „:16S:LINK“
                       :16S: Blockende                        M 1
                             Konstante                        M 1 „:16S:GENL“
             B               Teilerfüllung und/oder           O 1 nur bei Teilausführung zu be-
                             Einzelheiten über                        legen
                             Recap                                    Ist eine Order bereits teil-
                                                                      ausgeführt und kommt es zur
                                                                      Ausführung der restlichen Or-
                                                                      der, so ist dieser Rest wie eine
                                                                      Teilausführung zu behandeln;
                                                                      d.h. bei der Restausführung
                                                                      sind im B-Teil immer alle bis-
                                                                      herigen Teilausführungen und
                                                                      im C-Teil die Einzelheiten zur
                                                                      Gesamtorder aufzuführen.
             B         :16R: Blockanfang                      M 1
                             Konstante                        M 1 „:16R:RCAP“
                  B1         Einzelheiten über                O 1..n
                             Teilerfüllung
                  B1 :16R: Blockanfang                        M 1
                             Konstante                        M 1 „:16R:PAFILL“
                  B1 :36B: Stückzahl des Finan-               M 1
                             zinstruments bei
                             Teilerfüllung
                             Konstante                        M 1 „:36B::PAFI//“
                             Typ                              M 1 „FAMT“ = Die Stückzahl wird
                                                                      als Nennbetrag ausgedrückt
                                                                      „UNIT“ = Die Stückzahl wird als
                                                                      Zahl (Zähler) ausgedrückt
                             Konstante                        M 1 „/“
                             Stückzahl               d ..15 M 1
                  B1 :90a: Abschluss-                         M 1
                             kurs/Handelspreis
                             des Teilgeschäfts
                             Option A:                                falls der Preis ein Prozentsatz
                                                                      ist
                             Konstante                        M 1 „:90A::DEAL//PRCT/“
                             Preis                   d ..15 M 1 Die Anzahl der Nachkomma-
                                                                      stellen wird nicht gegen die
                                                                      Währung geprüft.
                             Option B:                                falls der Preis ein Betrag ist
                             Konstante                        M 1 „:90B::DEAL//ACTU/“
                             Währung                 a    3 M 1 ISO 4217-Währungscode
                             Preis                   d ..15 M 1 Die Anzahl der Nachkomma-
                                                                      stellen wird nicht gegen die
                                                                      Währung geprüft.
                  B1 :22F: Indikator: Art des                 O 1
                             Preises
                             Konstante                        M 1 „:22F::PRIC//“
```

## [Seite 141](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=141)

```text
Financial Transaction Services (FinTS)                                   Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                               4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                        Stand:                Seite:
Abschnitt:     MT 513                                                             20.01.2014              139

             Folge Sub- Tag Name                      For- Län Sta- An- Inhalt/Bemerkungen
                   folge                              mat ge tus zahl
                            Indikator                           M 1 „AVER“ = Preis in B1:90a: ist
                                                                        ein durchschnittlicher Ausfüh-
                                                                        rungspreis bei Teilausführung
                                                                        „NET1“ = Preis in B1:90a: ist
                                                                        ein Nettopreis, d.h. ohne Ge-
                                                                        bühren, Spesen, Steuern
                    B1   :98C: Datum/Uhrzeit des                O 1
                               Handels
                               Konstante                        M    1 „:98C::TRAD//“
                               Datum                   n    8   M    1 JJJJMMTT
                               Uhrzeit                 n    6   M    1 hhmmss
                    B1   :94B: Ort des Handels                  O    1 Börsenplatz
                               Konstante                        M    1 „:94B::TRAD//“
                               Ort                              M    1 „EXCH“ = Der Handelsort ist
                                                                       eine Börse (bei börslich ge-
                                                                       handelten Wertpapieren)
                                                                       “OTCO“ = Der Handelsort ist
                                                                       außerbörslich (Over the Coun-
                                                                       ter) (z.B. bei Investmentfonds)
                               Konstante                        M    1 „/“
                               Freier Text             x   ..30 M    1 Bei EXCH, muss der Freie
                                                                       Text den Kennungscode einer
                                                                       Börse bezeichnen (MIC).
                                                                       Bei OTCO Name des Systems
                                                                       (wenn bekannt) bzw.
                                                                       „AUSSERBOERSLICH“ (wenn
                                                                       Name nicht bekannt oder
                                                                       Festpreisgeschäft) oder
                                                                       „SUBSCRIPTION“ (bei Zeich-
                                                                       nung)
                    B1   :16S: Blockende                        M    1
                               Konstante                        M    1 „:16S:PAFILL“
              B          :36B: Stückzahl des Finan-             M    1 Gesamte georderte Stückzahl
                               zinstrumentes
                               Konstante                        M    1 „:36B::ORDR//“
                               Typ                              M    1 „FAMT“ = Die Stückzahl wird
                                                                       als Nennbetrag ausgedrückt
                                                                       „UNIT“ = Die Stückzahl wird als
                                                                       Zahl (Zähler) ausgedrückt
                               Konstante                        M    1 „/“
                               Stückzahl               d   ..15 M    1
              B          :36B: Stückzahl des Finan-             M    1 Stückzahl, die bereits vorher
                               zinstrumentes                           ausgeführt wurde
                               Konstante                        M    1 „:36B::PREX//“
                               Typ                              M    1 „FAMT“ = Die Stückzahl wird
                                                                       als Nennbetrag ausgedrückt
                                                                       „UNIT“ = Die Stückzahl wird als
                                                                       Zahl (Zähler) ausgedrückt
                               Konstante                        M    1 „/“
                               Stückzahl               d   ..15 M    1
              B          :36B: Stückzahl des Finan-             M    1 Stückzahl, die als Auftrag übrig
                               zinstrumentes                           bleibt
```

## [Seite 142](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=142)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           140            20.01.2014 Abschnitt:   MT 513

           Folge Sub- Tag Name                          For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                  mat ge tus zahl
                          Konstante                               M 1 „:36B::REMA//“
                          Typ                                     M 1 „FAMT“ = Die Stückzahl wird
                                                                          als Nennbetrag ausgedrückt
                                                                          „UNIT“ = Die Stückzahl wird als
                                                                          Zahl (Zähler) ausgedrückt
                                  Konstante                       M 1 „/“
                                  Stückzahl              d ..15 M 1
             B              :16S: Blockende                       M 1
                                  Konstante                       M 1 „:16S:RCAP“
             C                    Einzelheiten über die           M 1
                                  Order
             C              :16R: Blockanfang                     M 1
                                  Konstante                       M 1 „:16R:ORDRDET“
             C              :98a: Datum/Uhrzeit                   M 1 Datum/Uhrzeit des Handels
                                  Option A:                               falls Teilausführungen inner-
                                                                          halb eines Tages vorliegen
                                  Konstante                       M 1 „:98A::TRAD//“
                                  Datum                  n    8 M 1 JJJJMMTT
                                  Option B:                               falls Teilausführungen an meh-
                                                                          reren Tagen vorliegen
                                  Konstante                       M 1 „:98B::TRAD//VARI“
                                  Option C:                               falls keine Teilausführung vor-
                                                                          liegt
                                  Konstante                       M 1 „:98C::TRAD//“
                                  Datum                  n    8 M 1 JJJJMMTT
                                  Uhrzeit                n    6 M 1 hhmmss
             C              :90a: Abschluss-                      M 1 falls Teilausführungen vorlie-
                                  kurs/Handelspreis                       gen, kann hier entweder ein
                                                                          Durchschnittspreis oder der
                                                                          Wert ‘0,’ angegeben werden.
                                  Option A:                               falls der Preis ein Prozentsatz
                                                                          ist
                                  Konstante                       M 1 „:90A::DEAL//PRCT/“
                                  Preis                  d ..15 M 1 Die Anzahl der Nachkomma-
                                                                          stellen wird nicht gegen die
                                                                          Währung geprüft.
                                  Option B:                               falls der Preis ein Betrag ist
                                  Konstante                       M 1 „:90B::DEAL//ACTU/“
                                  Währung                a    3 M 1 ISO 4217-Währungscode
                                  Preis                  d ..15 M 1 Die Anzahl der Nachkomma-
                                                                          stellen wird nicht gegen die
                                                                          Währung geprüft.
             C              :99A: Anzahl der aufgelau-            O 1
                                  fenen Tage
                                  Konstante                       M 1 „:99A::DAAC//“
                                  Vorzeichen             a    1 C 1 „N“ (nur wenn Anzahl der Tage
                                                                          negativ)
                                  Nummer                 n    3 M 1 ggf. mit führenden Nullen auf-
                                                                          füllen
             C              :94B: Ort des Handels                 O 1 Börsenplatz
```

## [Seite 143](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=143)

```text
Financial Transaction Services (FinTS)                                 Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                             4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                      Stand:                Seite:
Abschnitt:     MT 513                                                           20.01.2014              141

             Folge Sub- Tag Name                      For- Län Sta- An- Inhalt/Bemerkungen
                   folge                              mat ge tus zahl
                                                                        (falls Teilausführungen an ver-
                                                                        schiedenen Börsenplätzen
                                                                        stattgefunden haben, wird das
                                                                        Feld nicht belegt)
                               Konstante                        M 1 „:94B::TRAD//“
                               Ort                              M 1 „EXCH“ = Der Handelsort ist
                                                                        eine Börse (bei börslich ge-
                                                                        handelten Wertpapieren)
                                                                        “OTCO“ = Der Handelsort ist
                                                                        außerbörslich (Over the Coun-
                                                                        ter) (z.B. bei Investmentfonds)
                               Konstante                        M 1 „/“
                               Freier Text             x ..30 M 1 Bei EXCH, muss der Freie
                                                                        Text den Kennungscode einer
                                                                        Börse bezeichnen (MIC).
                                                                        Bei OTCO Name des Systems
                                                                        (wenn bekannt) bzw.
                                                                        „AUSSERBOERSLICH“ (wenn
                                                                        Name nicht bekannt oder
                                                                        Festpreisgeschäft) oder „SUB-
                                                                        SCRIPTION“ (bei Zeichnung)
              C          :22H: Indikator:                       M 1
                               Kauf/Verkauf
                               Konstante                        M    1 „:22H::BUSE//“
                               Indikator                        M    1 „BUYI“ = Kauf
                                                                       „SELL“ = Verkauf
              C          :22F: Indikator: Art des               O    1
                               Preises
                               Konstante                        M    1 „:22F::PRIC//“
                               Indikator                        M    1 „AVER“ = Preis in C:90a: ist ein
                                                                       durchschnittlicher Ausfüh-
                                                                       rungspreis bei Teilausführung
                                                                       „NET1“ = Preis in C:90a: ist ein
                                                                       Nettopreis, d.h. ohne Gebüh-
                                                                       ren, Spesen, Steuern
              C          :22F: Indikator: Bedingun-             O    1
                               gen der Handels-
                               transaktion
                               Konstante                        M    1 „:22F::TTCO//“
                               Indikator                        M    1 „CBNS“ = cum Bonus
                                                                       „CCPN“ = cum Kupon
                                                                       „CDIV“ = cum Dividende
                                                                       „CRTS“ = cum Bezugsrecht
                                                                       „XBNS“ = ex Bonus
                                                                       „XCPN“ = ex Kupon
                                                                       „XDIV“ = ex Dividende
                                                                       „XRTS“ = ex Bezugsrecht
              C          :22H: Indikator: Zahlungs-             M    1
                               weise
                               Konstante                        M    1 „:22H::PAYM//APMT“
                    C1         Parteien bei der Be-             M    1
                               stätigung
```

## [Seite 144](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=144)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           142            20.01.2014 Abschnitt:   MT 513

           Folge Sub- Tag Name                         For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                 mat ge tus zahl
                  C1 :16R: Blockanfang                           M 1
                           Konstante                             M 1 „:16R:CONFPRTY“
                  C1 :95R: Partei                                M 1 ausführendes Institut
                           Konstante                             M 1 „:95R::INVE/DEBL/“
                           BLZ                          x ..34 M 1 BLZ des ausführenden Instituts
                  C1 :97A: Konto                                 O 1 Depotkonto
                           Konstante                             M 1 „:97A::SAFE//“
                           Konto                        x ..35 M 1 BLZ gefolgt von „/“ und der
                                                                         Kontonummer
                    C1      :97A: Konto                          O 1 Geld-/Verrechnungskonto
                                  Konstante                      M 1 „:97A::CASH//“
                                  Konto                 x ..35 M 1 BLZ gefolgt von „/“ und der
                                                                         Kontonummer
                    C1      :70E: Freier Text für Ein-           O 1 Zusätzliche Informationen über
                                  zelerklärungen                         die Ausführung
                                  Konstante                      M 1 „:70E::DECL//“
                                  Freier Text           x ..35 M 1.. Die Zeilen werden mit
                                                                     10 <CR><LF> getrennt.
                    C1      :16S: Blockende                      M 1
                                  Konstante                      M 1 „:16S:CONFPRTY“
             C              :36B: Stückzahl des ange-            M 1 Wenn Teilausführungen vorlie-
                                  zeigten Finanzin-                      gen, ist die Summe der Teil-
                                  struments                              ausführungen in Folge B anzu-
                                                                         geben
                                  Konstante                      M 1 „:36B::ADVI//“
                                  Typ                            M 1 „FAMT“ = Die Stückzahl wird
                                                                         als Nennbetrag ausgedrückt
                                                                         „UNIT“ = Die Stückzahl wird als
                                                                         Zahl (Zähler) ausgedrückt
                                  Konstante                      M 1 „/“
                                  Stückzahl             d ..15 M 1
             C              :35B: Kennung des Finanz-            M 1 Es muss entweder die ISIN
                                  instruments                            oder die WKN oder beide an-
                                                                         gegeben werden.
                                  Konstante                      M 1 „:35B:“
                                  Konstante                      C 1 „ISIN“ (nur wenn ISIN angege-
                                                                         ben wird)
                                  Konstante                      C 1 „ „ (Leerzeichen, nur wenn ISIN
                                                                         angegeben wird)
                                  ISIN-Kennung          x ..12 O 1
                                  Konstante                      C 1 <CR><LF> (nur, wenn ISIN
                                                                         angegeben wird)
                                  Freier Text           x ..35 M 1..4 Wird keine ISIN verwendet, so
                                                                         ist „/DE/“ gefolgt von der deut-
                                                                         schen Wertpapierkennnummer
                                                                         (WKN) anzugeben.
                                                                         In den nicht belegten Zeilen
                                                                         wird die Wertpapierbe-
                                                                         zeichnung angegeben.
                                                                         Falls ISIN und WKN ge-
                                                                         meinsam angegeben werden,
```

## [Seite 145](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=145)

```text
Financial Transaction Services (FinTS)                                  Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                              4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                       Stand:                Seite:
Abschnitt:     MT 513                                                            20.01.2014              143

             Folge Sub- Tag Name                       For- Län Sta- An- Inhalt/Bemerkungen
                   folge                               mat ge tus zahl
                                                                         ist die WKN in die erste Zeile
                                                                         und die Bezeichnung in die Zei-
                                                                         len 2-4 einzustellen.
                                                                         Die Zeilen werden mit
                                                                         <CR><LF> getrennt.
                    C2         Attribute für das Fi-             O 1
                               nanzinstrument
                    C2   :16R: Blockanfang                       M    1
                               Konstante                         M    1 „:16R:FIA“
                    C2   :22F: Indikator: Methode                O    1
                               der Zinsberechnung
                               Konstante                         M    1 „:22F::MICO//“
                               Indikator                         M    1 „A001“ = 30/360
                                                                        „A002“ = 30/365
                                                                        „A003“ = 30/Aktuell
                                                                        „A004“ = Aktuell/360
                                                                        „A005“ = Aktuell/365
                                                                        „A006“ = Aktuell/Aktuell oder
                                                                        1/1
                                                                        „A007“ = 30E/360 oder Euro-
                                                                        bond Basis
                    C2   :22F: Indikator: Art der                O    1
                               Wertpapiere
                               Konstante                         M    1 „:22F::FORM//“
                               Indikator                         M    1 „BEAR“ = Inhaberpapier
                                                                        „REGD“ = Namenspapier
                    C2   :22F: Indikator: Häufigkeit             O    1
                               der Zahlung
                               Konstante                         M    1 „:22F::PFRE//“
                               Indikator                         M    1 „ANNU“ = jährlich
                                                                        „MNTH“ = monatlich
                                                                        „QUTR = vierteljährlich
                                                                        „SEMI“ = halbjährlich
                                                                        „WEEK“ = wöchentlich
                    C2   :22F: Indikator: Vorzüge                O    1
                               bei den Erträgen
                               Konstante                         M    1 „:22F::PREF//“
                               Indikator                         M    1 „ORDN“ = Stammaktien
                                                                        „PRFD“ = Das Wertpapier hat
                                                                        einen bevorzugten Anspruch
                                                                        auf Erträge und Anlagen
                    C2   :22F: Indikator: Status der             O    1
                               Zahlung
                               Konstante                         M    1 „:22F::PAYS//“
                               Indikator                         M    1 „FULL“ = vollständig bezahlt
                                                                        „NILL“ = nichts bezahlt
                                                                        „PART“ = teilweise bezahlt
                    C2   :22F: Indikator: Beschrän-              O    1
                               kungen
                               Konstante                         M    1 „:22F::REST//“
```

## [Seite 146](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=146)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           144            20.01.2014 Abschnitt:   MT 513

           Folge Sub- Tag Name                          For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                  mat ge tus zahl
                          Indikator                               M 1 „144A“ = Nicht registriertes
                                                                          Papier nach den gesetzlichen
                                                                          Beschränkungen 144A in den
                                                                          USA
                                                                          „NRST“ = Eigentum oder Über-
                                                                          tragung unterliegt keinen Be-
                                                                          schränkungen
                                                                          „RSTR“ = Eigentum oder Über-
                                                                          tragung unterliegt Beschrän-
                                                                          kungen (nicht nach 144A)
                    C2      :11A: Währung                         O 1 Währung des Nennwerts
                                  Konstante                       M 1 „:11A::DENO//“
                                  Währung                a    3 M 1 ISO 4217-Code
                    C2      :98A: Datum                           O n Termine
                                  Konstante                       M 1 „:98A::“
                                  Qualifier                       M 1 „COUP“ = Nächster Kupon-
                                                                          Termin
                                                                          „EXPI“ = Verfallsdatum
                                                                          „FRNR“ = Reset-Datum für ei-
                                                                          ne Floating Rate Note
                                                                          „MATU“ = Fälligkeitstermin
                                                                          „ISSU“ = Ausgabedatum
                                                                          (Emissionsdatum des Wert-
                                                                          papiers)
                                                                          „CALD“ = Kündigungstermin
                                                                          „CONV“ = Umtauschdatum
                                                                          „PUTT“ = Put-Datum
                                                                          „DDTE“ = Stichtag (Termin,
                                                                          von dem ab ein festverzinsli-
                                                                          ches Papier Zinsen trägt)
                                  Konstante                       M 1 „//“
                                  Datum                  n    8 M 1 JJJJMMTT
                    C2      :92A: Kurs/Satz                       O n Faktoren und Zinssätze bei
                                                                          verzinslichen Wertpapieren
                                 Konstante                        M 1 „:92A::“
                                 Qualifier                        M 1 „PRFC“ = Voriger Faktor als
                                                                          Dezimalbruch zwischen 0 und
                                                                          1, mit dem der ausstehende
                                                                          Hauptbetrag des Rentenpa-
                                                                          piers definiert wird
                                                                          „CUFC“ = Laufender Faktor als
                                                                          Dezimalbruch zwischen 0 und
                                                                          1, mit dem der ausstehende
                                                                          Hauptbetrag des Rentenpa-
                                                                          piers definiert wird
                                                                          „NWFC“ = Nächster Faktor als
                                                                          Dezimalbruch zwischen 0 und
                                                                          1, mit dem der ausstehende
                                                                          Hauptbetrag des Rentenpa-
                                                                          piers definiert wird
                                                                          „INTR“ = Zinssatz (1. Verhält-
                                                                          nis des während einer be-
                                                                          stimmten Zeitperiode gezahlten
```

## [Seite 147](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=147)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:     MT 513                                                          20.01.2014              145

             Folge Sub- Tag Name                     For- Län Sta- An- Inhalt/Bemerkungen
                   folge                             mat ge tus zahl
                                                                       Zinsbetrages zum Hauptbetrag
                                                                       des festverzinslichen Wertpa-
                                                                       piers; 2. Gegenwärtiger Zins-
                                                                       satz eines Schuldscheins mit
                                                                       variabler Verzinsung)
                                                                       „NXRT“ = Nächster Zinssatz
                                                                       (bei einem Schuldschein mit
                                                                       variabler Verzinsung der Zins-
                                                                       satz, der für die nächste Zah-
                                                                       lungsperiode gilt)
                               Konstante                       M 1 „//“
                               Vorzeichen             a    1 C 1 „N“ (nur wenn Betrag negativ)
                               Kurs/Satz              d ..15 M 1
                    C2   :13B: Numerische Kennung              O n
                               Konstante                       M 1 „:13B::“
                               Qualifier                       M 1 „COUP“ = Kupon-Nummer
                                                                       (Nummer des nächsten Ku-
                                                                       pons auf dem Bogen)
                                                                       „POOL“ = Pool-Nummer
                                                                       (Nummer, die vom Emittenten
                                                                       eines Asset-backed security
                                                                       (USA) vergeben wird, um die
                                                                       Gruppe von Grundpfandrech-
                                                                       ten zu bezeichnen)
                                                                       „LOTS“ = Anteil-Nummer (Nu-
                                                                       merische Kennung des Anteils
                                                                       einer Wertpapieremission)
                                                                       „VERN“ = Versions-Nummer
                                                                       des Options-Kontraktes oder
                                                                       der Tranche
                               Konstante                       M 1 „//“
                               Nummer                 x ..30 M 1
                    C2   :70E: Freier Text zu Eigen-           O 1
                               schaften des Finan-
                               zinstruments
                               Konstante                       M 1 „:70E::FIAN//“
                               Freier Text            x ..35 M 1.. Die Zeilen werden mit
                                                                   10 <CR><LF> getrennt.
                    C2   :16S: Blockende                       M 1
                               Konstante                       M 1 „:16S:FIA“
              C          :13B: Nummer des Zertifi-             O n
                               kates
                               Konstante                       M 1 „:13B::CERT//“
                               Nummer                 x ..30 M 1 Stückenummer des Wertpa-
                                                                       piers
              C          :16S: Blockende                       M 1
                               Konstante                       M 1 „:16S:ORDRDET“
```

## [Seite 148](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=148)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           146            20.01.2014 Abschnitt:   MT 513
```

### ♦ Beispiel

```text
Beispiel: Kauf ohne Teilausführung:
 Folge Sub- Beispiel
       folge
   A         :16R:GENL
                 :20C::SEME//NONREF
                 :23G:NEWM
                 :98C::PREP//19990305122030
                 :22F::TRTR//TRAD
         A1      :16R:LINK
                 :20C::RELA//0000000000000000
                 :16S:LINK
                 :16S:GENL
  C              :16R:ORDRDET
                 :98C::TRAD//19990302112030
                 :90B::DEAL//ACTU/EUR52,7
                 :94B::TRAD//EXCH/XFRA
                 :22H::BUSE//BUYI
                 :22F::PRIC//NET1
                 :22F::TTCO//CBNS
                 :22H::PAYM//APMT
         C1      :16R:CONFPRTY
                 :95R::INVE/DEBL/10020030
                 :97A::SAFE//10020030/1234567
                 :97A::CASH//10020030/987654321
                 :16S:CONFPRTY
                 :36B::ADVI//UNIT/50,
                 :35B:/DE/123456
                 Mustermann AG, Stammaktien
         C2      :16R:FIA
                 :22F::FORM//BEAR
                 :16S:FIA
                 :16S:ORDRDET
```

## [Seite 149](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=149)

```text
Financial Transaction Services (FinTS)                        Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                    4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                             Stand:                Seite:
Abschnitt:     MT 513                                                  20.01.2014              147

             Folge Sub- Beispiel
                   folge
                         -

             Beispiel: Verkauf mit zwei Teilausführungen zum Kurs von 52 Euro bei 50 Stück
             und 54 Euro bei 30 Stück:
             Folge Sub- Beispiel
                   folge
               A         :16R:GENL
                         :20C::SEME//NONREF
                         :23G:NEWM
                         :98C::PREP//19990305122030
                         :22F::TRTR//TRAD
                    A1   :16R:LINK
                         :20C::RELA//0000000000000000
                         :16S:LINK
                         :16S:GENL
               B         :16R:RCAP
                    B1   :16R:PAFILL
                         :36B::PAFI//UNIT/50,
                         :90B::DEAL//ACTU/EUR52,
                         :22F::PRIC//NET1
                         :98C::TRAD//19990302112030
                         :94B::TRAD//EXCH/XFRA
                         :16S:PAFILL
                    B1   :16R:PAFILL
                         :36B::PAFI//UNIT/30,
                         :90B::DEAL//ACTU/EUR54,
                         :22F::PRIC//NET1
                         :98C::TRAD//19990302112101
                         :94B::TRAD//EXCH/XFRA
                         :16S:PAFILL
                         :36B::ORDR//UNIT/300,
                         :36B::PREX//UNIT/120,
                         :36B::REMA//UNIT/100,
```

## [Seite 150](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=150)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           148            20.01.2014 Abschnitt:   MT 513

           Folge Sub- Beispiel
                 folge
                            :16S:RCAP
             C              :16R:ORDRDET
                            :98A::TRAD//19990302
                            :90B::DEAL//ACTU/EUR52,75
                            :94B::TRAD//EXCH/XFRA
                            :22H::BUSE//SELL
                            :22F::PRIC//AVER
                            :22F::TTCO//CCPN
                            :22H::PAYM//APMT
                    C1      :16R:CONFPRTY
                            :95R::INVE/DEBL/10020030
                            :97A::SAFE//10020030/1234567
                            :97A::CASH//10020030/987654321
                            :16S:CONFPRTY
                            :36B::ADVI//UNIT/80,
                            :35B:ISIN DE0123456789
                            /DE/123456
                            Mustermann AG, Stammaktien
                    C2      :16R:FIA
                            :22F::FORM//BEAR
                            :13B::COUP//1234567
                            :16S:FIA
                            :13B::CERT//1234567890
                            :16S:ORDRDET
                            -
```

## [Seite 151](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=151)

```text
Financial Transaction Services (FinTS)                              Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                          4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                   Stand:                Seite:
Abschnitt:     MT 515                                                        20.01.2014              149
```

### C.3 MT 515

```text
Version: SRG 1998
„Client Confirmation of Purchase or Sale“; basiert auf S.W.I.F.T. Standards Release
Guide 1998
```

### ♦ Übersicht

```text
(ohne konstante Felder)
    Folge Sub- Tag Sta- Inhalt
          folge       tus
      A                M Allgemeine Information
                :98C: O Datum/Uhrzeit zu dem die Nachricht erstellt wurde
      B                O Einzelheiten über Teilerfüllung
                :36B: M Stückzahl des Wertpapiers, bei dem ein Teilkauf oder Teilverkauf
                          bestätigt wird
                :90a: M Abschlusskurs/Handelspreis des Teilgeschäfts (angegeben als Be-
                          trag oder Prozentsatz)
                :22F: O Art des Preises, die im Abschlusskurs bezeichnet wird
                :98C: O Datum/Uhrzeit des Handels
                :94B: O Börsenplatz, an dem der Teilhandel ausgeführt werden soll bzw.
                          ausgeführt wurde
     C                 M Einzelheiten zur Bestätigung
                :98a: M Datum/Uhrzeit des Handels
                :98C: M Datum/Uhrzeit der Abrechnung
                :90a: M Abschlusskurs/Handelspreis (angegeben als Betrag bzw. Prozent-
                          satz)
                :99A: O Anzahl der aufgelaufenen Tage, die für die Berechnung des Betra-
                          ges der aufgelaufenen Zinsen benutzt wird
                :94B: O Börsenplatz, an dem die Order gehandelt wurde
                :19A: M Abrechnungsbetrag (inkl. Gebühren, Spesen etc.)
                :22H: M Kauf/Verkauf
                :22F: O Art des Preises
                :22F: O Bedingungen der Handelstransaktion
           C1          M Parteien bei der Bestätigung
                :95R: M Bankleitzahl des ausführenden Instituts
                :97A: O Depotkonto des Kunden
                :97A: O Geld-/Verrechnungskonto des Kunden
                :70E: O Zusätzliche Informationen über die Ausführung
                :36B: M Stückzahl des Wertpapiers
                :35B: M Referenznummer (ISIN bzw. WKN) und Gattungsbezeichnung des
                          Wertpapiers
           C2          O Attribute für das Finanzinstrument
                :22F: O Methode der Zinsberechnung
                :22F: O Art der Wertpapiere
                :22F: O Häufigkeit der Zahlung
                :22F: O Vorzüge bei den Erträgen
                :22F: O Status der Zahlung
                :22F: O Beschränkungen
                :11A: O Währung des Nennwertes (Währung, in der die Stückzahl des
```

## [Seite 152](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=152)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           150            20.01.2014 Abschnitt:   MT 515

           Folge Sub- Tag Sta- Inhalt
                 folge       tus
                                 Wertpapiers als Nennbetrag in C1, Feld :36B: angegeben wird)
                       :98A: O Termine:
                                 • Nächster Kupon-Termin
                                 • Verfallsdatum
                                 • Reset-Datum für eine Floating Rate Note
                                 • Fälligkeitstermin
                                 • Ausgabedatum (Emissionsdatum des Wertpapiers)
                                 • Kündigungstermin
                                 • Umtauschdatum
                                 • Put-Datum
                                 • Termin, von dem ab ein festverzinsliches Papier Zinsen trägt)
                       :92A: O Faktoren und Zinssätze bei verzinslichen Wertpapieren
                       :13B: O • Kupon-Nummer
                                 • Pool-Nummer
                                 • Anteil-Nummer
                                 • Versions-Nummer des Options-Kontraktes oder der Tranche
                       :70E: O Zusätzliche Informationen zum Wertpapier (z.B. Depotart, Verwah-
                                 rungsart, Depotschlüssel)
                       :13B: O Stückenummer des Wertpapiers
            D                 O Einzelheiten zur Abrechnung
                  D3          O Beträge
                       :19A: M Barbeträge (Steuern, Gebühren, Spesen, Maklerprovisionen etc.)
                       :98A: O Wertstellungsdatum (Datum, zu dem der Geldübertrag stattfinden
                                 muss)
                       :92B: O Wechselkurs (dient zur Umrechnung von Barbeträgen aus Feld
                                 :19A: in den Sequenzen C und D3
```

### ♦ Belegungsrichtlinien

```text
Folge Sub- Tag Name                     For- Län Sta- An- Inhalt/Bemerkungen
      folge                             mat ge tus zahl
  A               Allgemeine Informa-             M 1
                  tion
  A         :16R: Blockanfang                     M 1
                  Konstante                       M 1 „:16R:GENL“
  A         :20C: Referenz des Sen-               M 1
                  ders
                  Konstante                       M 1 „:20C::SEME//NONREF“
  A         :23G: Funktion der Nach-              M 1
                  richt
                  Konstante                       M 1 „:23G:NEWM“
  A         :98C: Erstellungsdatum/-              O 1
                  uhrzeit
                  Konstante                       M 1 „:98C::PREP//“
                  Datum                  n    8 M 1 JJJJMMTT
                  Uhrzeit                n    6 M 1 hhmmss
  A         :22F: Indikator: Transakti-           M 1
                  onstyp eines Handels
                  Konstante                       M 1 „:22F::TRTR//TRAD“
```

## [Seite 153](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=153)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:     MT 515                                                          20.01.2014              151

             Folge Sub- Tag Name                    For- Län Sta- An- Inhalt/Bemerkungen
                   folge                            mat ge tus zahl
                    A1         Verknüpfungen                  M 1
                    A1 :16R: Blockanfang                      M 1
                               Konstante                      M 1 „:16R:LINK“
                    A1 :20C: Referenz des Sen-                M 1
                               ders
                               Konstante                      M 1 „:20C::RELA//“
                               Konstante             x ..16 M 1 „0000000000000000“
                    A1 :16S: Blockende                        M 1
                               Konstante                      M 1 „:16S:LINK“
               A         :16S: Blockende                      M 1
                               Konstante                      M 1 „:16S:GENL“
               B               Einzelheiten über              O n nur bei Teilausführung zu be-
                               Teilerfüllung                          legen
               B         :16R: Blockanfang                    M 1
                               Konstante                      M 1 „:16R:PAFILL“
               B         :36B: Stückzahl des Finan-           M 1
                               zinstruments bei
                               Teilerfüllung
                               Konstante                      M 1 „:36B::PAFI//“
                               Typ                            M 1 „FAMT“ = Die Stückzahl wird
                                                                      als Nennbetrag ausgedrückt
                                                                      „UNIT“ = Die Stückzahl wird als
                                                                      Zahl (Zähler) ausgedrückt
                               Konstante                      M 1 „/“
                               Stückzahl             d ..15 M 1
               B         :90a: Abschluss-                     M 1
                               kurs/Handelspreis
                               des Teilgeschäfts
                               Option A:                              falls der Preis ein Prozentsatz
                                                                      ist
                               Konstante                      M 1 „:90A::DEAL//PRCT/“
                               Preis                 d ..15 M 1 Die Anzahl der Nachkomma-
                                                                      stellen wird nicht gegen die
                                                                      Währung geprüft.
                               Option B:                              falls der Preis ein Betrag ist
                               Konstante                      M 1 „:90B::DEAL//ACTU/“
                               Währung               a    3 M 1 ISO 4217-Währungscode
                               Preis                 d ..15 M 1 Die Anzahl der Nachkomma-
                                                                      stellen wird nicht gegen die
                                                                      Währung geprüft.
               B         :22F: Indikator: Art des             O 1
                               Preises
                               Konstante                      M 1 „:22F::PRIC//“
                               Indikator                      M 1 „AVER“ = Preis in B:90a: ist ein
                                                                      durchschnittlicher Ausfüh-
                                                                      rungspreis bei Teilausführung
                                                                      „NET1“ = Preis in B:90a: ist ein
                                                                      Nettopreis, d.h. ohne Gebüh-
                                                                      ren, Spesen, Steuern
               B         :98C: Datum/Uhrzeit des              O 1
                               Handels
```

## [Seite 154](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=154)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           152            20.01.2014 Abschnitt:   MT 515

           Folge Sub- Tag Name                           For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                   mat ge tus zahl
                             Konstante                             M 1 „:98C::TRAD//“
                             Datum                        n    8 M 1 JJJJMMTT
                             Uhrzeit                      n    6 M 1 hhmmss
             B         :94B: Ort des Handels                       O 1
                             Konstante                             M 1 „:94B::TRAD//“
                             Ort                                   M 1 „EXCH“ = Der Handelsort ist
                                                                           eine Börse (bei börslich ge-
                                                                           handelten Wertpapieren)
                                                                           “OTCO“ = Der Handelsort ist
                                                                           außerbörslich (Over the Coun-
                                                                           ter) (z.B. bei Investmentfonds)
                                  Konstante                        M 1 „/“
                                  Freier Text             x ..30 M 1 Bei EXCH, muss der Freie
                                                                           Text den Kennungscode einer
                                                                           Börse bezeichnen (MIC).
                                                                           Bei OTCO Name des Systems
                                                                           (wenn bekannt) bzw.
                                                                           „AUSSERBOERSLICH“ (wenn
                                                                           Name nicht bekannt oder
                                                                           Festpreisgeschäft) oder
                                                                           „SUBSCRIPTION“ (bei Zeich-
                                                                           nung)
             B              :16S: Blockende                        M 1
                                  Konstante                        M 1 „:16S:PAFILL“
             C                    Einzelheiten zur Be-             M 1
                                  stätigung
             C              :16R: Blockanfang                      M    1
                                  Konstante                        M    1 „:16R:CONFDET“
             C              :98a: Datum/Uhrzeit                    M    1 Datum/Uhrzeit des Handels
                                  Option A:                               falls Teilausführungen inner-
                                                                          halb eines Tages vorliegen
                                  Konstante                        M    1 „:98A::TRAD//“
                                  Datum                   n    8   M    1 JJJJMMTT
                                  Option B:                               falls Teilausführungen an meh-
                                                                          reren Tagen vorliegen
                                  Konstante                        M    1 „:98B::TRAD//VARI“
                                  Option C:                               falls keine Teilausführung vor-
                                                                          liegt
                                  Konstante                        M    1 „:98C::TRAD//“
                                  Datum                   n    8   M    1 JJJJMMTT
                                  Uhrzeit                 n    6   M    1 hhmmss
             C              :98C: Datum/Uhrzeit                    M    1 Datum/Uhrzeit der Abrechnung
                                  Konstante                        M    1 „:98C::SETT//“
                                  Datum                   n    8   M    1 JJJJMMTT
                                  Uhrzeit                 n    6   M    1 hhmmss
             C              :90a: Abschluss-                       M    1 falls Teilausführungen vorlie-
                                  kurs/Handelspreis                       gen, kann hier entweder ein
                                                                          Durchschnittspreis oder der
                                                                          Wert ‘0,’ angegeben werden.
                                  Option A:                               falls der Preis ein Prozentsatz
                                                                          ist
```

## [Seite 155](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=155)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:     MT 515                                                          20.01.2014              153

             Folge Sub- Tag Name                    For- Län Sta- An- Inhalt/Bemerkungen
                   folge                            mat ge tus zahl
                            Konstante                         M 1 „:90A::DEAL//PRCT/“
                            Preis                    d ..15 M 1 Die Anzahl der Nachkomma-
                                                                      stellen wird nicht gegen die
                                                                      Währung geprüft.
                               Option B:                              falls der Preis ein Betrag ist
                               Konstante                      M 1 „:90B::DEAL//ACTU/“
                               Währung               a    3 M 1 ISO 4217-Währungscode
                               Preis                 d ..15 M 1 Die Anzahl der Nachkomma-
                                                                      stellen wird nicht gegen die
                                                                      Währung geprüft.
              C          :99A: Anzahl der aufgelau-           O 1
                               fenen Tage
                               Konstante                      M 1 „:99A::DAAC//“
                               Vorzeichen            a    1 C 1 „N“ (nur wenn Anzahl der Tage
                                                                      negativ)
                               Nummer                n    3 M 1 ggf. mit führenden Nullen auf-
                                                                      füllen
              C          :94B: Ort des Handels                O 1 Börsenplatz
                                                                      (falls Teilausführungen an ver-
                                                                      schiedenen Börsenplätzen
                                                                      stattgefunden haben, wird das
                                                                      Feld nicht belegt)
                               Konstante                      M 1 „:94B::TRAD//“
                               Ort                            M 1 „EXCH“ = Der Handelsort ist
                                                                      eine Börse (bei börslich ge-
                                                                      handelten Wertpapieren)
                                                                      “OTCO“ = Der Handelsort ist
                                                                      außerbörslich (Over the Coun-
                                                                      ter) (z.B. bei Investmentfonds)
                               Konstante                      M 1 „/“
                               Freier Text           x ..30 M 1 Bei EXCH, muss der Freie
                                                                      Text den Kennungscode einer
                                                                      Börse bezeichnen (MIC).
                                                                      Bei OTCO Name des Systems
                                                                      (wenn bekannt) bzw.
                                                                      „AUSSERBOERSLICH“ (wenn
                                                                      Name nicht bekannt oder
                                                                      Festpreisgeschäft) oder
                                                                      „SUBSCRIPTION“ (bei Zeich-
                                                                      nung)
              C          :19A: Betrag der Abrech-             M 1 inkl. Gebühren, Spesen etc.
                               nung
                               Konstante                      M 1 „:19A::SETT//“
                               Vorzeichen            a    1 C 1 „N“ (nur wenn Betrag negativ)
                               Währungscode          a    3 M 1 ISO 4217-Code
                               Betrag                d ..15 M 1
                         :22H: Indikator:                     M 1
                               Kauf/Verkauf
                               Konstante                      M 1 „:22H::BUSE//“
                               Indikator             c    4 M 1 „BUYI“ = Kauf
                                                                      „SELL“ = Verkauf
              C          :22F: Indikator: Art des             O 1
```

## [Seite 156](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=156)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           154            20.01.2014 Abschnitt:   MT 515

           Folge Sub- Tag Name                           For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                   mat ge tus zahl
                          Preises
                          Konstante                                M   1 „:22F::PRIC//“
                          Indikator                                M   1 „AVER“ = Preis in C:90a: ist ein
                                                                         durchschnittlicher Ausfüh-
                                                                         rungspreis bei Teilausführung
                                                                         „NET1“ = Preis in C:90a: ist ein
                                                                         Nettopreis, d.h. ohne Gebüh-
                                                                         ren, Spesen, Steuern
             C              :22F: Indikator: Bedingun-             O   1
                                  gen der Handels-
                                  transaktion
                                  Konstante                        M   1 „:22F::TTCO//“
                                  Indikator                        M   1 „CBNS“ = cum Bonus
                                                                         „CCPN“ = cum Kupon
                                                                         „CDIV“ = cum Dividende
                                                                         „CRTS“ = cum Bezugsrecht
                                                                         „XBNS“ = ex Bonus
                                                                         „XCPN“ = ex Kupon
                                                                         „XDIV“ = ex Dividende
                                                                         „XRTS“ = ex Bezugsrecht
             C              :22H: Indikator: Zahlungs-             M   1
                                  weise
                                  Konstante                        M   1 „:22H::PAYM//APMT“
                    C1            Parteien bei der Be-             M   1
                                  stätigung
                    C1      :16R: Blockanfang                      M   1
                                  Konstante                        M   1 „:16R:CONFPRTY“
                    C1      :95R: Partei                           M   1 ausführendes Institut
                                  Konstante                        M   1 „:95R::INVE/DEBL/“
                                  BLZ                     x   ..34 M   1 BLZ des ausführenden Instituts
                    C1      :97A: Konto                            O   1 Depotkonto
                                  Konstante                        M   1 „:97A::SAFE//“
                                  Konto                   x   ..35 M   1 BLZ gefolgt von „/“ und der
                                                                         Kontonummer
                    C1      :97A: Konto                            O   1 Geld-/Verrechnungskonto
                                  Konstante                        M   1 „:97A::CASH//“
                                  Konto                   x   ..35 M   1 BLZ gefolgt von „/“ und der
                                                                         Kontonummer
                    C1      :70E: Freier Text für Ein-             O   1
                                  zelerklärungen
                                  Konstante                        M    1 „:70E::DECL//“
                                  Freier Text             x   ..35 M   1.. Die Zeilen werden mit
                                                                       10 <CR><LF> getrennt.
                    C1      :16S: Blockende                        M    1
                                  Konstante                        M    1 „:16S:CONFPRTY“
             C              :36B: Stückzahl des bestä-             M    1 Wenn Teilausführungen vorlie-
                                  tigten Finanzin-                         gen, ist die Summe der Teil-
                                  struments                                ausführungen in Folge B anzu-
                                                                           geben
                                  Konstante                        M    1 „:36B::CONF//“
```

## [Seite 157](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=157)

```text
Financial Transaction Services (FinTS)                                 Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                             4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                      Stand:                Seite:
Abschnitt:     MT 515                                                           20.01.2014              155

             Folge Sub- Tag Name                     For- Län Sta- An- Inhalt/Bemerkungen
                   folge                             mat ge tus zahl
                            Typ                                M 1 „FAMT“ = Die Stückzahl wird
                                                                       als Nennbetrag ausgedrückt
                                                                       „UNIT“ = Die Stückzahl wird als
                                                                       Zahl (Zähler) ausgedrückt
                               Konstante                       M 1 „/“
                               Stückzahl              d ..15 M 1
              C          :35B: Kennung des Finanz-             M 1 Es muss entweder die ISIN
                               instruments                             oder die WKN oder beide an-
                                                                       gegeben werden.
                               Konstante                       M 1 „:35B:“
                               Konstante                       C 1 „ISIN“ (nur wenn ISIN angege-
                                                                       ben wird)
                               Konstante                       C 1 „ „ (Leerzeichen, nur wenn ISIN
                                                                       angegeben wird)
                               ISIN-Kennung           x ..12 O 1
                               Konstante                       C 1 <CR><LF> (nur, wenn ISIN
                                                                       angegeben wird)
                               Freier Text            x ..35 M 1..4 Wird keine ISIN verwendet, so
                                                                       ist im Feld „Freier Text“ in der
                                                                       ersten Zeile „/DE/“ gefolgt von
                                                                       der deutschen Wertpapier-
                                                                       kennnummer (WKN) anzuge-
                                                                       ben.
                                                                       In den nicht belegten Zeilen
                                                                       wird die Wertpapierbe-
                                                                       zeichnung angegeben.
                                                                       Falls ISIN und WKN gemein-
                                                                       sam angegeben werden, ist die
                                                                       WKN in die erste Zeile und die
                                                                       Bezeichnung in die Zeilen 2-4
                                                                       einzustellen.
                                                                       Die Zeilen werden mit
                                                                       <CR><LF> getrennt.
                    C2         Attribute für das Fi-           O 1
                               nanzinstrument
                    C2   :16R: Blockanfang                     M 1
                               Konstante                       M 1 „:16R:FIA“
                    C2   :22F: Indikator: Methode              O 1
                               der Zinsberechnung
                               Konstante                       M 1 „:22F::MICO//“
                               Indikator                       M 1 „A001“ = 30/360
                                                                       „A002“ = 30/365
                                                                       „A003“ = 30/Aktuell
                                                                       „A004“ = Aktuell/360
                                                                       „A005“ = Aktuell/365
                                                                       „A006“ = Aktuell/Aktuell oder
                                                                       1/1
                                                                       „A007“ = 30E/360 oder Euro-
                                                                       bond Basis
                    C2   :22F: Indikator: Art der              O 1
                               Wertpapiere
                               Konstante                       M 1 „:22F::FORM//“
```

## [Seite 158](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=158)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           156            20.01.2014 Abschnitt:   MT 515

           Folge Sub- Tag Name                            For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                    mat ge tus zahl
                          Indikator                                 M 1 „BEAR“ = Inhaberpapier
                                                                            „REGD“ = Namenspapier
                    C2      :22F: Indikator: Häufigkeit             O 1
                                  der Zahlung
                                  Konstante                        M   1 „:22F::PFRE//“
                                  Indikator                        M   1 „ANNU“ = jährlich
                                                                         „MNTH“ = monatlich
                                                                         „QUTR = vierteljährlich
                                                                         „SEMI“ = halbjährlich
                                                                         „WEEK“ = wöchentlich
                    C2      :22F: Indikator: Vorzüge               O   1
                                  bei den Erträgen
                                  Konstante                        M   1 „:22F::PREF//“
                                  Indikator                        M   1 „ORDN“ = Stammaktien
                                                                         „PRFD“ = Das Wertpapier hat
                                                                         einen bevorzugten Anspruch
                                                                         auf Erträge und Anlagen
                    C2      :22F: Indikator: Status der            O   1
                                  Zahlung
                                  Konstante                        M   1 „:22F::PAYS//“
                                  Indikator                        M   1 „FULL“ = vollständig bezahlt
                                                                         „NILL“ = nichts bezahlt
                                                                         „PART“ = teilweise bezahlt
                    C2      :22F: Indikator: Beschrän-             O   1
                                  kungen
                                  Konstante                        M   1 „:22F::REST//“
                                  Indikator                        M   1 „144A“ = Nicht registriertes
                                                                         Papier nach den gesetzlichen
                                                                         Beschränkungen 144A in den
                                                                         USA
                                                                         „NRST“ = Eigentum oder Über-
                                                                         tragung unterliegt keinen Be-
                                                                         schränkungen
                                                                         „RSTR“ = Eigentum oder Über-
                                                                         tragung unterliegt Beschrän-
                                                                         kungen (nicht nach 144A)
                    C2      :11A: Währung                          O   1 Währung des Nennwerts
                                  Konstante                        M   1 „:11A::DENO//“
                                  Währung                  a   3   M   1 ISO 4217-Code
                    C2      :98A: Datum                            O   n Termine
                                  Konstante                        M   1 „:98A::“
                                  Qualifier                        M   1 „COUP“ = Nächster Kupon-
                                                                         Termin
                                                                         „EXPI“ = Verfallsdatum
                                                                         „FRNR“ = Reset-Datum für ei-
                                                                         ne Floating Rate Note
                                                                         „MATU“ = Fälligkeitstermin
                                                                         „ISSU“ = Ausgabedatum
                                                                         (Emissionsdatum des Wert-
                                                                         papiers)
                                                                         „CALD“ = Kündigungstermin
```

## [Seite 159](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=159)

```text
Financial Transaction Services (FinTS)                              Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                          4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                   Stand:                Seite:
Abschnitt:     MT 515                                                        20.01.2014              157

             Folge Sub- Tag Name                  For- Län Sta- An- Inhalt/Bemerkungen
                   folge                          mat ge tus zahl
                                                                    „CONV“ = Umtauschdatum
                                                                    „PUTT“ = Put-Datum
                                                                    „DDTE“ = Stichtag (Termin,
                                                                    von dem ab ein fest-
                                                                    verzinsliches Papier Zinsen
                                                                    trägt)
                               Konstante                    M 1 „//“
                               Datum               n    8 M 1 JJJJMMTT
                    C2   :92A: Kurs/Satz                    O n Faktoren und Zinssätze bei
                                                                    verzinslichen Wertpapieren
                               Konstante                    M 1 „:92A::“
                               Qualifier                    M 1 „PRFC“ = Voriger Faktor als
                                                                    Dezimalbruch zwischen 0 und
                                                                    1, mit dem der ausstehende
                                                                    Hauptbetrag des Rentenpa-
                                                                    piers definiert wird
                                                                    „CUFC“ = Laufender Faktor als
                                                                    Dezimalbruch zwischen 0 und
                                                                    1, mit dem der ausstehende
                                                                    Hauptbetrag des Rentenpa-
                                                                    piers definiert wird
                                                                    „NWFC“ = Nächster Faktor als
                                                                    Dezimalbruch zwischen 0 und
                                                                    1, mit dem der ausstehende
                                                                    Hauptbetrag des Rentenpa-
                                                                    piers definiert wird
                                                                    „INTR“ = Zinssatz (1. Ver-
                                                                    hältnis des während einer be-
                                                                    stimmten Zeitperiode gezahlten
                                                                    Zinsbetrages zum Hauptbetrag
                                                                    des festverzinslichen Wertpa-
                                                                    piers; 2. Gegenwärtiger Zins-
                                                                    satz eines Schuldscheins mit
                                                                    variabler Verzinsung)
                                                                    „NXRT“ = Nächster Zinssatz
                                                                    (bei einem Schuldschein mit
                                                                    variabler Verzinsung der Zins-
                                                                    satz, der für die nächste Zah-
                                                                    lungsperiode gilt)
                               Konstante                    M 1 „//“
                               Vorzeichen          a    1 C 1 „N“ (nur wenn Betrag negativ)
                               Kurs/Satz           d ..15 M 1
                    C2   :13B: Numerische Kennung           O n
                               Konstante                    M 1 „:13B::“
                               Qualifier                    M 1 „COUP“ = Kupon-Nummer
                                                                    (Nummer des nächsten Ku-
                                                                    pons auf dem Bogen)
                                                                    „POOL“ = Pool-Nummer
                                                                    (Nummer, die vom Emittenten
                                                                    eines Asset-backed security
                                                                    (USA) vergeben wird, um die
                                                                    Gruppe von Grundpfandrech-
                                                                    ten zu bezeichnen)
                                                                    „LOTS“ = Anteil-Nummer (Nu-
```

## [Seite 160](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=160)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           158            20.01.2014 Abschnitt:   MT 515

           Folge Sub- Tag Name                           For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                   mat ge tus zahl
                                                                           merische Kennung des Anteils
                                                                           einer Wertpapieremission)
                                                                           „VERN“ = Versions-Nummer
                                                                           des Options-Kontraktes oder
                                                                           der Tranche
                                  Konstante                        M 1 „//“
                                  Nummer                  x ..30 M 1
                    C2      :70E: Freier Text zu Eigen-            O 1
                                  schaften des Finan-
                                  zinstruments
                                  Konstante                        M 1 „:70E::FIAN//“
                                  Freier Text             x ..35 M 1.. Die Zeilen werden mit
                                                                       10 <CR><LF> getrennt.
                    C2      :16S: Blockende                        M 1
                                  Konstante                        M 1 „:16S:FIA“
             C              :13B: Nummer des Zertifi-              O n
                                  kates
                                  Konstante                        M 1 „:13B::CERT//“
                                  Nummer                  x ..30 M 1 Stückenummer des Wert-
                                                                           papiers
             C              :16S: Blockende                        M 1
                                  Konstante                        M 1 „:16S:CONFDET“
             D                    Einzelheiten zur Ab-             O 1
                                  rechnung
             D              :16R: Blockanfang                      M 1
                                  Konstante                        M 1 „:16R:SETDET“
             D              :22F: Indikator: Art der Ab-           M 1
                                  rechnungstransaktion
                                  Konstante                        M 1 „:22F::SETR//TRAD“
             D              :17B: Merkmal für Ersatz               M 1
                                  von Dauer-
                                  Anweisungen
                                  Konstante                        M 1 „:17B::STAN//N“
                    D3            Beträge                          O n
                    D3      :16R: Blockanfang                      M 1
                                  Konstante                        M 1 „:16R:AMT“
                    D3      :19A: Betrag                           M n Gebühren, Spesen etc.
                                  Konstante                        M 1 „:19A::“
                                  Qualifier                        M 1 „ACRU“ = Betrag der Stückzin-
                                                                           sen
                                                                           „EXEC“ = Provision des aus-
                                                                           führenden Brokers
                                                                           „CHAR“ = Gebühren/Spesen
                                                                           „LOCO“ = Maklerge-
                                                                           bühr/Courtage
                                                                           „COUN“ = Bundessteuer, Län-
                                                                           dersteuer (ZAST, KEST)
                                                                           „DEAL“ = Betrag des Handels-
                                                                           geschäftes
                                                                           „ISDI“ = Bonifikation
                                                                           „LEVY“ = Steuer auf Zahlung
```

## [Seite 161](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=161)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                    Stand:                Seite:
Abschnitt:     MT 515                                                         20.01.2014              159

             Folge Sub- Tag Name                    For- Län Sta- An- Inhalt/Bemerkungen
                   folge                            mat ge tus zahl
                                                                      „LOCL“ = Lokale Steuer (Soli-
                                                                      daritätszuschlag)
                                                                      „MACO“ = Clearing- und/oder
                                                                      Umschreibungsgebühr
                                                                      „MARG“ = Betrag der Marge
                                                                      „ORGV“ = Ursprünglicher
                                                                      Nennwert
                                                                      „POST“ = Porto
                                                                      „REGF“ = XETRA-Gebühr
                                                                      „SHIP“ = Fracht
                                                                      „SPCN“ = Provision
                                                                      „STAM“ = Stempelsteuer (bei
                                                                      ausländischen Wertpapieren)
                                                                      „STEX“ = Börsenumsatzsteuer
                                                                      „TRAN“ = Übertragungssteuer
                                                                      „TRAX“ = Transaktionssteuer
                                                                      „VATA“ = Mehrwertsteuer
                                                                      „WITH“ = Quellensteuer
                                                                      „OTHR“ = Sonstige (Limit-
                                                                      gebühr, Limitverwaltungs-
                                                                      gebühr, Gebühren für Än-
                                                                      derungen/Streichungen)
                                                                      „RESU“ = Betrag der sich aus
                                                                      der Währungsumrechnung
                                                                      ergibt (für alle Beträge außer
                                                                      OCMT)
                                                                      „OCMT“ = Abrechnungsbetrag
                                                                      (Feld C:19A:) umgerechnet
                                                                      von/in Euro
                               Konstante                      M 1 „//“
                               Vorzeichen            a    1 C 1 „N“ (nur wenn Betrag negativ)
                               Währungscode          a    3 M 1 ISO 4217-Code
                               Betrag                d ..15 M 1
                    D3   :98A: Wertstellungsdatum             O 1
                               Konstante                      M 1 „:98A::VALU//“
                               Datum                 n    8 M 1 JJJJMMTT
                    D3   :92B: Wechselkurs                    O 1
                               Konstante                      M 1 „:92B::EXCH//“
                               Erste Währung         a    3 M 1 ISO 4217-Code
                               Konstante                      M 1 „/“
                               Zweite Währung        a    3 M 1 ISO 4217-Code
                               Konstante                      M 1 „/“
                               Kurs/Satz             d ..15 M 1
                    D3   :16S: Blockende                      M 1
                               Konstante                      M 1 „:16S:AMT“
              D          :16S: Blockende                      M 1
                               Konstante                      M 1 „:16S:SETDET“
```

## [Seite 162](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=162)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           160            20.01.2014 Abschnitt:   MT 515
```

### ♦ Häufig verwendete Abrechnungspositionen und ihre Zuordnung zu S.W.I.F.T.-

```text
Feldern
Position der Abrechnung                                         Folge     Tag    Qualifier
Abrechnungs-(End-)betrag in Abrechnungswährung (inkl.             C      :19A:    SETT
Währungskennzeichen)
Abrechnungs-(End-)betrag umgerechnet von/in Euro (inkl.             D3   :19A:    OCMT
Währungskennzeichen)
Abrechnungsdatum                                                    C    :98C:    SETT
Börsenplatz/Ausführungsort                                          C    :94B:    TRAD
Courtage/Maklergebühr (inkl. Währungskennzeichen)                   D3   :19A:    LOCO
Depotnummer                                                         C1   :97A:    SAFE
Devisen-/Wechselkurs                                                D3   :92B:    EXCH
Freitextliche Erläuterungen (Depotart, Verwahrart, Depot-           C2   :70E:    FIAN
schlüssel)
Geld-/Verrechnungskonto                                             C1   :97A:    CASH
Handelsdatum                                                        C    :98a:    TRAD
Kapitalertragssteuer/Zinsabschlagsteuer                             D3   :19A:    COUN
Kennzeichen, ob Kauf oder Verkauf                                   C    :22H:    BUSE
Kurs/Preis                                                          C    :90a:    DEAL
Kurswert in Abrechnungswährung                                      D3   :19A:    RESU
Kurswert in Handelswährung                                          D3   :19A:    DEAL
Kurszusatz                                                          C    :22F:    TTCO
Nennwert                                                            C    :36B:    CONF
Provision (inkl. Währungskennzeichen)                               D3   :19A:    SPCN
Solidaritätszuschlag                                                D3   :19A:    LOCL
Spesen (inkl. Währungskennzeichen)                                  D3   :19A:    CHAR
Stückzahl                                                           C    :36B:    CONF
Währung des Nennwertes                                              C2   :11A:    DENO
Wertpapierbezeichnung                                               C    :35B:
Wertpapierkennnummer bzw. ISIN                                      C    :35B:
Wertstellungsdatum                                                  D3   :98A:    VALU
Zinsbetrag/Stückzinsen (inkl. Währungskennzeichen)                  D3   :19A:    ACRU
Zinsdatum                                                           C2   :98A:    COUP
Zinsmethode bzw. Kennzeichen, ob Berechnung abwei-                  C2   :22F:    MICO
chend von deutscher Zinsmethode
Zinssatz                                                            C2   :92A:    INTR
Zinstage                                                            C    :99A:    DAAC
```

### ♦ Beispiel

```text
Kauf von 50 Stammaktien der Mustermann AG zum Kurs von 52,70 Euro in Frank-
furt/Main, Girosammelverwahrung. Abrechnungswährung ist Euro, ausgewiesen
wird auch der entsprechende Endbetrag in DM.
Folge Sub- Beispiel
      folge
  A         :16R:GENL
                 :20C::SEME//NONREF
                 :23G:NEWM
```

## [Seite 163](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=163)

```text
Financial Transaction Services (FinTS)           Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                       4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                Stand:                Seite:
Abschnitt:     MT 515                                     20.01.2014              161

             Folge Sub- Beispiel
                   folge
                         :98C::PREP//19990305122030
                         :22F::TRTR//TRAD
                    A1   :16R:LINK
                         :20C::RELA//0000000000000000
                         :16S:LINK
                         :16S:GENL
              C          :16R:CONFDET
                         :98C::TRAD//19990302112030
                         :98C::SETT//19990303112030
                         :90B::DEAL//ACTU/EUR52,7
                         :94B::TRAD//EXCH/XFRA
                         :19A::SETT//NEUR2666,49
                         :22H::BUSE//BUYI
                         :22F::PRIC//NET1
                         :22H::PAYM//APMT
                    C1   :16R:CONFPRTY
                         :95R::INVE/DEBL/10020030
                         :97A::SAFE//10020030/1234567
                         :97A::CASH//10020030/987654321
                         :16S:CONFPRTY
                         :36B::CONF//UNIT/50,
                         :35B:ISIN DE0123456789
                         /DE/123456
                         Mustermann AG, Stammaktien
                    C2   :16R:FIA
                         :22F::FORM//BEAR
                         :22F::PREF//ORDN
                         :16S:FIA
                         :16S:CONFDET
              D          :16R:SETDET
                         :22F::SETR//TRAD
```

## [Seite 164](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=164)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           162            20.01.2014 Abschnitt:   MT 515

           Folge Sub- Beispiel
                 folge
                            :17B::STAN//N
                    D3      :16R:AMT
                            :19A::DEAL//NEUR2635,
                            :19A::SPCN//NEUR26,35
                            :19A::LOCO//NEUR2,64
                            :19A::MACO//NEUR2,5
                            :19A::OCMT//NDEM5215,2
                            :98A::VALU//19990305
                            :92B::EXCH//EUR/DEM/1,95583
                            :16S:AMT
                            :16S:SETDET
                            -

           Verkauf von 10.000 Australische Dollar „Anleihe Staat Australien, 6,25%“ zum Kurs
           von 105% in London; Abrechnungswährung ist Euro.
           Folge Sub- Beispiel
                 folge
             A         :16R:GENL
                            :20C::SEME//NONREF
                            :23G:NEWM
                            :98C::PREP//19990629153045
                            :22F::TRTR//TRAD
                    A1      :16R:LINK
                            :20C::RELA//0000000000000000
                            :16S:LINK
                            :16S:GENL
             C              :16R:CONFDET
                            :98C::TRAD//19990625130510
                            :98C::SETT//19990628121212
                            :90A::DEAL//PRCT/105,
                            :99A::DAAC//090
                            :94B::TRAD//EXCH/XISE
                            :19A::SETT//EUR6296,9
```

## [Seite 165](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=165)

```text
Financial Transaction Services (FinTS)           Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                       4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                Stand:                Seite:
Abschnitt:     MT 515                                     20.01.2014              163

             Folge Sub- Beispiel
                   folge
                         :22H::BUSE//SELL
                         :22F::PRIC//NET1
                         :22H::PAYM//APMT
                    C1   :16R:CONFPRTY
                         :95Q::INVE//10020030
                         :97A::SAFE//10020030/1234567
                         :97A::CASH//10020030/987654321
                         :16S:CONFPRTY
                         :36B::CONF//FAMT/10000,
                         :35B:ISIN AU9876543210
                         Australian Domestic Bonds
                         1993 (2003) SER. 10
                    C2   :16R:FIA
                         :22F::MICO//A001
                         :22F::PFRE//ANNU
                         :11A::DENO//AUD
                         :98A::COUP//20000401
                         :98A::MATU//20030401
                         :92A::INTR//6,25
                         :13B::COUP//7
                         :16S:FIA
                         :16S:CONFDET
              D          :16R:SETDET
                         :22F::SETR//TRAD
                         :17B::STAN//N
                    D3   :16R:AMT
                         :19A::DEAL//AUD10500,
                         :19A::RESU//EUR6294,65
                         :92B::EXCH//AUD/EUR/0,59949
                         :16S:AMT
                    D3   :16R:AMT
```

## [Seite 166](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=166)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           164            20.01.2014 Abschnitt:   MT 515

           Folge Sub- Beispiel
                 folge
                            :19A::ACRU//AUD150,
                            :19A::RESU//EUR89,92
                            :92B::EXCH//AUD/EUR/0,59949
                            :16S:AMT
                    D3      :16R:AMT
                            :19A::EXEC//NGBP15,
                            :19A::RESU//NEUR22,22
                            :92B::EXCH//EUR/GBP/0,6751
                            :16S:AMT
                    D3      :16R:AMT
                            :19A::SPCN//NEUR62,95
                            :19A::MACO//NEUR2,5
                            :19A::OCMT//DEM12315,67
                            :98A::VALU//19990701
                            :92B::EXCH//EUR/DEM/1,95583
                            :16S:AMT
                            :16S:SETDET
                            -
```

## [Seite 167](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=167)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                    Stand:                Seite:
Abschnitt:     MT 535                                                         20.01.2014              165
```

### C.4 MT 535

```text
Version: SRG 1998
„Statement of Holdings“; basiert auf S.W.I.F.T. Standards Release Guide 1998
```

### ♦ Übersicht

```text
(ohne konstante Felder)
    Folge Sub- Tag Sta- Inhalt
          folge       tus
      A                M Allgemeine Informationen
                :28E: M Seitennummer/Indikator für Fortsetzung
                :13A: O Nummer der Aufstellung
                :98a: O Datum (und Uhrzeit), zu der die Aufstellung erstellt wurde
                :98a: M Datum (und Uhrzeit), auf dem/der die Aufstellung basiert
                :97A: M Depotkonto
                :17B: M Kennzeichen, ob Bestände vorhanden
      B                O Finanzinstrument
                :35B: M Wertpapierkennung und -bezeichnung
                :90a: O Preis (aktueller Kurs)
                :94B: O Ort (Herkunft von Preis/Kurs in B:90a:)
                :98a: O Notierungsdatum (und -uhrzeit) von Preis/Kurs in B:90a:
                :93B: M Gesamtstückzahl bzw. Nominale der Depotposition
           B1          M Untersaldo
                :93C: M Saldo (Stückzahl bzw. Nominale der Unterposition zu B:93B:)
                :94C: O Depotstelle (Lagerland)
                :70C: O Freier Text für Einzelheiten zum Untersaldo
                :99A: O Anzahl der aufgelaufenen Tage für die Zinsberechnung (nur bei
                          Rentenpapieren)
                :19A: O Wert der Depotposition in Währung des Feldes C:19A:
                :19A: O Wert der Depotposition in Depotwährung
                :19A: O Betrag der Stückzinsen in Währung des Feldes C:19A:
                :19A: O Betrag der Stückzinsen in Depotwährung
                :92B: O Wechselkurs
                :70E: O Zusatzinformationen zur Depotposition
     C                 O Zusätzliche Informationen
                :19A: M Gesamtwert der Depotbestände der Nachricht
```

### ♦ Belegungsrichtlinien

```text
Folge Sub- Tag Name                       For- Län Sta- An- Inhalt/Bemerkungen
      folge                               mat ge tus zahl
  A               Allgemeine Informatio-            M 1
                  nen
            :16R: Blockanfang                       M 1
                  Konstante                         M 1 „:16R:GENL“
  A         :28E: Seitennum-                        M 1
                  mer/Indikator für Fort-
                  setzung
                  Konstante                         M 1 „:28E:“
```

## [Seite 168](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=168)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           166            20.01.2014 Abschnitt:   MT 535

           Folge Sub- Tag Name                             For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                     mat ge tus zahl
                          Seitennummer                      n ..5 M 1
                          Konstante                                  M 1 „/“
                          Indikator für Fortset-            c    4 M 1 „LAST“ = Letzte Seite
                          zung                                               „MORE“ = Zwischenseite (es
                                                                             folgen noch Seiten)
                                                                             „ONLY“ = Einzige Seite
             A              :13A: Nummer der Aufstel-                O 1
                                  lung
                                  Konstante                            M   1 „:13A::STAT//“
                                  Numerische ID             c   3      M   1 Eindeutige Nummer der Auf-
                                                                             stellung
                                                                             Die Nummer ist mit füh-
                                                                             renden Nullen aufzufüllen
             A              :20C: Referenz des Senders                 M   1
                                  Konstante                            M   1 „:20C::SEME//NONREF“
             A              :23G: Funktion der Nachricht               M   1
                                  Konstante                            M   1 „:23G:NEWM“
             A              :98a: Erstellungsdatum                     O   1
                                  Option A:
                                  Konstante                            M   1 „:98A::PREP//“
                                  Datum                     n   8      M   1 JJJJMMTT
                                  Option C:
                                  Konstante                            M   1 „:98C::PREP//“
                                  Datum                     n   8      M   1 JJJJMMTT
                                  Uhrzeit                   n   6      M   1 hhmmss
             A              :98a: Datum der Aufstellung                M   1
                                  Option A:
                                  Konstante                            M   1 „:98A::STAT//“
                                  Datum                     n   8      M   1 JJJJMMTT
                                  Option C:
                                  Konstante                          M     1   „:98C::STAT//“
                                  Datum                     n   8    M     1   JJJJMMTT
                                  Uhrzeit                   n   6    M     1   hhmmss
             A              :22F: Art der Aufstellung                M     1
                                  Konstante                          M     1   „:22F::STTY//CUST“
             A              :97A: Depotkonto                         M     1
                                  Konstante                          M     1   „:97A::SAFE//“
                                  Konto                     x   ..35 M     1   BLZ gefolgt von „/“ und der
                                                                               Kontonummer
             A              :17B: Merkmal für Aktivität                M   1
                                  Konstante                            M   1 „:17B::ACTI//“
                                  Merkmal                   a   1      M   1 „Y“, wenn Depotbestände
                                                                             vorhanden (dann ist Folge B
                                                                             Pflicht)
                                                                             „N“, wenn keine Depotbe-
                                                                             stände vorhanden (dann
                                                                             muss Folge B ausgelassen
                                                                             werden)
             A              :16S: Blockende                            M   1
```

## [Seite 169](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=169)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:         S.W.I.F.T.-Formate                                   Stand:                Seite:
Abschnitt:       MT 535                                                        20.01.2014              167

             Folge Sub- Tag Name                       For- Län Sta- An- Inhalt/Bemerkungen
                   folge                               mat ge tus zahl
                            Konstante                            M 1 „:16S:GENL“
               B            Finanzinstrument                     O n Pro Gattung muss minde-
                                                                         stens eine B-Sequenz ein-
                                                                         gestellt werden. Nach in-
                                                                         dividuellen Kriterien können
                                                                         pro Gattung auch mehrere B-
                                                                         Sequenzen gebildet werden
                                                                         (z.B. für gesperrte und nicht
                                                                         gesperrte Bestände oder un-
                                                                         terschiedliche Depot-
                                                                                     5
                                                                         schlüssel).
                                                                         Wenn keine Depotbestände
                                                                         vorhanden, muss Feld A:17B:
                                                                         mit „N“ belegt sein
                 B         :16R: Blockanfang                     M 1
                                 Konstante                       M 1 „:16R:FIN“
                 B         :35B: Kennung des Finanz-             M 1 Es muss entweder die ISIN
                                 instruments                             oder die WKN oder beide an-
                                                                         gegeben werden.
                                 Konstante                       M 1 „:35B:“
                                 Konstante                       C 1 „ISIN“ (nur wenn ISIN ange-
                                                                         geben wird)
                                 Konstante                       C 1 „ „ (Leerzeichen, nur wenn
                                                                         ISIN angegeben wird)
                                 ISIN-Kennung           x ..12 O 1
                                 Konstante                       C 1 <CR><LF> (nur, wenn ISIN
                                                                         angegeben wird)
                                 Freier Text            x ..35 M 1..4 Wird keine ISIN verwendet,
                                                                         so ist „/DE/“ gefolgt von der
                                                                         deutschen Wertpapier-
                                                                         kennnummer (WKN) anzu-
                                                                         geben.
                                                                         In den nicht belegten Zeilen
                                                                         wird die Wertpapierbe-
                                                                         zeichnung angegeben.
                                                                         Falls ISIN und WKN gemein-
                                                                         sam angegeben werden, ist
                                                                         die WKN in die erste Zeile
                                                                         und die Bezeichnung in die
                                                                         Zeilen 2-4 einzustellen.
                                                                         Die Zeilen werden mit
                                                                         <CR><LF> getrennt.
                 B         :90a: Preis                           O 1

             5

                 💻      Das Kundenprodukt kann beispielsweise als Kurzübersicht jeweils
                        die Gattungen der B-Folge und als detaillierte Information auf An-
                        forderung die zugehörigen B1-Folgen anzeigen.
```

## [Seite 170](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=170)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           168            20.01.2014 Abschnitt:   MT 535

           Folge Sub- Tag Name                            For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                    mat ge tus zahl
                          Option A:                                         falls der Preis ein Prozentsatz
                                                                            ist
                                  Konstante                         M 1 „:90A::“
                                  Qualifier                c    4 M 1 „MRKT“ = Marktpreis (z.B.
                                                                            aktueller Börsenkurs)
                                                                            "INDC" = Hinweispreis (rech-
                                                                            nerischer bzw. ermittelter
                                                                            Preis)
                                  Konstante                         M 1 „//PRCT/“
                                  Preis                    d ..15 M 1
                                  Option B:                                 falls der Preis ein Betrag ist
                                  Konstante                         M 1 „:90B::“
                                  Qualifier                c    4 M 1 „MRKT“ = Marktpreis (z.B.
                                                                            Börsenkurs)
                                                                            "INDC" = Hinweispreis (rech-
                                                                            nerischer bzw. ermittelter
                                                                            Preis)
                                  Konstante                         M 1 „//ACTU/“
                                  Währung                  a    3 M 1 ISO 4217-Währungscode
                                  Preis                    d ..15 M 1 Die Anzahl der Nachkomma-
                                                                            stellen wird nicht gegen die
                                                                            Währung geprüft.
             B              :94B: Ort (Herkunft von                 O 1
                                  Preis/ Kurs)
                                  Konstante                            M   1 „:94B::PRIC//“
                                  Ort                       c   4      M   1 „LMAR“ = Lokale Börse
                                                                             „THEO“ = Theoretischer
                                                                             Wert, der auf der Markt-
                                                                             rendite basiert
                                                                             „VEND“ = Verkäufer als Quel-
                                                                             le
                                  Konstante                            C   1 „/“ (nur, wenn Freier Text be-
                                                                             legt)
                                  Freier Text               x   ..30 O     1 Bei „LMAR“ kann hier der
                                                                             Name der Börse als MIC an-
                                                                             gegeben werden.
             B              :98a: Notierungsdatum von                  O   1
                                  Preis/Kurs
                                  Option A:
                                  Konstante                            M   1 „:98A::PRIC//“
                                  Datum                     n   8      M   1 JJJJMMTT
                                  Option C:
                                  Konstante                            M   1 „:98C::PRIC//“
                                  Datum                     n   8      M   1 JJJJMMTT
                                  Uhrzeit                   n   6      M   1 hhmmss
             B              :93B: Gesamtsaldo                          M   1 Stückzahl, ausgedrückt als
                                                                             Zahl oder Nennbetrag
                                                                             Die Stückzahl muss der
                                                                             Summe der Untersalden aus
                                                                             Feld B1:93C: entsprechen
                                  Konstante                            M   1 „:93B::AGGR//“
```

## [Seite 171](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=171)

```text
Financial Transaction Services (FinTS)                         Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                     4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                              Stand:                Seite:
Abschnitt:     MT 535                                                   20.01.2014              169

             Folge Sub- Tag Name               For- Län Sta- An- Inhalt/Bemerkungen
                   folge                       mat ge tus zahl
                            Stückzahl Typ       c    4 M 1 „FAMT“ = Die Stückzahl wird
                                                                 als Nennbetrag ausgedrückt
                                                                 „UNIT“ = Die Stückzahl wird
                                                                 als Zahl (Zähler) ausgedrückt
                               Konstante        c    1 M 1 „/“
                               Vorzeichen       a ..1 C 1 „N“ (nur wenn Saldo negativ)
                               Saldo            d ..15 M 1 Bei Nennbeträgen wird die
                                                                 Währung durch die „Depot-
                                                                 währung“ in Feld B:70E: be-
                                                                 stimmt
                    B1         Untersaldo                M 1..n Jede Position der B-Folge ist
                                                                 mindestens einmal als B1-
                                                                 Folge zu wiederholen. Existie-
                                                                 ren zu einer B-Folge mehrere
                                                                 Untersalden (z.B. gesperrt
                                                                 und nicht gesperrt), so ist für
                                                                 jede dieser Positionen eine
                                                                 B1-Folge einzustellen (s. Bei-
                                                                 spiel)
                    B1   :16R: Blockanfang               M 1
                               Konstante                 M 1 „:16R:SUBBAL“
                    B1   :93C: Saldo                     M 1 Stückzahl, ausgedrückt als
                                                                 Zahl oder Nennbetrag
                               Konstante                 M 1 „:93C::“
                               Qualifier        c    4 M 1 „BLOK“ = Blockiert
                                                                 „BORR“ = Geliehen
                                                                 „COLI“ = Sicherheit in
                                                                 „COLO“ = Sicherheit aus
                                                                 „LOAN“ = Ausgeliehen
                                                                 „NOMI“ = Im Namen eines
                                                                 Treuhänders
                                                                 „PECA“ = Schwebende Cor-
                                                                 porate Action
                                                                 „PEND“ = Schwebende Liefe-
                                                                 rung
                                                                 „PENR“ = Schwebender Ein-
                                                                 gang
                                                                 „REGO“ = Herausgegeben
                                                                 zur Registrierung
                                                                 „RSTR“ = Eingeschränkt
                                                                 „SPOS“ = Außerbörsliche Po-
                                                                 sition
                                                                 „TAVI“ = Insgesamt verfügbar
                                                                 „TRAN“ = In Übertragung
                                                                 Es ist darauf zu achten, dass
                                                                 diese Information nicht im
                                                                 Widerspruch zur Angabe im
                                                                 Feld „Saldo Code“ steht.
                               Konstante                 M 1 „//“
                               Stückzahl Typ    c    4 M 1 „FAMT“ = Die Stückzahl wird
                                                                 als Nennbetrag ausgedrückt
                                                                 „UNIT“ = Die Stückzahl wird
```

## [Seite 172](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=172)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           170            20.01.2014 Abschnitt:   MT 535

           Folge Sub- Tag Name                              For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                      mat ge tus zahl
                                                                              als Zahl (Zähler) ausgedrückt
                                  Konstante                           M 1 „/“
                                  Saldo Code                 c    4 M 1 „AVAI“ = Verfügbar (nicht ge-
                                                                              sperrt)
                                                                              „NAVL“ = Nicht verfügbar
                                                                              (gesperrt)
                                                                              Das Feld gibt an, ob das Pa-
                                                                              pier für einen Verkauf zur
                                                                              Verfügung steht.
                                  Konstante                           M 1 „/“
                                  Vorzeichen                 a ..1 C 1 „N“ (nur wenn Saldo negativ)
                                  Saldo                      d ..15 M 1
                    B1      :94C: Depotstelle                         O 1 Lagerland
                                  Konstante                           M 1 „:94C::SAFE//“
                                  Land                       a    2 M 1 ISO 3166-Ländercode
                    B1      :70C: Freier Text für Einzel-             O 1
                                  heiten zum Untersaldo
                                  Konstante                           M 1 „:70C::SUBB//“
                                  Freier Text                x   ..35 M 1..4 gemäß strukturierter Bele-
                                                                             gung
                    B1      :16S: Blockende                           M 1
                                  Konstante                           M 1 „:16S:SUBBAL“
             B              :99A: Anzahl der aufgelaufe-              O 1
                                  nen Tage
                                  Konstante                            M   1 „:99A::DAAC//“
                                  Vorzeichen                 a   ..1   C   1 „N“ (nur wenn Anzahl der Ta-
                                                                             ge negativ)
                                  Nummer                     n    3    M   1 Anzahl Tage (ggf. mit füh-
                                                                             renden Nullen auffüllen)
             B              :19A: Depotwert                            O   1 Kurswert zum Gesamtsaldo
                                                                             aus B:93B: in gleicher Wäh-
                                                                             rung wie C:19A:
                                  Konstante                           M    1 „:19A::HOLD//“
                                  Vorzeichen                 a    ..1 C    1 „N“ (nur wenn Betrag negativ)
                                  Währung                    a     3 M     1 ISO 4217-Code
                                  Betrag                     d   ..15 M    1
             B              :19A: Depotwert                           O    1 Kurswert zum Gesamtsaldo
                                                                             aus B:93B: (falls abweichend
                                                                             von Währung in C:19A:)
                                                                             a) bei prozentnotierten Papie-
                                                                             ren in Depotwährung
                                                                             b) bei stücknotierten Papieren
                                                                             in der Währung des Preises
                                                                             in B:90B:
                                  Konstante                           M    1 „:19A::HOLD//“
                                  Vorzeichen                 a    ..1 C    1 „N“ (nur wenn Betrag negativ)
                                  Währung                    a     3 M     1 ISO 4217-Code
                                  Betrag                     d   ..15 M    1
```

## [Seite 173](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=173)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:     MT 535                                                          20.01.2014              171

             Folge Sub- Tag Name                       For- Län Sta- An- Inhalt/Bemerkungen
                   folge                               mat ge tus zahl
               B         :19A: Betrag der Stückzinsen            O 1 Stückzinsbetrag zum Ge-
                                                                         samtsaldo aus B:93B: in glei-
                                                                         cher Währung wie C:19A:
                               Konstante                         M 1 „:19A::ACRU//“
                               Vorzeichen               a ..1 C 1 „N“ (nur wenn Betrag negativ)
                               Währung                  a    3 M 1 ISO 4217-Code
                               Betrag                   d ..15 M 1
               B         :19A: Betrag der Stückzinsen            O 1 Stückzinsbetrag zum Ge-
                                                                         samtsaldo aus B:93B: in De-
                                                                         potwährung (falls abweichend
                                                                         von Währung in C:19A:)
                               Konstante                         M 1 „:19A::ACRU//“
                               Vorzeichen               a ..1 C 1 „N“ (nur wenn Betrag negativ)
                               Währung                  a    3 M 1 ISO 4217-Code
                               Betrag                   d ..15 M 1
               B         :92B: Wechselkurs                       O 1 Es kann bspw. der Wech-
                                                                         selkurs zwischen den beiden
                                                                         Depotwert- oder Stückzinsbe-
                                                                         tragswährungen (B:19A:) an-
                                                                         gegeben werden.
                               Konstante                         M 1 „:92B::EXCH//“
                               Erste Währung            a    3 M 1 ISO 4217-Code
                               Konstante                         M 1 „/“
                               Zweite Währung           a    3 M 1 ISO 4217-Code
                               Konstante                         M 1 „/“
                               Kurs/Satz                d ..15 M 1
               B         :70E: Freier Text zu Depot-             O 1
                               beständen
                               Konstante                         M 1 „:70E::HOLD//“
                               Freier Text              x ..35 M 1..4 gemäß strukturierter Bele-
                                                                         gung
               B         :16S: Blockende                         M 1
                               Konstante                         M 1 „:16S:FIN“
              C                Zusätzliche Informatio-           O 1 Bei einem unbewerteten De-
                               nen                                       potbestand wird Folge C nicht
                                                                         gesendet.
                         :16R: Blockanfang                       M 1
                               Konstante                         M 1 „:16R:ADDINFO“
              C          :19A: Gesamtwert der De-                M 1 Summe der Beträge aus
                               potbestände der Nach-                     B:19A: (d.h. sowohl Kurs-
                               richt                                     werte als auch Stückzinsen)
                               Konstante                         M 1 „:19A::HOLP//“
                               Vorzeichen               a ..1 C 1 „N“ (nur wenn Betrag negativ)
                               Währung                  a    3 M 1 ISO 4217-Code
                               Betrag                   d ..15 M 1
              C          :16S: Blockende                         M 1
                               Konstante                         M 1 „:16S:ADDINFO“
```

## [Seite 174](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=174)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           172            20.01.2014 Abschnitt:   MT 535
```

### ♦ Beispiel

```text
Bei der ersten Depotposition (Mustermann AG Stammaktien) liegt ein Bestand von
100 Stück vor. Die zweite Position (Mustermann AG Vorzugsaktien) setzt sich aus
einem Guthaben von 130 Stück und einem schwebenden Abgang von 30 Stück zu
einem Saldo von 100 Stück zusammen. Bei der dritten Position (Australian Domes-
tic Bonds) ist im Gesamtsaldo von 10.000 Australischen Dollar ein Bestand von
2.500 Dollar als gesperrt gekennzeichnet.
 Folge Sub- Beispiel
       folge
   A         :16R:GENL
                 :28E:1/ONLY
                 :13A::STAT//004
                 :20C::SEME//NONREF
                 :23G:NEWM
                 :98C::PREP//19990530120538
                 :98A::STAT//19990529
                 :22F::STTY//CUST
                 :97A::SAFE//10020030/1234567
                 :17B::ACTI//Y
                 :16S:GENL
  B              :16R:FIN
                 :35B:ISIN DE0123456789
                 /DE/123456
                 Mustermann AG, Stammaktien
                 :90B::MRKT//ACTU/EUR52,7
                 :94B::PRIC//LMAR/XFRA
                 :98A::PRIC//19990529
                 :93B::AGGR//UNIT/100,
         B1      :16R:SUBBAL
                 :93C::TAVI//UNIT/AVAI/100,
                 :94C::SAFE//DE
                 :70C::SUBB//12345678901234567890
                 1
                 :16S:SUBBAL
                 :19A::HOLD//EUR5270,
```

## [Seite 175](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=175)

```text
Financial Transaction Services (FinTS)           Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                       4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                Stand:                Seite:
Abschnitt:     MT 535                                     20.01.2014              173

             Folge Sub- Beispiel
                   folge
                         :70E::HOLD//1STK+511+00081+DE+19990815
                         268,5+EUR
                         :16S:FIN
              B          :16R:FIN
                         :35B:ISIN DE0123456790
                         /DE/123457
                         Mustermann AG, Vorzugsaktien
                         :90B::MRKT//ACTU/EUR54,6
                         :94B::PRIC//LMAR/XFRA
                         :98A::PRIC//19990529
                         :93B::AGGR//UNIT/100,
                    B1   :16R:SUBBAL
                         :93C::TAVI//UNIT/AVAI/130,
                         :94C::SAFE//DE
                         :70C::SUBB//123456799123456799
                         1
                         :16S:SUBBAL
                    B1   :16R:SUBBAL
                         :93C::PEND//UNIT/NAVL/N30,
                         :94C::SAFE//DE
                         :70C::SUBB//123456799123456799
                         1
                         :16S:SUBBAL
                         :19A::HOLD//EUR5460,
                         :70E::HOLD//1STK+512+00081+DE+19981013
                         242,75+EUR
                         :16S:FIN
              B          :16R:FIN
                         :35B:ISIN AU9876543210
                         Australian Domestic Bonds
                         1993 (2003) Ser. 10
```

## [Seite 176](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=176)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           174            20.01.2014 Abschnitt:   MT 535

           Folge Sub- Beispiel
                 folge
                            :90A::MRKT//PRCT/105,
                            :94B::PRIC//LMAR/XASX
                            :98A::PRIC//19990528
                            :93B::AGGR//FAMT/10000,
                    B1      :16R:SUBBAL
                            :93C::TAVI//FAMT/AVAI/7500,
                            :94C::SAFE//AU
                            :70C::SUBB//98765432109876543210
                            4+Sydney
                            :16S:SUBBAL
                    B1      :16R:SUBBAL
                            :93C::BLOK//FAMT/NAVL/2500,
                            :94C::SAFE//AU
                            :70C::SUBB//98765432109876543210
                            4+Sydney+20021231
                            :16S:SUBBAL
                            :99A::DAAC//004
                            :19A::HOLD//EUR6294,65
                            :19A::HOLD//AUD10500,
                            :19A::ACRU//EUR1,72
                            :19A::ACRU//AUD2,87
                            :92B::EXCH//AUD/EUR/0,59949
                            :70E::HOLD//1AUD+525+00611+AU+19990315+20
                            031231
                            299,75++6,25
                            :16S:FIN
             C              :16R:ADDINFO
                            :19A::HOLP//EUR17026,37
                            :16S:ADDINFO
                            -
```

## [Seite 177](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=177)

```text
Financial Transaction Services (FinTS)                                  Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                              4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                       Stand:                Seite:
Abschnitt:     MT 535                                                            20.01.2014              175
```

### ♦ Strukturierte Belegung des Feldes :70E:

```text
Jede Zeile beginnt mit einer Ziffer, die die Zeilennummer angibt. Die Felder sind je-
weils durch „+“ zu trennen (Ausnahme: Die Zeilennummer wird vom nachfolgenden
Feld nicht getrennt). Wird ein Feld nicht belegt, so ist das Auslassen durch das Set-
zen des Trennzeichens zu kennzeichnen. Vor dem ersten und hinter dem letzten
Feld wird kein Trennzeichen eingefügt. Nicht belegte Felder am Ende einer Zeile
können inklusive des Trennzeichens entfallen. Die Zeilen werden jeweils mit
<CR><LF> getrennt. Nicht belegte Zeilen am Ende des S.W.I.F.T.-Freitextfeldes
können entfallen.
    Die Zeilen 3 und 4 sind nur bei Terminkontrakten zu belegen.
    Nr. Name                            For- Län Sta- An- Bemerkungen
                                        mat ge tus zahl
    Zeile 1
     1 Zeilennummer                      n   1     M   1 „1“
     2 Depotwährung                      a   3     O   1 „STK“ = stücknotierte Wertpapiere
                                                         „KON“ = Kontrakte
                                                         oder ISO-Währungscode der Gat-
                                                         tungswährung bei prozentnotierten
                                                         Wertpapieren
     3 Wertpapierart                     n   3     O   1 gemäß WM GD 195
     4 Branchenschlüssel                 n   5     O   1 gemäß WM GD 200
     5 Land des Emittenten               x   2     O   1 gemäß WM GD 161 (ISO 3166-
                                                         Ländercode)
     6 Kaufdatum                         n   8     O   1 JJJJMMTT
     7 Fälligkeitsdatum                  n   8     O   1 JJJJMMTT (z.B. bei Rentenpapie-
                                                         ren oder Optionsscheinen)
    Zeile 2
      8 Zeilennummer                     n     1 M     1 „2“
      9 Einstandspreis/-kurs, Betrag     d   ..15 O    1 ggf. Durchschnittswert
     10 Einstandspreis/-kurs, Währung    a     3 O     1 ISO 4217-Währungscode (nur,
                                                         wenn auch Betrag belegt ist)
                                                         Wenn im Betragsfeld eine Prozent-
                                                         eingabe erfolgt, wird das Wäh-
                                                         rungsfeld nicht belegt.
     11 Zinssatz                         d   ..15 O    1 als Prozentangabe bei verzinslichen
                                                         Papieren
    Zeile 3
     12 Zeilennummer                     n   1     M   1 „3“
     13 Schlüssel des Terminkontrak-     a   1     O   1 „C“ = Call
         tes                                             „P“ = Put
                                                         „F“ = Future
     14 Verfalldatum des Terminkon-      n   6     O   1 JJJJMM
         traktes
     15 Version des Terminkontraktes     n    1    O   1 z.B. 0/1/2/3
     16 Unit/Kontraktgröße des Ter-      n   ..8   O   1
         minkontraktes
     17 Symbol                           a   ..4   O   1 Kürzel (z.B. „FDAX“, „BMW“)
     18 WKN des Underlying               n    6    O   1
    Zeile 4
     19 Zeilennummer                     n    1    M   1 „4“
     20 ISIN des Underlying              x   12    O   1
```

## [Seite 178](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=178)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           176            20.01.2014 Abschnitt:   MT 535

            Nr. Name                          For- Län Sta- An- Bemerkungen
                                              mat ge tus zahl
             21 Basispreis des Terminkontrak- d ..15 O 1 Betrag
                tes, Betrag
             22 Basispreis des Terminkontrak- a     3   C 1 ISO 4217-Währungscode (nur,
                tes, Währung                                    wenn auch Betrag belegt ist)
```

### ♦ Beispiel

```text
bei Aktien:
1STK+511+00081+DE+19990815
268,5+EUR
bei Renten:
1EUR+141+00024+DE+19990930+20051001
2100,25++5,25
bei Optionen:
1KON+857+00170+US+19991028+20001015
21247,75+EUR
3C+200010+1+500+BMW+519000
4DE0005190003+1000,+EUR
```

### ♦ Strukturierte Belegung des Feldes :70C:

```text
Es gelten dieselben Regeln wie für das Feld :70E: (s.o.).
 Nr. Name                               For- Län Sta- An- Bemerkungen
                                        mat ge tus zahl
 Zeile 1
  1 Zeilennummer                          n     1 M         1 „1“
  2 Depotschlüssel                        x   ..34 O        1 institutsindividuell zu belegen
                                                              Der Depotschlüssel dient u.a. im
                                                              Feld B2:70E: des MT 502 zur Identi-
                                                              fizierung der Depotposition bei Ver-
                                                              käufen.
 Zeile 2
  3 Zeilennummer                          n    1    M       1 „2“
  4 Verwahrart                            n    1    O       1 1 = Girosammelverwahrung
                                                              2 = Streifbandverwahrung
                                                              3 = Haussammelverwahrung
                                                              4 = Wertpapierrechnung
                                                              9 = Sonstige
  5 Lagerstelle                           x   ..15 O        1 Freitext
  6 Sperre bis                            n     8 O         1 JJJJMMTT
 Zeile 3
  7 Zeilennummer                          n    1    M       1 „3“
```

## [Seite 179](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=179)

```text
Financial Transaction Services (FinTS)                          Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                      4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                               Stand:                Seite:
Abschnitt:     MT 535                                                    20.01.2014              177

             Nr. Name                        For- Län Sta- An- Bemerkungen
                                             mat ge tus zahl
               8 Sperrvermerke/Zusatzvermer-  x ..34 O 1 Freitext
                  ke der Bank
             Zeile 4
               9 Zeilennummer                 n    1 M 1 „4“
              10 Sperrvermerke/Zusatzvermer-  x ..34 O 1 Freitext
                  ke der Bank
```

### ♦ Beispiel

```text
112345678901234567890
21+London+20021231
3Verpfaendet fuer Darlehen Nr 6020
```

## [Seite 180](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=180)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           178            20.01.2014 Abschnitt:   MT 536
```

### C.5 MT 536

```text
Version: SRG 1998
„Statement of Transactions“; basiert auf S.W.I.F.T. Standards Release Guide 1998
```

### ♦ Übersicht

```text
(ohne konstante Felder)
 Folge Sub- Tag Sta- Inhalt
       folge       tus
   A                M Allgemeine Informationen
             :28E: M Seitennummer/Indikator für Fortsetzung
             :13A: O Nummer der Aufstellung
             :98a: O Datum (und Uhrzeit), zu der die Aufstellung erstellt wurde
             :69a: M Periode für die Aufstellung
             :97A: M Depotkonto
             :17B: M Kennzeichen, ob Umsätze stattgefunden haben
   B                O Finanzinstrument
             :35B: M Wertpapierkennung und -bezeichnung
             :90a: O Preis/Abrechnungskurs
             :94B: O Ort (Herkunft von Preis/Kurs)
             :98a: O Notierungsdatum (und -uhrzeit) von Preis/Kurs
             :93B: O Bestand vor und nach der Transaktion
        B1          M Transaktion
        B1b         O Einzelheiten der Transaktion
             :36B: M Gebuchte Stückzahl
             :99A: O Anzahl der aufgelaufenen Tage für die Zinsberechnung (nur bei
                       Rentenpapieren)
             :19A: O Gebuchter Betrag/Kurswert
             :19A: O Betrag der Stückzinsen
             :22F: M Indikator für die Transaktion
             :22H: M Indikator für Eingang/Lieferung
             :98a: M Effektives Abrechnungsdatum (Schlusstag)
             :98a: O Valutadatum
             :25D: O Status einer Bewegung (Stornokennzeichen)
             :70E: O Freier Text zu Einzelheiten der Transaktion
```

### ♦ Belegungsrichtlinien

```text
Folge Sub- Tag Name                     For Län Sta- An- Inhalt/Bemerkungen
      folge                             mat ge tus zahl
  A               Allgemeine Informati-          M 1
                  onen
  A         :16R: Blockanfang                    M 1
                  Konstante                      M 1 „:16R:GENL“
  A         :28E: Seitennum-                     M 1
                  mer/Indikator für
                  Fortsetzung
                  Konstante                      M 1 „:28E:“
                  Seitennummer           n ..5 M 1
```

## [Seite 181](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=181)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:     MT 536                                                          20.01.2014              179

             Folge Sub- Tag Name                      For Län Sta- An- Inhalt/Bemerkungen
                   folge                              mat ge tus zahl
                               Konstante                       M 1 „/“
                               Indikator für Fortset-          M 1 „LAST“ = Letzte Seite
                               zung                                    „MORE“ = Zwischenseite (es
                                                                       folgen noch Seiten)
                                                                       „ONLY“ = Einzige Seite
               A         :13A: Nummer der Aufstel-             O 1
                               lung
                               Konstante                       M 1 „:13A::STAT//“
                               Numerische ID           c   3 M 1 Eindeutige Nummer der Auf-
                                                                       stellung
                                                                       Die Nummer ist mit führenden
                                                                       Nullen aufzufüllen
               A         :20C: Referenz des Sen-               M 1
                               ders
                               Konstante                       M 1 „:20C::SEME//NONREF“
               A         :23G: Funktion der Nach-              M 1
                               richt
                               Konstante                       M 1 „:23G::NEWM“
               A         :98a: Erstellungsdatum                O 1
                               Option A:
                               Konstante                       M 1 „:98A::PREP//“
                               Datum                   n   8 M 1 JJJJMMTT
                               Option C:
                               Konstante                       M 1 „:98C::PREP//“
                               Datum                   n   8 M 1 JJJJMMTT
                               Uhrzeit                 n   6 M 1 hhmmss
               A         :69a: Periode für die Auf-            M 1
                               stellung
                               Option A:
                               Konstante                       M 1 „:69A::STAT//“
                               von Datum               n   8 M 1 JJJJMMTT
                               Konstante                       M 1 „/“
                               bis Datum               n   8 M 1 JJJJMMTT
                               Option B:
                               Konstante                       M 1 „:69B::STAT//“
                               von Datum               n   8 M 1 JJJJMMTT
                               Uhrzeit                 n   6 M 1 hhmmss
                               Konstante                       M 1 „/“
                               bis Datum               n   8 M 1 JJJJMMTT
                               Uhrzeit                 n   6 M 1 hhmmss
               A         :97A: Depotkonto                      M 1
                               Konstante                       M 1 „:97A::SAFE//“
                               Konto                   x ..35 M 1 BLZ gefolgt von „/“ und der
                                                                       Kontonummer
               A         :17B: Merkmal für Aktivität           M 1
                               Konstante                       M 1 „:17B::ACTI//“
                               Merkmal                         M 1 „Y“, wenn Umsätze vorhanden
                                                                       (dann ist Folge B Pflicht)
                                                                       „N“, wenn keine Umsätze statt-
```

## [Seite 182](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=182)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           180            20.01.2014 Abschnitt:   MT 536

           Folge Sub- Tag Name                           For Län Sta- An- Inhalt/Bemerkungen
                 folge                                   mat ge tus zahl
                                                                          gefunden haben (dann muss
                                                                          Folge B ausgelassen werden)
             A              :16S: Blockende                       M 1
                                  Konstante                       M 1 „:16S:GENL“
             B                    Finanzinstrument                O n
                            :16R: Blockanfang                     M 1
                                  Konstante                       M 1 „:16R:FIN“
             B              :35B: Kennung des Finan-              M 1 Es muss entweder die ISIN
                                  zinstruments                            oder die WKN oder beide an-
                                                                          gegeben werden.
                                 Konstante                        M 1 „:35B:“
                                 Konstante                        C 1 „ISIN“ (nur wenn ISIN angege-
                                                                          ben wird)
                                 Konstante                        C 1 „ „ (Leerzeichen, nur wenn ISIN
                                                                          angegeben wird)
                                 ISIN-Kennung             x ..12 O 1
                                 Konstante                        C 1 <CR><LF> (nur, wenn ISIN
                                                                          angegeben wird)
                                 Freier Text              x ..35 M 1..4 Wird keine ISIN verwendet, so
                                                                          ist „/DE/“ gefolgt von der deut-
                                                                          schen Wertpapierkennnummer
                                                                          (WKN) anzugeben.
                                                                          In den nicht belegten Zeilen
                                                                          wird die Wertpapierbe-
                                                                          zeichnung angegeben.
                                                                          Falls ISIN und WKN gemein-
                                                                          sam angegeben werden, ist die
                                                                          WKN in die erste Zeile und die
                                                                          Bezeichnung in die Zeilen 2-4
                                                                          einzustellen.
                                                                          Die Zeilen werden mit
                                                                          <CR><LF> getrennt.
             B              :90a: Preis                           O 1 Abrechnungskurs
                                  Option A:                               falls der Preis ein Prozentsatz
                                                                          ist
                                 Konstante                        M 1 „:90A::“
                                 Qualifier                        M 1 „MRKT“ = Marktpreis (z.B. Bör-
                                                                          senkurs)
                                                                          "INDC" = Hinweispreis (rechne-
                                                                          rischer bzw. ermittelter Preis)
                                 Konstante                        M 1 „//PRCT/“
                                 Preis                    d ..15 M 1
                                 Option B:                                falls der Preis ein Betrag ist
                                 Konstante                        M 1 „:90B::“
                                 Qualifier                        M 1 „MRKT“ = Marktpreis (z.B. Bör-
                                                                          senkurs)
                                                                          "INDC" = Hinweispreis (rechne-
                                                                          rischer bzw. ermittelter Preis)
                                 Konstante                        M 1 „//ACTU/“
                                 Währung                  a   3 M 1 ISO 4217-Währungscode
                                 Preis                    d ..15 M 1 Die Anzahl der Nachkomma-
```

## [Seite 183](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=183)

```text
Financial Transaction Services (FinTS)                                  Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                              4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                       Stand:                Seite:
Abschnitt:     MT 536                                                            20.01.2014              181

             Folge Sub- Tag Name                     For Län Sta- An- Inhalt/Bemerkungen
                   folge                             mat ge tus zahl
                                                                      stellen wird nicht gegen die
                                                                      Währung geprüft.
              B          :94B: Ort (Herkunft von              O 1
                               Preis/ Kurs)
                               Konstante                       M    1 „:94B::PRIC//“
                               Ort                             M    1 „LMAR“ = Lokale Börse
                                                                      „THEO“ = Theoretischer Wert,
                                                                      der auf der Marktrendite basiert
                                                                      „VEND“ = Verkäufer als Quelle
                               Konstante                       C    1 „/“ (nur, wenn Freier Text be-
                                                                      legt)
                               Freier Text            x   ..30 O    1 Bei „LMAR“ kann hier der Na-
                                                                      me der Börse als MIC angege-
                                                                      ben werden.
              B          :98a: Notierungsdatum von             O    1
                               Preis/Kurs
                               Option A:
                               Konstante                       M    1 „:98A::PRIC//“
                               Datum                  n   8    M    1 JJJJMMTT
                               Option C:
                               Konstante                       M    1    „:98C::PRIC//“
                               Datum                  n   8    M    1    JJJJMMTT
                               Uhrzeit                n   6    M    1    hhmmss
              B          :93B: Saldo                           O    n    Stückzahl, ausgedrückt als
                                                                         Zahl oder Nennbetrag
                               Konstante                       M    1    „:93B::“
                               Qualifier                       M    1    „FIOP“ = Erster Eröffnungs-
                                                                         saldo
                                                                         „INOP“ = Eröffnungssaldo als
                                                                         Zwischensaldo
                                                                         „FICL“ = Endgültiger Ab-
                                                                         schlusssaldo
                                                                         „INCL“ = Abschlusssaldo als
                                                                         Zwischensaldo
                               Konstante                       M    1    „//“
                               Stückzahl Typ                   M    1    „FAMT“ = Die Stückzahl wird
                                                                         als Nennbetrag ausgedrückt
                                                                         „UNIT“ = Die Stückzahl wird als
                                                                         Zahl (Zähler) ausgedrückt
                             Konstante                         M    1    „/“
                             Vorzeichen                        C    1    „N“ (nur wenn Saldo negativ)
                             Saldo                    d   ..15 M    1
                   B1        Transaktion                       M    1
                       :16R: Blockanfang                       M    1
                             Konstante                         M    1 „:16R:TRAN“
                   B1a       Verbindungen                      M    1
                       :16R: Blockanfang                       M    1
                             Konstante                         M    1 „:16R:LINK“
                   B1a :20C: Referenz des Sen-                 M    1
                             ders
```

## [Seite 184](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=184)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           182            20.01.2014 Abschnitt:   MT 536

           Folge Sub- Tag Name                     For Län Sta- An- Inhalt/Bemerkungen
                 folge                             mat ge tus zahl
                            Konstante                       M 1 „:20C::RELA//NONREF“
                  B1a :16S: Blockende                       M 1
                            Konstante                       M 1 „:16S:LINK“
                  B1b       Einzelheiten der                O 1 Angaben gemäß Abrech-
                            Transaktion                             nung/Depotbuchung
                  B1b :16R: Blockanfang                     M 1
                            Konstante                       M 1 „:16R:TRANSDET“
                  B1b :36B: Gebuchte Stückzahl              M 1
                            Konstante                       M 1 „:36B::PSTA//“
                            Typ                             M 1 „FAMT“ = Die Stückzahl wird
                                                                    als Nennbetrag ausgedrückt
                                                                    „UNIT“ = Die Stückzahl wird als
                                                                    Zahl (Zähler) ausgedrückt
                              Konstante                     M 1 „/“
                              Stückzahl             d ..15 M 1
                    B1b :99A: Anzahl der aufgelau-          O 1 z.B. Stückzinstage gemäß Ab-
                              fenen Tage                            rechnung
                              Konstante                     M 1 „:99A::DAAC//“
                              Vorzeichen                    C 1 „N“ (nur wenn Anzahl der Tage
                                                                    negativ)
                              Nummer                n   3 M 1 ggf. mit führenden Nullen auf-
                                                                    füllen
                    B1b :19A: Gebuchter Betrag              O 1 Kurswert
                              Konstante                     M 1 „:19A::PSTA//“
                              Vorzeichen                    C 1 „N“ (nur wenn Betrag negativ)
                              Währung               a   3 M 1 ISO 4217-Code
                              Betrag                d ..15 M 1
                    B1b :19A: Betrag der Stückzin-          O 1
                              sen
                              Konstante                     M 1 „:19A::ACRU//“
                              Vorzeichen                    C 1 „N“ (nur wenn Betrag negativ)
                              Währung               a   3 M 1 ISO 4217-Code
                              Betrag                d ..15 M 1
                    B1b :22F: Indikator für die             M 1
                              Transaktion
                              Konstante                     M 1 „:22F::TRAN//“
                              Indikator                     M 1 „BOLE“ = Aktivität im Zusam-
                                                                    menhang mit Leihen/Verleihen
                                                                    „COLL“ = Aktivität im Zusam-
                                                                    menhang mit Sicherheiten
                                                                    „CORP“ = Aktivität im Zusam-
                                                                    menhang mit einer Corporate
                                                                    Action (z.B. Übertragung)
                                                                    „SETT“ = Aktivität im Zusam-
                                                                    menhang mit Abrechnung und
                                                                    Clearing (i.d.R. bei Kauf und
                                                                    Verkauf)
                    B1b :22H: Indikator für Ein-            M 1
                              gang/Lieferung
                              Konstante                     M 1 „:22H::REDE//“
```

## [Seite 185](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=185)

```text
Financial Transaction Services (FinTS)                                  Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                              4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                       Stand:                Seite:
Abschnitt:     MT 536                                                            20.01.2014              183

             Folge Sub- Tag Name                      For Län Sta- An- Inhalt/Bemerkungen
                   folge                              mat ge tus zahl
                            Indikator                          M 1 „DELI“ = Lieferung (Belastung)
                                                                       „RECE“ = Eingang (Gutschrift)
                   B1b :22H: Indikator für Zah-                M 1
                             lungsweise
                             Konstante                         M    1 „:22H::PAYM//FREE“
                   B1b :98a: Effektives Abrech-                M    1 Schlusstag
                             nungsdatum
                             Option A:
                             Konstante                         M    1 „:98A::ESET//“
                             Datum                     n   8   M    1 JJJJMMTT
                             Option C:
                             Konstante                         M    1    „:98C::ESET//“
                             Datum                     n   8   M    1    JJJJMMTT
                             Uhrzeit                   n   6   M    1    hhmmss
                   B1b :98a: Abrechnungsdatum                  O    1    Valutadatum
                             Option A:
                             Konstante                         M    1 „:98A::SETT//“
                             Datum                     n   8   M    1 JJJJMMTT
                             Option C:
                             Konstante                         M    1 „:98C::SETT//“
                             Datum                     n   8   M    1 JJJJMMTT
                             Uhrzeit                   n   6   M    1 hhmmss
                   B1b :25D: Status einer Bewe-                O    1 Feld wird nur gesendet, wenn
                             gung                                     Bewegung die Umkehrung ei-
                                                                      ner vorherigen Bewegung ist
                                                                      (Stornokennzeichen)
                             Konstante                         M    1 „:25D::MOVE//REVE“
                   B1b :70E: Freier Text zu Einzel-            O    1
                             heiten der Transakti-
                             on
                             Konstante                          M    1 „:70E::TRDE//“
                             Freier Text               x   ..35 M   1.. beliebige Informationen zum
                                                                    10 Umsatz
                                                                        (keine strukturierte Belegung
                                                                        wie im MT 535)
                   B1b :16S: Blockende                         M     1
                             Konstante                         M     1 „:16S:TRANSDET“
                   B1 :16S: Blockende                          M     1
                             Konstante                         M     1 „:16S:TRAN“
               B       :16S: Blockende                         M     1
                             Konstante                         M     1 „:16S:FIN“
```

### ♦ Beispiel

```text
Innerhalb des Berichtszeitraumes fanden drei Umsätze statt:
    • Kauf (Zugang) von 100 Stück Mustermann AG mit Schlusstag 15. Mai 1999
    • Verkauf (Abgang) von 70 Stück Mustermann AG mit Schlusstag 28. Mai 1999
```

## [Seite 186](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=186)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           184            20.01.2014 Abschnitt:   MT 536

           • Verkauf (Abgang) von 5.000 CAD 6,5 % DaimlerChrysler Lux. Fin. mit Schluss-
             tag 21. Mai 1999
           Folge Sub- Sub- Beispiel
                 folge folge
             A                   :16R:GENL
                                 :28E:1/ONLY
                                 :13A::STAT//005
                                 :20C::SEME//NONREF
                                 :23G:NEWM
                                 :98A::PREP//19990530
                                 :69A::STAT//19990501/19990529
                                 :97A::SAFE//10020030/1234567
                                 :17B::ACTI//Y
                                 :16S:GENL
             B                   :16R:FIN
                                 :35B:ISIN DE0123456789
                                 /DE/123456
                                 Mustermann AG, Stammaktien
                                 :90B::MRKT//ACTU/EUR52,7
                                 :94B::PRIC//LMAR/XFRA
                                 :98A::PRIC//19990515
                                 :93B::FIOP//UNIT/200,
                                 :93B::FICL//UNIT/300,
                    B1           :16R:TRAN
                            B1a :16R:LINK
                                 :20C::RELA//NONREF
                                 :16S:LINK
                            B1b :16R:TRANSDET
                                 :36B::PSTA//UNIT/100,
                                 :19A::PSTA//NEUR5270,
                                 :22F::TRAN//SETT
                                 :22H::REDE//RECE
                                 :22H::PAYM//FREE
                                 :98A::ESET//19990515
```

## [Seite 187](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=187)

```text
Financial Transaction Services (FinTS)                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                            4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                     Stand:                Seite:
Abschnitt:     MT 536                                          20.01.2014              185

             Folge Sub- Sub- Beispiel
                   folge folge
                               :98A::SETT//19990517
                               :16S:TRANSDET
                               :16S:TRAN
                               :16S:FIN
              B                :16R:FIN
                               :35B:ISIN DE0123456789
                               /DE/123456
                               Mustermann AG, Stammaktien
                               :90B::MRKT//ACTU/EUR61,9
                               :94B::PRIC//LMAR/XFRA
                               :98A::PRIC//19990528
                               :93B::FIOP//UNIT/300,
                               :93B::FICL//UNIT/230,
                    B1         :16R:TRAN
                         B1a :16R:LINK
                               :20C::RELA//NONREF
                               :16S:LINK
                         B1b :16R:TRANSDET
                               :36B::PSTA//UNIT/70,
                               :19A::PSTA//EUR4333,
                               :22F::TRAN//SETT
                               :22H::REDE//DELI
                               :22H::PAYM//FREE
                               :98A::ESET//19990528
                               :98A::SETT//19990530
                               :16S:TRANSDET
                               :16S:TRAN
                               :16S:FIN
              B                :16R:FIN
                               :35B:/DE/987654
                               DaimlerChrysler Lux. Fin.
```

## [Seite 188](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=188)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           186            20.01.2014 Abschnitt:   MT 536

           Folge Sub- Sub- Beispiel
                 folge folge
                                 1999 (2002)
                                 :90B::MRKT//PRCT/105,
                                 :94B::PRIC//LMAR/XLUX
                                 :98A::PRIC//19990521
                                 :93B::FIOP//FAMT/5000,
                    B1           :16R:TRAN
                            B1a :16R:LINK
                                 :20C::RELA//NONREF
                                 :16S:LINK
                            B1b :16R:TRANSDET
                                 :36B::PSTA//FAMT/5000,
                                 :99A::DAAC//003
                                 :19A::PSTA//CAD5250,
                                 :19A::ACRU//CAD2,71
                                 :22F::TRAN//SETT
                                 :22H::REDE//DELI
                                 :22H::PAYM//FREE
                                 :98A::ESET//19990521
                                 :98A::SETT//19990526
                                 :16S:TRANSDET
                                 :16S:TRAN
                                 :16S:FIN
                                 -
```

## [Seite 189](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=189)

```text
Financial Transaction Services (FinTS)                          Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                      4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                               Stand:                Seite:
Abschnitt:     MT 571                                                    20.01.2014              187
```

### C.6 MT 571

Das Format MT 571 ist im Standards Release Guide 2002 nicht mehr enthalten und
wird durch das Format MT 535 ersetzt. Bei Bedarf kann es bei der HBCI-Leitstelle
(info@hbci.de) angefordert werden.

## [Seite 190](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=190)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           188            20.01.2014 Abschnitt:   MT 572
```

### C.7 MT 572

Das Format MT 572 ist im Standards Release Guide 2002 nicht mehr enthalten und
wird durch das Format MT 536 ersetzt. Bei Bedarf kann es bei der HBCI-Leitstelle
(info@hbci.de) angefordert werden.

## [Seite 191](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=191)

```text
Financial Transaction Services (FinTS)                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                         4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                  Stand:                Seite:
Abschnitt:     MT 940                                                       20.01.2014              189
```

### C.8 MT 940

### C.8.1 Version: SRG 2001

„Transaction Report“; basiert auf S.W.I.F.T. Standards Release Guide 2001 (keine
Änderungen im SRG 2002)

### ♦ Übersicht

```text
(ohne konstante Felder)
    Folge Sub- Tag Sta- Inhalt
          folge       tus
                 :20: M Auftragsreferenznummer
                 :21: O Bezugsreferenznummer
                 :25: M Kontobezeichnung
                :28C: M Auszugsnummer
                :60a: M Anfangssaldo
                       O Wiederholungszyklus
                 :61: O Umsatz
                 :86: O Mehrzweckfeld
                :62a: M Schlusssaldo
                 :64: O Aktueller Valutensaldo
                 :65: O Zukünftige Valutensalden
                 :86: O Mehrzweckfeld
```

### ♦ Belegungsrichtlinien

```text
Fol- Sub- Tag Name                  For- Län Sta- An- Inhalt/Bemerkungen
 ge folge                           mat ge tus zahl
          :20: Auftragsreferenznum-           M 1
               mer
               Konstante                      M 1 „:20:“
               Referenz              x ..16 M 1 Referenznummer, die vom
                                                      Sender als eindeutige Ken-
                                                      nung für die Nachricht verge-
                                                      ben wurde (z.B. als Referenz
                                                      auf stornierte Nachrichten).
                                                      Die Referenz darf nicht mit "/"
                                                      starten oder enden; darf nicht
                                                      "//" enthalten
          :21: Bezugsreferenznum-             O 1
               mer
               Konstante                      M 1 „:21:“
               Referenz              x ..16 M 1 Bezugsreferenz oder
                                                      „NONREF“
                                                      Die Referenz darf nicht mit "/"
                                                      starten oder enden; darf nicht
                                                      "//" enthalten
          :25: Kontobezeichnung               M 1
               Konstante                      M 1 „:25:“
               Bank                  x ..35 M 1 xxxxxxxxxxx/Konto-Nr. oder
                                                      yyyyyyyy/Konto-Nr.
```

## [Seite 192](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=192)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           190            20.01.2014 Abschnitt:   MT 940

            Fol- Sub- Tag Name                  For- Län Sta- An- Inhalt/Bemerkungen
             ge folge                            mat ge tus zahl
                                                                  wobei
                                                                  xxxxxxxxxxx = S.W.I.F.T.-
                                                                  Code
                                                                  yyyyyyyy = Bankleitzahl
                                                                  Konto-Nr. = max. 23 Stellen
                                                                  (ggf. mit Währung)
                                                                  Zukünftig kann hier auch die
                                                                  IBAN angegeben werden.
                      :28C: Auszugsnummer                  M 1
                            Konstante                      M 1 „:28C:“
                            Auszugsnummer         n ..5 M 1 falls eine Auszugsnummer
                                                                  nicht unterstützt wird, ist „0“
                                                                  einzustellen
                            Konstante                      C   1 „/“, falls Blattnummer belegt
                            Blattnummer           n ..5 O 1 beginnend mit „1“
                      :60a: Anfangssaldo                   M 1
                            Option F                              bei Anfangssaldo
                            Konstante                      M 1 „:60F:“
                            Soll/Haben-Kennung    a   1 M 1 “C” = Credit (Habensaldo)
                                                                  ”D” = Debit (Sollsaldo)
                            Buchungsdatum         n ..6 M 1 JJMMTT = Buchungsdatum
                                                                  des Saldos oder '0' beim ers-
                                                                  ten Auszug
                            Währung               a   3 M 1 Währungsschlüssel gem.
                                                                  ISO 4217
                            Betrag                d ..15 M 1
                            Option M                              bei Zwischensaldo
                            Konstante                      M 1 „:60M:“
                            Soll/Haben-Kennung    a   1 M 1 “C” = Credit (Habensaldo)
                                                                  ”D” = Debit (Sollsaldo)
                            Buchungsdatum         n   6 M 1 JJMMTT = Buchungsdatum
                                                                  des Saldos oder '0' beim ers-
                                                                  ten Auszug
                            Währung               a   3 M 1 Währungsschlüssel gem.
                                                                  ISO 4217
                            Betrag                d ..15 M 1
           ↓ Beginn des Wiederholungszyklus gemäß S.W.I.F.T.
                       :61: Umsatz                         O   1
                            Konstante                      M 1 „:61:“
                            Datum                 n   6 M 1 Valuta (JJMMTT)
                            Buchungsdatum         n   4 O      1 MMTT
                            Soll/Haben-Kennung    a ..2 M 1 „C“ = Haben
                                                                  „D“ = Soll
                                                                  „RC“ = Storno Haben
                                                                  „RD“ = Storno Soll
                            Währungsart           a   1 O      1 dritte Stelle der Währungs-
                                                                  bezeichnung, falls sie zur Un-
                                                                  terscheidung notwendig ist
                            Betrag                d ..15 M 1 in Kontowährung
                            Konstante             a   1 M 1 „N“
                            Buchungsschlüssel     c   3 M 1 Codes:
```

## [Seite 193](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=193)

```text
Financial Transaction Services (FinTS)                   Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                               4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                         Stand:                Seite:
Abschnitt:    MT 940                                              20.01.2014              191

             Fol- Sub- Tag Name           For- Län Sta- An- Inhalt/Bemerkungen
              ge folge                    mat ge tus zahl
                                                            „BOE“ = Bill of exchange
                                                            (Sichttratte)
                                                            „BRF“ = Brokerage fee
                                                            (Wertpapierprovision)
                                                            „CHG“ = Gebühren und an-
                                                            dere Auslagen
                                                            „CHK“ = Schecks
                                                            „CLR“ = Geldbriefe/ Scheck-
                                                            einreichungen
                                                            „CMI“ = Posten für Cash Ma-
                                                            nagement – Keine Einzelhei-
                                                            ten
                                                            „CMN“ = Posten für Cash
                                                            Management – Notional Pool-
                                                            ing
                                                            „CMS“ = Posten für Cash
                                                            Management – Sweeping
                                                            „CMT“ = Posten für Cash
                                                            Management – Topping
                                                            „CMZ“ = Posten für Cash
                                                            Management – Zero balan-
                                                            cing
                                                            „COL“ = Inkassi (bei Angabe
                                                            eines Hauptbetrages)
                                                            „COM“ = Provision
                                                            „DCR“ = Dokumentenakkre-
                                                            ditiv (bei Angabe eines
                                                            Hauptbetrages)
                                                            „DDT“ = Lastschriftposten
                                                            „DIV“ = Dividenden-Be-
                                                            zugsrechte
                                                            „EQA“ = Equivalent amount
                                                            (Gegenwertverrechnung)
                                                            „ECK“ = Eurocheques
                                                            „FEX“ = Foreign exchange
                                                            (Devisenhandel)
                                                            „INT“ = Interest (Zinsen)
                                                            „LBX“ = Schließfach
                                                            „LDP“ = Loan deposit (Darle-
                                                            hen)
                                                            „MSC“ = Miscellaneous (Ver-
                                                            schiedenes)
                                                            „RTI“ = Returned item (Rück-
                                                            buchung)
                                                            „SEC“ = Wertpapiere (bei
                                                            Angabe eines Hauptbetra-
                                                            ges)
                                                            „STO“ = Standing order
                                                            (Dauerauftrag)
                                                            „TCK“ = Reiseschecks
                                                            „TRF“ = Transfer (Übertrag)
                                                            „VDA“ = Berichtigung des
                                                            Wertstellungsdatums (wenn
```

## [Seite 194](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=194)

```text
Kapitel:           Version:            Financial Transaction Services (FinTS)
               B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:             Stand:              Kapitel:     S.W.I.F.T.-Formate
           192              20.01.2014 Abschnitt:   MT 940

               Fol- Sub- Tag Name                     For- Län Sta- An- Inhalt/Bemerkungen
                ge folge                               mat ge tus zahl
                                                                        eine Buchung unter einem
                                                                        falschen Datum ausgeführt
                                                                        wurde, wird dieser Code für
                                                                        die Korrektur verwendet - es
                                                                        folgt die korrekte Buchung
                                                                        mit dem entsprechenden
                                                                        Code)
                                Referenz                x ..16 M 1 Kundenreferenz. Bei Nicht-
                                                                        belegung wird „NONREF„
                                                                        eingestellt, zum Beispiel bei
                                                                        Schecknummer oder DTA-
                                                                        Satz A, Feld 10
                                Konstante                       C    1 „//“, falls Bankreferenz vor-
                                                                        handen
                                Bankreferenz            x ..16 O     1 Bankreferenz (z.B. bei DTA:
                                                                        Feld 6b)
                                Konstante                       C    1 <CR><LF>, falls „Weitere In-
                                                                        formationen“ vorhanden
                                Konstante                       C    1 „/“, falls „Weitere Informa-
                                                                        tionen“ vorhanden
                                Weitere Informationen/ x ..34 O      1 Währungsart und Umsatz-
                                Ursprungsbetrag und                     betrag in Ursprungswährung
                                               6
                                Gebührenbetrag                          (original currency amount) in
                                                                        folgendem Format:
                                                                        /OCMT/3a..15d/
                                                                        sowie Währungsart und Ge-
                                                                        bührenbetrag (charges) in
                                                                        folgendem Format:
                                                                        /CHGS/3a..15d/
                                                                        3a = 3-stelliger Währungs-
                                                                        code gemäß ISO 4217
                                                                        ..15d = Betrag mit Komma als
                                                                        Dezimalzeichen (gemäß
                                                                        S.W.I.F.T.-Konvention)
                           :86: Mehrzweckfeld                   O    1
                                Konstante                       M 1 „:86:“
                                Freier Text             x   .. M 6 siehe Belegungsrichtlinien
                                                           65           des MT 940 einschließlich
                                                                        der zugehörigen Geschäfts-
                                                                        vorfallcodes
                                                                        Die Zeilen werden mit
                                                                        <CR><LF> getrennt.
               ↑ Ende des Wiederholungszyklus gemäß S.W.I.F.T.
                          :62a: Schlusssaldo                    M 1
                                Option F                                bei Schlusssaldo
                                Konstante                       M 1 „:62F:“

           6
                 Die Belegung des Feldes wird empfohlen, wenn Ursprungswährung und Kontowährung voneinan-
                 der abweichen. Falls die Länge des Feldes nicht ausreicht, können die Angaben auch in Feld 86
                 eingestellt werden. In jedem Fall sind Originalbetrag und - falls vorhanden - Gebührenbetrag in
                 dasselbe Feld einzustellen.
```

## [Seite 195](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=195)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:    MT 940                                                          20.01.2014              193

             Fol- Sub- Tag Name                      For- Län Sta- An- Inhalt/Bemerkungen
              ge folge                               mat ge tus zahl
                           Soll/Haben-Kennung         a    1 M 1 “C” = Credit (Habensaldo)
                                                                       ”D” = Debit (Sollsaldo)
                              Buchungsdatum           n    6 M 1 JJMMTT
                              Währung                 a    3 M 1 Währungsschlüssel gem.
                                                                       ISO 4217
                              Betrag                  d ..15 M 1
                              Option M                                 bei Zwischensaldo
                              Konstante                        M 1 „:62M:“
                              Soll/Haben-Kennung      a    1 M 1 “C” = Credit (Habensaldo)
                                                                       ”D” = Debit (Sollsaldo)
                              Buchungsdatum           n ..6 M 1 JJMMTT = Buchungsdatum
                                                                       des Saldos oder '0' beim ers-
                                                                       ten Auszug
                              Währung                 a    3 M 1 Währungsschlüssel gem.
                                                                       ISO 4217
                              Betrag                  d ..15 M 1
                         :64: Aktueller Valutensaldo           O    1
                              Konstante                        M 1 „:64:“
                              Soll/Haben-Kennung      a    1 M 1 “C” = Credit (Habensaldo)
                                                                       ”D” = Debit (Sollsaldo)
                              Buchungsdatum           n    6 M 1 JJMMTT
                              Währung                 a    3 M 1 Währungsschlüssel gem.
                                                                       ISO 4217
                              Betrag                  d ..15 M 1
                         :65: Zukünftige Valutensal-           O    n
                              den
                              Konstante                        M 1 „:65:“
                              Soll/Haben-Kennung      a    1 M 1 “C” = Credit (Habensaldo)
                                                                       ”D” = Debit (Sollsaldo)
                              Buchungsdatum           n    6 M 1 JJMMTT
                              Währung                 a    3 M 1 Währungsschlüssel gem.
                                                                       ISO 4217
                              Betrag                  d ..15 M 1
                         :86: Mehrzweckfeld                    O    1
                              Konstante                        M 1 „:86:“
                              Freier Text             x    ..  O    6 Es dürfen nur unstrukturierte
                                                          65           Informationen eingestellt
                                                                       werden. Es dürfen keine In-
                                                                       formationen, die auf einzelne
                                                                       Umsätze bezogen sind, ein-
                                                                       gestellt werden.
                                                                       Die Zeilen werden mit
                                                                       <CR><LF> getrennt.
```

## [Seite 196](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=196)

```text
Kapitel:           Version:            Financial Transaction Services (FinTS)
               B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:             Stand:              Kapitel:     S.W.I.F.T.-Formate
           194              20.01.2014 Abschnitt:   MT 940
```

### ♦ Strukturierte Belegung des Feldes 86

```text
                                                   7

  Feld-   Name                               Format   Län- Sta-          An-    Bemerkungen
schlüssel                                              ge  tus           zahl
          Geschäftsvorfall-Code             numerisch   3   M              1    gemäß Anlage
   00     Buchungstext                        alpha   ..27  O              1
   10     Primanoten-Nr.                    alphanum ..10   O              1
                             8
  20-29 Verwendungszweck                    alphanum ..27   O             10
   30     BLZ Auftraggeber/                 numerisch ..12  O              1
          Zahlungsempfänger
   31     Konto-Nr. Auftraggeber/           numerisch     ..24    O        1
          Zahlungsempfänger
  32-33 Name Auftraggeber/                  alphanum      ..27    O        2
          Zahlungsempfänger
   34     Textschlüsselergänzung            numerisch       3     O        1
  60-63 Verwendungszweck                    alphanum      ..27    O        4
```

Das Steuerzeichen "?" steht vor jedem Feldschlüssel.

```text
7
      Die strukturierte Belegung des Mehrzweckfeldes :86: ist freigestellt. Wird jedoch die strukturierte
      Belegung des Feldes :86: genutzt, so dürfen ausschließlich die vom ZKA in der nachfolgenden An-
      lage definierten Geschäftsvorfall-Codes eingestellt werden.
8
      Soweit das Kreditinstitut den Umsatzbetrag auch in Äquivalenzwährung (Euro bei DM-Umsätzen
      und umgekehrt) mitteilt, so wird empfohlen, diesen Betrag in einem der Verwendungszweckfelder
      linksbündig in folgender Formatierung einzustellen:
          /ECMT/3a15num/, wobei
          3a = Äquivalenzwährung gemäß ISO 4217
          15num = Äquivalenzbetrag mit Komma als Dezimalzeichen (gemäß S.W.I.F.T.-Konvention)
      Soweit der Ursprungsumsatzbetrag und Gebührenbetrag nicht in Feld 61/9 eingestellt werden, so
      wird empfohlen, diese Angaben linksbündig in zwei aufeinanderfolgenden Verwendungszweckfel-
      dern einzustellen.
      Beispiel: ?20/OCMT/FRF1000,/?21/CHGS/EUR2,1/
```

## [Seite 197](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=197)

```text
Financial Transaction Services (FinTS)                          Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                      4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                               Stand:                Seite:
Abschnitt:     MT 940                                                    20.01.2014              195
```

### ♦ Beispiel

```text
Folge Sub- Beispiel
      folge
               :20:1234567
               :21:9876543210
               :25:10020030/1234567
               :28C:5/1
               :60F:C011101EUR2187,95
               :61:0111011102DR800,NSTONONREF//55555
               /OCMT/EUR409,03/
               :86:008?00DAUERAUFTRAG?100599?20Miete Nov
               ember?3010020030?31234567
               ?32MUELLER?34339
               :61:0111021102CR3000,NTRFNONREF//55555
               /OCMT/EUR1533,88/
               :86:051?00UEBERWEISUNG?100599?20Gehalt Ok
               tober
               ?21Firma Mustermann GmbH?3050060400?31084
               7564700?32MUELLER?34339
               :62F:C011131EUR4387,95
               -
```

### ♦ Geschäftsvorfallcodes

Der Geschäftsvorfall-Code definiert alle aus der Bankbuchung resultierenden Ge-
schäftsvorfälle in Form eines einheitlichen dreistelligen Schlüssels, der es den Kun-
den ermöglicht, bei der Weiterverarbeitung von Umsatzinformationen eine Um-
setzung in betriebsspezifische Geschäftsvorfallarten durchzuführen.

```text
Aufbau des Geschäftsvorfall-Codes:
       X X X
       |   |    |__________Geschäftsvorfallart
       |   |_____________Geschäftsvorfallart
       |________________Geschäftssparte

       Stelle 1:
       0 = Inlandszahlungsverkehr
       1 = Inlandszahlungsverkehr
       2 = Auslandsgeschäfts
       3 = Wertpapiergeschäft
```

## [Seite 198](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=198)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           196            20.01.2014 Abschnitt:   MT 940

                    4 = Devisengeschäft
                    5 = MAOBE
                    6 = Kreditgeschäft
                    7 = Reserve
                    8 = Sonstige
                    9 = Unstrukturierte Belegung

                    Stellen 2 und 3:
                    siehe nächste Seiten

           Der Geschäftsvorfall-Code ist im MT 940, Feld 86, Stellen 1 bis 3 enthalten. Bei
           Stornobuchungen ist zusätzlich im Feld 61, Subfeld 3, die Belegung RC oder RD er-
           forderlich.

            Code Geschäftsvorfall

            0XX     INLANDSZAHLUNGSVERKEHR
            001     Inhaberscheck (nicht eurocheque)
            002     Orderscheck
            003     DM-Reisescheck
            004     Lastschrift (Abbuchungsverfahren)
            005     Lastschrift (Einzugsermächtigungsverfahren)
            006     sonstige Einzugspapiere
            008     Dauerauftrag Belastung
            009     Retourenhülle (Lastschrift) für Einzugspapier, Rücklastschrift aus Datenträgeraus-
                    tausch, Lastschrift (Rückbelastung) - DTA -
             010    Rückrechnung (Lastschrift) für
                    - Direktrückgabe
                    - nicht eingelösten BSE-Scheck

                    Hülle (Lastschrift) für
                    - angeforderten BSE-Scheck
                    - Neueinreichung eines garantierten BSE-Schecks
                    - Auslieferung einer BSE-Scheckkopie/eines BSE-Originalschecks
                    Ersatzstück für verlorengegangenen Scheck
             011    eurocheque
             012    Zahlungsanweisung zur Verrechnung
             013    EU-Standardüberweisung
             014    Lastschrift für Fremdwährungs-eurocheque / Lastschrift für über die GZS abgewi-
                    ckelte Auslandsschecks
             015    Auslandsüberweisung ohne Meldeteil
             017    Überweisungsauftrag beim neutralen Überweisungs-/Zahlscheinvordruck mit prüfzif-
                    fergesicherten Zuordnungsdaten
             018    Überweisungsauftrag beim neutralen Überweisungs-/Zahlscheinvordruck
             019    Überweisungsauftrag beim neutralen Spenden-Überweisungs-/Zahlscheinvordruck
             020    Überweisungsauftrag
             051    Überweisungsgutschrift
             052    Dauerauftragsgutschrift
             053    Lohn-, Gehalts-, Rentengutschrift
```

## [Seite 199](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=199)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:    MT 940                                                          20.01.2014              197

             Code Geschäftsvorfall

             054   Vermögenswirksame Leistungen
             056   Überweisung öffentlicher Kassen
             058   Bank-an-Bank-Zahlung (Überweisungsgutschrift)
             059   Retourenhülle (Gutschrift) für unanbringliche Überweisung, Gutschrift (Rücküber-
                   weisung) - DTA -
             063   Überweisungsgutschrift - EU-Standardüberweisung
             065   Überweisungsgutschrift (Auslandsüberweisung ohne Meldeteil)
             066   Gutschrift aus Scheckeinreichung E.v. (Exportscheckabwicklung über GZS)
             067   Gutschrift beim neutralen Überweisungs-/Zahlscheinvordruck mit prüfziffergesicher-
                   ten internen Zuordnungsdaten
             068   Gutschrift beim neutralen Überweisungs-/Zahlscheinvordruck EZÜ
             069   Gutschrift beim neutralen Spenden-Überweisungs-/Zahlscheinvordruck EZÜ
             070   Scheckeinreichung
             071   Lastschrifteinreichung
             072   Wechseleinreichung
             073   Wechsel
             074   TC (Scheckbelastung)
             075   Scheck BSE
             076   Telefonauftrag
             077   BTX-Überweisung
             078   Überweisung (Versorgungsbezüge)
             079   Sammler
             080   Gehalt
             081   Vergütung
             082   Einzahlungen
             083   Auszahlungen
             084   BTX-Einzugsauftrag
             087   Überweisungsauftrag mit Festvaluta
             088   Überweisungsgutschrift mit Festvaluta
             089   drahtlicher Überweisungsauftrag mit Festvaluta
             090   drahtliche Überweisungsgutschrift mit Festvaluta
             091   DATA-Einreichung Überweisungen
             092   DATA-Einreichung Lastschriften
             093   Diskont-Wechsel
             094   Rediskont-Wechsel
             095   Aval (Inland)
             096   Kontoübertrag (Soll)
             097   Kontoübertrag (Haben)
             098   GeldKarte (Umsatz Elektronische Geldbörse)
             099   GeldKarte (Händlerprovision für Zahlungsgarantie)

             1XX   INLANDSZAHLUNGSVERKEHR
                   Reserve

             2XX   AUSLANDSGESCHÄFT
             201   Zahlungsauftrag
             202   Auslandsvergütung
             203   Inkasso
             204   Akkreditiv
```

## [Seite 200](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=200)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           198            20.01.2014 Abschnitt:   MT 940
```

| Code | Geschäftsvorfall |
| --- | --- |
| 205 | Aval |
| 206 | Auslandsüberweisung |
| 207 | zunächst frei |
| 208 | Rembourse |
| 209 | Zahlung per Scheck |
| 210 | Zahlung über elektronische Medien |
| 211 | Zahlungseingang über elektronische Medien |
| 212 | Dauerauftrag |
| 213 | Lastschrift-Einzug aus dem Ausland |
| 214 | Dokumenten-Inkasso (Import) |
| 215 | Dokumenten-Inkasso (Export) |
| 216 | Wechsel-Inkasso (Import) |
| 217 | Wechsel-Inkasso (Export) |
| 218 | Import-Akkreditiv |
| 219 | Export-Akkreditiv |
| 220 | Gutschrift e.V. eines Auslands-Schecks |
| 221 | Gutschrift Auslands-Scheck-Inkasso |
| 222 | Belastung Auslands-Scheck |
| 223 | Belastung Auslands-ec-Scheck |
| 224 | Sorten-Ankauf |
| 225 | Sorten-Verkauf |
| 3XX | WERTPAPIERGESCHÄFT |
| 301 | Inkasso |
| 302 | Kupon/Dividenden |
| 303 | Effekten |
| 304 | Übertrag |
| 305 | Namensschuldverschreibung |
| 306 | Schuldschein |
| 307 | Wertpapierzeichnung |
| 308 | Handel von Bezugsrechten |
| 309 | Handel von Bonusrechten |
| 310 | Handel von Optionen |
| 311 | Termingeschäfte |
| 320 | Gebühren für Wertpapiergeschäfte |
| 321 | Depotgebühren |
| 330 | Erträge aus Wertpapieren |
| 340 | Gutschrift für fällige Wertpapiere |
| 399 | Storno |
| 4XX | DEVISENGESCHÄFT |
| 401 | Kassedevisen |
| 402 | Termindevisen |
| 403 | Reisedevisen |
| 404 | Devisenscheck |
| 405 | Finanzinnovationen |
| 406 |  |
| 407 |  |
| 408 |  |

## [Seite 201](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=201)

```text
Financial Transaction Services (FinTS)                   Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                               4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                         Stand:                Seite:
Abschnitt:    MT 940                                              20.01.2014              199
```

| Code | Geschäftsvorfall |
| --- | --- |
| 409 |  |
| 410 |  |
| 411 | Devisenkassa-Kauf |
| 412 | Devisenkassa-Verkauf |
| 413 | Devisentermin-Kauf |
| 414 | Devisentermin-Verkauf |
| 415 | FW-Tagegeld-Aktiv |
| 416 | FW-Tagegeld-Passiv |
| 417 | FW-Termingeld-Aktiv |
| 418 | FW-Termingeld-Passiv |
| 419 | Call-Geld-Aktiv |
| 420 | Call-Geld-Passiv |
| 421 | Optionen |
| 422 | Swap |
| 423 | Edelmetall-Ankauf |
| 424 | Edelmetall-Verkauf |
| 5XX | MAOBE |
| 6XX | KREDITGESCHÄFT |
| 601 | Einzug von Raten/Annuitäten |
| 602 | Überweisung von Raten/Annuitäten |
| 603 | Tilgung |
| 604 | Darlehenszinsen |
| 605 | Darlehenszinsen mit Nebenleistungen |
| 7XX | RESERVE |
| 8XX | SONSTIGE |
| 801 | Scheckkarte |
| 802 | Scheckheft |
| 803 | Depotverwahrung |
| 804 | Dauerauftragsgebühren |
| 805 | Abschluss |
| 806 | Porto/Zustellgebühren |
| 807 | Preise/Spesen |
| 808 | Gebühren |
| 809 | Provisionen |
| 810 | Mahngebühren |
| 811 | Kreditkosten |
| 812 | Stundungszinsen |
| 813 | Disagio |
| 814 | Zinsen |
| 815 | kapitalisierte Zinsen |
| 816 | Zinssatzänderung |
| 817 | Zinsberichtigung |
| 818 | Abbuchung |
| 819 | Bezüge |
| 820 | Übertrag |

## [Seite 202](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=202)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           200            20.01.2014 Abschnitt:   MT 940
```

| Code | Geschäftsvorfall |
| --- | --- |
| 821 | Telefon |
| 822 | Auszahlplan |
| 823 | Festgeld |
| 824 | Leihgeld |
| 825 | Universaldarlehn |
| 826 | dynamisches Sparen |
| 827 | Überschusssparen |
| 828 | Sparbrief |
| 829 | Sparplan |
| 830 | Bonus |
| 831 | alte Rechnung |
| 832 | Hypothek |
| 833 | Cash Concentrating - Buchung Hauptkonten |
| 834 | Cash Concentrating - Avisinformation für Nebenkonten |
| 835 | sonstige nicht definierte GV-Arten |
| 836 | Reklamationsbuchung |
| 888 | Umbuchung wegen Euro-Umstellung |
| 899 | Storno |
| 9XX | UNSTRUKTURIERTER INHALT |
| 997 | Depotaufstellung -> MT 571 |
| 999 | Unstrukturierte Belegung des Mehrzweckfeldes Feld '86' |

## [Seite 203](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=203)

```text
Financial Transaction Services (FinTS)                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                         4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                  Stand:                Seite:
Abschnitt:     MT 940                                                       20.01.2014              201
```

### C.8.2 Version: SRG 2001/ Anpassung an das DFÜ-Abkommen 1.1

„Transaction Report“; basiert auf S.W.I.F.T. Standards Release Guide 2001 (keine
Änderungen im SRG 2002)

### ♦ Übersicht

```text
(ohne konstante Felder)
    Folge Sub- Tag Sta- Inhalt
          folge       tus
                 :20: M Auftragsreferenznummer
                 :21: O Bezugsreferenznummer
                 :25: M Kontobezeichnung
                :28C: M Auszugsnummer
                :60a: M Anfangssaldo
                       O Wiederholungszyklus
                 :61: O Umsatz
                 :86: O Mehrzweckfeld
                :62a: M Schlusssaldo
                 :64: O Aktueller Valutensaldo
                 :65: O Zukünftige Valutensalden
                 :86: O Mehrzweckfeld
```

### ♦ Belegungsrichtlinien

```text
Fol- Sub- Tag Name                  For- Län Sta- An- Inhalt/Bemerkungen
 ge folge                           mat ge tus zahl
          :20: Auftragsreferenznum-           M 1
               mer
               Konstante                      M 1 „:20:“
               Referenz              x ..16 M 1 Referenznummer, die vom
                                                      Sender als eindeutige Ken-
                                                      nung für die Nachricht verge-
                                                      ben wurde (z.B. als Referenz
                                                      auf stornierte Nachrichten).
                                                      Die Referenz darf nicht mit "/"
                                                      starten oder enden; darf nicht
                                                      "//" enthalten
          :21: Bezugsreferenznum-             O 1
               mer
               Konstante                      M 1 „:21:“
               Referenz              x ..16 M 1 Bezugsreferenz oder
                                                      „NONREF“
                                                      Die Referenz darf nicht mit "/"
                                                      starten oder enden; darf nicht
                                                      "//" enthalten
          :25: Kontobezeichnung               M 1
               Konstante                      M 1 „:25:“
```

## [Seite 204](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=204)

```text
Kapitel:           Version:            Financial Transaction Services (FinTS)
               B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:             Stand:              Kapitel:     S.W.I.F.T.-Formate
           202              20.01.2014 Abschnitt:   MT 940

               Fol- Sub- Tag Name                           For- Län Sta- An- Inhalt/Bemerkungen
                ge folge                                    mat ge tus zahl
                             Bank                            x ..35 M 1 BLZ/Konto-Nr. oder
                                                                                              9
                                                                              BIC/Konto-Nr.
                                                                                          1
                                                                              oder IBAN
                                                                              wobei
                                                                              Konto-Nr. = max. 23 Stellen
                                                                              (ggf. mit Währung)
                                                                              BLZ = 8-stell. Bankleitzahl
                                                                              BIC = max. 11-stell.
                                                                              SWIFT-Code
                              :28C: Auszugsnummer                     M 1
                                    Konstante                         M 1 „:28C:“
                                    Auszugsnummer            n ..5 M 1 falls eine Auszugsnummer
                                                                              nicht unterstützt wird, ist „0“
                                                                              einzustellen
                                    Konstante                         C    1 „/“, falls Blattnummer belegt
                                    Blattnummer              n ..5 O 1 beginnend mit „1“
                              :60a: Anfangssaldo                      M 1
                                    Option F                                  bei Anfangssaldo
                                    Konstante                         M 1 „:60F:“
                                    Soll/Haben-Kennung       a    1 M 1 “C” = Credit (Habensaldo)
                                                                              ”D” = Debit (Sollsaldo)
                                   Buchungsdatum             n ..6 M 1 JJMMTT = Buchungsdatum
                                                                              des Saldos oder '000000'
                                                                              beim ersten Auszug
                                   Währung                   a    3 M 1 Währungsschlüssel gem.
                                                                              ISO 4217
                                   Betrag                    d ..15 M 1
                                   Option M                                   bei Zwischensaldo
                                   Konstante                          M 1 „:60M:“
                                   Soll/Haben-Kennung        a    1 M 1 “C” = Credit (Habensaldo)
                                                                              ”D” = Debit (Sollsaldo)
                                   Buchungsdatum             n    6 M 1 JJMMTT = Buchungsdatum
                                                                              des Saldos oder '000000'
                                                                              beim ersten Auszug
                                   Währung                   a    3 M 1 Währungsschlüssel gem.
                                                                              ISO 4217
                                   Betrag                    d ..15 M 1

           9
                Bedürfen der besonderen Abstimmung zwischen Kunde und Bank. Bei Bedarf ist vom Kreditinstitut
                zu prüfen, inwieweit für den jeweiligen Kunden die Umstellung erfolgen kann. Der Kunde hat ggf.
                Anpassungen an seinem Electronic Banking Produkt vorzunehmen.
```

## [Seite 205](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=205)

```text
Financial Transaction Services (FinTS)                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                         4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                  Stand:                Seite:
Abschnitt:     MT 940                                                       20.01.2014              203

             Fol- Sub- Tag Name                   For- Län Sta- An- Inhalt/Bemerkungen
              ge folge                             mat ge tus zahl
             ↓ Beginn des Wiederholungszyklus gemäß S.W.I.F.T.
                        :61: Umsatz                          O   1
                             Konstante                       M 1 „:61:“
                             Datum                  n   6 M 1 Valuta (JJMMTT)
                             Buchungsdatum          n   4 O      1 MMTT
                             Soll/Haben-Kennung     a ..2 M 1 „C“ = Haben
                                                                    „D“ = Soll
                                                                    „RC“ = Storno Haben
                                                                    „RD“ = Storno Soll
                             Währungsart            a   1 O      1 dritte Stelle der Währungs-
                                                                    bezeichnung, falls sie zur Un-
                                                                    terscheidung notwendig ist
                             Betrag                 d ..15 M 1 in Kontowährung
                             Konstante              a   1 M 1 „N“
                             Buchungsschlüssel      c   3 M 1 Codes:
                                                                    „BOE“ = Bill of exchange
                                                                    (Sichttratte)
                                                                    „BRF“ = Brokerage fee
                                                                    (Wertpapierprovision)
                                                                    „CHG“ = Gebühren und an-
                                                                    dere Auslagen
                                                                    „CHK“ = Schecks
                                                                    „CLR“ = Geldbriefe/ Scheck-
                                                                    einreichungen
                                                                    „CMI“ = Posten für Cash Ma-
                                                                    nagement – Keine Einzelhei-
                                                                    ten
                                                                    „CMN“ = Posten für Cash
                                                                    Management – Notional Pool-
                                                                    ing
                                                                    „CMS“ = Posten für Cash
                                                                    Management – Sweeping
                                                                    „CMT“ = Posten für Cash
                                                                    Management – Topping
                                                                    „CMZ“ = Posten für Cash
                                                                    Management – Zero balan-
                                                                    cing
                                                                    „COL“ = Inkassi (bei Angabe
                                                                    eines Hauptbetrages)
                                                                    „COM“ = Provision
                                                                    „DCR“ = Dokumentenakkre-
                                                                    ditiv (bei Angabe eines
                                                                    Hauptbetrages)
                                                                    „DDT“ = Lastschriftposten
                                                                    „DIV“ = Dividenden-Be-
                                                                    zugsrechte
                                                                    „EQA“ = Equivalent amount
                                                                    (Gegenwertverrechnung)
                                                                    „ECK“ = Eurocheques
                                                                    „FEX“ = Foreign exchange
                                                                    (Devisenhandel)
                                                                    „INT“ = Interest (Zinsen)
```

## [Seite 206](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=206)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     S.W.I.F.T.-Formate
           204               20.01.2014 Abschnitt:   MT 940

            Fol- Sub- Tag Name                            For- Län Sta- An- Inhalt/Bemerkungen
             ge folge                                      mat ge tus zahl
                                                                            „LBX“ = Schließfach
                                                                            „LDP“ = Loan deposit (Darle-
                                                                            hen)
                                                                            „MSC“ = Miscellaneous (Ver-
                                                                            schiedenes)
                                                                            „RTI“ = Returned item (Rück-
                                                                            buchung)
                                                                            „SEC“ = Wertpapiere (bei
                                                                            Angabe eines Hauptbetra-
                                                                            ges)
                                                                            „STO“ = Standing order
                                                                            (Dauerauftrag)
                                                                            „TCK“ = Reiseschecks
                                                                            „TRF“ = Transfer (Übertrag)
                                                                            „VDA“ = Berichtigung des
                                                                            Wertstellungsdatums (wenn
                                                                            eine Buchung unter einem
                                                                            falschen Datum ausgeführt
                                                                            wurde, wird dieser Code für
                                                                            die Korrektur verwendet - es
                                                                            folgt die korrekte Buchung
                                                                            mit dem entsprechenden
                                                                            Code)
                                    Referenz                x ..16 M 1 Kundenreferenz. Bei Nicht-
                                                                            belegung wird „NONREF„
                                                                            eingestellt, zum Beispiel bei
                                                                            Schecknummer oder DTA-
                                                                            Satz A, Feld 10
                                    Konstante                       C    1 „//“, falls Bankreferenz vor-
                                                                            handen
                                    Bankreferenz            x ..16 O     1 Bankreferenz (z.B. bei DTA:
                                                                            Feld 6b)
                                    Konstante                       C    1 <CR><LF>, falls „Weitere In-
                                                                            formationen“ vorhanden
                                    Weitere Informationen/ x ..34 O      1 Währungsart und Umsatz-
                                    Ursprungsbetrag und                     betrag in Ursprungswährung
                                                   10
                                    Gebührenbetrag                          (original currency amount) in
                                                                            folgendem Format:
                                                                            /OCMT/3a..15d/
                                                                            sowie Währungsart und Ge-
                                                                            bührenbetrag (charges) in
                                                                            folgendem Format:
                                                                            /CHGS/3a..15d/
                                                                            3a = 3-stelliger Währungs-
                                                                            code gemäß ISO 4217
                                                                            ..15d = Betrag mit Komma als
                                                                            Dezimalzeichen (gemäß
                                                                            S.W.I.F.T.-Konvention)

           10
                 Die Belegung des Feldes wird empfohlen, wenn Ursprungswährung und Kontowährung voneinan-
                 der abweichen. Falls die Länge des Feldes nicht ausreicht, können die Angaben auch in Feld 86
                 eingestellt werden. In jedem Fall sind Originalbetrag und - falls vorhanden - Gebührenbetrag in
                 dasselbe Feld einzustellen.
```

## [Seite 207](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=207)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                    Stand:                Seite:
Abschnitt:     MT 940                                                         20.01.2014              205

             Fol- Sub- Tag Name                      For- Län Sta- An- Inhalt/Bemerkungen
              ge folge                               mat ge tus zahl
                       :86: Mehrzweckfeld                      O    1
                            Konstante                          M 1 „:86:“
                            Freier Text               x    .. M 6 siehe Belegungsrichtlinien
                                                          65           des MT 940 einschließlich
                                                                       der zugehörigen Geschäfts-
                                                                       vorfallcodes
                                                                       Die Zeilen werden mit
                                                                       <CR><LF> getrennt.
             ↑ Ende des Wiederholungszyklus gemäß S.W.I.F.T.
                        :62a: Schlusssaldo                     M 1
                              Option F                                 bei Schlusssaldo
                              Konstante                        M 1 „:62F“
                              Soll/Haben-Kennung      a    1 M 1 “C” = Credit (Habensaldo)
                                                                       ”D” = Debit (Sollsaldo)
                              Buchungsdatum           n    6 M 1 JJMMTT
                              Währung                 a    3 M 1 Währungsschlüssel gem.
                                                                       ISO 4217
                              Betrag                  d ..15 M 1
                              Option M                                 bei Zwischensaldo
                              Konstante                        M 1 „:62M“
                              Soll/Haben-Kennung      a    1 M 1 “C” = Credit (Habensaldo)
                                                                       ”D” = Debit (Sollsaldo)
                              Buchungsdatum           n ..6 M 1 JJMMTT = Buchungsdatum
                                                                       des Saldos oder '0' beim ers-
                                                                       ten Auszug
                              Währung                 a    3 M 1 Währungsschlüssel gem.
                                                                       ISO 4217
                              Betrag                  d ..15 M 1
                         :64: Aktueller Valutensaldo           O    1
                              Konstante                        M 1 „:64:“
                              Soll/Haben-Kennung      a    1 M 1 “C” = Credit (Habensaldo)
                                                                       ”D” = Debit (Sollsaldo)
                              Buchungsdatum           n    6 M 1 JJMMTT
                              Währung                 a    3 M 1 Währungsschlüssel gem.
                                                                       ISO 4217
                              Betrag                  d ..15 M 1
                         :65: Zukünftige Valutensal-           O    n
                              den
                              Konstante                        M 1 „:65:“
                              Soll/Haben-Kennung      a    1 M 1 “C” = Credit (Habensaldo)
                                                                       ”D” = Debit (Sollsaldo)
                              Buchungsdatum           n    6 M 1 JJMMTT
                              Währung                 a    3 M 1 Währungsschlüssel gem.
                                                                       ISO 4217
                              Betrag                  d ..15 M 1
                         :86: Mehrzweckfeld                    O    1
                              Konstante                        M 1 „:86:“
```

## [Seite 208](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=208)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     S.W.I.F.T.-Formate
           206               20.01.2014 Abschnitt:   MT 940

            Fol- Sub- Tag Name                               For- Län Sta- An- Inhalt/Bemerkungen
             ge folge                                        mat ge tus zahl
                          Freier Text                         x    ..  O    6 Es dürfen nur unstrukturierte
                                                                  65           Informationen eingestellt
                                                                               werden. Es dürfen keine In-
                                                                               formationen, die auf einzelne
                                                                               Umsätze bezogen sind, ein-
                                                                               gestellt werden.
                                                                               Die Zeilen werden mit
                                                                               <CR><LF> getrennt.
```

### ♦ Strukturierte Belegung des Feldes 86<sup>11</sup>

```text
  Feld-   Name                               Format  Län- Sta-          An-    Bemerkungen
schlüssel                                             ge  tus           zahl
          Geschäftsvorfall-Code            numerisch   3   M              1    gemäß Anlage
   00     Buchungstext                       alpha   ..27  O              1
   10     Primanoten-Nr.                   alphanum ..10   O              1
                             12
  20-29 Verwendungszweck                   alphanum ..27   O             10
   30     BLZ Auftraggeber/                numerisch ..12  O              1
          Zahlungsempfänger
   31     Konto-Nr. Auftraggeber/          numerisch     ..24    O        1
          Zahlungsempfänger
  32-33 Name Auftraggeber/                  alphanum     ..27    O        2
          Zahlungsempfänger
   34     Textschlüsselergänzung           numerisch       3     O        1
  60-63 Verwendungszweck                   alphanum      ..27    O        4
```

Das Steuerzeichen "?" steht vor jedem Feldschlüssel.

```text
11
      Die strukturierte Belegung des Mehrzweckfeldes :86: ist freigestellt. Wird jedoch die strukturierte
      Belegung des Feldes :86: genutzt, so dürfen ausschließlich die vom ZKA in der nachfolgenden An-
      lage definierten Geschäftsvorfall-Codes eingestellt werden. Hinweis: Bei voller Belegung wird die
      maximale Feldlänge von 6 X 65 Zeichen überschritten (die Nutzung aller Optionen inkl. Steuerzei-
      chen benötigt 568 Zeichen). Dies bedarf der bilateralen Absprache zwischen Kunde und Bank.
12
      Soweit das Kreditinstitut den Umsatzbetrag auch in Äquivalenzwährung (Euro bei DM-Umsätzen
      und umgekehrt) mitteilt, so wird empfohlen, diesen Betrag in einem der Verwendungszweckfelder
      linksbündig in folgender Formatierung einzustellen:
          /OCMT/3a15num/, wobei
          3a = Äquivalenzwährung gemäß ISO 4217
          15num = Äquivalenzbetrag mit Komma als Dezimalzeichen (gemäß S.W.I.F.T.-Konvention)
      Soweit der Ursprungsumsatzbetrag und Gebührenbetrag nicht in Feld 61/9 eingestellt werden, so
      wird empfohlen, diese Angaben linksbündig in zwei aufeinanderfolgenden Verwendungszweckfel-
      dern einzustellen.
      Beispiel: ?20/OCMT/FRF1000,/?21/CHGS/EUR2,1/
```

## [Seite 209](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=209)

```text
Financial Transaction Services (FinTS)                          Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                      4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                               Stand:                Seite:
Abschnitt:     MT 940                                                    20.01.2014              207
```

### ♦ Beispiel

```text
Folge Sub- Beispiel
      folge
               :20:1234567
               :21:9876543210
               :25:10020030/1234567
               :28C:5/1
               :60F:C011101EUR2187,95
               :61:0111011102DR800,NSTONONREF//55555
               /OCMT/EUR409,03/
               :86:008?00DAUERAUFTRAG?100599?20Miete Nov
               ember?3010020030?31234567
               ?32MUELLER?34339
               :61:0111021102CR3000,NTRFNONREF//55555
               /OCMT/EUR1533,88/
               :86:051?00UEBERWEISUNG?100599?20Gehalt Ok
               tober
               ?21Firma Mustermann GmbH?3050060400?31084
               7564700?32MUELLER?34339
               :62F:C011131EUR4387,95
               -
```

### ♦ Geschäftsvorfallcodes

Der Geschäftsvorfall-Code definiert alle aus der Bankbuchung resultierenden Ge-
schäftsvorfälle in Form eines einheitlichen dreistelligen Schlüssels, der es den Kun-
den ermöglicht, bei der Weiterverarbeitung von Umsatzinformationen eine Um-
setzung in betriebsspezifische Geschäftsvorfallarten durchzuführen.

```text
Aufbau des Geschäftsvorfall-Codes:
       X X X
       |   |    |__________Geschäftsvorfallart
       |   |_____________Geschäftsvorfallart
       |________________Geschäftssparte

       Stelle 1:
       0 = Inlandszahlungsverkehr
       1 = Inlandszahlungsverkehr
       2 = Auslandsgeschäfts
       3 = Wertpapiergeschäft
```

## [Seite 210](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=210)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           208            20.01.2014 Abschnitt:   MT 940

                    4 = Devisengeschäft
                    5 = MAOBE
                    6 = Kreditgeschäft
                    7 = Reserve
                    8 = Sonstige
                    9 = Unstrukturierte Belegung

                    Stellen 2 und 3:
                    siehe nächste Seiten

           Der Geschäftsvorfall-Code ist im MT 940, Feld 86, Stellen 1 bis 3 enthalten. Bei
           Stornobuchungen ist zusätzlich im Feld 61, Subfeld 3, die Belegung RC oder RD er-
           forderlich.

            Code Geschäftsvorfall

            0XX     INLANDSZAHLUNGSVERKEHR
            001     Inhaberscheck (nicht eurocheque)
            002     Orderscheck
            003     DM-Reisescheck
            004     Lastschrift (Abbuchungsverfahren)
            005     Lastschrift (Einzugsermächtigungsverfahren)
            006     sonstige Einzugspapiere
            008     Dauerauftrag Belastung
            009     Retourenhülle (Lastschrift) für Einzugspapier, Rücklastschrift aus Datenträgeraus-
                    tausch, Lastschrift (Rückbelastung) - DTA -
             010    Rückrechnung (Lastschrift) für
                    - Direktrückgabe
                    - nicht eingelösten BSE-Scheck

                    Hülle (Lastschrift) für
                    - angeforderten BSE-Scheck
                    - Neueinreichung eines garantierten BSE-Schecks
                    - Auslieferung einer BSE-Scheckkopie/eines BSE-Originalschecks
                    Ersatzstück für verlorengegangenen Scheck
             011    eurocheque
             012    Zahlungsanweisung zur Verrechnung
             013    EU-Standardüberweisung
             014    Lastschrift für Fremdwährungs-eurocheque / Lastschrift für über die GZS abgewi-
                    ckelte Auslandsschecks
             015    Auslandsüberweisung ohne Meldeteil
             017    Überweisungsauftrag beim neutralen Überweisungs-/Zahlscheinvordruck mit prüfzif-
                    fergesicherten Zuordnungsdaten
             018    Überweisungsauftrag beim neutralen Überweisungs-/Zahlscheinvordruck
             019    Überweisungsauftrag beim neutralen Spenden-Überweisungs-/Zahlscheinvordruck
             020    Überweisungsauftrag
             051    Überweisungsgutschrift
             052    Dauerauftragsgutschrift
             053    Lohn-, Gehalts-, Rentengutschrift
```

## [Seite 211](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=211)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:    MT 940                                                          20.01.2014              209

             Code Geschäftsvorfall

             054   Vermögenswirksame Leistungen
             056   Überweisung öffentlicher Kassen
             058   Bank-an-Bank-Zahlung (Überweisungsgutschrift)
             059   Retourenhülle (Gutschrift) für unanbringliche Überweisung, Gutschrift (Rücküber-
                   weisung) - DTA -
             063   Überweisungsgutschrift-EU-Standardüberweisung
             065   Überweisungsgutschrift (Auslandsüberweisung ohne Meldeteil)
             066   Gutschrift aus Scheckeinreichung E.v. (Exportscheckabwicklung über GZS)
             067   Gutschrift beim neutralen Überweisungs-/Zahlscheinvordruck mit prüfziffergesicher-
                   ten internen Zuordnungsdaten
             068   Gutschrift beim neutralen Überweisungs-/Zahlscheinvordruck EZÜ
             069   Gutschrift beim neutralen Spenden-Überweisungs-/Zahlscheinvordruck EZÜ
             070   Scheckeinreichung
             071   Lastschrifteinreichung
             072   Wechseleinreichung
             073   Wechsel
             074   TC (Scheckbelastung)
             075   Scheck BSE
             076   Telefonauftrag
             077   BTX-Überweisung
             078   Überweisung (Versorgungsbezüge)
             079   Sammler
             080   Gehalt
             081   Vergütung
             082   Einzahlungen
             083   Auszahlungen
             084   BTX-Einzugsauftrag
             087   Überweisungsauftrag mit Festvaluta
             088   Überweisungsgutschrift mit Festvaluta
             089   drahtlicher Überweisungsauftrag mit Festvaluta
             090   drahtliche Überweisungsgutschrift mit Festvaluta
             091   DATA-Einreichung Überweisungen
             092   DATA-Einreichung Lastschriften
             093   Diskont-Wechsel
             094   Rediskont-Wechsel
             095   Aval (Inland)
             096   Kontoübertrag (Soll)
             097   Kontoübertrag (Haben)
             098   GeldKarte (Umsatz Elektronische Geldbörse)
             099   GeldKarte (Händlerprovision für Zahlungsgarantie)

             1XX   INLANDSZAHLUNGSVERKEHR
                   Reserve

             2XX   AUSLANDSGESCHÄFT
             201   Zahlungsauftrag
             202   Auslandsvergütung
             203   Inkasso
             204   Akkreditiv
```

## [Seite 212](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=212)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           210            20.01.2014 Abschnitt:   MT 940
```

| Code | Geschäftsvorfall |
| --- | --- |
| 205 | Aval |
| 206 | Auslandsüberweisung |
| 207 | zunächst frei |
| 208 | Rembourse |
| 209 | Zahlung per Scheck |
| 210 | Zahlung über elektronische Medien |
| 211 | Zahlungseingang über elektronische Medien |
| 212 | Dauerauftrag |
| 213 | Lastschrift-Einzug aus dem Ausland |
| 214 | Dokumenten-Inkasso (Import) |
| 215 | Dokumenten-Inkasso (Export) |
| 216 | Wechsel-Inkasso (Import) |
| 217 | Wechsel-Inkasso (Export) |
| 218 | Import-Akkreditiv |
| 219 | Export-Akkreditiv |
| 220 | Gutschrift e.V. eines Auslands-Schecks |
| 221 | Gutschrift Auslands-Scheck-Inkasso |
| 222 | Belastung Auslands-Scheck |
| 223 | Belastung Auslands-ec-Scheck |
| 224 | Sorten-Ankauf |
| 225 | Sorten-Verkauf |
| 3XX | WERTPAPIERGESCHÄFT |
| 301 | Inkasso |
| 302 | Kupon/Dividenden |
| 303 | Effekten |
| 304 | Übertrag |
| 305 | Namensschuldverschreibung |
| 306 | Schuldschein |
| 307 | Wertpapierzeichnung |
| 308 | Handel von Bezugsrechten |
| 309 | Handel von Bonusrechten |
| 310 | Handel von Optionen |
| 311 | Termingeschäfte |
| 320 | Gebühren für Wertpapiergeschäfte |
| 321 | Depotgebühren |
| 330 | Erträge aus Wertpapieren |
| 340 | Gutschrift für fällige Wertpapiere |
| 399 | Storno |
| 4XX | DEVISENGESCHÄFT |
| 401 | Kassedevisen |
| 402 | Termindevisen |
| 403 | Reisedevisen |
| 404 | Devisenscheck |
| 405 | Finanzinnovationen |
| 406 |  |
| 407 |  |
| 408 |  |

## [Seite 213](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=213)

```text
Financial Transaction Services (FinTS)                   Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                               4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                         Stand:                Seite:
Abschnitt:    MT 940                                              20.01.2014              211
```

| Code | Geschäftsvorfall |
| --- | --- |
| 409 |  |
| 410 |  |
| 411 | Devisenkassa-Kauf |
| 412 | Devisenkassa-Verkauf |
| 413 | Devisentermin-Kauf |
| 414 | Devisentermin-Verkauf |
| 415 | FW-Tagegeld-Aktiv |
| 416 | FW-Tagegeld-Passiv |
| 417 | FW-Termingeld-Aktiv |
| 418 | FW-Termingeld-Passiv |
| 419 | Call-Geld-Aktiv |
| 420 | Call-Geld-Passiv |
| 421 | Optionen |
| 422 | Swap |
| 423 | Edelmetall-Ankauf |
| 424 | Edelmetall-Verkauf |
| 5XX | MAOBE |
| 6XX | KREDITGESCHÄFT |
| 601 | Einzug von Raten/Annuitäten |
| 602 | Überweisung von Raten/Annuitäten |
| 603 | Tilgung |
| 604 | Darlehenszinsen |
| 605 | Darlehenszinsen mit Nebenleistungen |
| 7XX | RESERVE |
| 8XX | SONSTIGE |
| 801 | Scheckkarte |
| 802 | Scheckheft |
| 803 | Depotverwahrung |
| 804 | Dauerauftragsgebühren |
| 805 | Abschluss |
| 806 | Porto/Zustellgebühren |
| 807 | Preise/Spesen |
| 808 | Gebühren |
| 809 | Provisionen |
| 810 | Mahngebühren |
| 811 | Kreditkosten |
| 812 | Stundungszinsen |
| 813 | Disagio |
| 814 | Zinsen |
| 815 | kapitalisierte Zinsen |
| 816 | Zinssatzänderung |
| 817 | Zinsberichtigung |
| 818 | Abbuchung |
| 819 | Bezüge |
| 820 | Übertrag |

## [Seite 214](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=214)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           212            20.01.2014 Abschnitt:   MT 940
```

| Code | Geschäftsvorfall |
| --- | --- |
| 821 | Telefon |
| 822 | Auszahlplan |
| 823 | Festgeld |
| 824 | Leihgeld |
| 825 | Universaldarlehn |
| 826 | dynamisches Sparen |
| 827 | Überschusssparen |
| 828 | Sparbrief |
| 829 | Sparplan |
| 830 | Bonus |
| 831 | alte Rechnung |
| 832 | Hypothek |
| 833 | Cash Concentrating - Buchung Hauptkonten |
| 834 | Cash Concentrating - Avisinformation für Nebenkonten |
| 835 | sonstige nicht definierte GV-Arten |
| 836 | Reklamationsbuchung |
| 888 | Umbuchung wegen Euro-Umstellung |
| 899 | Storno |
| 9XX | UNSTRUKTURIERTER INHALT |
| 997 | Depotaufstellung -> MT 571 |
| 999 | Unstrukturierte Belegung des Mehrzweckfeldes Feld '86' |

## [Seite 215](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=215)

```text
Financial Transaction Services (FinTS)                                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                         4.1 FV                B
Kapitel:           S.W.I.F.T.-Formate                                              Stand:                Seite:
Abschnitt:         MT 940                                                                   20.01.2014              213
```

### C.8.3 Version: SRG 2001/ Anpassung an das SEPA-Datenformat

„Transaction Report“; basiert auf S.W.I.F.T. Standards Release Guide 2001 (keine
Änderungen im SRG 2002)

### ♦ Übersicht

```text
(ohne konstante Felder)
    Folge Sub- Tag Sta- Inhalt
          folge    tus
                             13

                      :20: M      Auftragsreferenznummer
                      :21: O      Bezugsreferenznummer
                      :25: M      Kontobezeichnung
                     :28C: M      Auszugsnummer
                     :60a: M      Anfangssaldo
                           O      Wiederholungszyklus
                      :61: O      Umsatz
                      :86: O      Mehrzweckfeld
                     :62a: M      Schlusssaldo
                      :64: O      Aktueller Valutensaldo
                      :65: O      Zukünftige Valutensalden
                      :86: O      Mehrzweckfeld
```

### ♦ Belegungsrichtlinien

```text
 Fol- Sub- Tag Name                                For- Län Sta- An- Inhalt/Bemerkungen
  ge folge                                         mat ge tus zahl
                                                     14

                  :20: Auftragsreferenznum-                     M     1
                       mer
                       Konstante                               M      1 „:20:“
                       Referenz                      x    ..16 M      1 Referenznummer, die vom
                                                                        Sender als eindeutige Ken-
                                                                        nung für die Nachricht verge-
                                                                        ben wurde (z.B. als Referenz
                                                                        auf stornierte Nachrichten).
                                                                        Die Referenz darf nicht mit "/"
                                                                        starten oder enden; darf nicht
                                                                        "//" enthalten
                  :21: Bezugsreferenznum-                       O     1
                       mer
                       Konstante                               M      1 „:21:“
                       Referenz                      x    ..16 M      1 Bezugsreferenz oder

13
     M = Pflichtfeld, O = Kannfeld, C = Konditionalfeld
14
     a = alpha (erlaubt sind „A“-„Z“), c = character (erlaubt sind „A“-„Z“ und „0“-„9“), d = dezimal (Fließ-
      kommazahl, der Vorkommaanteil muss wenigstens ein Zeichen enthalten, ein Dezimalkomma ist
      Pflicht und in der maximalen Länge enthalten), n = nummerisch (erlaubt sind die Ziffern 0-9), x =
      alphanummerisch (erlaubt sind alle Zeichen aus dem SWIFT-Zeichensatz)
```

## [Seite 216](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=216)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           214            20.01.2014 Abschnitt:   MT 940

            Fol- Sub- Tag Name                            For- Län Sta- An- Inhalt/Bemerkungen
             ge folge                                     mat ge tus zahl
                                                           14

                                                                              „NONREF“
                                                                              Die Referenz darf nicht mit "/"
                                                                              starten oder enden; darf nicht
                                                                              "//" enthalten
                            :25: Kontobezeichnung                    M     1
                                 Konstante                           M     1 „:25:“
                                 Bank                      x    ..35 M     1 BLZ/Konto-Nr.
                                                                                                 15
                                                                             oder BIC/Konto-Nr.
                                                                                        1
                                                                             oder IBAN
                                                                             wobei
                                                                             Konto-Nr. = max. 23 Stellen
                                                                             (ggf. mit Währung)
                                                                             BLZ = 8-stell. Bankleitzahl
                                                                             BIC = max. 11-stell. SWIFT-
                                                                             Code

                            :28C: Auszugsnummer                        M   1
                                  Konstante                            M   1 „:28C:“
                                  Auszugsnummer            n    ..5    M   1 falls eine Auszugsnummer
                                                                             nicht unterstützt wird, ist „0“
                                                                             einzustellen
                                  Konstante                            C   1 „/“, falls Blattnummer belegt
                                  Blattnummer              n    ..5    O   1 beginnend mit „1“
                            :60a: Anfangssaldo                         M   1
                                  Option F                                   bei Anfangssaldo
                                  Konstante                            M   1 „:60F:“
                                  Soll/Haben-Kennung       a    1      M   1 “C” = Credit (Habensaldo)
                                                                             ”D” = Debit (Sollsaldo)
                                 Buchungsdatum             n    ..6    M   1 JJMMTT = Buchungsdatum
                                                                             des Saldos oder '000000'
                                                                             beim ersten Auszug
                                 Währung                   a    3      M   1 Währungsschlüssel gem.
                                                                             ISO 4217
                                 Betrag                    d    ..15 M     1
                                 Option M                                    bei Zwischensaldo
                                 Konstante                             M   1 „:60M:“
                                 Soll/Haben-Kennung        a    1      M   1 “C” = Credit (Habensaldo)
                                                                             ”D” = Debit (Sollsaldo)
                                 Buchungsdatum             n    6      M   1 JJMMTT = Buchungsdatum
                                                                             des Saldos oder '000000'
                                                                             beim ersten Auszug
                                 Währung                   a    3      M   1 Währungsschlüssel gem.
                                                                             ISO 4217
                                 Betrag                    d    ..15 M     1

15
  Bedürfen der besonderen Abstimmung zwischen Kunde und Bank.
Bei Bedarf ist vom Kreditinstitut zu prüfen, inwieweit für den jeweiligen Kunden die Umstellung erfolgen
kann. Der Kunde hat ggf. Anpassungen an seinem Electronic Banking Produkt vorzunehmen.
```

## [Seite 217](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=217)

```text
Financial Transaction Services (FinTS)                                        Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                    4.1 FV               B
Kapitel:          S.W.I.F.T.-Formate                                          Stand:                Seite:
Abschnitt:        MT 940                                                               20.01.2014              215

              Fol- Sub- Tag Name                            For- Län Sta- An- Inhalt/Bemerkungen
               ge folge                                     mat ge tus zahl
                                                             14

              ↓ Beginn des Wiederholungszyklus gemäß S.W.I.F.T.
                         :61: Umsatz                          O              1
                              Konstante                       M              1 „:61:“
                              Datum                  n   6 M                 1 Valuta (JJMMTT)

                                                                                  Gemäß EPC-Regelwerk zur
                                                                                 SEPA Direct Debit:
                                                                                 Fälligkeitsdatum des Einzugs
                                                                                 (Due Date). Soweit das Fäl-
                                                                                 ligkeitsdatum kein TARGET-
                                                                                 Geschäftstag ist, ist das Da-
                                                                                 tum Valuta der dem Due
                                                                                 Date folgende TARGET-
                                                                                 Geschäftstag.
                                   Buchungsdatum              n    4    O    1   MMTT
                                   Soll/Haben-Kennung         a   ..2   M    1   „C“ = Haben
                                                                                 „D“ = Soll
                                                                                 „RC“ = Storno Haben
                                                                                 „RD“ = Storno Soll
                                   Währungsart                a    1    O    1   dritte Stelle der Währungs-
                                                                                 bezeichnung, falls sie zur Un-
                                                                                 terscheidung notwendig ist
                                   Betrag                     d   ..15 M     1   in Kontowährung
                                   Konstante                  a     1 M      1   „N“
                                   Buchungsschlüssel          c     3 M      1   siehe Tabelle „Buchungs-
                                                                                 schlüssel“
                                   Referenz                   x   ..16 M     1   Kundenreferenz. Bei Nicht-
                                                                                 belegung wird „NONREF„
                                                                                 eingestellt, zum Beispiel bei
                                                                                 Schecknummer oder DTA-
                                                                                 Satz A, Feld 10

                                                                                 Wenn „KREF+“ eingestellt ist,
                                                                                 dann erfolgt die Angabe der
                                                                                 Referenznummer in Tag :86:
                                                                                 .

                                   Konstante                            C    1 „//“, falls Bankreferenz vor-
                                                                               handen
                                   Bankreferenz               x   ..16 O     1 Bankreferenz (z.B. bei DTA:
                                                                               Feld 6b)
                                   Konstante                            C    1 <CR><LF>, falls „Weitere In-
                                                                               formationen“ vorhanden
                                   Weitere Informationen/     x   ..34 O     1 Währungsart und Umsatz-
                                   Ursprungsbetrag und                         betrag in Ursprungswährung
                                                  16
                                   Gebührenbetrag                              (original currency amount) in

             16
                  Die Belegung des Feldes wird empfohlen, wenn Ursprungswährung und Kontowährung voneinan-
                  der abweichen. Falls die Länge des Feldes nicht ausreicht, können die Angaben auch in Feld 86
                  eingestellt werden. In jedem Fall sind Originalbetrag und - falls vorhanden - Gebührenbetrag in
                  dasselbe Feld einzustellen.
```

## [Seite 218](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=218)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           216            20.01.2014 Abschnitt:   MT 940

            Fol- Sub- Tag Name                            For- Län Sta- An- Inhalt/Bemerkungen
             ge folge                                     mat ge tus zahl
                                                           14

                                                                               folgendem Format:
                                                                               /OCMT/3a..15d/
                                                                               sowie Währungsart und Ge-
                                                                               bührenbetrag (charges) in
                                                                               folgendem Format:
                                                                               /CHGS/3a..15d/
                                                                               3a = 3-stelliger Währungs-
                                                                               code gemäß ISO 4217
                                                                               ..15d = Betrag mit Komma als
                                                                               Dezimalzeichen (gemäß
                                                                               S.W.I.F.T.-Konvention)
                            :86: Mehrzweckfeld                         O   1
                                 Konstante                             M   1 „:86:“
                                 Freier Text               x     ..    M   6 siehe Belegungsrichtlinien
                                                                65           des MT 940 einschließlich
                                                                             der zugehörigen Geschäfts-
                                                                             vorfallcodes
                                                                             Die Zeilen werden mit
                                                                             <CR><LF> getrennt.
           ↑ Ende des Wiederholungszyklus gemäß S.W.I.F.T.
                      :62a: Schlusssaldo                   M               1
                            Option F                                         bei Schlusssaldo
                            Konstante                      M               1 „:62F:“
                            Soll/Haben-Kennung   a    1 M                  1 “C” = Credit (Habensaldo)
                                                                             ”D” = Debit (Sollsaldo)
                                 Buchungsdatum             n    6      M   1 JJMMTT
                                 Währung                   a    3      M   1 Währungsschlüssel gem.
                                                                             ISO 4217
                                 Betrag                    d    ..15 M     1
                                 Option M                                    bei Zwischensaldo
                                 Konstante                             M   1 „:62M:“
                                 Soll/Haben-Kennung        a    1      M   1 “C” = Credit (Habensaldo)
                                                                             ”D” = Debit (Sollsaldo)
                                 Buchungsdatum             n    ..6    M   1 JJMMTT = Buchungsdatum
                                                                             des Saldos oder '0' beim ers-
                                                                             ten Auszug
                                 Währung                   a    3      M   1 Währungsschlüssel gem.
                                                                             ISO 4217
                                 Betrag                    d    ..15 M     1
                            :64: Aktueller Valutensaldo              O     1
                                 Konstante                           M     1 „:64:“
                                 Soll/Haben-Kennung        a      1 M      1 “C” = Credit (Habensaldo)
                                                                             ”D” = Debit (Sollsaldo)
                                 Buchungsdatum             n    6      M   1 JJMMTT
                                 Währung                   a    3      M   1 Währungsschlüssel gem.
                                                                             ISO 4217
                                 Betrag                    d    ..15 M     1
                            :65: Zukünftige Valutensal-              O     n
                                 den
                                 Konstante                             M   1 „:65:“
```

## [Seite 219](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=219)

```text
Financial Transaction Services (FinTS)                            Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                        4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                                  Stand:                Seite:
Abschnitt:    MT 940                                                       20.01.2014              217

             Fol- Sub- Tag Name                    For- Län Sta- An- Inhalt/Bemerkungen
              ge folge                             mat ge tus zahl
                                                    14

                              Soll/Haben-Kennung    a    1   M    1   “C” = Credit (Habensaldo)
                                                                      ”D” = Debit (Sollsaldo)
                              Buchungsdatum         n    6   M    1   JJMMTT
                              Währung               a    3   M    1   Währungsschlüssel gem.
                                                                      ISO 4217
                              Betrag                d    ..15 M   1
                         :86: Mehrzweckfeld                   O   1
                              Konstante                       M   1 „:86:“
                              Freier Text           x      .. O   6 Es dürfen nur unstrukturierte
                                                          65        Informationen eingestellt
                                                                    werden. Es dürfen keine In-
                                                                    formationen, die auf einzelne
                                                                    Umsätze bezogen sind, ein-
                                                                    gestellt werden.
                                                                    Die Zeilen werden mit
                                                                    <CR><LF> getrennt.
```

## [Seite 220](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=220)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           218            20.01.2014 Abschnitt:   MT 940
```

### ♦ Buchungsschlüssel (Feld 61)

```text
Buchungscode Text gemäß SWIFT                                Deutsche Übersetzung,
                                                             soweit vorhanden
       BNK          Securities Related Item - Bank fees
       BOE          Bill of exchange                         Sichttratte
       BRF          Brokerage fee                            Wertpapierprovision
       CAR          Securities Related Item - Corporate
                    Actions Related (Should only be used
                    when no specific corporate action
                    event code is available)
       CAS          Securities Related Item - Cash in Lieu
       CHG          Charges and other expenses               Gebühren und andere Auslagen
       CHK          Cheques                                  Schecks
       CLR          Cash letters/Cheques remittance          Geldbriefe/Scheckeinreichungen
       CMI          Cash management item - No detail         Posten für Cash Management –
                                                             Keine Einzelheiten
       CMN          Cash management item - Notional          Posten für Cash Management –
                    pooling                                  Notional Pooling
       CMP          Compensation claims
       CMS          Cash management item - Sweeping       Posten für Cash Management
       CMT          Cash management item –Topping         Posten für Cash Management -
                                                          Topping
       CMZ          Cash management item - Zero balanc- Posten für Cash Management -
                    ing                                   Zero balancing
       COL          Collections (used when entering a     Inkassi (bei Angabe eines
                    principal amount)                     Hauptbetrages)
       COM          Commission                            Provision
       CPN          Securities Related Item - Coupon
                    payments
       DCR          Documentary credit (used when enter- Dokumentenakkreditiv (bei An-
                    ing a principal amount)               gabe eines Hauptbetrages)
       DDT          Direct Debit Item                     Lastschriftposten
       DIS          Securities Related Item - Gains dis-
                    bursement
       DIV          Securities Related Item - Dividends   Dividenden
       EQA          Equivalent amount                     Equivalent amount (Gegen-
                                                          wertverrechnung)
       ECK          Eurocheques                           Eurocheques
       EXT          Securities Related Item - External
                    transfer for own account
       FEX          Foreign exchange                      Foreign exchange (Devisen-
                                                          handel)
       INT          Interest                              Interest (Zinsen)
       LBX          Lock box                              Schließfach
       LDP          Loan deposit                          Loan deposit (Darlehen)
       MAR          Securities Related Item - Margin pay-
                    ments/Receipts
       MAT          Securities Related Item - Maturity
       MGT          Securities Related Item - Management
                    fees
       MSC          Miscellaneous                         Miscellaneous (Verschiedenes)
       NWI          Securities Related Item - New issues
```

## [Seite 221](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=221)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:     S.W.I.F.T.-Formate                                       Stand:                Seite:
Abschnitt:   MT 940                                                            20.01.2014              219

                            distribution
                ODC         Overdraft charge
                OPT         Securities Related Item - Options
                PCH         Securities Related Item - Purchase (in-
                            cluding STIF and Time deposits)
                POP         Securities Related Item - Pair-off pro-
                            ceeds
                PRN         Securities Related Item - Principal pay-
                            down/pay-up
                REC         Securities Related Item - Tax reclaim
                REC         Securities Related Item - Tax reclaim
                RED         RED       Securities Related Item - Re-
                            demption/Withdrawal
                RIG         Securities Related Item - Rights
                RTI         Returned item                            Returned item (Rückbuchung)
                SAL         Securities Related Item - Sale (includ-
                            ing STIF and Time
                            deposits)
                SEC         Securities (used when entering a prin- Wertpapiere (bei Angabe eines
                            cipal amount)                            Hauptbetrages)
                SLE         Securities Related Item - Securities
                            lending related
                STO         Standing order                           Standing order (Dauerauftrag)
                STP         Securities Related Item - Stamp duty
                SUB         Securities Related Item - Subscription
                SWP         Securities Related Item - SWAP pay-
                            ment
                TAX         Securities Related Item - Withholding
                            tax payment
                TCK         Travellers cheques                        Reiseschecks
                TCM         Securities Related Item - Tripartite col-
                            lateral management
                TRA         Securities Related Item - Internal
                            transfer for own account
                TRF         Transfer                               Transfer (Übertrag)
                TRN         Securities Related Item - Transaction
                            fee
               UWC          Securities Related Item - Underwriting
                            commission
                VDA         Value date adjustment                  Berichtigung des Wertstellungs-
                                                                   datums
                                                                   (wenn eine Buchung unter ei-
                                                                   nem falschen Datum ausgeführt
                                                                   wurde, wird dieser Code für die
                                                                   Korrektur verwendet - es folgt
                                                                   die korrekte Buchung mit dem
                                                                   entsprechenden Code)
                WAR         Securities Related Item - Warran
```

## [Seite 222](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=222)

```text
Kapitel:             Version:            Financial Transaction Services (FinTS)
                B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:               Stand:              Kapitel:      S.W.I.F.T.-Formate
           220                20.01.2014 Abschnitt:    MT 940
```

### ♦ Strukturierte Belegung des Feldes 86

```text
                                                       17

   Feld-   Name                    Format      Länge Status      An-     Hinweise zu SEPA-
 schlüssel                                                       zahl   Zahlungen
           Geschäfts-               nume-         3         M     1      Siehe Tabelle Geschäftsvor-
           vorfall-Code              risch                              fallcodes
                                                                        (AT 20 Identifikationscode
                                                                        des Verfahrens)
          00         Bu-            alpha       ..27        O     1
                     chungstext
          10         Primanoten-    alpha-      ..10        O     1
                     Nr.             num
         20-29       Verwen-        alpha-      ..27        O    10      Jeder Bezeichner [z. B.
                     dungs-          num                                EREF+] muss am Anfang ei-
                           18
                     zweck                                              nes Subfeldes [z. B. ?21] ste-
                                                                        hen.
                                                                        Bei Längenüberschreitung
                                                                        wird im nachfolgenden Sub-
                                                                        feld ohne Wiederholung des
                                                                        Bezeichners fortgesetzt.
                                                                        Bei Wechsel des Bezeichners
                                                                        ist ein neues Subfeld zu be-
                                                                        ginnen.

                                                                        Belegung in der nachfolgen-
                                                                        den Reihenfolge, wenn vor-
                                                                        handen:

                                                                        EREF+[Ende-zu-Ende Refe-
                                                                        renz] (DD-AT10; CT-AT41 -
                                                                        Angabe verpflichtend;
                                                                        NOTPROVIDED wird nicht
                                                                        eingestellt.)

                                                                        KREF+[Kundenreferenz]
                                                                        MREF+[Mandatsreferenz]
                                                                        (DD-AT01 - Angabe verpflich-
                                                                        tend)
                                                                        CRED+[Creditor Identifier]
                                                                        (DD-AT02 - Angabe verpflich-

17
      Die strukturierte Belegung des Mehrzweckfeldes :86: ist freigestellt. Wird jedoch die strukturierte
      Belegung des Feldes :86: genutzt, so dürfen ausschließlich die vom ZKA in der nachfolgenden An-
      lage definierten Geschäftsvorfall-Codes eingestellt werden. Hinweis: Bei voller Belegung wird die
      maximale Feldlänge von 6 X 65 Zeichen überschritten (die Nutzung aller Optionen inkl. Steuerzei-
      chen benötigt 568 Zeichen). Dies bedarf der bilateralen Absprache zwischen Kunde und Bank.
18
      Soweit das Kreditinstitut den Umsatzbetrag auch in Äquivalenzwährung (Euro bei DM-Umsätzen
      und umgekehrt) mitteilt, so wird empfohlen, diesen Betrag in einem der Verwendungszweckfelder
      linksbündig in folgender Formatierung einzustellen:
          /OCMT/3a15num/, wobei
          3a = Äquivalenzwährung gemäß ISO 4217
          15num = Äquivalenzbetrag mit Komma als Dezimalzeichen (gemäß S.W.I.F.T.-Konvention)
      Soweit der Ursprungsumsatzbetrag und Gebührenbetrag nicht in Feld 61/9 eingestellt werden, so
      wird empfohlen, diese Angaben linksbündig in zwei aufeinanderfolgenden Verwendungszweckfel-
      dern einzustellen.
      Beispiel: ?20/OCMT/FRF1000,/?21/CHGS/EUR2,1/
```

## [Seite 223](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=223)

```text
Financial Transaction Services (FinTS)                              Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                          4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                   Stand:                Seite:
Abschnitt:     MT 940                                                        20.01.2014              221

                                                                      tend)
                                                                      DEBT+[Originators Identifica-
                                                                      tion Code] (CT-AT10 - Anga-
                                                                      be verpflichtend)
                                                                      Entweder CRED oder DEBT

                                                                      SVWZ+[SEPA-
                                                                      Verwendungszweck] (DD-
                                                                      AT22; CT-AT05 - Angabe
                                                                      verpflichtend)

                                                                      ABWA+[Abweichender Auf-
                                                                      traggeber] (DD-AT17; CT-
                                                                      AT08 optional)
                 30      BLZ Auftrag-   alpha-   ..12   O      1       Bei SEPA-Zahlungen
                         geber/         nume-                         BIC des Überweisenden /
                         Zahlungs-       risch                        Zahlungsempfängers
                         empfänger
                 31      Konto-Nr.      alpha-   ..34   O      1       AT 01 Kontonummer des
                         Auftragge-     nume-                         Überweisenden (Zahlungs-
                         ber/            risch                        eingang Überweisung)
                         Zahlungs-                                    AT 04 Kontonummer des
                         empfänger                                    Zahlungsempfängers (Ein-
                                                                      gang Lastschrift)
                32-33    Name Auf-      alpha-   ..27   O      2       AT 02 Name des Überwei-
                         traggeber/      num                          senden
                         Zahlungs-                                    AT 03 Name des Zahlungs-
                         empfänger                                    empfängers
                                                                      (bei mehr als 54 Zeichen wird
                                                                      der Name gekürzt)
                 34      Textschlüs-    nume-     3     O      1       Siehe Tabelle SEPA-
                         selergänzung    risch                        Rückgabecodes
                60-63    Verwen-        alpha-   ..27   O      4      Fortführung aus ?20 bis ?29
                         dungszweck      num
```

Das Steuerzeichen "?" steht vor jedem Feldschlüssel.

## [Seite 224](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=224)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
             B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           222            20.01.2014 Abschnitt:   MT 940
```

### ♦ Beispiel

```text
Folge Sub- Beispiel
      folge
                  :20:1234567
                  :21:9876543210
                  :25:10020030/1234567
                  :28C:5/1
                  :60F:C021101EUR2187,95
                  :61:0211011102DR800,NSTONONREF//55555
                  :86:008?00DAUERAUFTRAG?100599?20Miete Nov
                  ember?3010020030?31234567
                  ?32MUELLER?34339
                  :61:0211021102CR3000,NTRFNONREF//55555
                  :86:051?00UEBERWEISUNG?100599?20Gehalt Ok
                  tober
                  ?21Firma Mustermann GmbH?3050060400?31084
                  7564700?32MUELLER?34339
                  :62F:C021131EUR4387,95
                  -
```

### ♦ Geschäftsvorfallcodes

Der Geschäftsvorfall-Code definiert alle aus der Bankbuchung resultierenden Ge-
schäftsvorfälle in Form eines einheitlichen dreistelligen Schlüssels, der es den Kun-
den ermöglicht, bei der Weiterverarbeitung von Umsatzinformationen eine Um-
setzung in betriebsspezifische Geschäftsvorfallarten durchzuführen.

```text
Aufbau des Geschäftsvorfall-Codes:
         X X X
         |     |    |__________Geschäftsvorfallart
         |     |_____________Geschäftsvorfallart
         |________________Geschäftssparte

         Stelle 1:
         0 = Inlandszahlungsverkehr
         1 = SEPA-Zahlungsverkehr
         2 = Auslandsgeschäfts
         3 = Wertpapiergeschäft
         4 = Devisengeschäft
```

## [Seite 225](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=225)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:     MT 940                                                          20.01.2014              223

                    5 = MAOBE
                    6 = Kreditgeschäft
                    7 = Reserve
                    8 = Sonstige
                    9 = Unstrukturierte Belegung

                    Stellen 2 und 3:
                    siehe nächste Seiten

             Der Geschäftsvorfall-Code ist im MT 940, Feld 86, Stellen 1 bis 3 enthalten. Bei
             Stornobuchungen ist zusätzlich im Feld 61, Subfeld 3, die Belegung RC oder RD er-
             forderlich.

              Code Geschäftsvorfall

              0XX   INLANDSZAHLUNGSVERKEHR
              001   Inhaberscheck (nicht eurocheque)
              002   Orderscheck
              003   DM-Reisescheck
              004   Lastschrift (Abbuchungsverfahren)
              005   Lastschrift (Einzugsermächtigungsverfahren)
              006   sonstige Einzugspapiere
              008   Dauerauftrag Belastung
              009   Retourenhülle (Lastschrift) für Einzugspapier, Rücklastschrift aus Datenträgeraus-
                    tausch, Lastschrift (Rückbelastung) - DTA -
              010    Wechselrückrechnung
              011   eurocheque
              012   Zahlungsanweisung zur Verrechnung
              013   EU-Standardüberweisung
              014   Lastschrift für Fremdwährungs-eurocheque / Lastschrift für über die GZS abgewi-
                    ckelte Auslandsschecks
              015   Auslandsüberweisung ohne Meldeteil
              017   Überweisungsauftrag beim neutralen Überweisungs-/Zahlscheinvordruck mit prüfzif-
                    fergesicherten Zuordnungsdaten
              018   Überweisungsauftrag beim neutralen Überweisungs-/Zahlscheinvordruck
              019   Überweisungsauftrag beim neutralen Spenden-Überweisungs-/Zahlscheinvordruck
              020   Überweisungsauftrag
              051   Überweisungsgutschrift
              052   Dauerauftragsgutschrift
              053   Lohn-, Gehalts-, Rentengutschrift
              054   Vermögenswirksame Leistungen
              056   Überweisung öffentlicher Kassen
              058   Bank-an-Bank-Zahlung (Überweisungsgutschrift)
              059   Retourenhülle (Gutschrift) für unanbringliche Überweisung, Gutschrift (Rücküber-
                    weisung) - DTA -
              063   Überweisungsgutschrift - EU-Standardüberweisung
              065   Überweisungsgutschrift (Auslandsüberweisung ohne Meldeteil)
              066   Gutschrift aus Scheckeinreichung E.v. (Exportscheckabwicklung über GZS)
              067   Gutschrift beim neutralen Überweisungs-/Zahlscheinvordruck mit prüfziffergesicher-
```

## [Seite 226](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=226)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     S.W.I.F.T.-Formate
           224               20.01.2014 Abschnitt:   MT 940

            Code Geschäftsvorfall

                       ten internen Zuordnungsdaten
                068    Gutschrift beim neutralen Überweisungs-/Zahlscheinvordruck EZÜ
                069    Gutschrift beim neutralen Spenden-Überweisungs-/Zahlscheinvordruck EZÜ
                070    Scheckeinreichung
                071    Lastschrifteinreichung
                072    Wechseleinreichung
                073    Wechsel
                074    TC (Scheckbelastung)
                075    Scheck BSE
                076    Telefonauftrag
                077    Online-Überweisung
                078    Überweisung (Versorgungsbezüge)
                079    Sammler
                080    Gehalt
                081    Vergütung
                082    Einzahlungen
                083    Auszahlungen
                084    Online-Einzugsauftrag
                087    Überweisungsauftrag mit Festvaluta
                088    Überweisungsgutschrift mit Festvaluta
                089    drahtliche Überweisung mit Festvaluta
                090    drahtliche Überweisungsgutschrift mit Festvaluta
                091    DATA-Einreichung Überweisungen
                092    DATA-Einreichung Lastschriften
                093    Diskont-Wechsel
                094    Rediskont-Wechsel
                095    Aval (Inland)
                096    Kontoübertrag (Soll)
                097    Kontoübertrag (Haben)
                098    GeldKarte (Umsatz Elektronische Geldbörse)
                099    GeldKarte (Händlerprovision für Zahlungsgarantie)

                1XX    SEPA - ZAHLUNGSVERKEHR
                104    reserviert
                                                                   19
                105    SEPA Direct Debit (Einzelbuchung-Soll, B2C)
                106    reserviert
                107    reserviert
                108    reserviert
                                                               5
                109    SEPA Direct Debit (Soll; Rückbelastung)

                116    SEPA Credit Transfer (Einzelbuchung-Soll)

                159    SEPA Credit Transfer Retoure (Haben) für unanbringliche Überweisung, (Rück-
                                    5
                       überweisung)
                166    SEPA Credit Transfer (Einzelbuchung - Haben)

           19
                Siehe separate Tabelle der SEPA-Codes
```

## [Seite 227](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=227)

```text
Financial Transaction Services (FinTS)                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                         4.1 FV               B
Kapitel:      S.W.I.F.T.-Formate                                   Stand:                Seite:
Abschnitt:    MT 940                                                        20.01.2014              225

             Code Geschäftsvorfall

             167   reserviert
             168   reserviert
             169   reserviert
             171   SEPA Direct Debit Einreichung (Haben)
             177   SEPA Credit Transfer Online (Soll)
                                                               5
             181   SEPA Direct Debit (Haben; Wiedergutschrift)

             191   SEPA Credit Transfer (Sammler - Soll)
             192   SEPA Direct Debit (Sammler - Haben)
             193   SEPA Direct Debit (Soll, Reversal)
             194   SEPA Credit Transfer (Sammler - Haben)
             195   SEPA Direct Debit (Sammler - Soll)

             2XX   AUSLANDSGESCHÄFT
             201   Zahlungsauftrag
             202   Auslandsvergütung
             203   Inkasso
             204   Akkreditiv
             205   Aval
             206   Auslandsüberweisung
             207   zunächst frei
             208   Rembourse
             209   Zahlung per Scheck
             210   Zahlung über elektronische Medien
             211   Zahlungseingang über elektronische Medien
             212   Dauerauftrag
             213   Lastschrift-Einzug aus dem Ausland
             214   Dokumenten-Inkasso (Import)
             215   Dokumenten-Inkasso (Export)
             216   Wechsel-Inkasso (Import)
             217   Wechsel-Inkasso (Export)
             218   Import-Akkreditiv
             219   Export-Akkreditiv
             220   Gutschrift e.V. eines Auslands-Schecks
             221   Gutschrift Auslands-Scheck-Inkasso
             222   Belastung Auslands-Scheck
             223   Belastung Auslands-ec-Scheck
             224   Sorten-Ankauf
             225   Sorten-Verkauf

             3XX   WERTPAPIERGESCHÄFT
             301   Inkasso
             302   Kupon/Dividenden
             303   Effekten
             304   Übertrag
             305   Namensschuldverschreibung
             306   Schuldschein
             307   Wertpapierzeichnung
             308   Handel von Bezugsrechten
```

## [Seite 228](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=228)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           226            20.01.2014 Abschnitt:   MT 940
```

| Code | Geschäftsvorfall |
| --- | --- |
| 309 | Handel von Bonusrechten |
| 310 | Handel von Optionen |
| 311 | Termingeschäfte |
| 320 | Gebühren für Wertpapiergeschäfte |
| 321 | Depotgebühren |
| 330 | Erträge aus Wertpapieren |
| 340 | Gutschrift für fällige Wertpapiere |
| 399 | Storno |
| 4XX | DEVISENGESCHÄFT |
| 401 | Kassedevisen |
| 402 | Termindevisen |
| 403 | Reisedevisen |
| 404 | Devisenscheck |
| 405 | Finanzinnovationen |
| 406 |  |
| 407 |  |
| 408 |  |
| 409 |  |
| 410 |  |
| 411 | Devisenkassa-Kauf |
| 412 | Devisenkassa-Verkauf |
| 413 | Devisentermin-Kauf |
| 414 | Devisentermin-Verkauf |
| 415 | FW-Tagegeld-Aktiv |
| 416 | FW-Tagegeld-Passiv |
| 417 | FW-Termingeld-Aktiv |
| 418 | FW-Termingeld-Passiv |
| 419 | Call-Geld-Aktiv |
| 420 | Call-Geld-Passiv |
| 421 | Optionen |
| 422 | Swap |
| 423 | Edelmetall-Ankauf |
| 424 | Edelmetall-Verkauf |
| 5XX | MAOBE |
| 6XX | KREDITGESCHÄFT |
| 601 | Einzug von Raten/Annuitäten |
| 602 | Überweisung von Raten/Annuitäten |
| 603 | Tilgung |
| 604 | Darlehenszinsen |
| 605 | Darlehenszinsen mit Nebenleistungen |
| 7XX | RESERVE |
| 8XX | SONSTIGE |
| 801 | Scheckkarte |
| 802 | Scheckheft |

## [Seite 229](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=229)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                    Stand:                Seite:
Abschnitt:     MT 940                                                         20.01.2014              227

              Code Geschäftsvorfall

              803   Depotverwahrung
              804   Dauerauftragsgebühren
              805   Abschluss
              806   Porto/Zustellgebühren
              807   Preise/Spesen
              808   Gebühren
              809   Provisionen
              810   Mahngebühren
              811   Kreditkosten
              812   Stundungszinsen
              813   Disagio
              814   Zinsen
              815   kapitalisierte Zinsen
              816   Zinssatzänderung
              817   Zinsberichtigung
              818   Abbuchung
              819   Bezüge
              820   Übertrag
              821   Telefon
              822   Auszahlplan
              823   Festgeld
              824   Leihgeld
              825   Universaldarlehn
              826   dynamisches Sparen
              827   Überschusssparen
              828   Sparbrief
              829   Sparplan
              830   Bonus
              831   alte Rechnung
              832   Hypothek
              833   Cash Concentrating - Buchung Hauptkonten
              834   Cash Concentrating - Avisinformation für Nebenkonten
              835   sonstige nicht definierte GV-Arten
              836   Reklamationsbuchung
              888   Umbuchung wegen Euro-Umstellung
              899   Storno

              9XX   UNSTRUKTURIERTER INHALT
              997   Depotaufstellung -> MT 571
              999   Unstrukturierte Belegung des Mehrzweckfeldes Feld '86'
```

Die SEPA-Codes werden in Feld ?34 Textschlüsselergänzung wie folgt hinterlegt:
Angabe bei Geschäftsvorfallcode 109, 159 oder 181

## [Seite 230](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=230)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
            B                  4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           228            20.01.2014 Abschnitt:   MT 940

           SEPA-            Textschlüssel-   ISO Name                     Erläuterung
           Codes            ergänzung
           AC01             901              IncorrectAccountNumber       Kontonummer fehlerhaft (ungül-
                                                                          tige IBAN)
           AC04             902              ClosedAccountNumber          Konto aufgelöst
           AC06             903              BlockedAccount               Konto gesperrt
           AG01             904              TransactionForbidden         Zahlungsart für diesen Kontotyp
                                                                          nicht zugelassen
           AG02             905              InvalidBankOperationCode Transaktions-Code unzulässig
                                                                          oder falsches Dateiformat
           AM04             906              InsufficientFunds            Rückgabe mangels Deckung
           AM05             907              Duplication (Dublicate Coll- Doppeleinreichung
                                             ection/Entry)
           BE04             908              MissingCreditorAddress       Adresse des Zahlungsempfän-
                                                                          gers fehlt oder ist unvollständig
           MD01             909              NoMandate (No Valid Man- Kein gültiges Mandat
                                             date / Unauthorised Trans-
                                             action)
           MD02             910              MissingMandatoryInfor-       Fehlerhafte oder unvollständige
                                             mation InMandate             Mandatsinformation

           MD03             911              InvalidFileFormatForOther    Ungültiges Dateiformat
                                             ReasonThanGroupingIndi-
                                             cator
           MD06             912              RefundRequestByEnd-          Lastschriftwiderspruch durch
                                             Customer                     den Zahlungspflichtigen
           MD07             913              EndCustomerDeceased          Kontoinhaber verstorben
           MS02             914              NotSpecifiedReason-
                                             Customer Generated
           MS03                              NotSpecifiedReasonAgent      Sonstige Gründe
                                             Generated
           NARR                              Narrative
           RC01             915              BankIdentifierIncorrect      Bankidentifikationscode feh-
                                                                          lerhaft (ungültige BIC)
           TM01             916              Cut-off Time                 Cut-Off-Zeit vor Dateiempfang
                                                                          erreicht
           RR01             917              Regulatory Reason            Ablehnung auf Grund von auf-
                                                                          sichtsrechtlichen Vorschriften

           Optionale Angabe bei Geschäftsvorfallcode 105:
           SEPA-            Textschlüssel-                                Erläuterung
           Codes            ergänzung        ISO Name
                                             Änderung der
           -                960              Mandatsreferenz
           FRST             961              Erstlastschrift
           RCUR             962              Folgelastschrift
           OOFF             963              Einmallastschrift
           FNAL             964              Letzte Lastschrift
```

## [Seite 231](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=231)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                    Stand:                Seite:
Abschnitt:     MT 942                                                         20.01.2014              229
```

### C.9 MT 942

### C.9.1 Version: SRG 2001

„Interim Transaction Report“; basiert auf S.W.I.F.T. Standards Release Guide 2001
(keine Änderungen im SRG 2002)

### ♦ Übersicht

```text
(ohne konstante Felder)
    Folge Sub- Tag Sta- Inhalt
          folge       tus
                 :20: M Auftragsreferenznummer
                 :21: O Bezugsreferenznummer
                 :25: M Kontobezeichnung
                :28C: M Auszugsnummer
                :34F: M Mindestbetrag (Kleinster Betrag der gemeldeten Umsätze)
                :34F: C Mindestbetrag (Kleinster Betrag der gemeldeten Haben-Umsätze)
                :13D: M Erstellungszeitpunkt
                       O Wiederholungszyklus
                 :61: O Umsatz
                 :86: O Mehrzweckfeld
                :90D: O Anzahl und Summe der Soll-Buchungen
                :90C: O Anzahl und Summe der Haben-Buchungen
```

### ♦ Belegungsrichtlinien

```text
Folge Sub- Tag Name                   For- Län Sta- An- Inhalt/Bemerkungen
      folge                           mat ge tus zahl
            :20: Auftragsreferenznum-           M 1
                 mer
                 Konstante                      M 1 „:20:“
                 Referenz              x ..16 M 1 Referenznummer, die vom
                                                        Sender als eindeutige Ken-
                                                        nung für die Nachricht verge-
                                                        ben wurde (z.B. als Referenz
                                                        auf stornierte Nachrichten).
                                                        Die Referenz darf nicht mit "/"
                                                        starten oder enden; darf nicht
                                                        "//" enthalten
            :21: Bezugsreferenznum-             O 1
                 mer
                 Konstante                      M 1 „:21:“
                 Referenz              x ..16 M 1 Bezugsreferenz oder
                                                        „NONREF“
                                                        Die Referenz darf nicht mit "/"
                                                        starten oder enden; darf nicht
                                                        "//" enthalten
            :25: Kontobezeichnung               M 1
                 Konstante                      M 1 „:25:“
                 Bank                  x ..35 M 1 xxxxxxxxxxx/Konto-Nr. oder
                                                        yyyyyyyy/Konto-Nr.
```

## [Seite 232](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=232)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           230            20.01.2014 Abschnitt:   MT 942

           Folge Sub- Tag Name                   For- Län Sta- An- Inhalt/Bemerkungen
                 folge                           mat ge tus zahl
                                                                   wobei
                                                                   xxxxxxxxxxx = S.W.I.F.T.-
                                                                   Code
                                                                   yyyyyyyy = Bankleitzahl
                                                                   Konto-Nr. = max. 23 Stellen
                                                                   (ggf. mit Währung)
                                                                   Zukünftig kann hier auch die
                                                                   IBAN angegeben werden.
                      :28C: Auszugsnummer                  M 1
                            Konstante                      M 1 „:28C:“
                            Auszugsnummer         n ..5 M 1 falls eine Auszugsnummer
                                                                   nicht unterstützt wird, ist „0“
                                                                   einzustellen
                            Konstante                      C 1 „/“, falls Blattnummer belegt
                            Blattnummer           n ..5 O 1 beginnend mit „1“
                      :34F: Mindestbetrag                  M 1 Kleinster Betrag der gemelde-
                                                                   ten Umsätze. Falls sich
                                                                   kleinster Soll- und Haben-
                                                                   Umsatz unterscheiden, sind
                                                                   beide Felder :34F: zu belegen
                            Konstante                      M 1 „:34F:“
                            Währung               a    3 M 1 gemäß ISO 4217
                            Soll/Haben-Kennung    a    1   C 1 „D“, falls Soll-Umsatz, sonst
                                                                   leer
                            Betrag                d ..15 M 1
                      :34F: Mindestbetrag                  C 1 Kleinster Betrag der gemelde-
                                                                   ten Haben-Umsätze (nur, falls
                                                                   sich kleinster Soll- und Ha-
                                                                   ben-Umsatz unterscheiden)
                            Konstante                      M 1 „:34F:“
                            Währung               a    3 M 1 gemäß ISO 4217
                            Soll/Haben-Kennung    a    1 M 1 „C“
                            Betrag                d ..15 M 1
                      :13D: Erstellungszeitpunkt           M 1
                            Konstante                      M 1 „:13D:“
                            Datum                 n    6 M 1 JJMMTT
                            Uhrzeit               n    4 M 1 hhmm
                            Vorzeichen            x    1 M 1 „+“ bzw. „-„
                            Differenz             n    4 M 1 Zeitzone, dargestellt als
                                                                   „hhmm“
           ↓ Beginn des Wiederholungszyklus gemäß S.W.I.F.T.
                       :61: Umsatz                         O 1
                            Konstante                      M 1 „:61:“
                            Datum                 n    6 M 1 JJMMTT
                            Buchungsdatum         n    4 O 1 MMTT
                            Soll/Haben-Kennung    a ..2 M 1 „C“ = Haben
                                                                   „D“ = Soll
                                                                   „RC“ = Storno Haben
                                                                   „RD“ = Storno Soll
                            Währungsart           a    1 O 1 dritte Stelle der Währungs-
                                                                   bezeichnung, falls sie zur Un-
```

## [Seite 233](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=233)

```text
Financial Transaction Services (FinTS)                            Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                        4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                 Stand:                Seite:
Abschnitt:     MT 942                                                      20.01.2014              231

             Folge Sub- Tag Name                   For- Län Sta- An- Inhalt/Bemerkungen
                   folge                           mat ge tus zahl
                                                                     terscheidung notwendig ist
                               Betrag               d ..15 M 1 in Kontowährung
                               Konstante            a    1 M 1 „N“
                               Buchungsschlüssel    c    3 M 1 Codes:
                                                                     „BOE“ = Bill of exchange
                                                                     (Sichttratte)
                                                                     „BRF“ = Brokerage fee
                                                                     (Wertpapierprovision)
                                                                     „CHG“ = Gebühren und an-
                                                                     dere Auslagen
                                                                     „CHK“ = Schecks
                                                                     „CLR“ = Geldbriefe/ Scheck-
                                                                     einreichungen
                                                                     „CMI“ = Posten für Cash Ma-
                                                                     nagement – Keine Einzelhei-
                                                                     ten
                                                                     „CMN“ = Posten für Cash
                                                                     Management – Notional Pool-
                                                                     ing
                                                                     „CMS“ = Posten für Cash
                                                                     Management – Sweeping
                                                                     „CMT“ = Posten für Cash
                                                                     Management – Topping
                                                                     „CMZ“ = Posten für Cash
                                                                     Management – Zero balan-
                                                                     cing
                                                                     „COL“ = Inkassi (bei Angabe
                                                                     eines Hauptbetrages)
                                                                     „COM“ = Provision
                                                                     „DCR“ = Dokumenten-
                                                                     akkreditiv (bei Angabe eines
                                                                     Hauptbetrages)
                                                                     „DDT“ = Lastschriftposten
                                                                     „DIV“ = Dividenden-Be-
                                                                     zugsrechte
                                                                     „EQA“ = Equivalent amount
                                                                     (Gegenwertverrechnung)
                                                                     „ECK“ = Eurocheques
                                                                     „FEX“ = Foreign exchange
                                                                     (Devisenhandel)
                                                                     „INT“ = Interest (Zinsen)
                                                                     „LBX“ = Schließfach
                                                                     „LDP“ = Loan deposit (Darle-
                                                                     hen)
                                                                     „MSC“ = Miscellaneous (Ver-
                                                                     schiedenes)
                                                                     „RTI“ = Returned item (Rück-
                                                                     buchung)
                                                                     „SEC“ = Wertpapiere (bei
                                                                     Angabe eines Hauptbetra-
                                                                     ges)
                                                                     „STO“ = Standing order
                                                                     (Dauerauftrag)
```

## [Seite 234](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=234)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     S.W.I.F.T.-Formate
           232               20.01.2014 Abschnitt:   MT 942

           Folge Sub- Tag Name                    For- Län Sta- An- Inhalt/Bemerkungen
                 folge                            mat ge tus zahl
                                                                    „TCK“ = Reiseschecks
                                                                    „TRF“ = Transfer (Übertrag)
                                                                    „VDA“ = Berichtigung des
                                                                    Wertstellungsdatums (wenn
                                                                    eine Buchung unter einem
                                                                    falschen Datum ausgeführt
                                                                    wurde, wird dieser Code für
                                                                    die Korrektur verwendet - es
                                                                    folgt die korrekte Buchung
                                                                    mit dem entsprechenden
                                                                    Code)
                            Referenz               x ..16 M 1 Kundenreferenz. Bei Nicht-
                                                                    belegung wird „NONREF„
                                                                    eingestellt, zum Beispiel bei
                                                                    Schecknummer oder DTA-
                                                                    Satz A, Feld 10
                            Konstante                       C 1 „//“, falls Bankreferenz vor-
                                                                    handen
                            Bankreferenz           x ..16 O 1 Bankenreferenz (z.B. bei
                                                                    DTA: Feld 6b)
                            Konstante                       C 1 <CR><LF>, falls „Weitere In-
                                                                    formationen“ vorhanden
                            Konstante                       C 1 „/“, falls „Weitere Informa-
                                                                    tionen“ vorhanden
                            Weitere Informationen/ x ..34 O 1 Währungsart und Umsatz-
                            Ursprungsbetrag und                     betrag in Ursprungswährung
                                           20
                            Gebührenbetrag                          (original currency amount) in
                                                                    folgendem Format:
                                                                    /OCMT/3a..15d/
                                                                    sowie Währungsart und Ge-
                                                                    bührenbetrag (charges) in
                                                                    folgendem Format:
                                                                    /CHGS/3a..15d/
                                                                    3a = 3-stelliger Währungs-
                                                                    code gemäß ISO 4217
                                                                    ..15d = Betrag mit Komma als
                                                                    Dezimalzeichen (gemäß
                                                                    S.W.I.F.T.-Konvention)
                       :86: Mehrzweckfeld                   O 1
                            Konstante                       M 1 „:86:“
                            Informationen          x     .. M 6 siehe Belegungsrichtlinien
                                                        65          des MT 940 einschließlich
                                                                    der zugehörigen Geschäfts-
                                                                    vorfallcodes
            ↑ Ende des Wiederholungszyklus gemäß S.W.I.F.T.
                      :90D: Anzahl und Summe                O 1
                            der Soll-Buchungen

           20
                Die Belegung des Feldes wird empfohlen, wenn Ursprungswährung und Kontowährung voneinander
                 abweichen. Falls die Länge des Feldes nicht ausreicht, können die Angaben auch in Feld 86 ein-
                 gestellt werden. In jedem Fall sind Originalbetrag und - falls vorhanden - Gebührenbetrag in das-
                 selbe Feld einzustellen.
```

## [Seite 235](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=235)

```text
Financial Transaction Services (FinTS)                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                         4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                  Stand:                Seite:
Abschnitt:     MT 942                                                       20.01.2014              233

             Folge Sub- Tag Name                    For- Län Sta- An- Inhalt/Bemerkungen
                   folge                            mat ge tus zahl
                               Konstante                      M 1 „:90D:“
                               Anzahl Soll-Buchungen n ..5 M 1
                               Währung               a    3 M 1 gemäß ISO 4217
                               Soll-Betrag           d ..15 M 1
                         :90C: Anzahl und Summe               O 1
                               der Haben-Buchungen
                               Konstante                      M 1 „:90C:“
                               Anzahl Haben-         n ..5 M 1
                               Buchungen
                               Währung               a    3 M 1 gemäß ISO 4217
                               Haben-Betrag          d ..15 M 1
```

### ♦ Beispiel

```text
Folge Sub- Beispiel
      folge
            :20:1234567
            :21:9876543210
            :25:10020030/1234567
            :28C:4/1
            :34F:EURD800,
            :34F:EURC3000,
            :13D:0111031245+0100
            :61:0111011102DR800,NSTONONREF//55555
            /OCMT/EUR409,03/
            :86:008?00DAUERAUFTRAG?100599?20Miete Nov
            ember?3010020030?31234567
            ?32MUELLER?34339
            :61:0111021102CR3000,NTRFNONREF//55555
            /OCMT/EUR1533,88/
            :86:051?00UEBERWEISUNG?100599?20Gehalt Ok
            tober
            ?21Firma Mustermann GmbH?3050060400?31084
            7564700?32MUELLER?34339
            :90D:1EUR800,
            :90C:1EUR3000,
            -
```

## [Seite 236](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=236)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           234            20.01.2014 Abschnitt:   MT 942
```

### C.9.2 Version: SRG 2001/Anpassung an das DFÜ-Abkommen 1.1

„Interim Transaction Report“; basiert auf S.W.I.F.T. Standards Release Guide 2001
(keine Änderungen im SRG 2002)

### ♦ Übersicht

```text
(ohne konstante Felder)
 Folge Sub- Tag Sta- Inhalt
       folge       tus
              :20: M Auftragsreferenznummer
              :21: O Bezugsreferenznummer
              :25: M Kontobezeichnung
             :28C: M Auszugsnummer
             :34F: M Mindestbetrag (Kleinster Betrag der gemeldeten Umsätze)
             :34F: C Mindestbetrag (Kleinster Betrag der gemeldeten Haben-Umsätze)
             :13D: M Erstellungszeitpunkt
                    O Wiederholungszyklus
              :61: O Umsatz
              :86: O Mehrzweckfeld
             :90D: O Anzahl und Summe der Soll-Buchungen
             :90C: O Anzahl und Summe der Haben-Buchungen
```

### ♦ Belegungsrichtlinien

```text
Folge Sub- Tag Name                   For- Län Sta- An- Inhalt/Bemerkungen
      folge                           mat ge tus zahl
            :20: Auftragsreferenznum-           M 1
                 mer
                 Konstante                      M 1 „:20:“
                 Referenz              x ..16 M 1 Referenznummer, die vom
                                                        Sender als eindeutige Ken-
                                                        nung für die Nachricht verge-
                                                        ben wurde (z.B. als Referenz
                                                        auf stornierte Nachrichten).
                                                        Die Referenz darf nicht mit "/"
                                                        starten oder enden; darf nicht
                                                        "//" enthalten
            :21: Bezugsreferenznum-             O 1
                 mer
                 Konstante                      M 1 „:21:“
                 Referenz              x ..16 M 1 Bezugsreferenz oder
                                                        „NONREF“
                                                        Die Referenz darf nicht mit "/"
                                                        starten oder enden; darf nicht
                                                        "//" enthalten
            :25: Kontobezeichnung               M 1
                 Konstante                      M 1 „:25:“
```

## [Seite 237](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=237)

```text
Financial Transaction Services (FinTS)                                       Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                   4.1 FV               B
Kapitel:          S.W.I.F.T.-Formate                                         Stand:                Seite:
Abschnitt:        MT 942                                                              20.01.2014              235

             Folge Sub- Tag Name                            For- Län Sta- An- Inhalt/Bemerkungen
                   folge                                    mat ge tus zahl
                            Bank                             x ..35 M 1 BLZ/Konto-Nr. oder
                                                                                              21
                                                                              BIC/Konto-Er.
                                                                                         5
                                                                              oder IBAN
                                                                              wobei
                                                                              Konto-Nr. = max. 23 Stellen
                                                                              (ggf. mit Währung)
                                                                              BLZ = 8-stell. Bankleitzahl
                                                                              BIC = max. 11-stell.
                                                                              SWIFT-Code
                            :28C: Auszugsnummer                       M 1
                                  Konstante                           M 1 „:28C:“
                                  Auszugsnummer              n ..5 M 1 falls eine Auszugsnummer
                                                                              nicht unterstützt wird, ist „0“
                                                                              einzustellen
                                  Konstante                           C 1 „/“, falls Blattnummer belegt
                                  Blattnummer                n ..5 O 1 beginnend mit „1“
                            :34F: Mindestbetrag                       M 1 Kleinster Betrag der gemelde-
                                                                              ten Umsätze. Falls sich
                                                                              kleinster Soll- und Haben-
                                                                              Umsatz unterscheiden, sind
                                                                              beide Felder :34F: zu belegen
                                   Konstante                          M 1 „:34F:“
                                   Währung                   a    3 M 1 gemäß ISO 4217
                                   Soll/Haben-Kennung        a    1   C 1 „D“, falls Soll-Umsatz, sonst
                                                                              leer
                                  Betrag                     d ..15 M 1
                            :34F: Mindestbetrag                       C 1 Kleinster Betrag der gemelde-
                                                                              ten Haben-Umsätze (nur, falls
                                                                              sich kleinster Soll- und Ha-
                                                                              ben-Umsatz unterscheiden)
                                  Konstante                           M 1 „:34F:“
                                  Währung                    a    3 M 1 gemäß ISO 4217
                                  Soll/Haben-Kennung         a    1 M 1 „C“
                                  Betrag                     d ..15 M 1
                            :13D: Erstellungszeitpunkt                M 1
                                  Konstante                           M 1 „:13D:“
                                  Datum                      n    6 M 1 JJMMTT
                                  Uhrzeit                    n    4 M 1 hhmm
                                  Vorzeichen                 x    1 M 1 „+“ bzw. „-„
                                  Differenz                  n    4 M 1 Zeitzone, dargestellt als
                                                                              „hhmm“

             21
                    Bedürfen der besonderen Abstimmung zwischen Kunde und Bank. Bei Bedarf ist vom Kreditinsti-
                  tut zu prüfen, inwieweit für den jeweiligen Kunden die Umstellung erfolgen kann. Der Kunde hat
                  ggf. Anpassungen an seinem Electronic Banking Produkt vorzunehmen.
```

## [Seite 238](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=238)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           236            20.01.2014 Abschnitt:   MT 942

           Folge Sub- Tag Name                   For- Län Sta- An- Inhalt/Bemerkungen
                 folge                           mat ge tus zahl
           ↓ Beginn des Wiederholungszyklus gemäß S.W.I.F.T.
                       :61: Umsatz                         O 1
                            Konstante                      M 1 „:61:“
                            Datum                 n    6 M 1 JJMMTT
                            Buchungsdatum         n    4 O 1 MMTT
                            Soll/Haben-Kennung    a ..2 M 1 „C“ = Haben
                                                                   „D“ = Soll
                                                                   „RC“ = Storno Haben
                                                                   „RD“ = Storno Soll
                            Währungsart           a    1 O 1 dritte Stelle der Währungs-
                                                                   bezeichnung, falls sie zur Un-
                                                                   terscheidung notwendig ist
                            Betrag                d ..15 M 1 in Kontowährung
                            Konstante             a    1 M 1 „N“
                            Buchungsschlüssel     c    3 M 1 Codes:
                                                                   „BOE“ = Bill of exchange
                                                                   (Sichttratte)
                                                                   „BRF“ = Brokerage fee
                                                                   (Wertpapierprovision)
                                                                   „CHG“ = Gebühren und an-
                                                                   dere Auslagen
                                                                   „CHK“ = Schecks
                                                                   „CLR“ = Geldbriefe/ Scheck-
                                                                   einreichungen
                                                                   „CMI“ = Posten für Cash Ma-
                                                                   nagement – Keine Einzelhei-
                                                                   ten
                                                                   „CMN“ = Posten für Cash
                                                                   Management – Notional Pool-
                                                                   ing
                                                                   „CMS“ = Posten für Cash
                                                                   Management – Sweeping
                                                                   „CMT“ = Posten für Cash
                                                                   Management – Topping
                                                                   „CMZ“ = Posten für Cash
                                                                   Management – Zero balan-
                                                                   cing„COL“ = Inkassi (bei An-
                                                                   gabe eines Hauptbetrages)
                                                                   „COM“ = Provision
                                                                   „DCR“ = Dokumenten-
                                                                   akkreditiv (bei Angabe eines
                                                                   Hauptbetrages)
                                                                   „DDT“ = Lastschriftpos-
                                                                   ten„DIV“ = Dividenden-Be-
                                                                   zugsrechte
                                                                   „EQA“ = Equivalent amount
                                                                   (Gegenwertverrechnung)
                                                                   „ECK“ = Eurocheques
                                                                   „FEX“ = Foreign exchange
                                                                   (Devisenhandel)
                                                                   „INT“ = Interest (Zinsen)
                                                                   „LBX“ = Schließfach
                                                                   „LDP“ = Loan deposit (Darle-
```

## [Seite 239](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=239)

```text
Financial Transaction Services (FinTS)                                        Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                    4.1 FV               B
Kapitel:          S.W.I.F.T.-Formate                                          Stand:                Seite:
Abschnitt:        MT 942                                                               20.01.2014              237

             Folge Sub- Tag Name                        For- Län Sta- An- Inhalt/Bemerkungen
                   folge                                mat ge tus zahl
                                                                          hen)
                                                                          „MSC“ = Miscellaneous (Ver-
                                                                          schiedenes)
                                                                          „RTI“ = Returned item (Rück-
                                                                          buchung)
                                                                          „SEC“ = Wertpapiere (bei
                                                                          Angabe eines Hauptbetra-
                                                                          ges)
                                                                          „STO“ = Standing order
                                                                          (Dauerauftrag)
                                                                          „TCK“ = Reiseschecks
                                                                          „TRF“ = Transfer (Übertrag)
                                                                          „VDA“ = Berichtigung des
                                                                          Wertstellungsdatums (wenn
                                                                          eine Buchung unter einem
                                                                          falschen Datum ausgeführt
                                                                          wurde, wird dieser Code für
                                                                          die Korrektur verwendet - es
                                                                          folgt die korrekte Buchung
                                                                          mit dem entsprechenden
                                                                          Code)
                                  Referenz               x ..16 M 1 Kundenreferenz. Bei Nicht-
                                                                          belegung wird „NONREF„
                                                                          eingestellt, zum Beispiel bei
                                                                          Schecknummer oder DTA-
                                                                          Satz A, Feld 10
                                  Konstante                       C 1 „//“, falls Bankreferenz vor-
                                                                          handen
                                  Bankreferenz           x ..16 O 1 Bankenreferenz (z.B. bei
                                                                          DTA: Feld 6b)
                                  Konstante                       C 1 <CR><LF>, falls „Weitere In-
                                                                          formationen“ vorhanden
                                  Weitere Informationen/ x ..34 O 1 Währungsart und Umsatz-
                                  Ursprungsbetrag und                     betrag in Ursprungswährung
                                                 22
                                  Gebührenbetrag                          (original currency amount) in
                                                                          folgendem Format:
                                                                          /OCMT/3a..15d/
                                                                          sowie Währungsart und Ge-
                                                                          bührenbetrag (charges) in
                                                                          folgendem Format:
                                                                          /CHGS/3a..15d/
                                                                          3a = 3-stelliger Währungs-
                                                                          code gemäß ISO 4217
                                                                          ..15d = Betrag mit Komma als
                                                                          Dezimalzeichen (gemäß
                                                                          S.W.I.F.T.-Konvention)
                             :86: Mehrzweckfeld                   O 1

             22
                  Die Belegung des Feldes wird empfohlen, wenn Ursprungswährung und Kontowährung voneinan-
                  der abweichen. Falls die Länge des Feldes nicht ausreicht, können die Angaben auch in Feld 86
                  eingestellt werden. In jedem Fall sind Originalbetrag und - falls vorhanden - Gebührenbetrag in
                  dasselbe Feld einzustellen.
```

## [Seite 240](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=240)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           238            20.01.2014 Abschnitt:   MT 942

           Folge Sub- Tag Name                  For- Län Sta- An- Inhalt/Bemerkungen
                 folge                          mat ge tus zahl
                          Konstante                        M 1 „:86:“
                          Informationen           x    .. M 6 siehe Belegungsrichtlinien
                                                      65          des MT 940 einschließlich
                                                                  der zugehörigen Geschäfts-
                                                                  vorfallcodes
           ↑ Ende des Wiederholungszyklus gemäß S.W.I.F.T.
                     :90D: Anzahl und Summe                O 1
                           der Soll-Buchungen
                           Konstante                       M 1 „:90D:“
                           Anzahl Soll-Buchungen n ..5 M 1
                           Währung                a    3 M 1 gemäß ISO 4217
                           Soll-Betrag            d ..15 M 1
                     :90C: Anzahl und Summe                O 1
                           der Haben-Buchungen
                           Konstante                       M 1 „:90C:“
                           Anzahl Haben-          n ..5 M 1
                           Buchungen
                           Währung                a    3 M 1 gemäß ISO 4217
                           Haben-Betrag           d ..15 M 1
```

## [Seite 241](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=241)

```text
Financial Transaction Services (FinTS)           Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                       4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                Stand:                Seite:
Abschnitt:     MT 942                                     20.01.2014              239
```

### ♦ Beispiel

```text
Folge Sub- Beispiel
      folge
            :20:1234567
            :21:9876543210
            :25:10020030/1234567
            :28C:4/1
            :34F:EURD800,
            :34F:EURC3000,
            :13D:0111031245+0100
            :61:0111011102DR800,NSTONONREF//55555
            /OCMT/EUR409,03/
            :86:008?00DAUERAUFTRAG?100599?20Miete Nov
            ember?3010020030?31234567
            ?32MUELLER?34339
            :61:0111021102CR3000,NTRFNONREF//55555
            /OCMT/EUR1533,88/
            :86:051?00UEBERWEISUNG?100599?20Gehalt Ok
            tober
            ?21Firma Mustermann GmbH?3050060400?31084
            7564700?32MUELLER?34339
            :90D:1EUR800,
            :90C:1EUR3000,
            -
```

## [Seite 242](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=242)

```text
Kapitel:            Version:             Financial Transaction Services (FinTS)
                B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:      S.W.I.F.T.-Formate
           240               20.01.2014 Abschnitt:    MT 942
```

### C.9.3 Version: SRG 2001/ Anpassung an das SEPA-Datenformat

„Interim Transaction Report“; basiert auf S.W.I.F.T. Standards Release Guide 2001
(keine Änderungen im SRG 2002)

### ♦ Übersicht

```text
(ohne konstante Felder)
 Folge Sub- Tag Sta- Inhalt
       folge    tus
                            23

                     :20: M      Auftragsreferenznummer
                     :21: O      Bezugsreferenznummer
                     :25: M      Kontobezeichnung
                    :28C: M      Auszugsnummer
                    :34F: M      Mindestbetrag (Kleinster Betrag der gemeldeten Umsätze)
                    :34F: C      Mindestbetrag (Kleinster Betrag der gemeldeten Haben-Umsätze)
                    :13D: M      Erstellungszeitpunkt
                          O      Wiederholungszyklus
                     :61: O      Umsatz
                     :86: O      Mehrzweckfeld
                    :90D: O      Anzahl und Summe der Soll-Buchungen
                    :90C: O      Anzahl und Summe der Haben-Buchungen
```

### ♦ Belegungsrichtlinien

```text
 Folge Sub- Tag Name                                For- Län Sta- An- Inhalt/Bemerkungen
       folge                                        mat ge tus zahl
                                                     24

                    :20: Auftragsreferenznum-                   M     1
                         mer
                         Konstante                             M      1 „:20:“
                         Referenz                    x    ..16 M      1 Referenznummer, die vom
                                                                        Sender als eindeutige Ken-
                                                                        nung für die Nachricht verge-
                                                                        ben wurde (z.B. als Referenz
                                                                        auf stornierte Nachrichten).
                                                                        Die Referenz darf nicht mit "/"
                                                                        starten oder enden; darf nicht
                                                                        "//" enthalten
                    :21: Bezugsreferenznum-                     O     1
                         mer
                         Konstante                             M      1 „:21:“
                         Referenz                    x    ..16 M      1 Bezugsreferenz oder
                                                                        „NONREF“
                                                                        Die Referenz darf nicht mit "/"

23
     M = Pflichtfeld, O = Kannfeld, C = Konditionalfeld
24
     a = alpha (erlaubt sind „A“-„Z“), c = character (erlaubt sind „A“-„Z“ und „0“-„9“), d = dezimal (Fließ-
      kommazahl, der Vorkommaanteil muss wenigstens ein Zeichen enthalten, ein Dezimalkomma ist
      Pflicht und in der maximalen Länge enthalten), n = nummerisch (erlaubt sind die Ziffern 0-9), x =
      alphanummerisch (erlaubt sind alle Zeichen aus dem SWIFT-Zeichensatz)
```

## [Seite 243](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=243)

```text
Financial Transaction Services (FinTS)                                Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                            4.1 FV               B
Kapitel:       S.W.I.F.T.-Formate                                     Stand:                Seite:
Abschnitt:     MT 942                                                          20.01.2014              241

             Folge Sub- Tag Name                      For- Län Sta- An- Inhalt/Bemerkungen
                   folge                              mat ge tus zahl
                                                       24

                                                                         starten oder enden; darf nicht
                                                                         "//" enthalten
                          :25: Kontobezeichnung                  M    1
                               Konstante                         M    1 „:25:“
                               Bank                    x    ..35 M    1 BLZ/Konto-Nr.
                                                                                            25
                                                                        oder BIC/Konto-Nr.
                                                                                   6
                                                                        oder IBAN
                                                                        wobei
                                                                        Konto-Nr. = max. 23 Stellen
                                                                        (ggf. mit Währung)
                                                                        BLZ = 8-stell. Bankleitzahl
                                                                        BIC = max. 11-stell. SWIFT-
                                                                        Code

                         :28C: Auszugsnummer                      M   1
                               Konstante                          M   1 „:28C:“
                               Auszugsnummer           n    ..5   M   1 falls eine Auszugsnummer
                                                                        nicht unterstützt wird, ist „0“
                                                                        einzustellen
                               Konstante                          C   1 „/“, falls Blattnummer belegt
                               Blattnummer             n    ..5   O   1 beginnend mit „1“
                         :34F: Mindestbetrag                      M   1 Kleinster Betrag der gemelde-
                                                                        ten Umsätze. Falls sich
                                                                        kleinster Soll- und Haben-
                                                                        Umsatz unterscheiden, sind
                                                                        beide Felder :34F: zu belegen
                               Konstante                          M   1 „:34F:“
                               Währung                 a    3     M   1 gemäß ISO 4217
                               Soll/Haben-Kennung      a    1     C   1 „D“, falls Soll-Umsatz, sonst
                                                                        leer
                               Betrag                  d    ..15 M    1
                         :34F: Mindestbetrag                     C    1 Kleinster Betrag der gemelde-
                                                                        ten Haben-Umsätze (nur, falls
                                                                        sich kleinster Soll- und Ha-
                                                                        ben-Umsatz unterscheiden)
                               Konstante                         M    1 „:34F:“
                               Währung                 a      3 M     1 gemäß ISO 4217
                               Soll/Haben-Kennung      a      1 M     1 „C“
                               Betrag                  d    ..15 M    1
                         :13D: Erstellungszeitpunkt              M    1
                               Konstante                         M    1 „:13D:“
                               Datum                   n      6 M     1 JJMMTT
                               Uhrzeit                 n      4 M     1 hhmm
                               Vorzeichen              x      1 M     1 „+“ bzw. „-„

25
  Bedürfen der besonderen Abstimmung zwischen Kunde und Bank.
Bei Bedarf ist vom Kreditinstitut zu prüfen, inwieweit für den jeweiligen Kunden die Umstellung erfolgen
kann. Der Kunde hat ggf. Anpassungen an seinem Electronic Banking Produkt vorzunehmen.
```

## [Seite 244](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=244)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           242            20.01.2014 Abschnitt:   MT 942

           Folge Sub- Tag Name                            For- Län Sta- An- Inhalt/Bemerkungen
                 folge                                    mat ge tus zahl
                                                           24

                                 Differenz                  n   4      M   1 Zeitzone, dargestellt als
                                                                             „hhmm“
           ↓ Beginn des Wiederholungszyklus gemäß S.W.I.F.T.
                      :61: Umsatz                          O               1
                           Konstante                       M               1 „:61:“
                           Datum                  n   6 M                  1 Valuta (JJMMTT)

                                                                                Gemäß EPC-Regelwerk zu
                                                                               SEPA Direct Debit:
                                                                               Fälligkeitsdatum des Einzugs
                                                                               (Due Date). Soweit das Fäl-
                                                                               ligkeitsdatum kein TARGET-
                                                                               Geschäftstag ist, ist das Da-
                                                                               tum Valuta der dem Due Date
                                                                               folgende TARGET-
                                                                               Geschäftstag.
                                 Buchungsdatum              n    4     O   1   MMTT
                                 Soll/Haben-Kennung         a   ..2    M   1   „C“ = Haben
                                                                               „D“ = Soll
                                                                               „RC“ = Storno Haben
                                                                               „RD“ = Storno Soll
                                 Währungsart                a   1      O   1   dritte Stelle der Währungs-
                                                                               bezeichnung, falls sie zur Un-
                                                                               terscheidung notwendig ist
                                 Betrag                     d   ..15 M     1   in Kontowährung
                                 Konstante                  a     1 M      1   „N“
                                 Buchungsschlüssel          c     3 M      1   siehe Tabelle „Buchungs-
                                                                               schlüssel“ im Kapitel zum
                                                                               MT940
                                 Referenz                   x   ..16 M     1   Kundenreferenz. Bei Nicht-
                                                                               belegung wird „NONREF„
                                                                               eingestellt, zum Beispiel bei
                                                                               Schecknummer oder DTA-
                                                                               Satz A, Feld 10

                                                                               Wenn „KREF+“ eingestellt ist,
                                                                               dann erfolgt die Angabe der
                                                                               Referenznummer in Tag :86:
                                                                               .

                                 Konstante                             C   1 „//“, falls Bankreferenz vor-
                                                                             handen
                                 Bankreferenz               x   ..16 O     1 Bankenreferenz (z.B. bei
                                                                             DTA: Feld 6b)
                                 Konstante                             C   1 <CR><LF>, falls „Weitere In-
                                                                             formationen“ vorhanden
```

## [Seite 245](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=245)

```text
Financial Transaction Services (FinTS)                                          Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                      4.1 FV               B
Kapitel:           S.W.I.F.T.-Formate                                           Stand:                Seite:
Abschnitt:         MT 942                                                                20.01.2014              243

             Folge Sub- Tag Name                              For- Län Sta- An- Inhalt/Bemerkungen
                   folge                                      mat ge tus zahl
                                                                24

                                    Weitere Informationen/      x    ..34 O    1 Währungsart und Umsatz-
                                    Ursprungsbetrag und                          betrag in Ursprungswährung
                                                   26
                                    Gebührenbetrag                               (original currency amount) in
                                                                                 folgendem Format:
                                                                                 /OCMT/3a..15d/
                                                                                 sowie Währungsart und Ge-
                                                                                 bührenbetrag (charges) in
                                                                                 folgendem Format:
                                                                                 /CHGS/3a..15d/
                                                                                 3a = 3-stelliger Währungs-
                                                                                 code gemäß ISO 4217
                                                                                 ..15d = Betrag mit Komma als
                                                                                 Dezimalzeichen (gemäß
                                                                                 S.W.I.F.T.-Konvention)
                              :86: Mehrzweckfeld                           O   1
                                   Konstante                               M   1 „:86:“
                                   Informationen                x     ..   M   6 siehe Belegungsrichtlinien
                                                                     65          des MT 940 einschließlich
                                                                                 der zugehörigen Geschäfts-
                                                                                 vorfallcodes
              ↑ Ende des Wiederholungszyklus gemäß S.W.I.F.T.
                        :90D: Anzahl und Summe                O                1
                              der Soll-Buchungen
                              Konstante                       M                1 „:90D:“
                              Anzahl Soll-Buchungen n ..5 M                    1
                              Währung                a   3 M                   1 gemäß ISO 4217
                              Soll-Betrag            d ..15 M                  1
                        :90C: Anzahl und Summe                O                1
                              der Haben-Buchungen
                              Konstante                       M                1 „:90C:“
                              Anzahl Haben-          n ..5 M                   1
                              Buchungen
                              Währung                a   3 M                   1 gemäß ISO 4217
                              Haben-Betrag           d ..15 M                  1

             26
                  Die Belegung des Feldes wird empfohlen, wenn Ursprungswährung und Kontowährung voneinander
                   abweichen. Falls die Länge des Feldes nicht ausreicht, können die Angaben auch in Feld 86 ein-
                   gestellt werden. In jedem Fall sind Originalbetrag und - falls vorhanden - Gebührenbetrag in das-
                   selbe Feld einzustellen.
```

## [Seite 246](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=246)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     S.W.I.F.T.-Formate
           244            20.01.2014 Abschnitt:   MT 942
```

### ♦ Beispiel

```text
Folge Sub- Beispiel
      folge
                 :20:1234567
                 :21:9876543210
                 :25:10020030/1234567
                 :28C:4/1
                 :34F:EURD800,
                 :34F:EURC3000,
                 :13D:0211031245+0100
                 :61:0211011102DR800,NSTONONREF//55555
                 :86:008?00DAUERAUFTRAG?100599?20Miete Nov
                 ember?3010020030?31234567
                 ?32MUELLER?34339
                 :61:9911021102CR3000,NTRFNONREF//55555
                 :86:051?00UEBERWEISUNG?100599?20Gehalt Ok
                 tober
                 ?21Firma Mustermann GmbH?3050060400?31084
                 7564700?32MUELLER?34339
                 :90D:1EUR800,
                 :90C:1EUR3000,
                 -
```

## [Seite 247](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=247)

```text
Financial Transaction Services (FinTS)                               Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                           4.1 FV               B
Kapitel:       Anlagen                                               Stand:                Seite:
Abschnitt:     Börsenplatzcodierungen                                         20.01.2014              245
```

### D. ANLAGEN

### D.1 Börsenplatzcodierungen

```text
Ausgewählte Börsenplätze und zugehöriger MIC-Code gemäß ISO 10383. Falls am
angegebenen Börsenplatz mehrere Börsen mit unterschiedlichem MIC-Code exis-
tieren, ist in Klammern jeweils der Name der Börse angegeben, auf den sich der
MIC-Code bezieht.

Deutsche Börsenplätze                            Code
Berlin                                           XBER
Bremen                                           XBRE
Düsseldorf                                       XDUS
Frankfurt                                        XFRA
Hamburg                                          XHAM
Hannover                                         XHAN
München                                          XMUN
Stuttgart                                        XSTU
XETRA                                            XETR
EUREX                                            XEUR

Europäische Börsenplätze                         Code
Amsterdam (Amsterdam Exchanges)                  XAMS
Antwerpen                                        XANT
Athen                                            XATH
Barcelona                                        XBAR
Bern                                             XBRN
Bilbao                                           XBIL
Bordeaux                                         XBOR
Bratislawa                                       XBRA
Budapest                                         XBUD
Brüssel (Société de la Bourse des Valeurs)       XBRU
Brüssel (EASDAQ)                                 XEAS
Dublin (Irish Stock Exchange)                    XDUB
Helsinki (Helsinki Stock Exchange)               XHEL
Istanbul                                         XIST
Kopenhagen (Kobenhavns Fondsbors)                XCSE
Lille                                            XLIL
Lissabon                                         XLIS
Ljubljana                                        XLJU
London (London Stock Exchange)                   XISE
London (London International Financial Futures   XLIF
and Options Exchange)
Luxemburg                                        XLUX
Lyon                                             XLYO
Madrid (Bolsa de Madrid)                         XMAD
Mailand                                          XMIL
```

## [Seite 248](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=248)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     Anlagen
           246            20.01.2014 Abschnitt:   Börsenplatzcodierungen

           Europäische Börsenplätze                                 Code
           Marseille                                                XMAR
           Nancy                                                    XNAY
           Nantes                                                   XNAN
           Nicosia                                                  XCYS
           Oslo                                                     XOSL
           Paris (Société des Bourses Francaises)                   XPAR
           Prag                                                     XPRA
           Reykjavik                                                XICE
           Rom (Mercato Italiano Futures)                           XMIF
           Sofia                                                    XBUL
           Stockholm                                                XSSE
           Valencia                                                 XVAL
           Warschau                                                 XWAR
           Valletta                                                 XMAL
           Wien (Wiener Wertpapierbörse)                            XVIE
           Wien (Österreichische Termin- und Optionsbörse)          XOTB
           Zagreb                                                   XZAG
           Zürich (Schweizer Börse)                                 XSWX
           Zürich (ISMA)                                            XISM

           Internationale Börsenplätze (Auswahl)                    Code
           Bangkok                                                  XBKK
           Boston                                                   XBOS
           Buenos Aires                                             XBUE
           Chicago (Chicago Stock Exchange)                         XCHI
           Hongkong (Stock Exchange of Hongkong)                    XHKG
           Johannesburg (Johannesburg Stock Exchange)               XJSE
           Kuala Lumpur (Kuala Lumpur Stock Exchange)               XKLS
           México                                                   XMEX
           Montreal (Montreal Exchange)                             XMON
           Moskau                                                   XMOS
           New York (American Stock Exchange)                       XASE
           New York (New York Stock Exchange)                       XNYS
           New York (New York Futures Exchange)                     XNYF
           Rio de Janeiro                                           XRIO
           San Francisco (Pacific Stock Exchange)                   XPSE
           São Paulo (Bolsa de Valores de São Paulo)                XBSP
           Shanghai (Shanghai Stock Exchange)                       XSHG
           Singapur (Stock Exchange of Singapur)                    XSES
           Sydney (Australian Stock Exchange)                       XASX
           Tokio (Tokyo Stock Exchange)                             XTKS
           Toronto (Toronto Stock Exchange)                         XTSE
```

## [Seite 249](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=249)

```text
Financial Transaction Services (FinTS)                                     Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                 4.1 FV               B
Kapitel:    Anlagen                                                        Stand:                Seite:
Abschnitt:  Berechnung der Prüfziffer für interne Zuordnungsdaten                   20.01.2014              247
(Kunden-Referenznummer)
```

### D.2 Berechnung der Prüfziffer für interne Zuordnungsdaten

```text
(Kunden-Referenznummer)27
          (nach DIN ISO 7064, MOD 11,10)
```

### D.2.1 Rechengang

```text
Die internen Zuordnungsdaten (Kunden-Referenznummer) bestehen aus 12 Ziffern
und einer einstelligen Prüfziffer, bilden also eine 13stellige Zeichenkette. Diese Ket-
te wird Zeichen für Zeichen von links nach rechts verarbeitet.
Mit dem Index j = 1..n (wobei n die Anzahl der Zeichen in der Kette einschließlich
Prüfziffer ist) und mit dem Anfangswert P1 = M für j = 1 berechnet man
           Sj = PjI(M+1) + a(n-j+1)
           P(j+1) = SjIIM x 2
Dabei ist
IIM         der Rest nach Division durch M; falls dieser gleich Null ist, ist statt dessen
            Wert M einzusetzen.
I(M+1)      der Rest nach Division durch (M+1); hier wird der Rest niemals gleich Null
a(n-j+1)    der Zeichenwert
Bei der Prüfung gilt die Kette als richtig, wenn Sn = 1 (mod M) ist.
Zur Berechnung des Prüfzeichens wird a1 so gewählt, dass PnI(M+1) + a1 = 1 (mod M)
ist. Mit dem für a1 gefundenen Wert werden die internen Zuordnungsdaten (Kun-
den-Referenznummer) ergänzt.

27
      Entnommen aus „Richtlinien für einheitliche Zahlungsverkehrsvordrucke und Merkblätter für neu-
      trale Zahlungsverkehrsvordrucke“.
```

## [Seite 250](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=250)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
             B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:   Anlagen
           248            20.01.2014 Abschnitt: Berechnung der Prüfziffer für interne Zuordnungsdaten
                                     (Kunden-Referenznummer)
```

### D.2.2 Beispiel

```text
Die internen Zuordnungsdaten (Kunden-Referenznummer) lauten 100845456115.
Sie sind am rechten Ende zu ergänzen durch die Prüfziffer nach DIN ISO 7064,
MOD 11,10.
```

### ♦ Rechnung

```text
Schritt          Über-          nächster     Zwischen-        Zwischen-           Produkt
               tragenes         Zeichen-      summe             summe            (mod 11)
                Produkt           wert                       (mod 10) x 2        Übertrag
                                                              = Produkt
    j            PjI11      +     a(n-j+1)       = Sj        SjII x 2=P(j+1)       P(j+1)I11
    1                                2                              3                 4
    1             10        +        1          = 11           1x2=2                  2
    2              2        +        0          =2             2x2=4                  4
    3              4        +        0          =4             4x2=8                  8
    4              8        +        8          = 16          6 x 2 = 12              1
    5              1        +        4          =5            5 x 2 = 10             10
    6             10        +        5          = 15          5 x 2 = 10             10
    7             10        +        4          = 14           4x2=8                  8
    8              8        +        5          = 13           3x2=6                  6
    9              6        +        6          = 12           2x2=4                  4
   10              4        +        1          =5            5 x 2 = 10             10
   11             10        +        1          = 11           1x2=2                  2
   12              2        +        5          =7            7 x 2 = 14              3
   13              3        +        8          =1
                                              (mod 10)
```

Die gesuchte Prüfziffer ist 8.

### ♦ Erläuterungen

```text
Der Ausgangswert, auf den im 1. Schritt der 1. Zeichenwert addiert wird, ist immer
10.
Zwischensumme (mod 10): Das Ergebnis der Rechenoperation in Sp. 2 wird durch
                        10 dividiert; der Divisionsrest (Einerstelle des Ergeb-
                        nisses) ergibt die Zwischensumme SjII10.
                                   Ist dieser Wert = 0, ist statt dessen der Wert 10 zu
                                   setzen.
Produkt (mod 11):                  Das Produkt in Sp. 3 wird durch 11 dividiert; der Divisi-
                                   onsrest ergibt den nächsten Berechnungsschritt.
Prüfziffer:                        Im letzten Berechnungsschritt ist der Übertrag auf den
                                   Wert 11 (= 1 (mod 10)) zu ergänzen. Der gefundene
                                   Zeichenwert ist die Prüfziffer. Ist der Übertrag aus
                                   Schritt 12 jedoch = 1, so ist die Prüfziffer = 0.
```

## [Seite 251](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=251)

```text
Financial Transaction Services (FinTS)                                         Version:               Kapitel:
Dokument: Messages - Finanzdatenformate                                                     4.1 FV                B
Kapitel:           Anlagen                                                     Stand:                 Seite:
Abschnitt:         Länderkennzeichen und Währungscodes                                  20.01.2014               249
```

### D.3 Länderkennzeichen und Währungscodes

```text
Nachfolgend sind für ausgewählte Länder jeweils der Ländercode laut ISO 3166-1
sowie der Währungscode und die Anzahl der Währungsnachkommastellen laut ISO
4217 aufgelistet:
    Ländername                      Ländercode       Ländercode       Währungs-         Nachkomma-
                                    (numerisch)       (Alpha-2)         code              stellen
                                                                             *
    Belgien                             056              BE             BEF                  0
    Bulgarien                           100              BG             BGL                  2
    Dänemark                            208              DK             DKK                  2
                                           28
    Deutschland                        280               DE             DEM*                 2
    Finnland                            246               FI            FIM*                 2
    Frankreich                          250              FR             FRF*                 2
    Griechenland                        300              GR             GRD*                 0
    Großbritannien                      826              GB             GBP                  2
    Irland                              372               IE            IEP*                 2
    Island                              352               IS             ISK                 2
    Italien                             380               IT             ITL*                0
    Japan                               392              JP              JPY                 0
    Kanada                              124              CA             CAD                  2
    Kroatien                            191              HR             HRK                  2
    Liechtenstein                       438               LI            CHF                  2
    Luxemburg                           442              LU             LUF*                 0
    Niederlande                         528              NL             NLG*                 2
    Norwegen                            578              NO             NOK                  2
    Österreich                          040              AT             ATS*                 2
    Polen                               616              PL             PLN                  2
    Portugal                            620              PT             PTE*                 0
    Rumänien                            642              RO             ROL                  2
    Russische Föderation                643              RU             RUR                  2
    Schweden                            752              SE             SEK                  2
    Schweiz                             756              CH             CHF                  2
    Slowakei                            703              SK             SKK                  2
    Slowenien                           705               SI             SIT                 2
    Spanien                             724              ES             ESP*                 0
    Tschechien                          203              CZ             CZK                  2
    Türkei                              792              TR             TRY                  2
    Ungarn                              348              HU             HUF                  2
    USA                                 840              US             USD                  2
    Euro                                978              EU             EUR                  2

*
      Die ab 01.01.2002 nicht mehr existierenden Währungscodes sind hier weiterhin aufgeführt, da sie
      im Rahmen von z.B. auf diese Währungen lautenden Wertpapieranleihen noch übergangsweise
      weiterhin gültig sind.
28
      Der neue Code 276 wird derzeit noch nicht verwendet, da der Code 280 im Kreditgewerbe ge-
      bräuchlicher ist.
```

## [Seite 252](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=252)

```text
Kapitel:            Version:            Financial Transaction Services (FinTS)
                B                4.1 FV Dokument: Messages - Finanzdatenformate
Seite:              Stand:              Kapitel:     Anlagen
           250               20.01.2014 Abschnitt:   Europäische Kontenadressierung
```

### D.4 Europäische Kontenadressierung

```text
Die DEG „Kontoverbindung“ (s. Kap. Fehler! Verweisquelle konnte nicht gefun-
                                                                           29
den werden.) ist für wichtige europäische Zielländer wie folgt zu belegen:

Belgien:
      Länderkennzeichen:                  056
            Kreditinstitutscode:          Das Feld wird nicht belegt (Der Bank-Code ist fester
                                          Bestandteil der Kontonummer).
            Konto-/Depotnummer:           Es ist die gesamte Ziffernfolge (genau 12-stellig)
                                          einzutragen.
                                          3 n30          7n                         2n

                                          Bank-Code      No. Compte oder Rekeningnr. Check Digit

Dänemark:
     Länderkennzeichen:                   208
            Kreditinstitutscode:          Das Feld wird mit dem S.W.I.F.T.-Code belegt.
                                          8 bzw. 11 an

                                          S.W.I.F.T.-Code

            Konto-/Depotnummer:           Der Bank-Code ist fester Bestandteil der Kontonum-
                                          mer. Es ist die gesamte Ziffernfolge (max. 14-stel-
                                          lig) einzutragen.
                                          4n                  max. 9 n                             1

                                          Bank-Code           Konto                                Check digit

Deutschland:
      Länderkennzeichen:                  280
            Kreditinstitutscode:          Das Feld wird mit der Bankleitzahl belegt.
                                          8n

                                          Bankleitzahl

            Konto-/Depotnummer:           Der Bank-Code ist kein fester Bestandteil der Kon-
                                          tonummer. Es ist die Kontonummer einzutragen.
                                          10 n

                                          Kontonummer

29
      vgl. „Register of European Account Numbers“, ECBS Technical Report TR 201, Version 2.1, Sep-
      tember 1999 (http://www.ecbs.org/download/tr201v2.1.pdf)
30
      Die Formatangabe gibt Länge und Datentyp des jeweiligen Feldes/Subfeldes an (n = numerisch;
      an = alphanumerisch)
```

## [Seite 253](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=253)

```text
Financial Transaction Services (FinTS)                                        Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                    4.1 FV                   B
Kapitel:       Anlagen                                                        Stand:                Seite:
Abschnitt:     Europäische Kontenadressierung                                          20.01.2014                  251

             Finnland:
                   Länderkennzeichen:              246
                   Kreditinstitutscode:            Das Feld wird nicht belegt (Der Bank-Code ist fester
                                                   Bestandteil der Kontonummer).
                   Konto-/Depotnummer:             Es ist die gesamte Ziffernfolge (max. 14-stellig) ein-
                                                   zutragen.
                                                   6n                       max. 7 n                     1

                                                   Bank-Code                Kontonummer                  Check Digit

             Frankreich:
                   Länderkennzeichen:              250
                   Kreditinstitutscode:            Das Feld wird nicht belegt.
                   Konto-/Depotnummer:             Der RIB-Code ist eine Kombination aus Bank-Code
                                                   und Kontonummer. Es ist die gesamte Ziffernfolge
                                                   (genau 23 Stellen) einzutragen.
                   5n                  5n                   11 an                                        2n

                   Code banque         Code guichet         No. de Compte                                Cié RIB

             Griechenland:
                   Länderkennzeichen:              300
                   Kreditinstitutscode:            Das Feld wird mit dem S.W.I.F.T.-Code belegt.
                                                   8 bzw. 11 an

                                                   S.W.I.F.T.-Code

                   Konto-/Depotnummer:             Der Bank-Code ist fester Bestandteil der Kontonum-
                                                   mer. Es ist die gesamte Ziffernfolge (genau 19 Zei-
                                                   chen) einzutragen.
                   3n            3n         12 n                                           1n

                   Bank code     Branch code Account Number                                Check digit

             Großbritannien:
                   Länderkennzeichen:              826
                   Kreditinstitutscode:            Das Feld wird mit dem Sort-Code belegt.
                                                   6n

                                                   Sort-Code

                   Konto-/Depotnummer:             Es ist die Kontonummer einzutragen.
                                                   8n

                                                   Account Number
```

## [Seite 254](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=254)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     Anlagen
           252            20.01.2014 Abschnitt:   Europäische Kontenadressierung

           Irland:
                     Länderkennzeichen:           372
                     Kreditinstitutscode:         Das Feld wird mit dem Sort-Code belegt.
                                                  6n

                                                  Sort-Code

                     Konto-/Depotnummer:          Es ist die Kontonummer einzutragen.
                                                  8n

                                                  Account Number

           Island:
                  Länderkennzeichen:              352
                     Kreditinstitutscode:         Das Feld wird mit dem Bank-Code belegt. Alternativ
                                                  kann auch der S.W.I.F.T.-Code angegeben werden.
                                                  4n

                                                  Bankanúmer

                     Konto-/Depotnummer:          Es ist die Kontonummer einzutragen.
                                                  18 n

                                                  Reikningsnúmer

           Italien:
                   Länderkennzeichen:             380
                     Kreditinstitutscode:         Das Feld wird mit dem S.W.I.F.T.-Code belegt.
                                                  8- bzw. 11 an

                                                  S.W.I.F.T.-Code

                     Konto-/Depotnummer:          Der Coordinata Bancaria ist eine Kombination aus
                                                  Bank-Code und Kontonummer. Es ist die gesamte
                                                  Ziffernfolge (genau 23 Stellen) einzutragen.
                     1a 5n                5n                      max. 12 x

                     CIN ABI Code         CAB Code                Numero di Conto

           Liechtenstein:
                 Länderkennzeichen:               438
                     Kreditinstitutscode:         Das Feld wird mit dem Bank-Code („SIC-Code) be-
                                                  legt. Alternativ kann auch der S.W.I.F.T.-Code an-
                                                  gegeben werden.
                                                  max. 5 an

                                                  SIC-Code
```

## [Seite 255](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=255)

```text
Financial Transaction Services (FinTS)                                   Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                               4.1 FV               B
Kapitel:       Anlagen                                                   Stand:                Seite:
Abschnitt:     Europäische Kontenadressierung                                     20.01.2014              253

                   Konto-/Depotnummer:          Es ist die Kontonummer einzutragen.
                                                max. 16 an

                                                Kontonummer

             Luxemburg:
                  Länderkennzeichen:            442
                   Kreditinstitutscode:         Das Feld wird mit dem S.W.I.F.T.-Code belegt.
                                                8- bzw. 11 an

                                                S.W.I.F.T.-Code

                   Konto-/Depotnummer:          Der Bank-Code ist ein fester Bestandteil der Konto-
                                                nummer (max. 14-stellig).
                                                2n     6n                  2n       4 an

                                                Bank- Numeró de Compte       Check bankinterne
                                                Code                         Digit Kennziffer

             Niederlande:
                   Länderkennzeichen:           528
                   Kreditinstitutscode:         Das Feld wird mit dem S.W.I.F.T.-Code belegt.
                                                8- bzw. 11 an

                                                S.W.I.F.T.-Code

                   Konto-/Depotnummer:          Der Bank-Code ist ein fester Bestandteil der Konto-
                                                nummer (insgesamt max. 9-stellig, davon Bank-
                                                Code 2- bis 3-stellig und Kontonummer max. 7-
                                                stellig).
                                                10 n

                                                Rekeningnummer

             Norwegen:
                  Länderkennzeichen:            578
                   Kreditinstitutscode:         Das Feld wird nicht belegt (Der Bank-Code ist ein
                                                fester Bestandteil der Kontonummer).
                   Konto-/Depotnummer:          Es ist die Kontonummer (max. 11-stellig) einzutra-
                                                gen.
                                                4n                7n                1n

                                                Registernummer Konto                Check digit

             Österreich:
                   Länderkennzeichen:           040
                   Kreditinstitutscode:         Das Feld wird mit der Bank-Code belegt. Alternativ
                                                kann auch der S.W.I.F.T.-Code angegeben werden.
```

## [Seite 256](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=256)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     Anlagen
           254            20.01.2014 Abschnitt:   Europäische Kontenadressierung

                                                  5n

                                                  Bankleitzahl

                    Konto-/Depotnummer:           Es ist die Kontonummer einzutragen.
                                                  11 n

                                                  Kontonummer

           Portugal:
                 Länderkennzeichen:               620
                    Kreditinstitutscode:          Das Feld wird nicht belegt (Der Bank-Code ist ein
                                                  fester Bestandteil der Kontonummer).
                    Konto-/Depotnummer:           Es ist die gesamte Ziffernfolge (insgesamt max. 21
                                                  Stellen) einzutragen.
                    4n              4n             11 n                             2n

                    National Bank   Bank Branch    Kontonummer                      Check
                    Code            Code                                            Digit

           Schweden:
                Länderkennzeichen:                752
                    Kreditinstitutscode:          Das Feld wird nicht belegt (Der Bank-Code ist ein
                                                  fester Bestandteil der Kontonummer).
                    Konto-/Depotnummer:           Es ist die Kontonummer (insgesamt max. 15-stellig,
                                                  meist 11-stellig) anzugeben.
                                                  4n               6n              1n

                                                  Bank-Code        Kontonummer     Check Digit

           Schweiz:
                Länderkennzeichen:                756
                    Kreditinstitutscode:          Der Bank-Code ist kein fester Bestandteil der Kon-
                                                  tonummer. Alternativ kann auch der S.W.I.F.T.-
                                                  Code angegeben werden.
                                                  max. 5 n

                                                  Clearingnummer

                    Konto-/Depotnummer:           Es ist die Kontonummer einzutragen.
                                                  max. 16 an

                                                  Kontonummer

           Spanien:
                 Länderkennzeichen:               724
                    Kreditinstitutscode:          Das Feld wird nicht belegt (Der Bank-Code ist ein
                                                  fester Bestandteil der Kontonummer).
```

## [Seite 257](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=257)

```text
Financial Transaction Services (FinTS)                                    Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                                4.1 FV               B
Kapitel:     Anlagen                                                      Stand:                Seite:
Abschnitt:   Europäische Kontenadressierung                                        20.01.2014              255

                 Konto-/Depotnummer:          Es ist die gesamte Ziffernfolge (genau 20-stellig)
                                              einzutragen.
                 4n             4n             2n     10 n

                 Código de      Código de      Dígitos Número de cuenta
                 entidad        oficina        de control
```

## [Seite 258](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=258)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     Anlagen
           256            20.01.2014 Abschnitt:   Verweise auf verwendete Dokumente
```

### D.5 Verweise auf verwendete Dokumente

```text
Die Verweise und weiterführende Literatur sind nachfolgend nach Themenberei-
chen geordnet:
```

### ♦ FinTS

```text
[Formals]             Financial Transaction Services (FinTS) – Formals (Grundsätzliche
                      Festlegungen), Version 3.0 ff, Die deutsche Kreditwirtschaft

[Syntax]              Financial Transaction Services (FinTS) – XML-Syntax, Version 4.0
                      ff, Die Deutsche Kreditwirtschaft
```

### ♦ Allgemeines

```text
[ISO 639-1]           ISO 639-1:2002: Code for the representation of names of lan-
                      guages – Part 1: Alpha-2 code
                      (http://lcweb.loc.gov/standards/iso639-2/iso639jac.html)

[ISO 3166]            ISO 3166-1:1996: Code for the representation of names of coun-
                      tries and their subdivisions - Part 1: Country code
                      (http://www.din.de/gremien/nas/nabd/iso3166ma/ oder
                      http://www.unece.org/trade/lcode/loc99.zip)

[ISO 4217]            ISO 4217:1995: Codes for the representation of currencies and
                      funds

[ISO 8601]            ISO 8601:2000: Data elements and interchange formats -- Infor-
                      mation interchange -- Representation of dates and times
                      (http://www.iso.ch/markete/8601.pdf)

[ISO 8859]            ISO 8859-1:1987: Information processing - 8 bit single-byte coded
                      graphic character sets - Part 1: Latin alphabet No. 1

[ISO 13616]           ISO 13616: Banking and related services - International Bank Ac-
                      count Number (IBAN)

[EBS 204]             IBAN: International Bank Account Number (EBS 204), hrsg. v. Eu-
                      ropean Committee for Banking Standards, November 1996
                      (http://www.ecbs.org/download.html)

[SIG 203]             IBAN: Standard Implementation Guidelines (SIG 203), hrsg. v. Eu-
                      ropean Committee for Banking Standards, November 1996
                      (http://.www.ecbs.org/download.html)
```

### ♦ Sicherheit

```text
[ZKA-Abkommen]
             Kryptographische Verfahren des deutschen Kreditgewerbes für die
             Elektronische Unterschrift und für die Verschlüsselung im Rahmen
             der Kunde-Bank-Kommunikation
             in: ZKA-Abkommen über die Datenfernübertragung zwischen
```

## [Seite 259](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=259)

```text
Financial Transaction Services (FinTS)                             Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                         4.1 FV               B
Kapitel:       Anlagen                                             Stand:                Seite:
Abschnitt:     Verweise auf verwendete Dokumente                            20.01.2014              257

                              Kunden und Kreditinstituten (DFÜ-Abkommen) v. 15.03.1995, An-
                              lage 2

             [ISO 9735-5]     ISO 9735-5:1999 Electronic data interchange for administration,
                              commerce and transport - (EDIFACT) - Application level syntax
                              rules; (Syntax version number: 4) - Part 5: Security rules for batch
                              EDI (Authenticity; Integrity and Non-repudiation of origin)

             [ISO 9735-7]     ISO 9735-7:1999 Electronic data interchange for administration,
                              commerce and transport - (EDIFACT) - Application level syntax
                              rules; (Syntax version number: 4) – Part 7: Security rules for batch
                              EDI (Confidentiality)

             [ISO 9735-9]     ISO 9735-9:1999 Electronic data interchange for administration,
                              commerce and transport - (EDIFACT) - Application level syntax
                              rules; (Syntax version number: 4) – Part 9: Security key and certif-
                              icate management message (Message type - KEYMAN)

             [ISO 9796-2]     ISO 9796-2:1997: Information technology - Security techniques -
                              Digital signature scheme giving message recovery – Part 2:
                              Mechanisms using a hash-function

             [ISO 9796-3]     ISO 9796-3:2000 Information technology - Security techniques -
                              Digital signature scheme giving message recovery – Part 3: Dis-
                              crete logarithm based mechanisms

             [ISO 10116]      ISO 10116:1997 Information technology Security techniques -
                              Modes of operation for an n-bit block cipher algorithm

             [ISO 10118-2]    ISO 10118-2:1994 Information technology - Security techniques -
                              Hash functions Part 2: Hash functions using an n-bit block cipher
                              algorithm

             [ISO 10118-3]    ISO 10118-3:1998 Information technology - Security techniques -
                              Hash functions Part 3: Dedicated hash-functions, Draft, 1997

             [ISO 10126-1]    ISO 10126-1:1991: Banking - Procedures for message encipher-
                              ment (wholesale) – Part 1: General principles

             [ISO 10126-2]    ISO 10126-2:1991 Banking - Procedures for message encipher-
                              ment (wholesale) – Part 2: DEA algorithm

             [X3.92]          ANSI X3.92-1981 (R1987): Data Encryption Algorithm

             [X3.106]         ANSI X3.106-1983 (R1996): Data Encryption Algorithm, Modes of
                              operation for the

             [X9.19]          ANSI X9.19-1996: Financial Institution Retail Message Authentica-
                              tion
```

## [Seite 260](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=260)

```text
Kapitel:         Version:            Financial Transaction Services (FinTS)
            B                 4.1 FV Dokument: Messages - Finanzdatenformate
Seite:           Stand:              Kapitel:     Anlagen
           258            20.01.2014 Abschnitt:   Verweise auf verwendete Dokumente

           [X9.23]               ANSI X9.23-1995 (R1995): Financial Institution Encryption of
                                 Wholesale Financial Messages

           [CIPHER]              EDIFACT Message Implementation Guidelines: Ciphered Text
                                 Message. CIPHER, SJWG; Working Draft Version, Paris Septem-
                                 ber 16th 1994

           [EDIFACT SIG]
                                 EDIFACT        Security      Implementation          Guidelines,
                                 Trade/WP.4/R.1026/Add.2, 22 February

           [KEYMAN]              MIG Handbook UN/EDIFACT Message KEYMAN (proposed draft),
                                 June 30, 1995

           [RSA]                 R. Rivest, A. Shamir, L. Adleman: A method for obtaining digital
                                 signatures and public key cryptosystems, Communications of the
                                 ACM, vol. 21 no. 2, 1978.

           [RIPEMD]              H. Dobbertin, A. Bosselaers, B. Preneel: „RIPEMD-160, a
                                 strengthened version of RIPEMD“, Fast Software Encryption -
                                 Cambridge Workshop 1996, LNCS, Band 1039, D. Gollmann, Ed.,
                                 Springer-Verlag, 1996, S. 71-82
                                 (http://www.esat.kuleuven.ac.be/~bosselae/ripemd160.html)
```

### ♦ Transportmedienspezifische Festlegungen

```text
[RFC 791]             Request for Comment (RFC) 791: Internet Protocol (IP), Septem-
                      ber 1981

[RFC 1700]            Request for Comment (RFC) 1700: Assigned Numbers, Oktober
                      1994

[RFC 2616]            Request for Comment (RFC) 2616: Hypertext Transfer Protocol –
                      HTTP/1.1, Juni 1999

[RFC 821]             Simple Mail Transfer Protocol

[RFC 2045]            Multipurpose Internet Mail Extensions (MIME) Part One: Format of
                      Internet Message Bodies

□                     [RFC 2046]       Multipurpose Internet Mail Extensions (MIME)
                      Part Two: Media Types
```

Bezugsquelle für RFC-Dokumente: z. B. ftp://ftp.eunet.de/pub

### ♦ Geschäftsvorfälle

```text
[Richtl. ZV]          Richtlinien für einheitliche Zahlungsverkehrsvordrucke und Merk-
                      blätter für neutrale Zahlungsverkehrsvordrucke

[SWIFT]               S.W.I.F.T. User Handbook, October 1998 Standards Release
```

## [Seite 261](FinTS_4.1_Messages_Finanzdatenformate.pdf#page=261)

```text
Financial Transaction Services (FinTS)                              Version:              Kapitel:
Dokument: Messages - Finanzdatenformate                                          4.1 FV               B
Kapitel:        Anlagen                                             Stand:                Seite:
Abschnitt:      Verweise auf verwendete Dokumente                            20.01.2014              259

             [ISO 6166]        ISO 6166: International Securities Numbering System

             [ISO 9362]        ISO 9362: Bank Identifier Code (BIC)

             [ISO 10383]       ISO 10383: Market Identifier Code (MIC)

             [ISO 15022-1]     ISO 15022-1:1999 Securities - Scheme for messages (Data Field
                               Dictionary) - Part 1: Data field and message design rules and
                               guidelines (http://www.iso15022.org)

             [ISO 15022-2]     ISO 15022-2:1999 Securities - Scheme for messages (Data Field
                               Dictionary) - Part 2: Maintenance of the Data Field Dictionary and
                               Catalogue of Messages (http://www.iso15022.org)

             [TR 201]          Register of European Account Numbers, Technical Report TR
                               201, Version 2.1, hrsg. v. European Committee for Banking
                               Standards,                   September               1999
                               (http://www.ecbs.org/download/tr201v2.1.pdf)

             [IPI]             International Payment Instruction (IPI), Electronic Banking Stand-
                               ard EBS 206, Version 1.4, hrsg. v. European Committee for Bank-
                               ing Standards, November 1999
                               (http://www.ecbs.org/download/ebs206v1.4.pdf)
```

### ♦ Chipkartenspezifikation

```text
[ISO PIN1]        ISO 9564-1, Banking – Personal Identification Number Manage-
                  ment and Security, Part 1: PIN protection principles and tech-
                  niques, DIS 1999

[LIT 1']          Schnittstellenspezifikation für die ZKA-Chipkarte, Datenstrukturen
                  und Kommandos, Version 4.1, 01.07.1999

[LIT 1A]          Schnittstellenspezifikation für die ec-Karte mit Chip, Dateien des
                  MF, Version 4.2, 01.12.1999

[LT]              Schnittstellenspezifikation für die ec-Karte mit Chip, Ladeterminal,
                  Version 3.0, 02.04.1998
```
