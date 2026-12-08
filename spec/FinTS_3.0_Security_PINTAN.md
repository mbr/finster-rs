## [Seite 1](FinTS_3.0_Security_PINTAN.pdf#page=1)

```text
Bundesverband der Deutschen Volksbanken und Raiffeisenbanken e. V.
Bundesverband deutscher Banken e. V.
Bundesverband Öffentlicher Banken Deutschlands e. V.
Deutscher Sparkassen- und Giroverband e. V.
Verband deutscher Pfandbriefbanken e. V.
Die Deutsche Kreditwirtschaft
```

FinTS Financial Transaction Services

Schnittstellenspezifikation

Sicherheitsverfahren PIN/TAN

```text
Herausgeber:
Bundesverband deutscher Banken e.V., Berlin
Deutscher Sparkassen- und Giroverband e.V., Bonn/Berlin
Bundesverband der Deutschen Volksbanken und Raiffeisenbanken e.V., Berlin
Bundesverband Öffentlicher Banken Deutschlands e.V., Berlin
```

```text
Version: 3.0-FV Rel. 2020          Stand: 10.07.2020          Final Version Rel. 2020
```

## [Seite 2](FinTS_3.0_Security_PINTAN.pdf#page=2)

## [Seite 3](FinTS_3.0_Security_PINTAN.pdf#page=3)

Die vorliegende Schnittstellenspezifikation für eine automatisiert nutzbare multibankfähige Banking-Schnittstelle (im Folgenden: Schnittstellenspezifikation) wurde im Auftrag der Deutschen Kreditwirtschaft entwickelt. Sie wird hiermit zur Implementation in Kunden- und Kreditinstitutssysteme freigegeben.

Die Schnittstellenspezifikation ist urheberrechtlich geschützt. Zur Implementation in Kunden- und Kreditinstitutssysteme wird interessierten Herstellern unentgeltlich ein einfaches Nutzungsrecht eingeräumt. Im Rahmen des genannten Zwecks darf die Schnittstellenspezifikation auch - in unveränderter Form - vervielfältigt und zu den nachstehenden Bedingungen verbreitet werden.

Umgestaltungen, Bearbeitungen, Übersetzungen und jegliche Änderung der Schnittstellenspezifikation sind untersagt. Kennzeichnungen, Copyright-Vermerke und Eigentumsangaben dürfen in keinem Fall geändert werden.

Im Hinblick auf die Unentgeltlichkeit des eingeräumten Nutzungsrechts wird keinerlei Gewährleistung oder Haftung für Fehler der Schnittstellenspezifikation oder die ordnungsgemäße Funktion der auf ihr beruhenden Produkte übernommen. Die Hersteller sind aufgefordert, Fehler oder Auslegungsspielräume der Spezifikation, die die ordnungsgemäße Funktion oder Multibankfähigkeit von Kundenprodukten behindern, der Deutschen Kreditwirtschaft zu melden. Es wird weiterhin ausdrücklich darauf hingewiesen, dass Änderungen der Schnittstellenspezifikation durch Die Deutsche Kreditwirtschaft jederzeit und ohne vorherige Ankündigung möglich sind.

Eine Weitergabe der Schnittstellenspezifikation durch den Hersteller an Dritte darf nur unentgeltlich, in unveränderter Form und zu den vorstehenden Bedingungen erfolgen.

Dieses Dokument kann im Internet abgerufen werden unter https://www.fints.org.

## [Seite 4](FinTS_3.0_Security_PINTAN.pdf#page=4)

## [Seite 5](FinTS_3.0_Security_PINTAN.pdf#page=5)

```text
Financial Transaction Services (FinTS)                                     Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                            3.0-FV Rel. 2020            A
Kapitel:      Einleitung                                                   Stand:             Seite:
                                                                                   10.07.2020            5
```

### Versionsführung

```text
Das vorliegende Dokument wurde von folgenden Personen erstellt bzw. geändert:
Name            Orga-     Datum    Version         Dokumente        Anmerkungen
                ni-
                sation
                SIZ     22.06.2004 3.0 Final FinTS_3.0_PINTAN.doc
                                   Version
Haubner         für SIZ 27.10.2010 3.0 Final FinTS_3.0_PINTAN_20
                                   Version 10-10-27_FV.docx
Haubner         für SIZ 06.10.2017 3.0 Final FinTS_3.0_PINTAN_20
                                   Version 17-10-
                                             06_final_version.docx
Haubner         für SIZ 23.02.2018 3.0 Final FinTS_3.0_PINTAN_20
                                   Version 18-02-
                                             23_final_version.docx
Mindnich        SIZ     10.07.2020 3.0 Final FinTS_3.0_Security_Sic
                                     Draft   herheitsverfah-
                                             ren_PINTAN_2020-07-
                                             10_final_version.docx
```

Grau dargestellte Spezifikationsteile sind aus Sicht der Spezifikation obsolet, können aber aus Migrationsgründen noch verwendet werden. Die Entscheidung hierüber ist institutsspezifisch.

### Änderungen gegenüber der Vorversion

```text
Änderungen zur Vorversion sind im Dokument durch einen Randbalken markiert.
Falls sich die Kapitelnummerierung geändert hat, bezieht sich die Kapitelangabe auf
die neue Nummerierung.
Releasedatum 27.10.2010
 lfd. Kapitel               Kapitel-       Ken- Art2 Beschreibung
 Nr.                        nummer         nung1
  1 GV HKTAN                B.4                  E Segmentversionen #3 und #5
  2 Management chip-        C.3                  E Erweiterungen im Management von
      TAN und mobi-                                  chipTAN und mobileTAN
      leTAN
```

```text
Releasedatum 11.05.2017
 lfd. Kapitel               Kapitel-       Ken- Art Beschreibung
 Nr.                        nummer         nung
```

```text
1   nur zur internen Zuordnung
2   F = Fehler; Ä = Änderung; K = Klarstellung; E = Erweiterung
```

## [Seite 6](FinTS_3.0_Security_PINTAN.pdf#page=6)

```text
Kapitel:      Version:           Financial Transaction Services (FinTS)
                3.0-FV Rel. 2020 Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:             Kapitel:     Einleitung
            6         10.07.2020
```

```text
lfd. Kapitel       Kapitel-           Ken- Art Beschreibung
Nr.                nummer             nung
 1 Management TAN- C.3                0475 E Erweiterungen bei den folgenden GVs
     Medien                                    für bilateral vereinbarte Sicherheitsver-
                                               fahren im Element „TAN-Medium-
                                               Klasse“:
                                                - HKTAB #5
                                                - HKTAU #3
                                                - HKMTR #3
                                                - HKMTF #3
                                                - HKMTA #3
                                                - HKTML #2
 2 Starke Authentifi-    B.3.3        0480 E Abläufe zur starken Authentifizierung
   zierung                                     während der Dialoginitialisierung
 3 Geschäftsvorfall      B.4.1        0480 E Neue HKTAN-Segmentversion #6 zur
   HKTAN#6                                     Unterstützung der starken Kun-
                                               denauthentifizierung während der Dialo-
                                               ginitialisierung und der Unterstützung
                                               der HHD_UC-Antwort bei bidirektionalen
                                               chipTAN-Lesern.
 4 Bankensignatur        Diverse      0480 Ä Die optionale Bankensignatur wird von
                                               keinem Kreditinstitut mehr verwendet
                                               und wurde daher komplett aus der Spe-
                                               zifikation entfernt. Dies bedeutet syntak-
                                               tisch, dass die Segmente „Signaturkopf“
                                               und „Signaturabschluss“ erhalten blei-
                                               ben, aber nicht mehr mit einer Banken-
                                               signatur belegt werden dürfen.
 5 TAN-                  Diverse      0480 Ä TAN-Listenverfahren (TAN-/iTAN-Liste)
   Listenverfahren                             wurden aus der Spezifikation entfernt.
                                               Dies betrifft die aktuellen Segmentversi-
                                               onen. In den älteren Segmentversionen
                                               sind die Elemente zu TAN-Listen aus
                                               Kompatibilitätsgründen noch enthalten.
                                               Betroffen Elemente wurden farblich ge-
                                               kennzeichnet.
 6 Archiv in Abschnitt   Diverse      0480 Ä Ältere Segmentversionen wurden in den
   E                                           Abschnitt E „Archiv: Ältere Segmentver-
                                               sionen“ verlagert.
```

```text
Releasedatum 06.10.2017
lfd. Kapitel             Kapitel-     Ken- Art Beschreibung
Nr.                      nummer       nung
 1 Starke Kun-           B.3          0496 E Neues Einleitungskapitel zur SCA
     denauthentifizie-
     rung
 2 Rahmenbedingun-       B.4.3.1       0496    Ä Diverse Konkretisierungen und Fehler-
     gen SCA                                     behebungen bei den Rahmenbedingun-
                                                 gen zur starken Kundenauthentifizierung
 3 HITAN                 B.5.1b        0496      Ergänzen FinTS-Füllwert bei Auftragsre-
                                                 ferenz und Challenge für Dummy-HITAN
 4 PIN/TAN-              C             0496    Ä Klarstellung zur Isolation von PIN/TAN-
   Management                                    Management-Geschäftsvorfällen
```

## [Seite 7](FinTS_3.0_Security_PINTAN.pdf#page=7)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             A
Kapitel:      Einleitung                                               Stand:             Seite:
                                                                               10.07.2020             7
```

```text
lfd. Kapitel             Kapitel-         Ken- Art Beschreibung
Nr.                      nummer           nung
 5 PIN-Änderung          C.1.1            0496 Ä Anpassung an die starke Kundenauthen-
                                                   tifizierung bzgl. des obligatorischen Ver-
                                                   wendens einer TAN bei SCA.
```

```text
Releasedatum 23.02.2018
 lfd. Kapitel             Kapitel-         Ken- Art Beschreibung
 Nr.                      nummer           nung
  1 Starke Kun-           B.3              0496 E Verständlichere Darstellung der Auth-
      denauthentifizie-                             Klasse 2
      rung
  2 Starke Authentifi-    B.4.3            0496    Ä Allgemeine Anpassungen und Fehlerkor-
      zierung                                        rekturen in den Abläufen zu Prozessva-
                                                     riante 1 und 2.
                                                     Speziell:
                                                     - Festlegung von fest definierten FinTS-
                                                     Füllwerten
                                                     - Entfernen der festgelegten Bezugs-
                                                     segmente in den Abläufen
  3 Rahmenbedingun-       B.4.3.1          0496    E Klarstellung, dass die Verwendung von 2
    gen                                              BPDs bei anonymen Dialogen nicht ver-
                                                     pflichtend ist.
  4 Data Dicitionary      D-M              0496    E Klarstellung, dass der Parameter „Mehr
                                                     als ein TAN-pflichtiger Auftrag pro Nach-
                                                     richt erlaubt“ = „J“ mit PSD2 nicht mehr
                                                     zulässig ist.
```

```text
Releasedatum 10.07.2020
 lfd. Kapitel             Kapitel-         Ken- Art Beschreibung
 Nr.                      nummer           nung
  1 Einleitung            A                0512 E Allgemeine Beschreibung des Decoup-
                                                    led-Verfahrens ergänzt
  2 Zwei-Schritt-TAN- B.2                  0512 E Ergänzung von TAN-Prozess in Pro-
    Verfahren                                       zessvariante 2
  3 Starke Kun-        B.3                 0511 K Klarstellung zur Umsatzabfrage ohne
    denauthentifizie-                               TAN
    rung
  4 Abläufe beim Zwei- B.4                 0512    E Ergänzung von Abläufen für das De-
    Schritt-Verfahren                                coupled-Verfahren
  5 Abläufe bei Pro-   B.4.2               0512    Ä Aufteilung des Kapitels in B.4.2.1 Klassi-
    zessvariante 2                                   sche TAN-Verfahren und B.4.2.2 De-
                                                     coupled-Verfahren
  6 Decoupled-          B.4.2.2            0512    E Neues Kapitel zu Abläufen in Prozessva-
    verfahren                                        riante 2 für das Decoupled-Verfahren
  7 Rahmenbedingun- B.4.3.1                0512    K Klarstellung zur besseren Unterschei-
    gen für den Einsatz                              dung von Challenge-Klasse 02 und dem
    der starken Kun-                                 Füllwert 99 im Element Challenge-
    denauthentifizie-                                Klasse des HKTAN
    rung                                             Streichung des Unterpunktes „Migration“
  8 Initialisierung bei B.4.3.4            0512    E Neues Unterkapitel zur Initialisierung in
    Prozessvariante 2                                Prozessvariante 2 für das Decoupled-
    im Decoupled-                                    Verfahren
    Verfahren
```

## [Seite 8](FinTS_3.0_Security_PINTAN.pdf#page=8)

```text
Kapitel:      Version:           Financial Transaction Services (FinTS)
                3.0-FV Rel. 2020 Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:             Kapitel:     Einleitung
            8         10.07.2020
```

```text
lfd. Kapitel             Kapitel-     Ken- Art Beschreibung
Nr.                      nummer       nung
 9 Geschäftsvorfall      B.5.1        0512 K/Ä Klarstellung zum Element „Segmentken-
     HKTAN in Seg-                             nung“
     mentversion #6
10 Geschäftsvorfall      B.5.2         0512    E Neue HKTAN-Segmentversion #7 zur
     HKTAN in Seg-                               Unterstützung des Decoupled-
     mentversion #7                              Verfahrens
11 Erweiterung der       B.6           0512    E Ergänzung neuer Rückmeldecodes für
     Rückmeldungs-                               das Decoupled-Verfahren
     codes
12 Data Dictionary       D             0512    E Ergänzung diverser DE und DEG
13 Übersicht der Seg-    F.1           0512    E Ergänzung HKTAN-Segmentversion #7
     mente
```

## [Seite 9](FinTS_3.0_Security_PINTAN.pdf#page=9)

```text
Financial Transaction Services (FinTS)                                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                                     3.0-FV Rel. 2020            A
Kapitel:      Einleitung                                                            Stand:             Seite:
                                                                                            10.07.2020            9
```

### Dokumentenstruktur

Das vorliegende Dokument steht in folgendem Bezug zu den anderen Bänden der FinTS V3.0 Spezifikation:

```text
  Hauptdokument                             Formals                       Rückmeldungen




     SEPA Messages                               Messages
    Geschäftsvorfälle                   Finanzdatenformate




   Security HBCI                         Security PIN/TAN                Security Secoder

                                         🖩            🖁
                Haubner ☺



                xxxxxxxxxx:

                            xxxxxxxx

                1    2      3   4   5

                6    7      8   9   0



DK-                             C   R



                Secoder                 chipTAN   mobileTAN              Secoder
Signaturkarte
```

## [Seite 10](FinTS_3.0_Security_PINTAN.pdf#page=10)

```text
Kapitel:       Version:           Financial Transaction Services (FinTS)
                 3.0-FV Rel. 2020 Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:             Kapitel:     Einleitung
            10         10.07.2020
```

### Inhaltsverzeichnis

```text
Versionsführung ........................................................................................... 5
```

```text
Änderungen gegenüber der Vorversion ..................................................... 5
```

```text
Dokumentenstruktur..................................................................................... 9
```

```text
Inhaltsverzeichnis ....................................................................................... 10
```

```text
Abbildungsverzeichnis ............................................................................... 14
```

```text
A. Einleitung .............................................................................................. 15
```

```text
B. Verfahrensbeschreibung ..................................................................... 19
     B.1     Allgemeines ............................................................................................ 19
     B.2     Zwei-Schritt-TAN-Verfahren .................................................................... 20
     B.3     Starke Kundenauthentifizierung .............................................................. 22
     B.4     Abläufe beim Zwei-Schritt-Verfahren ...................................................... 25
             B.4.1       Abläufe bei Prozessvariante 1 ................................................... 25
                         B.4.1.1      Einfach-TAN bei Prozessvariante 1 .......................................26
                         B.4.1.2      Synchrone Eingabe von Mehrfach-TANs bei
                                      Prozessvariante 1 ...................................................................27
             B.4.2       Abläufe bei Prozessvariante 2 ................................................... 29
                         B.4.2.1      Klassische TAN-Verfahren .....................................................29
                         B.4.2.2      Decoupled-Verfahren .............................................................36
             B.4.3       Abläufe bei der Initialisierung mit starker
                         Kundenauthentifizierung............................................................ 44
                         B.4.3.1      Rahmenbedingungen für den Einsatz der starken
                                      Kundenauthentifizierung.........................................................45
                         B.4.3.2      Initialisierung bei Prozessvariante 1 .......................................49
                         B.4.3.3      Initialisierung bei Prozessvariante 2 .......................................51
                         B.4.3.4      Initialisierung bei Prozessvariante 2 im Decoupled-
                                      Verfahren ................................................................................53
             B.4.4       Allgemeine Festlegungen zum Zeitverhalten beim Zwei-
                         Schritt-Verfahren ....................................................................... 55
                         B.4.4.1      Verteilung von Aufträgen auf FinTS-Nachrichten ..................56
                         B.4.4.2      Zeitüberwachung beim Zwei-Schritt-Verfahren bei
                                      Einfach-TANs .........................................................................56
     B.5     Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung .................... 57
             B.5.1       Geschäftsvorfall HKTAN in Segmentversion #6 ........................ 57
             B.5.2       Geschäftsvorfall HKTAN in Segmentversion #7 ........................ 64
     B.6     Erweiterung der Rückmeldungscodes ..................................................... 70
             B.6.1       Beschreibung spezieller Rückmeldungen im Zwei-Schritt-
                         Verfahren .................................................................................. 71
```

## [Seite 11](FinTS_3.0_Security_PINTAN.pdf#page=11)

```text
Financial Transaction Services (FinTS)                                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                                     3.0-FV Rel. 2020                        A
Kapitel:      Einleitung                                                            Stand:             Seite:
                                                                                            10.07.2020                      11
```

```text
B.7   Bankfachliche Anforderungen ................................................................. 73
B.8   Erweiterung der Bank- und Userparameterdaten (BPD / UPD) ............... 73
      B.8.1       PIN/TAN-spezifische Informationen (HIPINS) ........................... 74
      B.8.2       Spezielle Festlegungen für die Dialoginitialisierung beim
                  Zwei-Schritt-Verfahren .............................................................. 76
B.9   Besondere Belegungsrichtlinien .............................................................. 77
      B.9.1       DEG „Sicherheitsprofil“.............................................................. 78
      B.9.2       DEG „Schlüsselname“ ............................................................... 78
      B.9.3       DEG „Sicherheitsidentifikation, Details“ ..................................... 78
      B.9.4       Segment „Signaturkopf“ ............................................................ 78
      B.9.5       DEG „Hashalgorithmus“ ............................................................ 78
      B.9.6       DEG „Signaturalgorithmus“ ....................................................... 78
      B.9.7       Segment „Signaturabschluss“ ................................................... 79
      B.9.8       Segment „Verschlüsselungskopf“ .............................................. 79
      B.9.9       DEG „Verschlüsselungsalgorithmus“ ......................................... 79
      B.9.10 Segment „Verschlüsselte Daten“ ............................................... 79
      B.9.11 Parametersegmente zu Geschäftsvorfällen ............................... 79
```

```text
C. PIN/TAN-Management .......................................................................... 80
     C.1   Verwalten der Online-Banking-PIN ......................................................... 81
           C.1.1       PIN-Änderung ........................................................................... 81
     C.2   Sperren der Online-Banking-PIN ............................................................ 83
           C.2.1       Sperre bei mehrmaliger Falscheingabe ..................................... 83
           C.2.2       PIN-Sperre ................................................................................ 84
           C.2.3       PIN-Sperre aufheben ................................................................ 85
     C.3   Management chipTAN, mobileTAN und bilaterale Verfahren .................. 87
           C.3.1       Anzeige der verfügbaren TAN-Medien ...................................... 87
                       C.3.1.1      Anzeigen der verfügbaren TAN-Medien,
                                    Segmentversion #5 ................................................................87
                       C.3.1.2      Übermitteln / Anzeigen von TAN-Generator (HHD)- und
                                    Secoder-Informationen ...........................................................90
           C.3.2       TAN-Medium an- bzw. ummelden in Segmentversion #3 .......... 93
           C.3.3       TAN-Generator Synchronisierung ............................................. 96
           C.3.4       Verwalten von Mobilfunkverbindungen ...................................... 99
                       C.3.4.1      Mobilfunkverbindung registrieren ...........................................99
                       C.3.4.2      Mobilfunkverbindung freischalten .........................................101
                       C.3.4.3      Mobilfunkverbindung ändern ................................................102
                       C.3.4.4      Deaktivieren / Löschen von TAN-Medien.............................104
     C.4   Sonstige................................................................................................ 107
           C.4.1       TAN-Verbrauchsinformationen anzeigen ................................. 107
```

## [Seite 12](FinTS_3.0_Security_PINTAN.pdf#page=12)

```text
Kapitel:       Version:           Financial Transaction Services (FinTS)
                 3.0-FV Rel. 2020 Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:             Kapitel:     Einleitung
            12         10.07.2020
```

```text
           C.4.1.1     TAN-Verbrauchsinformationen anzeigen,
                       Segmentversion #2 ..............................................................107
C.4.2      TAN prüfen und „verbrennen“.................................................. 109
C.4.3      PIN prüfen ............................................................................... 109
```

```text
D. Data-Dictionary ................................................................................... 111
```

```text
E. Archiv: Ältere Segmentversionen ..................................................... 178
     E.1     HKTAN für Zwei-Schritt-TAN-Einreichung............................................. 178
             E.1.1      Geschäftsvorfall HKTAN in Segmentversion #1 ...................... 178
             E.1.2      Geschäftsvorfall HKTAN in Segmentversion #2 ...................... 181
             E.1.3      Geschäftsvorfall HKTAN in Segmentversion #3 ...................... 186
             E.1.4      Geschäftsvorfall HKTAN in Segmentversion #4 ...................... 192
             E.1.5      Geschäftsvorfall HKTAN in Segmentversion #5 ...................... 197
     E.2     Management chipTAN, mobileTAN und bilaterale Verfahren ................ 204
             E.2.1      Anzeige der verfügbaren TAN-Medien .................................... 204
                        E.2.1.1     Anzeigen der verfügbaren TAN-Medien,
                                    Segmentversion #1 ..............................................................204
                        E.2.1.2     Anzeigen der verfügbaren TAN-Medien,
                                    Segmentversion #2 ..............................................................205
                        E.2.1.3     Anzeigen der verfügbaren TAN-Medien,
                                    Segmentversion #3 ..............................................................207
                        E.2.1.4     Anzeigen der verfügbaren TAN-Medien,
                                    Segmentversion #4 ..............................................................209
             E.2.2      TAN-Generator / TAN-Liste an- bzw. ummelden ..................... 212
                        E.2.2.1     TAN-Generator / TAN-Liste an- bzw. ummelden in
                                    Segmentversion #1 ..............................................................212
                        E.2.2.2     TAN-Generator / TAN-Liste an- bzw. ummelden in
                                    Segmentversion #2 ..............................................................214
             E.2.3      Verwalten von Mobilfunkverbindungen .................................... 216
                        E.2.3.1     Mobilfunkverbindung registrieren .........................................216
                        E.2.3.2     Mobilfunkverbindung freischalten .........................................221
                        E.2.3.3     Mobilfunkverbindung ändern ................................................223
                        E.2.3.4     Deaktivieren / Löschen von TAN-Medien.............................227
             E.2.4      TAN-Verbrauchsinformationen anzeigen ................................. 229
                        E.2.4.1     TAN-Verbrauchsinformationen anzeigen,
                                    Segmentversion #1 ..............................................................229
```

```text
F. Anlagen ............................................................................................... 232
     F.1     Übersicht der Segmente ....................................................................... 232
     F.2     Übersicht Nachrichtenaufbau ................................................................ 234
             F.2.1      Beispieldialog im Ein-Schritt-Verfahren ................................... 235
             F.2.2      Nachricht „Dialoginitialisierung“ ............................................... 235
             F.2.3      Nachricht „SEPA Einzelüberweisung“ ..................................... 237
```

## [Seite 13](FinTS_3.0_Security_PINTAN.pdf#page=13)

```text
Financial Transaction Services (FinTS)                                     Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                            3.0-FV Rel. 2020                  A
Kapitel:      Einleitung                                                   Stand:             Seite:
                                                                                   10.07.2020                 13
```

```text
F.2.4     Nachricht „Saldenabfrage“ ...................................................... 238
F.2.5     Nachricht „Dialogbeendigung“ ................................................. 238
```

## [Seite 14](FinTS_3.0_Security_PINTAN.pdf#page=14)

```text
Kapitel:      Version:           Financial Transaction Services (FinTS)
                3.0-FV Rel. 2020 Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:             Kapitel:     Einleitung
           14         10.07.2020
```

### Abbildungsverzeichnis

```text
Abbildung 1: Online-Banking mit PIN/TAN und HBCI .............................................. 15
```

```text
Abbildung 2: Vereinfachte Darstellung eines Decoupled-Verfahrens ...................... 18
```

```text
Abbildung 3: Präsentationsbeispiel für ein konkretes Zwei-Schritt-Verfahren .......... 22
```

```text
Abbildung 4: Wirkung der PSD2 Ausnahmen auf den Ablauf .................................. 24
```

## [Seite 15](FinTS_3.0_Security_PINTAN.pdf#page=15)

```text
Financial Transaction Services (FinTS)                             Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                    3.0-FV Rel. 2020            A
Kapitel:      Einleitung                                           Stand:             Seite:
                                                                           10.07.2020            15
```

### A. EINLEITUNG

In dieser Spezifikation wird ein multibankfähiges FinTS-Protokoll für das Sicherheitsverfahren PIN/TAN beschrieben. Dieses Sicherheitsverfahren kann in multibankfähigen Online-Banking-Verfahren der deutschen Kreditwirtschaft eingesetzt werden. Informationen bzgl. Nachrichtenaufbau und Dialogablauf sind dem Dokument [Formals] zu entnehmen.

Um ein möglichst hohes Maß an Synergie nutzen zu können, wird für die Kommunikation zwischen Kundenprogramm und Kreditinstitut weitestgehend auf der FinTS-Spezifikation V3.0 (Sicherheitsverfahren HBCI) [HBCI] aufgesetzt, insbesondere bzgl. Syntax, Datenformaten und Abläufen. Sofern nicht anders vermerkt gelten für den Nachrichtenaufbau, Dialogablauf etc. die dort getroffenen Regelungen. Dieses Dokument beschreibt daher nur die für das PIN/TAN-Verfahren abweichenden Festlegungen.

Die Einführung eines PIN/TAN-Protokolls auf Basis der FinTS-Syntax bietet die Möglichkeit, sämtliche Online-Banking-Verfahren über eine einheitliche Plattform abzuwickeln.

```text
  Finanz-
 Software         FinTS-
 für FinTS   Komponenten                             PIN/TAN-
-PIN/TAN-       PIN/TAN                             Verwaltung
                           PIN/TAN-
                           Interface                                   Bank-
                                        Internet-    FinTS-
                                                                      anwen-
                                       Protokolle    Server
                                                                      dungen
  Finanz-
 Software                  HBCI
                  FinTS-
 für FinTS   Komponenten                            Schlüssel-
  -HBCI-           HBCI                             verwaltung
```

Abbildung 1: Online-Banking mit PIN/TAN und HBCI

FinTS mit dem Sicherheitsverfahren PIN/TAN verfolgt als primären Zweck das Online-Banking mit Offline-Finanzsoftwareprodukten. Um eine möglichst einfache Integration in bestehende FinTS-Systeme zu erlauben, sollen die in der FinTS-

## [Seite 16](FinTS_3.0_Security_PINTAN.pdf#page=16)

```text
Kapitel:       Version:           Financial Transaction Services (FinTS)
                 3.0-FV Rel. 2020 Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:             Kapitel:     Einleitung
            16         10.07.2020
```

Spezifikation beschriebene Syntax und die Datenformate möglichst unverändert als Grundlage verwendet werden. Somit gelten auch die für den Transport von Signatur- und Verschlüsselungsinformationen erforderlichen Datenstrukturen weiterhin, obwohl sie teilweise für das PIN/TAN-Verfahren nicht benötigt werden. Es wird lediglich eine neue DEG, die so genannte „Benutzerspezifische Signatur“ für die Aufnahme von PIN und TAN definiert, die anstatt der elektronischen HBCI-Signatur in den Signaturabschluss eingestellt wird. Die nicht verwendeten Datenelemente der Sicherheitssegmente werden, falls notwendig, mit Defaultwerten belegt.

Ob ein Kreditinstitut das Sicherheitsverfahren PIN/TAN anbietet, erkennt das Kundenprodukt in den Bankparameterdaten am Vorhandensein des Geschäftsvorfallparametersegments HIPINS („PIN/TAN-spezifische Informationen“, vgl. Kapitel B.8.1) bzw. des Kommunikationsdienstes 3 (https) im HIKOM-Segment.

Grundsätzlich können mit dem Sicherheitsverfahren PIN/TAN alle im Dokument [Messages] aufgeführten Geschäftsvorfälle verwendet werden. Dies gilt auch für verbandsindividuelle Erweiterungen. Welche Geschäftsvorfälle konkret zulässig sind, teilt das Kreditinstitut im Segment HIPINS (s. Kap. B.8.1) mit.

Da bei PIN/TAN aufgrund der nicht vorhandenen kryptographischen Verfahren auf Protokollebene keine Verschlüsselung zum Einsatz kommen kann, muss https (TLS) auf Transportebene verwendet werden. Das FinTS Sicherheitsverfahren PIN/TAN verbindet damit die Sicherheit eines Einmalpassworts (TAN) mit der in TLS bewährten Transportverschlüsselung.

Das Sicherheitsverfahren PIN/TAN tritt in FinTS bezüglich der Einreichung von TAN-pflichtigen Geschäftsvorfällen in zwei unterschiedlichen Ausprägungen auf, die sich vom Prozessablauf her unterscheiden:

Ein-Schritt-TAN-Verfahren

Beim Ein-Schritt-TAN-Verfahren wird der Geschäftsvorfall in einem Prozess-Schritt zusammen mit der TAN eingereicht, d. h. in einem Dialogschritt bestehend aus Auftrag und Antwort wird ein TAN-pflichtiger Geschäftsvorfall komplett abgewickelt.

Diese Verfahrensweise entspricht dem Vorgehen bei signaturbasierten Verfahren und war bis zur Einführung des Zwei-Schritt-Verfahrens die einzige Möglichkeit, TAN-pflichtige Aufträge über das FinTS-Protokoll einzureichen. Mit dem Ein-Schritt-Verfahren kann keine starke Authentifizierung (vgl. [PSD2]) durchgeführt werden. Es wird jedoch benötigt, um PIN/TAN-Management-Geschäftsvorfälle wie z. B. eine initiale PIN-Änderung durchführen zu können.

## [Seite 17](FinTS_3.0_Security_PINTAN.pdf#page=17)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020            A
Kapitel:      Einleitung                                        Stand:             Seite:
                                                                        10.07.2020            17
```

Zwei-Schritt-TAN-Verfahren

Beim Zwei-Schritt-Verfahren werden die Auftragseinreichung und die TAN-Übermittlung in zwei Teilschritte zerlegt. Dadurch hat das Kreditinstitut auch die Möglichkeit, als Antwort auf die erste Nachricht eine so genannte „Challenge“ zu übermitteln, aus der der Kunde dann die zu verwendende TAN herleiten muss.

Dadurch wird auch eine logische Bindung (auch als „Dynamic Linking“ bezeichnet) der TAN an den Auftrag erreicht. Ein Zwei-Schritt-Verfahren ist die Voraussetzung für die Durchführung einer starken Authentifizierung (vgl. [PSD2]).

Das Zwei-Schritt-Verfahren in FinTS beschreibt ausschließlich die Protokollabläufe und dient als abstrakte Beschreibung, die in konkreten Ausprägungen wie z. B.

chipTAN verwendet werden kann. Die konkreten Ausprägungen selbst sind nicht Bestandteil dieser Spezifikation.

Die Vorteile des FinTS Sicherheitsverfahrens PIN/TAN:

• Abwicklung aller Online-Banking-Verfahren (Kommunikationszugänge, Sicherheitsverfahren PIN/TAN und HBCI) über eine einheitliche Plattform

• Verfügbarkeit aller FinTS-Geschäftsvorfälle auch für PIN/TAN-Kunden

• Die Anpassung bestehender HBCI-Kundenprodukte ist mit Hilfe eines durch das PIN/TAN-Verfahren erweiterten FinTS-Protokollbausteins möglich.

• einheitliche Stammdatenhaltung für alle Online-Banking-Verfahren

• einheitliche Anbindung der Banken-Fachanwendungen

• Kundenauthentisierung und –autorisierung an einer zentralen Stelle

• Standardisierung der Geschäftsvorfälle für das PIN/TAN-Management (z. B. PIN ändern, TAN-Medien-Management u. ä.)

Im Folgenden gilt die Definition:

FinTS-Füllwert

Als FinTS-Füllwert wird eine Belegung des entsprechenden Datenelementes betrachtet, welche den getroffenen Festlegungen (Formatvorgaben, Restriktionen, Belegungshinweise) nicht widerspricht. Ein FinTS-Füllwert ist somit ein gültiger Wert im Sinne der Definition des Datenelementes. Trotzdem ist dieser FinTS-Füllwert des betroffenen Datenelements für die Verarbeitung nicht relevant und wird daher von den verarbeitenden Systemen auf Kreditinstitutsseite ignoriert.

Handelt es sich um Datenelemente mit Status „O“, sollten diese leer gelassen werden. Auch hier gilt, dass Vorhandensein und Inhalt kreditinstitutsseitig nicht geprüft werden.

Allgemeine Beschreibung eines Decoupled-Verfahrens

Nach Einreichung eines freigabepflichtigen Auftrags wird dem Kunden beim sogenannten Decoupled-Verfahren auf einem anderen Gerät per Push-Nachricht signalisiert, dass er die dort installierte Authentifizierungsanwendung starten soll. Im Gegensatz zu klassischen App-basierten TAN-Verfahren erfolgt die Sicherheitsfreigabe nicht durch eine TAN-Eingabe in das Kundenprodukt des Benutzers, sondern durch Freigabe in der Authentifizierungsanwendung auf dem anderen Gerät und Antwort auf dem dazugehörigen separaten Kanal. Sobald diese Freigabe im Institut eintrifft,

## [Seite 18](FinTS_3.0_Security_PINTAN.pdf#page=18)

```text
Kapitel:      Version:           Financial Transaction Services (FinTS)
                3.0-FV Rel. 2020 Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:             Kapitel:     Einleitung
           18         10.07.2020
```

kann dort der Auftrag ausgeführt und dem Benutzer auf dem Einreichungskanal bestätigt werden.

```text
Benutzer                              Institut
1. Auftrag einreichen
Keine TAN-Eingabe nötig               Authentifizierungs-Service
Anderes Gerät des Benutzers
2. Challenge an Authentifizierungs-App
3. Sicherheitsfreigabe
4. Auftrag bestätigen
```

Abbildung 2: Vereinfachte Darstellung eines Decoupled-Verfahrens

## [Seite 19](FinTS_3.0_Security_PINTAN.pdf#page=19)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                           Stand:             Seite:
Abschnitt:    Allgemeines                                              10.07.2020            19
```

### B. VERFAHRENSBESCHREIBUNG

### B.1 Allgemeines

```text
Es gelten die in [Formals] und [HBCI] aufgeführten Formate und Belegungsrichtli-
nien.
Ergänzend bzw. abweichend hierzu gilt:
• Datenelemente in den Sicherheitssegmenten werden teilweise abweichend be-
  legt (s. Kap. B.8). Die korrekte Segmentabfolge ist in Kap. F.1 beschrieben.
• PIN und TAN werden in die DEG „Benutzerdefinierte Signatur“ des Segments
  HNSHA ab der Version #2 eingestellt.
• Für die Rückmeldungen wurden neue Codes definiert (s. Kap. B.5.1).
• Beim HBCI DDV-Verfahren und TAN-Verfahren unter Verwendung von HKTAN >
  Segmentversion #4 dürfen in der Dialoginitialisierung keine Schlüssel ausge-
  tauscht werden (Segmente HKISA und HIISA).
• Die Bankparameterdaten werden um das Segment HIPINS erweitert, das die
  PIN/TAN-spezifischen Informationen des Kreditinstituts enthält. Zusätzlich
  kommt bei Einsatz des Zwei-Schritt-TAN-Verfahrens der neue Geschäftsvorfall
  HKTAN für die Abwicklung und das Parametersegment HITANS für die Festle-
  gungen hinzu.
• Der für den Kunden zugelassene Geschäftsvorfall HKTAN und die Geschäftsvor-
  fälle für das PIN/TAN-Management sind im Segment HIUPD mitzuteilen.
• Die Verschlüsselungssegmente werden auch beim PIN/TAN-Verfahren benötigt,
  obwohl dort auf Protokollebene keine Verschlüsselung stattfindet. Dies ist erfor-
  derlich, damit der Aufbau personalisierter Nachrichten bei den Sicherheitsverfah-
  ren HBCI und PIN/TAN identisch ist.
• Als Kommunikationsdienst ist https ab der Version #4 des Segmentes HIKOM zu
  verwenden [Formals].
Für den Einsatz von Zwei-Schritt-Verfahren gelten zusätzlich die folgenden allge-
meinen Festlegungen:
• 1 bis 98 unterschiedliche Zwei-Schritt-Verfahren pro Institut
  1 bis 9 unterschiedliche Zwei-Schritt-Verfahren pro Benutzer
  (+ ggf. Ein-Schritt-Verfahren)
• Zur eindeutigen Bezeichnung des Ein- oder Zwei-Schritt-Verfahrens wird das
  Element „Sicherheitsfunktion, kodiert“ verwendet:
  999: Ein-Schritt-Verfahren;
  900 … 997: Zwei-Schritt-Verfahren
  Die Verknüpfung von Code und Verfahren ist institutsspezifisch und wird in der
  BPD festgelegt (vgl. hierzu Kapitel B.8.2 und D).
• Alle unterstützten TAN-Verfahren (das Ein-Schritt-Verfahren und bis zu 98 in der
  BPD definierte konkrete Zwei-Schritt-Verfahren) gelten als gleichberechtigte
  PIN/TAN-Sicherheitsverfahren, die in HIPINS nicht dediziert angesprochen wer-
  den können.
```

## [Seite 20](FinTS_3.0_Security_PINTAN.pdf#page=20)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           20         10.07.2020   Abschnitt: Zwei-Schritt-TAN-Verfahren
```

Daher muss ein in HIPINS definierter TAN-pflichtiger Auftrag über irgendeines aber kein spezielles der unterstützten TAN-Verfahren autorisiert werden.

• Mit dem Rückmeldungscode 3920 und Rückmeldeparametern werden dem Kunden in der Dialoginitialisierungsantwort die für ihn zugelassenen PIN/TAN-Sicherheitsverfahren (ein Einschritt-Verfahren und bis zu 9 unterschiedliche Zwei-Schritt-Verfahren) mitgeteilt. Als Bezugssegment für das Rückmeldungssegment HIRMS wird HKVVB (Verarbeitungsvorbereitung) verwendet.

• Der Kunde übermittelt im Signaturkopf der Dialoginitialisierungsnachricht, mit welchem konkreten TAN-Verfahren er den Dialog führen will. Das konkrete TAN-Verfahren darf während des Dialogs nicht gewechselt werden.

• Die beiden Teilschritte des Zwei-Schritt-Verfahrens müssen nicht zwingend in einem einzigen Dialog abgewickelt werden, außer es handelt sich um eine Dialoginitialisierung. Über den Auftrags-Hashwert bzw. die Auftragsreferenz ist eine entsprechende Verkettung über mehrere Dialoge hinweg möglich. Über einen BPD-Parameter wird gesteuert, ob zeitversetztes / dialogübergreifendes Arbeiten erlaubt ist.

• Beim Einsatz von Mehrfach-TANs gilt ein konkretes Zwei-Schritt-Verfahren für den gesamten Dialog des jeweiligen Benutzers. Jeder Benutzer kann ein eigenes konkretes Zwei-Schritt-Verfahren verwenden, die Prozessvariante (vgl. Kapitel B.2) darf im Kontext einer Mehrfach-TAN-Einreichung jedoch nicht gewechselt werden. Im Falle eines nicht zugelassenen Wechsels der Prozessvariante muss das Kreditinstitut den Dialog mit Rückmeldungscode 9957 „Wechsel der TAN Prozessvariante bei Mehrfach-TANs nicht erlaubt“ beenden. Für die Anmeldung mit starker Authentifizierung (vgl. Kapitel B.4.2.2) sind Mehrfach-TANs nicht zugelassen. Innerhalb eines Dialoges, der vom dialogführenden Benutzer mittels starker Authentifizierung eröffnet wurde, können jedoch Aufträge mit Mehrfach-TANs eingereicht werden.

• Eine im Rahmen der Dialoginitialisierung für die starke Kundenauthentifizierung verwendete TAN gilt nicht für weitere in diesem Dialog eingereichte TAN-pflichtige Aufträge (dies ist keine Session-TAN).

```text
🖳        Gemäß §7 der „Bedingungen für die konto-/depotbezogene Nutzung
         des Online-Banking mit PIN und TAN“ dürfen sowohl die PIN als
         auch TANs nicht elektronisch im Kundenprodukt gespeichert wer-
         den.
```

### B.2 Zwei-Schritt-TAN-Verfahren

Das einschrittige PIN/TAN-Verfahren orientiert sich an der Arbeitsweise des HBCI-Sicherheitsverfahrens und verwendet PIN und TAN im Sinne einer „Signatur“ einer FinTS-Nachricht. Die Verwendung des Ein-Schritt-Verfahrens ist jedoch nur noch in bestimmten Situationen, z. B. zur Ermittlung der zugelassenen Sicherheitsverfahren, zugelassen. Die Arbeitsweise aller gängigen PIN/TAN-basierten Verfahren erfordert jedoch bei TAN-pflichtigen Aufträgen eine Aufteilung zwischen Auftragseinreichung und Authentisierung / Autorisierung in zwei Prozess-Schritte, um dem Kunden zum Zweck der Transparenz über die relevanten Inhalte des Auftrags wie z. B. Betrag und Empfänger eine Sicherheitsfrage, die so genannte „Challenge“ mitzuteilen, die er für die Ermittlung / Erzeugung der TAN benötigt. Damit wird die TAN über einen

## [Seite 21](FinTS_3.0_Security_PINTAN.pdf#page=21)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                            Stand:             Seite:
Abschnitt:    Zwei-Schritt-TAN-Verfahren                                10.07.2020            21
```

verfahrensabhängigen Algorithmus logisch an den Auftrag gebunden („Dynamic Linking“). Dabei gibt es in FinTS grundsätzlich zwei unterschiedliche Prozessvarianten, die mit insgesamt vier TAN-Prozessen abgebildet werden:

Prozessvariante 1

• TAN-Prozess=1:

Im ersten Schritt wird ein Auftrags-Hashwert zum Institut übermittelt, der zur Herleitung der Challenge dient, die vom Institut zum Kundenprodukt gesendet wird.

Im zweiten Schritt werden die Auftragsdaten inklusive TAN eingereicht und bestätigt.

Prozessvariante 2

Bei der Prozessvariante 2 werden die TAN-Prozesse=2 bis 4 sowie S verwendet.

Die TAN-Prozesse 3, 4 sind nur Unterprozesse von TAN-Prozess=2 und können nicht isoliert auftreten.

• TAN-Prozess=2:

Zuerst wird der Auftrag eingereicht (siehe TAN-Prozess=4), aus dem eine Challenge errechnet wird. Anschließend wird mit TAN-Prozess=2 die TAN zum Institut übertragen.

• TAN-Prozess=3:

Bei Verwendung von Mehrfach-TANs kann mit diesem Prozess die Einreichung einer TAN eines weiteren Benutzers eingeleitet werden.

• TAN-Prozess=4:

Dient der Einleitung des Zwei-Schritt-Verfahrens für die erste TAN und wird bei der Auftragseinreichung (Schritt 1) verwendet. TAN-Prozess=4 wird weiterhin in Verbindung mit dem Geschäftsvorfall „TAN Prüfen und Verbrennen“ benutzt.

• TAN-Prozess=S:

Dient im Decoupled-Verfahren der Statusabfrage der vom Kunden zu tätigenden Sicherheitsfreigabe auf einem anderen Gerät.

Beispiele für solche Zwei-Schritt-Verfahren sind Lösungen wie z. B. chipTAN- oder mobileTAN-Verfahren.

Mit dem FinTS Zwei-Schritt-TAN-Verfahren wird keines dieser genannten Verfahren konkret spezifiziert – es erfolgt nur eine abstrakte Definition des Ablaufs, der über Parameter gesteuert wird. Der Ablauf selbst ist für alle Zwei-Schritt-Verfahren identisch. Die Parametrisierung eines konkreten Zwei-Schritt-Verfahrens erfolgt über das Parametersegment HITANS (Geschäftsvorfallparameter zu „Zwei-Schritt-TAN-Einreichung“ HKTAN).

Bei Verwendung von Mehrfach-TANs wird innerhalb eines Ablaufs die Prozessvariante durch den Dialogführer des ersten (und ggf. einzigen) Dialogs für alle beteiligten Benutzer festgelegt.

Durch Verwendung des Parametersegmentes HITANS ist die abstrakte Beschreibung von maximal 98 konkreten Zwei-Schritt-Verfahren in der BPD möglich, die über das Datenelement „Sicherheitsfunktion, kodiert“ referenziert werden.

## [Seite 22](FinTS_3.0_Security_PINTAN.pdf#page=22)

```text
Kapitel:          Version:               Financial Transaction Services (FinTS)
               B    3.0-FV Rel. 2020     Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:            Stand:                 Kapitel:     Verfahrensbeschreibung
               22         10.07.2020     Abschnitt: Starke Kundenauthentifizierung
```

Einem Benutzer können maximal 9 konkrete Zwei-Schritt-Verfahren zugeordnet werden. Bei der Verwendung von Mehrfach-TANs kann jeder beteiligte Benutzer ein eigenes konkretes Zwei-Schritt-Verfahren verwenden – die Verfahren können also innerhalb einer Nachricht unterschiedlich sein1.

```text
Überweisungsformular
Empfängername
Kontonummer                          Bankleitzahl
```

```text
Zwei-Schritt-Verfahren Nr. 1:
                                    Sicherheitsfkt, kodiert:   995
        chipTAN-Verfahren
                                    Techn. Identifikation:     „chipTAN“
```

```text
                                Name TAN-Verfahren:        „chipTAN-Verfahren“
Start-Code     2045201998
```

```text
                              Länge TAN-Eingabe:         6
TAN:
                              Format TAN-Eingabe:        1
```

```text
Text Rückgabewert:         „Start-Code“
```

```text
Länge Rückgabewert:        10
```

Abbildung 3: Präsentationsbeispiel für ein konkretes Zwei-Schritt-Verfahren

Das Präsentationsbeispiel in Abbildung 3 soll zeigen, wie auf Basis der übermittelten Parameter eine Gestaltung eines konkreten Zwei-Schritt-Verfahrens aussehen kann.

### B.3 Starke Kundenauthentifizierung

Durch [MaSI] und [PSD2] besteht die Forderung nach einer starken Kundenauthentifizierung (Strong Customer Authentication – SCA) bei Zugriff auf Kontodaten (Dialoginitialisierung) und Geschäftsvorfällen, die aufgrund ihres Missbrauchsrisikos entsprechend geschützt werden müssen (TAN-pflichtige Geschäftsvorfälle).

Zusätzlich enthält [PSD2] aber auch Ausnahmen von dieser starken Kundenauthentifizierung, d. h. unter bestimmten Rahmenbedingungen einen Verzicht auf die starke Kundenauthentifizierung, was ebenfalls durch entsprechende FinTS-Prozesse abzubilden ist. Da die Prüfung auf diese SCA-Ausnahmen zur Laufzeit erfolgen muss, wird die Entscheidung, ob eine TAN erforderlich ist dynamisch gefällt. Während die Rahmenbedingungen zur Durchführung einer starken Kundenauthentifizierung im Rahmen der Dialoginitialisierung in Abschnitt B.4.2.2 vollständig beschrieben sind, folgen an dieser Stelle noch einige allgemeine Festlegungen zu den Geschäftsvorfällen.

```text
1   Da es im aktuellen Dialog nur einen Dialogführer geben kann, müssen die zulässigen konkreten
     Zwei-Schritt-Verfahren der weiteren Benutzer bereits vorab über separate Dialoge (und entspre-
     chende Rückmeldecodes 3920) festgelegt worden sein.
```

## [Seite 23](FinTS_3.0_Security_PINTAN.pdf#page=23)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020              B
Kapitel:      Verfahrensbeschreibung                            Stand:             Seite:
Abschnitt:    Starke Kundenauthentifizierung                            10.07.2020            23
```

Da sich die PSD2-Vorgaben nur auf den Zahlungsverkehr beziehen, gibt es in FinTS weiterhin Geschäftsvorfälle, bei denen abhängig von der Deklaration in HIPINS in keinem Fall oder immer eine TAN verwendet werden muss.

Durch die Einführung der Ausnahmen zur TAN-Pflicht ergeben sich für die FinTS-Verarbeitung daher vier unterschiedliche Authentifizierungsklassen, die auch Auswirkungen auf die Belegung des Elements TAN erforderlich im Parametersegment PIN/TAN-Spezifische Informationen (HIPINS) haben:

```text
Auth- Beschreibung                                                         TAN
Klas-                                                                      erforder-
se                                                                         lich
                                                                           in HIPINS
   1    Nicht-Zahlungsverkehrs-Geschäftsvorfälle, für die grundsätz-            N
        lich keine TAN erforderlich ist. Dies betrifft z. B. den Bereich
        Wertpapier.
        Salden- und Umsatzabfragen im Sinne der PSD2, die kreditin-
        stitutsseitig von vorneherein so bereitgestellt werden, dass sie
        immer unter die Ausnahmeregelungen für die die starke Kun-
        denauthentifizierung fallen.
   2    Zahlungsverkehrs-Geschäftsvorfälle im Sinne der PSD2 wie                J
        z. B. SEPA-Überweisungen, aber auch Salden- und Umsatzab-
        fragen, für die die starke Kundenauthentifizierung inkl. ihrer
        Ausnahmen gilt. Diese werden zwar abweichend von der ur-
        sprünglichen Bedeutung in HIPINS nun grundsätzlich als TAN-
        pflichtig definiert, es wird jedoch erst zum Ausführungszeit-
        punkt durch das Kreditinstitut festgelegt, ob wirklich eine SCA
        (=TAN-Eingabe) notwendig ist, oder es sich um eine SCA-
        Ausnahme handelt. Dabei kann dann die Definition in HIPINS
        dergestalt übersteuert werden, dass für einen als TAN-pflichtig
        gekennzeichneten Geschäftsvorfall aufgrund einer SCA Aus-
        nahme doch keine TAN benötigt wird.
   3    Nicht-Zahlungsverkehrs-Geschäftsvorfälle, für die grundsätz-            J
        lich eine TAN erforderlich ist. Dies betrifft z. B. den Bereich
        Wertpapier.
   4    PIN/TAN-Management-Geschäftsvorfälle, für die situationsbe-             J
        dingt eine starke Kundenauthentifizierung bis zum Abschluss
        des gesamten Prozesses ausgesetzt werden kann, z. B. im
        Rahmen einer initialen PIN-Änderung.
```

Die Authentifizierungsklassen 1 und 3 entsprechen den heutigen statischen TAN-Festlegungen auf Basis der Definitionen in HIPINS.

Bei der Durchführung von Geschäftsvorfällen der Authentifizierungsklasse 2 – hierzu gehört auch die Dialoginitialisierung – fällt die Entscheidung, ob eine TAN erforderlich ist, erst nach dem Einreichen der Kundennachricht. Diese enthält bei Authentifizierungsklasse 2 grundsätzlich eine TAN-Anforderung in Form eines HKTAN ab Segmentversion #6. Institutsseitig wird nun gegen die in [PSD2] definierten Ausnahmen geprüft, wodurch zwei Möglichkeiten für die weitere Verarbeitung entstehen:

## [Seite 24](FinTS_3.0_Security_PINTAN.pdf#page=24)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           24         10.07.2020   Abschnitt: Starke Kundenauthentifizierung
```

1. Fortführen des Zwei-Schritt-TAN-Verfahrens. Dies wird vom Kreditinstitut generell durch den neuen Rückmeldungscode 0030 Auftrag empfangen - Sicherheitsfreigabe erforderlich signalisiert.

2. Keine starke Kundenauthentifizierung erforderlich. Dies wird durch den Rückmeldungscode 3076 Keine starke Authentifizierung erforderlich angezeigt, zusätzlich zu fachlichen Rückmeldungen zum eingereichten Auftrag wie z. B. 0010 Auftrag entgegengenommen.

```text
Benutzer                                      Institut
            Schritt 1a: Auftrag einreichen
                        und TAN anfordern
                                                         Prüfung auf PSD2
                                                         Ausnahmen und
                                                         Entscheidung,
                                                         ob Schritte 1b & 2a nötig
                                                         sind
```

Schritt 1b: Challenge

Nur, wenn Schritt 1b/2a nötig

Schritt 2a: TAN

Schritt 2b: Antwort

Abbildung 4: Wirkung der PSD2 Ausnahmen auf den Ablauf

Ein Kundensystem, das HKTAN ab #6 anbietet, muss auf diese beiden Möglichkeiten der Auftragseinreichung entsprechend reagieren können.

Details zu den genauen Abläufen sind in Kapitel B.4.2.2 für die Dialoginitialisierung beschrieben. Das Verhalten beim Einreichen von Zahlungsverkehrsaufträgen ist bzgl. der Ausnahmen analog dazu zu sehen.

```text
✇        Während der Migrationsphase: Da die Dialoginitialisierungsnach-
         richt durch die Existenz des HKTAN ab Segmentversion #6 signali-
         siert, ob das Kundenprodukt die starke Kundenauthentifizierung un-
         terstützt, sollte das Kreditinstitut in der Antwort passende BPD
         übermitteln, in denen das Segment HIPINS die für das Kundenpro-
         dukt passenden Belegungen enthält. Somit sollten Geschäftsvorfälle
         der Authentifizierungsklasse 2 nur bei SCA-fähigen Kundenproduk-
         ten den Wert J besitzen, ansonsten den Wert N. Anderenfalls müss-
         te ein Benutzer für Geschäftsvorfälle wie z. B. eine Saldenabfrage
         bei nicht SCA-fähigen Kundenprodukten immer eine TAN eingeben.
```

## [Seite 25](FinTS_3.0_Security_PINTAN.pdf#page=25)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                             Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                        10.07.2020            25
```

### B.4 Abläufe beim Zwei-Schritt-Verfahren

```text
Die Abläufe zur Abwicklung des Zwei-Schritt-Verfahrens unterscheiden sich je nach
gewählter Variante und der Behandlung von Mehrfach-TANs. Konkret werden fol-
gende in der Praxis vorkommenden Abläufe beschrieben:
Ablauf 1:       Prozessvariante 1 mit Einfach-TAN
Ablauf 2:       Prozessvariante 1 mit synchroner Eingabe von Mehrfach-TANs
Ablauf 3:       Prozessvariante 2 mit Einfach-TAN
Ablauf 4:       Prozessvariante 2 mit synchroner Eingabe von Mehrfach-TANs in ei-
                nem Dialog
Ablauf 5:       Prozessvariante 2 mit zeitversetzter Eingabe von Mehrfach-TANs,
                dialogübergreifend
Ablauf 6:       Prozessvariante 2 mit Einfach-Sicherheitsfreigabe
Ablauf 7:       Prozessvariante 2 mit synchroner          Eingabe     von    Mehrfach-
                Sicherheitsfreigaben in einem Dialog
Ablauf 8:       Prozessvariante 2 mit zeitversetzter Eingabe von Mehrfach-
                Sicherheitsfreigaben, dialogübergreifend
```

```text
Hinzu kommen folgende Abläufe für die Initialisierung mit starker Authentifizierung:
Ablauf 9:       Initialisierung bei Prozessvariante 1
Ablauf 10:      Initialisierung bei Prozessvariante 2
Ablauf 11:      Initialisierung bei Prozessvariante 2 im Decoupled-Verfahren
```

Alle Abläufe sind bezogen auf die einzelnen Prozessschritte exakt in der beschriebenen Form umzusetzen; die Bildung von anderen Derivaten ist nicht zugelassen.

Die Dialogendenachricht und die darauf folgende allgemeine Kreditinstitutsnachricht werden aus Gründen der Übersichtlichkeit in den Prozessen nicht dargestellt.

Bei den Abläufen 1, 3, 4, 6 und 7 wird davon ausgegangen, dass alle enthaltenen Schritte zwingend in einem einzigen Dialog abgewickelt werden.

In einem Dialog ist es grundsätzlich möglich aber nicht verpflichtend, dass mehrere in sich abgeschlossene Abläufe hintereinander durchgeführt werden. Es gelten hierbei als Rahmenbedingungen die für den gesamten Dialog getroffenen Festlegungen, z. B., dass die Prozessvariante innerhalb eines Dialoges nicht gewechselt werden darf.

In den Prozessen mit Einfach-TAN sind die starke Kundenauthentifizierung und deren Ausnahmen, wie in Kapitel B.3 beschrieben, berücksichtigt.

### B.4.1 Abläufe bei Prozessvariante 1

Um einen TAN-pflichtigen Auftrag im Zwei-Schritt-Verfahren über Prozessvariante 1 einzureichen, müssen die im Folgenden beschriebenen Schritte durchgeführt werden. Dabei gilt grundlegende Abfolge der Segmente am Beispiel einer SEPA-Einzelüberweisung:

1. Schritt: HKTAN ⬄ HITAN

## [Seite 26](FinTS_3.0_Security_PINTAN.pdf#page=26)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           26         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

2. Schritt: HKCCS ⬄ HIRMS zu HKCCS

### B.4.1.1 Einfach-TAN bei Prozessvariante 1

```text
Der vollständige Ablauf sieht bei einem Auftrag mit nur einer benötigten TAN („Ein-
fach-TAN“) folgendermaßen aus:
 Einfach-TAN bei Prozessvariante 1
 Ausgangszustand:
 • Es wurde ein Auftrags-Hashwertverfahren ungleich „0“ gewählt.
 • Die Dialoginitialisierung ist erfolgt; der Kunde hat dort durch entsprechende
   Belegung des DE „Sicherheitsfunktion, kodiert“ ein konkretes Zwei-Schritt-
   Verfahren für den gesamten Dialog gewählt. Im Rahmen der Dialoginitialisie-
   rung wurde ggf. bereits eine starke Kundenauthentifizierung durchgeführt (vgl.
   Kapitel B.4.3).
 Schritt 1a   🡪 Auftrags-Hashwert einreichen
 HKTAN             Durch Einreichung des Geschäftsvorfalls HKTAN mit der Bele-
                   gung gemäß TAN-Prozess=1 wird der Auftrags-Hashwert zum
                   Institut übertragen. Über die Belegung „Weitere TAN folgt“ = „N“
                   wird signalisiert, dass dies die letzte und einzige TAN zu dem
                   eingereichten Auftrag ist.
                   Durch eine Prüfung der eingereichten Daten, im Speziellen der
                   Benutzerkennung und der PIN, gegen die PSD2 Ausnahmen
                   legt das Kreditinstitut fest, wie weiter vorgegangen werden soll:
                         •   starke Kundenauthentifizierung erforderlich, angezeigt
                             durch den Rückmeldungscode 0030 Auftrag emp-
                             fangen - Sicherheitsfreigabe erforderlich
                             (🡪weiter mit Schritt 1b (B))
                         •   der Faktor Wissen ist ausreichend, angezeigt durch den
                             Rückmeldungscode 3076 Keine starke Authen-
                             tifizierung erforderlich (🡪weiter mit Schritt 1b,
                             Fall (A)).
 Schritt 1b   🡨 Challenge senden
 HITAN             (A) Ohne starke Kundenauthentifizierung:
                   Durch RM-Code 3076 wird signalisiert, dass keine Challenge
                   benötigt wird. Die Antwortnachricht enthält einen syntaktisch
                   korrekten HITAN, d. h. für die Elemente Auftragsreferenz
                   und Challenge sind vom Kreditinstitut die festen FinTS-
                   Füllwerte „noref“ und „nochallenge“ einzustellen. Diese sind
                   vom Kundenprodukt zu ignorieren.
                   (B) Bei starker Kundenauthentifizierung:
                   Der Auftrag-Hashwert wird auf Institutsseite zwischengespei-
                   chert und anschließend eine verfahrensspezifische Challenge
                   ermittelt, die dem Kundenprodukt in HITAN mitgeteilt wird.
                   Durch RM-Code 0030 zusammen mit den Elementen „Auf-
                   trags-Hashwert“ und „Challenge“ aus HITAN erhält das Kun-
                   denprodukt in der Kreditinstitutsantwort die Information, dass
                   der Kunde nun auf Basis der Challenge in vereinbarter Form ei-
```

## [Seite 27](FinTS_3.0_Security_PINTAN.pdf#page=27)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020             B
Kapitel:      Verfahrensbeschreibung                             Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                        10.07.2020            27
```

```text
                    ne TAN ermitteln muss.
Schritt 2a     🡪 1. TAN einreichen
z.B.                (A) Ohne starke Kundenauthentifizierung:
HKCCS
                    Einreichen des eigentlichen Geschäftsvorfalls ohne TAN.
                    (B) Bei starker Kundenauthentifizierung:
                    Zusammen mit dem eigentlichen Geschäftsvorfall, z. B. HKCCS
                    wird die ermittelte TAN zum Kreditinstitut übertragen. Nach er-
                    folgreicher TAN-Verifikation kann der Auftrag verarbeitet wer-
                    den.
Schritt 2b     🡨 Rückmeldungen senden
z. B.               (A) Ohne starke Kundenauthentifizierung:
HIRMS zu
                    Mit der Kreditinstitutsantwort werden ggf. erzeugte Antwortseg-
HKCCS
                    mente sowie die Rückmeldungen zum Auftrag selbst zum Kun-
                    denprodukt gesendet.
                    (B) Bei starker Kundenauthentifizierung:
                    Mit der Kreditinstitutsantwort werden ggf. erzeugte Antwortseg-
                    mente sowie die Rückmeldungen zur TAN-Verifikation und zum
                    Auftrag selbst zum Kundenprodukt gesendet.
```

### B.4.1.2 Synchrone Eingabe von Mehrfach-TANs bei Prozessvariante 1

Bereits beim etablierten Ein-Schritt-TAN-Verfahren ist die Verwendung von Mehrfach-TANs möglich. Diese müssen dort in einem Schritt zusammen mit dem Auftrag eingereicht werden.

Beim Zwei-Schritt-TAN-Verfahren wird die Verwendung von Mehrfach-TANs optional in gleicher Weise unterstützt. Bei Prozessvariante 1 wird nur die synchrone Eingabe von Mehrfach-TANs unterstützt. Der Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS muss mit „N“ belegt werden.

Bei Verwendung von Mehrfach-TANs gemäß Prozessvariante 1 wird grundsätzlich eine starke Kundenauthentifizierung gefordert; SCA-Ausnahmen werden nicht unterstützt.

Der erweiterte Ablauf für die synchrone Einreichung eines Auftrages mit Mehrfach-TAN mit Prozessvariante 1 sieht folgendermaßen aus:

Synchrone Eingabe von Mehrfach-TANs bei Prozessvariante 1 Ausgangszustand:

• Der Parameter „Mehrfach-TAN erlaubt“ in HITANS ist mit „J“ belegt.

• Der Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS ist mit „N“ belegt.

• Es wurde ein Auftrags-Hashwertverfahren ungleich „0“ gewählt.

• Die Dialoginitialisierung ist erfolgt; der erste Benutzer hat dort durch Belegung des DE „Sicherheitsfunktion, kodiert“ ein konkretes Zwei-Schritt-Verfahren für sich gewählt und dadurch die Prozessvariante 1 für den gesamten Ablauf festgelegt. Im Rahmen der Dialoginitialisierung wurde ggf. bereits eine starke

## [Seite 28](FinTS_3.0_Security_PINTAN.pdf#page=28)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
           B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           28         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
    Kundenauthentifizierung durchgeführt (vgl. Kapitel B.4.2.2).
Schritt 1a    🡪 Auftrags-Hashwert einreichen
HKTAN              wie bei Einfach-TAN nach Prozessvariante 1. Über die Bele-
                   gung „Weitere TAN folgt“ = „J“ wird signalisiert, dass vor Einrei-
                   chung des Auftrags mindestens eine weitere Challenge ange-
                   fordert wird.
Schritt 1b    🡨 Challenge 1 senden
HITAN              (wie bei Einfach-TAN).
Neuer Dialog mit zweitem Benutzer und ggf. anderem konkreten Zwei-Schritt-
Verfahren („Sicherheitsfunktion, kodiert“)
```

```text
Schritt 2a    🡪 Auftrags-Hashwert einreichen
HKTAN              wie bei Einfach-TAN nach Prozessvariante 1. Über die Bele-
                   gung „Weitere TAN folgt“ = „J“ wird signalisiert, dass vor Einrei-
                   chung des Auftrags noch eine weitere Challenge angefordert
                   wird.
Schritt 2b    🡨 Challenge 2 senden
HITAN              wie bei Einfach-TAN
Neuer Dialog mit drittem Benutzer und ggf. anderem konkreten Zwei-Schritt-
Verfahren („Sicherheitsfunktion, kodiert“)
```

```text
Schritt 3a    🡪 Auftrags-Hashwert einreichen
HKTAN              wie bei Einfach-TAN nach Prozessvariante 1. Über die Bele-
                   gung „Weitere TAN folgt“ = „N“ wird signalisiert, dass dies die
                   letzte TAN zu dem eingereichten Auftrag ist.
Schritt 3b    🡨 Challenge 3 senden
HITAN              wie bei Einfach-TAN nach Prozessvariante 1
Schritt 4a    🡪 Auftrag einreichen
z.B.               Zusammen mit dem eigentlichen Geschäftsvorfall, z. B. HKCCS
HKCCS              werden die ermittelten PINs und TANs in mehreren Signaturab-
                   schlüssen zum Kreditinstitut übertragen. Nach erfolgreichen
                   TAN-Verifikationen kann der Auftrag verarbeitet werden.“
Schritt 4b    🡨 Rückmeldungen senden
z. B.              Mit der Kreditinstitutsantwort zum Geschäftsvorfall werden die
HIRMS zu           Rückmeldungen zum Auftrag selbst und zur TAN-Verifikation
HKCCS              zum Kundenprodukt gesendet.
                   Über den Rückmeldecode 9910 – „Auftrag abgelehnt - Kompe-
                   tenz nicht ausreichend“ wird ggf. signalisiert, dass die für die
                   Ausführung des Auftrags benötigten Berechtigungen nicht aus-
                   reichend sind.
```

## [Seite 29](FinTS_3.0_Security_PINTAN.pdf#page=29)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                             Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                        10.07.2020            29
```

### B.4.2 Abläufe bei Prozessvariante 2

### B.4.2.1 Klassische TAN-Verfahren

Um einen TAN-pflichtigen Auftrag im Zwei-Schritt-Verfahren über Prozessvariante 2 einzureichen, müssen die im Folgenden beschriebenen Schritte durchgeführt werden. Dabei gilt die grundlegende Abfolge der Segmente am Beispiel einer Einzelüberweisung:

Schritt 1: HKCCS und HKTAN ⬄ HITAN Schritt 2: HKTAN ⬄ HITAN und HIRMS zu HKCCS Durch die Verschachtelung der beiden Prozessschritte ergibt sich eine Sondersituation für die Verarbeitung der Rückmeldungen. Hierbei gelten folgende Regelungen:

• Alle Rückmeldungen in der letzten Antwort beziehen sich auf den Auftrag selbst, auch die Rückmeldungen auf die ggf. erfolgte TAN-Einreichung mit HKTAN. In der Antwort können auch explizite Kreditinstitutsantworten, z. B. „SEPA Dauerauftragsbestand rückmelden (HICDB)“ enthalten sein.

• Bei dialogübergreifender Verarbeitung kann nicht auf Bezugssegmente referenziert werden. Daher muss auf Basis der DE „Auftragsreferenz“ eine Referenz auf den eigentlichen Auftrag hergestellt werden.

```text
✇        Tritt in Prozessvariante 2 bei der Prüfung im ersten Schritt des ein-
         gereichten Auftrags eine ggf. behebbare Fehlersituation auf, so be-
         stehen für das Kreditinstitut folgende Reaktionsmöglichkeiten:
             •   Falls eine starke Kundenauthentifizierung erforderlich ist: Übermit-
                 teln einer Warnung (Rückmeldungscode 3xxx) zusammen mit ei-
                 nem Segment HITAN inklusive einer Challenge. Unterstützt das
                 Kreditinstitut das Stornieren von Aufträgen (BPD-Parameter „Auf-
                 tragsstorno erlaubt“=J) kann der Kunde im 2. Schritt den Auftrag
                 stornieren bzw. trotz der Warnung per TAN freigeben.
```

Falls das Kreditinstitut ein Auftragsstorno nicht unterstützt (BPD-Parameter „Auftragsstorno erlaubt“=N) und der Kunde die TAN für den Auftrag aufgrund der Warnung nicht einreicht, wird vom Kreditinstitut die TAN für diesen Auftrag entwertet.

```text
•   Übermitteln eines Rückmeldungscode 9xxx ohne ein Segment
    HITAN. Das Kundenprodukt muss dann den Auftrag verwerfen.
    Andere Aufträge derselben Nachricht können jedoch ausgeführt
    werden.
```

```text
•   Beenden des Dialogs mit Rückmeldungscode 9800 ohne Übermitt-
    lung eines Segmentes HITAN. Keiner der in der Nachricht enthal-
    tenen Aufträge wird ausgeführt.
```

## [Seite 30](FinTS_3.0_Security_PINTAN.pdf#page=30)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Verfahrensbeschreibung
            30         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

### B.4.2.1.1 Einfach-TAN bei Prozessvariante 2

```text
Der vollständige Ablauf sieht bei einem Auftrag mit nur einer benötigten TAN („Ein-
fach-TAN“) folgendermaßen aus:
 Einfach-TAN bei Prozessvariante 2
 Ausgangszustand:
 • Die Dialoginitialisierung ist erfolgt; der Benutzer hat dort durch Belegung des
   DE „Sicherheitsfunktion, kodiert“ ein konkretes Zwei-Schritt-Verfahren für sich
   gewählt und dadurch die Prozessvariante 2 für den gesamten Ablauf festgelegt.
   Im Rahmen der Dialoginitialisierung wurde ggf. bereits eine starke Kun-
   denauthentifizierung durchgeführt (vgl. Kapitel B.4.3).
 Schritt 1a          🡪 Auftrag einreichen
 z.B.                       Es wird ein TAN-pflichtiger Auftrag in einer FinTS-Nachricht
 HKCCS,                     eingereicht. Die Nachricht enthält zusätzlich das Segment
 HKTAN                      HKTAN mit der Belegung gemäß TAN-Prozess=4. Der Sig-
                            naturabschluss enthält die PIN des Benutzers aber keine
                            TAN. Als „Rolle des Sicherheitslieferanten, kodiert“ wird „1“
                            für Herausgeber (ISS) verwendet.
                            Durch eine Prüfung der eingereichten Daten, im Speziellen
                            der Benutzerkennung und der PIN, gegen die PSD2 Aus-
                            nahmen legt das Kreditinstitut fest, wie weiter vorgegangen
                            werden soll:
                                •   starke Kundenauthentifizierung erforderlich, ange-
                                    zeigt durch den Rückmeldungscode 0030 Auf-
                                    trag empfangen - Sicherheitsfreigabe
                                    erforderlich (🡪weiter mit Schritt 1b)
                                •   der Faktor Wissen ist ausreichend, angezeigt durch
                                    den Rückmeldungscode 3076 Keine starke
                                    Authentifizierung erforderlich (🡪weiter
                                    mit Schritt 2b, Fall (A)).
 Schritt 1b          🡨 Challenge senden
 HITAN                      Da die Eingabe einer TAN erforderlich ist, erfolgt eine Zwi-
                            schenspeicherung des Auftrags. Anschließend wird auf In-
                            stitutsseite eine verfahrensspezifische Challenge ermittelt
                            und dem Kundenprodukt im Segment HITAN mitgeteilt. In
                            HITAN erfolgt die Belegung ebenfalls gemäß TAN-
                            Prozess=4. Durch RM-Code 0030 zusammen mit den In-
                            formationen „Auftragsreferenz“ und „Challenge“ aus HITAN
                            erhält das Kundenprodukt in der Kreditinstitutsantwort die
                            Information, dass der Kunde nun auf Basis der Challenge in
                            vereinbarter Form eine TAN ermitteln muss.
 Schritt 2a          🡪 TAN einreichen
 HKTAN                      Mit dem Geschäftsvorfall HKTAN mit der Belegung gemäß
                            TAN-Prozess=2 wird die ermittelte TAN zusammen mit der
                            Auftragsreferenz zum Kreditinstitut übermittelt. Wie beim
                            Ein-Schritt-Verfahren enthält der Signaturkopf die Benut-
                            zerkennung und der Signaturabschluss PIN und TAN des
                            aktiven Benutzers für diesen Auftrag. Als „Rolle des Sicher-
```

## [Seite 31](FinTS_3.0_Security_PINTAN.pdf#page=31)

```text
Financial Transaction Services (FinTS)                            Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                   3.0-FV Rel. 2020             B
Kapitel:      Verfahrensbeschreibung                              Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                         10.07.2020            31
```

```text
                        heitslieferanten, kodiert“ wird „1“ für Herausgeber (ISS)
                        verwendet. Über die Belegung „Weitere TAN folgt“ = „N“
                        wird signalisiert, dass dies die letzte und einzige TAN zu
                        dem eingereichten Auftrag ist. Nach erfolgreicher TAN-
                        Verifikation kann der Auftrag verarbeitet werden.
Schritt 2b         🡨 Rückmeldungen senden
z. B. HIRMS zu          Die Nachricht enthält auch ein Segment HITAN mit TAN-
HKCCS,                  Prozess=2 als Beantwortung des HKTAN. Bei Anwendung
HITAN                   einer SCA-Ausnahme ist das Segment HITAN mit FinTS-
                        Füllwerten belegt.
                        (A) Ohne starke Kundenauthentifizierung:
                        Mit der Kreditinstitutsantwort werden ggf. erzeugte Antwort-
                        segmente sowie die Rückmeldungen zum Auftrag selbst
                        zum Kundenprodukt gesendet. Die Nachricht enthält auch
                        ein Segment HITAN mit TAN-Prozess=4 als Beantwortung
                        des HKTAN aus Schritt 1a.
                        Für die Elemente Auftragsreferenz und Challenge
                        sind vom Kreditinstitut die festen FinTS-Füllwerte „noref“
                        und „nochallenge“) einzustellen. Diese sind vom Kunden-
                        produkt zu ignorieren.
                        (B) Bei starker Kundenauthentifizierung:
                        Mit der Kreditinstitutsantwort werden ggf. erzeugte Antwort-
                        segmente sowie die Rückmeldungen zur TAN-Verifikation
                        und zum Auftrag selbst zum Kundenprodukt gesendet. Die
                        Nachricht enthält auch ein Segment HITAN mit TAN-
                        Prozess=2 als Beantwortung des HKTAN aus Schritt 2a.
```

### B.4.2.1.2 Synchrone Eingabe von Mehrfach-TANs in einem Dialog bei Prozessva-

riante 2

Bei Prozessvariante 2 wird die synchrone und zeitversetzte / dialogübergreifende Eingabe von Mehrfach-TANs unterstützt. Dies wird über den Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS gesteuert.

Bei der synchronen Eingabe von Mehrfach-TANs muss die Eingabe aller TANs zum Auftrag innerhalb eines FinTS Dialoges erfolgen.

Bei Verwendung von Mehrfach-TANs gemäß Prozessvariante 2 wird grundsätzlich eine starke Kundenauthentifizierung gefordert; SCA-Ausnahmen werden nicht unterstützt.

Der entsprechende Ablauf sieht folgendermaßen aus:

Synchrone Eingabe von Mehrfach-TANs in einem Dialog bei Prozessvariante 2 Ausgangszustand:

• Der Parameter „Mehrfach-TAN erlaubt“ in HITANS ist mit „J“ belegt.

• Der Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS ist

## [Seite 32](FinTS_3.0_Security_PINTAN.pdf#page=32)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
           B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           32         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
    mit „N“ belegt.
• Der Kunde hat die Schritte 1a und 1b wie bei Einfach-TAN bei Prozessvariante
  2 durchgeführt
Schritt 2a    🡪 1. TAN einreichen
HKTAN                 wie bei Einfach-TAN mit Prozessvariante 2
                      Über die Belegung „Weitere TAN folgt“ = „J“ wird signalisiert,
                      dass dies nicht die letzte TAN zu dem eingereichten Auftrag war
                      und noch mindestens eine weitere TAN nachgereicht wird. Als
                      „Rolle des Sicherheitslieferanten, kodiert“ wird „1“ für Heraus-
                      geber (ISS) verwendet.
Schritt 2b    🡨 Rückmeldungen zur 1. TAN senden
HITAN                 Zusammen mit dem Segment HITAN mit der Belegung gemäß
                      TAN-Prozess=2 werden in der Kreditinstitutsantwort die Rück-
                      meldungen zur TAN-Verifikation, nicht aber zum Auftrag selbst
                      zum Kundenprodukt gesendet.
Weiterer Benutzer innerhalb des gleichen Dialogs mit ggf. anderem konkreten
Zwei-Schritt-Verfahren („Sicherheitsfunktion, kodiert“)
Schritt 3a    🡪 Challenge anfordern für TAN durch weiteren Benutzer
HKTAN                 Mit dem Geschäftsvorfall HKTAN mit der Belegung gemäß
                      TAN-Prozess=3 wird signalisiert, dass das Kundenprodukt eine
                      weitere TAN zu einem bereits eingereichten Auftrag übermitteln
                      möchte.
                      Dabei enthält ein 1. Signaturkopf die Benutzerkennung des dia-
                      logführenden Benutzers. Als „Rolle des Sicherheitslieferanten,
                      kodiert“ wird „4“ für Zeuge (WIT) verwendet. Der korrespondie-
                      rende Signaturabschluss enthält die zugehörige PIN des Dialog-
                      führers.
                      Ein 2. Signaturkopf enthält die Benutzerkennung des weiteren
                      Benutzers, für den die Challenge angefordert werden soll. Als
                      „Rolle des Sicherheitslieferanten, kodiert“ wird „1“ für Heraus-
                      geber (ISS) verwendet. Der korrespondierende Signaturab-
                      schluss enthält die zugehörige PIN des weiteren Benutzers.
                      Über die mitgeschickte Auftragsreferenz erfolgt die Zuordnung
                      zu einem im Institut zuvor gespeicherten Auftrag.
```

```text
Schritt 3b    🡨 Challenge senden für weitere TAN
HITAN                 Nach Überprüfung der PIN des weiteren Benutzers und Identifi-
                      zieren des zwischengespeicherten Auftrags auf Institutsseite
                      wird eine verfahrensspezifische Challenge ermittelt und dem
                      Kundenprodukt mitgeteilt. Durch Verwenden des Rückmel-
                      dungscode 0030 – „Auftrag empfangen - Sicherheitsfreigabe er-
                      forderlich“ zusammen mit den Informationen „Auftragsreferenz“
                      und „Challenge“ aus HITAN erhält das Kundenprodukt in der
                      Kreditinstitutsantwort die Information, dass der weitere Benutzer
                      nun auf Basis der Challenge in vereinbarter Form eine TAN er-
                      mitteln muss.
```

## [Seite 33](FinTS_3.0_Security_PINTAN.pdf#page=33)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                             Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                        10.07.2020            33
```

```text
Schritt 4a     🡪 TAN eines weiteren Benutzers einreichen
HKTAN               Mit dem Geschäftsvorfall HKTAN mit der Belegung gemäß TAN-
                    Prozess=2 wird die ermittelte TAN eines weiteren Benutzers zum
                    Kreditinstitut übertragen.
                    Dabei enthält ein 1. Signaturkopf wieder die Benutzerkennung
                    des dialogführenden Benutzers. Als „Rolle des Sicherheitsliefe-
                    ranten, kodiert“ wird „4“ für Zeuge (WIT) verwendet. Der korres-
                    pondierende Signaturabschluss enthält die zugehörige PIN des
                    Dialogführers.
                    Ein 2. Signaturkopf enthält die Benutzerkennung des weiteren
                    Benutzers, der die TAN einreichen möchte. Als „Rolle des Si-
                    cherheitslieferanten, kodiert“ wird „1“ für Herausgeber (ISS) ver-
                    wendet. Der korrespondierende Signaturabschluss enthält die
                    zugehörige PIN und TAN des weiteren Benutzers.
                    Über die Belegung „Weitere TAN folgt“ = „N“ wird signalisiert,
                    dass dies die letzte TAN zu dem eingereichten Auftrag war. An-
                    derenfalls werden innerhalb des gleichen Dialogs von einem wei-
                    teren Benutzer die Schritte 3 und 4 in gleicher Weise nochmals
                    durchgeführt.
Schritt 4b     🡨 Rückmeldungen senden
z. B.               Falls keine weitere TAN mehr folgt, werden mit der Kreditinstitut-
HIRMS zu            santwort zum eigentlichen Auftrag ggf. erzeugte Antwortsegmen-
HKCCS,              te, sowie die Rückmeldungen zum Auftrag selbst und zur TAN-
HITAN               Verifikation zum Kundenprodukt gesendet. Die Nachricht enthält
                    auch ein Segment HITAN mit der Belegung gemäß TAN-
                    Prozess=2 als Beantwortung des HKTAN.
```

### B.4.2.1.3 Zeitversetzte, dialogübergreifende Eingabe von Mehrfach-TANs bei Pro-

zessvariante 2

Bereits beim etablierten Ein-Schritt-TAN-Verfahren ist die Verwendung von Mehrfach-TANs möglich. Diese müssen dort in einem Schritt zusammen mit dem Auftrag eingereicht werden.

Beim Zwei-Schritt-TAN-Verfahren wird die Verwendung von Mehrfach-TANs optional in gleicher Weise unterstützt. Bei Prozessvariante 2 wird zusätzlich zur synchronen Eingabe innerhalb eines Dialoges auch die asynchrone Eingabe von Mehrfach-TANs unterstützt. Der Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS muss hierfür mit „J“ belegt werden.

Dabei besteht aufgrund des komplexen Zeitverhaltens (vgl. Kapitel B.4.4.1 und B.4.4.2.1) die Möglichkeit, die Auftrags-Einreichung mit der Eingabe der ersten TAN von der Eingabe weiterer TANs zeitlich zu trennen. Mit dieser optionalen Möglichkeit kann ein Einreicher einen Auftrag zusammen mit seiner PIN und TAN übermitteln – weitere TANs anderer Berechtigter werden in separaten Prozessen in eigenen FinTS-Dialogen nachgereicht.

Bei Verwendung von Mehrfach-TANs gemäß Prozessvariante 2 wird grundsätzlich eine starke Kundenauthentifizierung gefordert; SCA-Ausnahmen werden nicht unterstützt.

## [Seite 34](FinTS_3.0_Security_PINTAN.pdf#page=34)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           34         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
Der entsprechend erweiterte Ablauf sieht folgendermaßen aus:
 Zeitversetzte, dialogübergreifende          Eingabe von Mehrfach-TANs bei Pro-
 zessvariante 2
 Ausgangszustand:
 • Der Parameter „Mehrfach-TAN erlaubt“ in HITANS ist mit „J“ belegt.
 • Der Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS ist
   mit „J“ belegt.
 • Der Kunde hat die Schritte 1a und 1b wie bei Einfach-TAN mit Prozessvariante
   2 durchgeführt
 Schritt 2a   🡪 1. TAN einreichen
 HKTAN             wie bei Einfach-TAN mit Prozessvariante 2
                   Über die Belegung „Weitere TAN folgt“ = „J“ wird signalisiert,
                   dass dies nicht die letzte TAN zu dem eingereichten Auftrag war
                   und noch mindestens eine weitere TAN nachgereicht wird.
 Schritt 2b   🡨 Rückmeldungen zur 1. TAN senden
 HITAN             Zusammen mit dem Segment HITAN mit der Belegung gemäß
                   TAN-Prozess=2 werden in der Kreditinstitutsantwort die Rück-
                   meldungen zur TAN-Verifikation, nicht aber zum Auftrag selbst
                   zum Kundenprodukt gesendet.
 Neuer Dialog mit weiterem Benutzer, zeitversetzt und ggf. anderem konkreten
 Zwei-Schritt-Verfahren („Sicherheitsfunktion, kodiert“) aber gleicher Prozessvari-
 ante
 Schritt 3a   🡪 Challenge anfordern für weitere TAN
 HKTAN             Mit dem Geschäftsvorfall HKTAN mit Belegung gemäß TAN-
                   Prozess=3 wird signalisiert, dass das Kundenprodukt eine wei-
                   tere TAN zu einem bereits eingereichten Auftrag übermitteln
                   möchte. Dabei enthält der Signaturkopf die Benutzerkennung
                   und der Signaturabschluss die PIN des weiteren Benutzers.
                   Über die mitgeschickte Auftragsreferenz erfolgt die Zuordnung
                   zu einem im Institut zuvor gespeicherten Auftrag.
 Schritt 3b   🡨 Challenge senden für weitere TAN
 HITAN             Nach Überprüfung der PIN des neuen Benutzers und Identifizie-
                   ren des zwischengespeicherten Auftrags auf Institutsseite wird
                   eine verfahrensspezifische Challenge ermittelt und dem Kun-
                   denprodukt mitgeteilt. Durch Verwenden des Rückmeldungs-
                   code 0030 – „Auftrag empfangen - Sicherheitsfreigabe erforder-
                   lich“ zusammen mit den Informationen „Auftragsreferenz“ und
                   „Challenge“ aus HITAN erhält das Kundenprodukt in der Kredit-
                   institutsantwort die Information, dass der Kunde nun auf Basis
                   der Challenge in vereinbarter Form eine TAN ermitteln muss.
 Schritt 4a   🡪 weitere TAN einreichen
 HKTAN             Mit dem Geschäftsvorfall HKTAN in der Belegung gemäß TAN-
                   Prozess=2 wird die ermittelte weitere TAN zum Kreditinstitut
```

## [Seite 35](FinTS_3.0_Security_PINTAN.pdf#page=35)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                            Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                       10.07.2020            35
```

```text
                    übertragen.
                    Über die Belegung „Weitere TAN folgt“ = „N“ wird signalisiert,
                    dass dies die letzte TAN zu dem eingereichten Auftrag war. An-
                    derenfalls werden zu einem späteren Zeitpunkt von einem wei-
                    teren Benutzer die Schritte 3 und 4 in gleicher Weise nochmals
                    durchgeführt.
Schritt 4b     🡨 Rückmeldungen senden
z. B.               Falls keine weitere TAN mehr folgt, werden mit der Kreditinsti-
HIRMS zu            tutsantwort zum eigentlichen Auftrag ggf. erzeugte Antwortseg-
HKCCS,              mente, sowie die Rückmeldungen zum Auftrag selbst und zur
HITAN               TAN-Verifikation zum Kundenprodukt gesendet. Die Nachricht
                    enthält auch ein Segment HITAN in der Belegung gemäß TAN-
                    Prozess=2 als Beantwortung des HKTAN.
```

## [Seite 36](FinTS_3.0_Security_PINTAN.pdf#page=36)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           36         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

### B.4.2.2 Decoupled-Verfahren

Um einen sicherheitsfreigabepflichtigen Auftrag im Decoupled-Verfahren in FinTS über Prozessvariante 2 einzureichen, müssen die im Folgenden beschriebenen Schritte durchgeführt werden. Dabei gilt die grundlegende Abfolge der Segmente am Beispiel einer Einzelüberweisung:

Schritt 1: HKCCS und HKTAN ⬄ HITAN Schritt Statusabfrage (n-fach): HKTAN ⬄ HITAN Schritt 2 und letzte Statusabfrage: HKTAN ⬄ HITAN und HIRMS zu HKCCS Durch die Überkreuzbeziehung der beiden Prozessschritte ergibt sich eine Sondersituation für die Verarbeitung der Rückmeldungen. Hierbei gelten folgende Regelungen:

• Alle Rückmeldungen in der letzten Antwort beziehen sich auf den Auftrag selbst, auch die Rückmeldungen auf die ggf. erfolgte Statusabfrage mit HKTAN. In der Antwort können auch explizite Kreditinstitutsantworten, z. B. „SEPA Dauerauftragsbestand rückmelden (HICDB)“ enthalten sein.

• Bei dialogübergreifender Verarbeitung kann nicht auf Bezugssegmente referenziert werden. Daher muss auf Basis der DE „Auftragsreferenz“ eine Referenz auf den eigentlichen Auftrag hergestellt werden.

```text
✇        Tritt in Prozessvariante 2 bei der Prüfung im ersten Schritt des ein-
         gereichten Auftrags eine ggf. behebbare Fehlersituation auf, so be-
         stehen für das Kreditinstitut folgende Reaktionsmöglichkeiten:
             •   Falls eine starke Kundenauthentifizierung erforderlich ist: Übermit-
                 teln einer Warnung (Rückmeldungscode 3xxx) zusammen mit ei-
                 nem Segment HITAN inklusive einer Challenge. Unterstützt das
                 Kreditinstitut das Stornieren von Aufträgen (BPD-Parameter „Auf-
                 tragsstorno erlaubt“=J) kann der Kunde im 2. Schritt den Auftrag
                 stornieren bzw. trotz der Warnung per Bestätigung freigeben.
```

Falls das Kreditinstitut ein Auftragsstorno nicht unterstützt (BPD-Parameter „Auftragsstorno erlaubt“=N) und der Kunde Bestätigung für den Auftrag aufgrund der Warnung nicht einreicht, wird vom Kreditinstitut die Bestätigung für diesen Auftrag entwertet.

```text
•   Übermitteln eines Rückmeldungscode 9xxx ohne ein Segment
    HITAN. Das Kundenprodukt muss dann den Auftrag verwerfen.
    Andere Aufträge derselben Nachricht können jedoch ausgeführt
    werden.
```

```text
•   Beenden des Dialogs mit Rückmeldungscode 9800 ohne Übermitt-
    lung eines Segmentes HITAN. Keiner der in der Nachricht enthal-
    tenen Aufträge wird ausgeführt.
```

## [Seite 37](FinTS_3.0_Security_PINTAN.pdf#page=37)

```text
Financial Transaction Services (FinTS)                            Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                   3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                              Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                         10.07.2020            37
```

### B.4.2.2.1 Einfach-Sicherheitsfreigabe bei Prozessvariante 2

```text
Der vollständige Ablauf sieht bei einem Auftrag mit nur einer benötigten Sicherheits-
freigabe („Einfach-Sicherheitsfreigabe“) folgendermaßen aus:
   B.4.2.2.1      Einfach-Sicherheitsfreigabe bei Prozessvariante 2
   Ausgangszustand:
   • Die Dialoginitialisierung ist erfolgt; der Benutzer hat dort durch Belegung des
     DE „Sicherheitsfunktion, kodiert“ ein konkretes Decoupled-Zwei-Schritt-
     Verfahren für sich gewählt und dadurch die Prozessvariante 2 mit Decoupled
     für den gesamten Ablauf festgelegt. Im Rahmen der Dialoginitialisierung wurde
     ggf. bereits eine starke Kundenauthentifizierung durchgeführt (vgl. Kapitel
     B.4.3B.4.3.4).
   Schritt 1a         🡪 Auftrag einreichen
   z.B.                    Es wird ein bestätigungspflichtiger Auftrag in einer FinTS-
   HKCCS,                  Nachricht eingereicht. Die Nachricht enthält zusätzlich das
   HKTAN                   Segment ab HKTAN#7 mit der Belegung gemäß TAN-
                           Prozess=4. Der Signaturabschluss enthält die PIN des Be-
                           nutzers aber keine TAN. Als Rolle des Sicherheits-
                           lieferanten, kodiert wird „1“ für Herausgeber (ISS)
                           verwendet.
                           Durch eine Prüfung der eingereichten Daten, im Speziellen
                           der Benutzerkennung und der PIN, gegen die PSD2 Aus-
                           nahmen legt das Kreditinstitut fest, wie weiter vorgegangen
                           werden soll:
                               •   starke Kundenauthentifizierung erforderlich, ange-
                                   zeigt durch den Rückmeldungscode 0030 Auf-
                                   trag empfangen - Sicherheitsfreigabe
                                   erforderlich (🡪weiter mit Schritt 1b)
                               •   der Faktor Wissen ist ausreichend, angezeigt durch
                                   den Rückmeldungscode 3076 Keine starke
                                   Authentifizierung erforderlich (🡪weiter
                                   mit Schritt 2c, Fall (A)).
   Schritt 1b         🡨 Aufforderung zur Sicherheitsfreigabe senden
   HITAN                   Da die Authentifizierung des Kunden erforderlich ist, erfolgt
                           eine Zwischenspeicherung des Auftrags. Anschließend wird
                           auf Institutsseite eine verfahrensspezifische Challenge er-
                           mittelt und an eine Authentifizierungsanwendung auf einem
                           anderen Gerät des Kunden über einen getrennten Kanal
                           gesendet.
                           In HITAN erfolgt die Belegung ebenfalls gemäß TAN-
                           Prozess=4. Durch RM-Code 3955 zusammen mit der
                           Auftragsreferenz aus HITAN erhält das Kundenpro-
                           dukt in der Kreditinstitutsantwort die Information, dass der
                           Kunde nun eine Sicherheitsfreigabe über anderen Kanal er-
                           teilen muss. Anweisungen für den Kunden, was zu tun ist,
                           werden im Feld Challenge transportiert.
                           Zusätzlich bei Nutzung einer aktiven Push-Infrastuktur:
```

## [Seite 38](FinTS_3.0_Security_PINTAN.pdf#page=38)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
           B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           38         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
                           Durch den zusätzlichen RM-Code 3957 wird dem Kunden-
                           produkt signalisiert, dass es auf eine Push-Nachricht war-
                           ten soll. Schritt 2a darf somit bei einem RM-Code 3957
                           erst ausgeführt werden, wenn eine Push-Nachricht einge-
                           gangen ist, dass die Freigabe durch den Kunden über den
                           anderen Kanal erfolgt ist.
Schritt 2a          🡪 Statusabfrage einreichen
HKTAN                      Der Geschäftsvorfall HKTAN mit der Belegung gemäß TAN-
                           Prozess=S und der Auftragsreferenz wird
                               •    manuell durch den Kunden im Kundenprodukt aus-
                                    gelöst, sobald er die Sicherheitsfreigabe auf dem
                                    separaten Kanal erteilt hat, und/oder
                               •    durch das Kundenprodukt automatisiert regelmäßig
                                    abgefragt, ob der Kunde zwischenzeitlich die Si-
                                    cherheitsfreigabe erteilt hat.
                           Mischformen sind möglich. Eventuelle Parameter über
                           Wartezeiten zwischen zwei Abfragen, die maximale Anzahl
                           von Abfragen etc. finden sich in den BPD.
```

```text
                           Der Signaturkopf enthält die Benutzerkennung und der Sig-
                           naturabschluss PIN des aktiven Benutzers aber keine TAN.
                           Als Rolle des Sicherheitslieferanten, kodiert
                           wird „1“ für Herausgeber (ISS) verwendet. Über die Bele-
                           gung Weitere TAN folgt = „N“ wird signalisiert, dass
                           dies die letzte und einzige Sicherheitsfreigabe zu dem ein-
                           gereichten Auftrag ist.
                           Abhängig vom tatsächlichen Status der Sicherheitsfreigabe
                           ergeben sich zwei Möglichkeiten:
                           Die Sicherheitsfreigabe ist mittlerweile auf dem separaten
                           Kanal erfolgt (🡪weiter mit Schritt 2c, Fall (B)).
                           Die Sicherheitsfreigabe auf dem separaten Kanal ist noch
                           nicht erfolgt (🡪weiter mit Schritt 2b).
Schritt 2b          🡨 In HITAN erfolgt die Belegung ebenfalls gemäß TAN-
HITAN                      Prozess=S. Durch RM-Code 3956 zusammen mit der
                           Auftragsreferenz aus HITAN erhält das Kundenprodukt
                           in der Kreditinstitutsantwort die Information, dass eine Si-
                           cherheitsfreigabe durch den Kunden über den anderen Ka-
                           nal für den Auftrag noch aussteht und weiterhin erteilt wer-
                           den muss. Anweisungen für den Kunden, was zu tun ist
                           können im Feld Challenge transportiert (🡪weiter mit
                           Schritt 2a) werden. Enthält das Feld Challenge den
                           FinTS-Füllwert „nochallenge“ ist dieser vom Kundenprodukt
                           zu ignorieren.
Schritt 2c          🡨 Rückmeldungen senden
z. B. HIRMS zu             Die Nachricht enthält auch ein Segment HITAN mit TAN-
HKCCS,                     Prozess=2 als Beantwortung des HKTAN. Bei Anwendung
```

## [Seite 39](FinTS_3.0_Security_PINTAN.pdf#page=39)

```text
Financial Transaction Services (FinTS)                            Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                   3.0-FV Rel. 2020             B
Kapitel:      Verfahrensbeschreibung                              Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                         10.07.2020             39
```

```text
HITAN                     einer SCA-Ausnahme ist das Segment HITAN mit FinTS-
                          Füllwerten belegt.
                          (A) Ohne starke Kundenauthentifizierung:
                          Mit der Kreditinstitutsantwort werden ggf. erzeugte Antwort-
                          segmente sowie die Rückmeldungen zum Auftrag selbst
                          zum Kundenprodukt gesendet. Die Nachricht enthält auch
                          ein Segment HITAN mit TAN-Prozess=4 als Beantwortung
                          des HKTAN aus Schritt 1a.
                          Für die Elemente Auftragsreferenz und Challenge
                          sind vom Kreditinstitut die festen FinTS-Füllwerte „noref“
                          und „nochallenge“ einzustellen. Diese sind vom Kunden-
                          produkt zu ignorieren.
                          (B) Bei starker Kundenauthentifizierung:
                          Mit der Kreditinstitutsantwort werden ggf. erzeugte Antwort-
                          segmente sowie die Rückmeldungen zur Sicherheitsfreiga-
                          ben-Verifikation und zum Auftrag selbst zum Kundenpro-
                          dukt gesendet. Die Nachricht enthält auch ein Segment
                          HITAN mit TAN-Prozess=S als Beantwortung des HKTAN
                          aus Schritt 2a.
```

### B.4.2.2.2 Synchrone Eingabe von Mehrfach-Sicherheitsfreigaben in einem Dialog

bei Prozessvariante 2

Bei Prozessvariante 2 wird die synchrone und zeitversetzte / dialogübergreifende Eingabe von Mehrfach-Sicherheitsfreigaben unterstützt. Dies wird über den Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS gesteuert.

Bei der synchronen Eingabe von Mehrfach-TANs muss die Eingabe aller Sicherheitsfreigaben zum Auftrag innerhalb eines FinTS Dialoges erfolgen.

Bei Verwendung von Mehrfach- Sicherheitsfreigaben gemäß Prozessvariante 2 wird grundsätzlich eine starke Kundenauthentifizierung gefordert; SCA-Ausnahmen werden nicht unterstützt.

```text
Der entsprechende Ablauf sieht folgendermaßen aus:
 Synchrone Eingabe von Mehrfach-Sicherheitsfreigaben in einem Dialog bei
 Prozessvariante 2
 Ausgangszustand:
  • Der Parameter „Mehrfach-TAN erlaubt“ in HITANS ist mit „J“ belegt.
  • Der Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS ist
    mit „N“ belegt.
           • Der Kunde hat die Schritte 1a und 1b wie bei                       Einfach-
             Sicherheitsfreigabe bei Prozessvariante 2 durchgeführt
 Schritt 2a     🡪 Statusabfrage einreichen zur 1 Sicherheitsfreigabe
 HKTAN               wie bei Einfach-Sicherheitsfreigabe mit Prozessvariante 2
                     Über die Belegung Weitere TAN folgt = „J“ wird signali-
```

## [Seite 40](FinTS_3.0_Security_PINTAN.pdf#page=40)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
           B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           40         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
                   siert, dass dies nicht die letzte Sicherheitsfreigabe zu dem ein-
                   gereichten Auftrag war und noch mindestens eine weitere Si-
                   cherheitsfreigabe nachgereicht wird. Als Rolle des Sicher-
                   heitslieferanten, kodiert wird „1“ für Herausgeber
                   (ISS) verwendet.
                   (Auf mögliche mehrfache Abfolgen von Statusabfragen analog
                   der Schritte 2a – 2b bei Einfach-Sicherheitsfreigaben wird zur
                   Vereinfachung der Darstellung der Abläufe verzichtet)
Schritt 2c    🡨 Rückmeldungen zur 1. Sicherheitsfreigabe senden
HITAN              Zusammen mit dem Segment HITAN mit der Belegung gemäß
                   TAN-Prozess=S werden in der Kreditinstitutsantwort die Rück-
                   meldungen zur Sicherheitsfreigaben-Verifikation, nicht aber zum
                   Auftrag selbst zum Kundenprodukt gesendet.
Weiterer Benutzer innerhalb des gleichen Dialogs mit ggf. anderem konkreten
Zwei-Schritt-Verfahren („Sicherheitsfunktion, kodiert“) (vgl. auch Kapitel B.4.2.1.2)
Schritt 3a    🡪 Sicherheitsfreigabe durch weiteren Benutzer einleiten
HKTAN              Mit dem Geschäftsvorfall HKTAN mit der Belegung gemäß TAN-
                   Prozess=3 wird signalisiert, dass das Kundenprodukt eine wei-
                   tere Sicherheitsfreigabe zu einem bereits eingereichten Auftrag
                   einleiten möchte.
                   Dabei enthält ein 1. Signaturkopf die Benutzerkennung des dia-
                   logführenden Benutzers. Als Rolle des Sicherheitslie-
                   feranten, kodiert wird „4“ für Zeuge (WIT) verwendet. Der
                   korrespondierende Signaturabschluss enthält die zugehörige
                   PIN des Dialogführers.
                   Ein 2. Signaturkopf enthält die Benutzerkennung des weiteren
                   Benutzers, für den die Challenge angefordert werden soll. Als
                   Rolle des Sicherheitslieferanten, kodiert wird „1“
                   für Herausgeber (ISS) verwendet. Der korrespondierende Sig-
                   naturabschluss enthält die zugehörige PIN des weiteren Benut-
                   zers.
                   Über die mitgeschickte Auftragsreferenz erfolgt die Zuordnung
                   zu einem im Institut zuvor gespeicherten Auftrag.
```

```text
Schritt 3b    🡨 Aufforderung für weitere Sicherheitsfreigabe senden
HITAN              Nach Überprüfung der PIN des weiteren Benutzers und Identifi-
                   zieren des zwischengespeicherten Auftrags auf Institutsseite
                   wird eine verfahrensspezifische Challenge ermittelt und an eine
                   Authentifizierungsanwendung auf einem anderen Gerät dieses
                   Benutzers über einen getrennten Kanal gesendet.
                   In HITAN erfolgt die Belegung ebenfalls gemäß TAN-
                   Prozess=3. Durch RM-Code 3955 zusammen mit der Auf-
                   tragsreferenz aus HITAN erhält das Kundenprodukt in der
                   Kreditinstitutsantwort die Information, dass der Kunde nun eine
                   Sicherheitsfreigabe über anderen Kanal erteilen muss. Anwei-
                   sungen für den Kunden, was zu tun ist, werden im Feld Chal-
```

## [Seite 41](FinTS_3.0_Security_PINTAN.pdf#page=41)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                             Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                        10.07.2020            41
```

```text
                    lenge transportiert.
                    Zusätzlich bei Nutzung einer aktiven Push-Infrastuktur:
                    Durch den zusätzlichen RM-Code 3957 wird dem Kundenpro-
                    dukt signalisiert, dass es auf eine Push-Nachricht warten soll.
                    Schritt 4a darf somit bei einem RM-Code 3957 erst ausgeführt
                    werden, wenn eine Push-Nachricht eingegangen ist, dass die
                    Freigabe durch den Kunden über den anderen Kanal erfolgt ist.
Schritt 4a     🡪 Statusabfrage einreichen
HKTAN               Der Geschäftsvorfall HKTAN mit der Belegung gemäß TAN-
                    Prozess=S und der Auftragsreferenz wird
                         •   manuell durch den Kunden im Kundenprodukt ausgelöst,
                             sobald er die Sicherheitsfreigabe auf dem separaten Ka-
                             nal erteilt hat, und/oder
                         •   durch das Kundenprodukt automatisiert regelmäßig ab-
                             gefragt, ob der Kunde zwischenzeitlich die Sicherheits-
                             freigabe erteilt hat.
                     Mischformen sind möglich. Eventuelle Parameter über Wartezei-
                     ten zwischen zwei Abfragen, die maximale Anzahl von Abfragen
                     etc. finden sich in den BPD.
```

```text
                    Dabei enthält ein 1. Signaturkopf wieder die Benutzerkennung
                    des dialogführenden Benutzers. Als Rolle des Sicher-
                    heitslieferanten, kodiert wird „4“ für Zeuge (WIT) ver-
                    wendet. Der korrespondierende Signaturabschluss enthält die
                    zugehörige PIN des Dialogführers.
                    Ein 2. Signaturkopf enthält die Benutzerkennung des weiteren
                    Benutzers, der die TAN einreichen möchte. Als Rolle des Si-
                    cherheitslieferanten, kodiert wird „1“ für Herausgeber
                    (ISS) verwendet. Der korrespondierende Signaturabschluss ent-
                    hält die zugehörige PIN aber keine TAN des weiteren Benutzers.
                    Über die Belegung Weitere TAN folgt = „N“ wird signalisiert,
                    dass dies die letzte Sicherheitsfreigabe zu dem eingereichten
                    Auftrag war. Anderenfalls werden innerhalb des gleichen Dialogs
                    von einem weiteren Benutzer die Schritte 3 und 4 in gleicher
                    Weise nochmals durchgeführt.
                    (Auf mögliche mehrfache Abfolgen von Statusabfragen 4a - 4b
                    analog der Schritte 2a – 2b bei Einfach-Sicherheitsfreigaben wird
                    zur Vereinfachung der Darstellung der Abläufe verzichtet)
Schritt 4c     🡨 Rückmeldungen senden
z. B.               Falls keine weitere Sicherheitsfreigabe mehr folgt, werden mit
HIRMS zu            der Kreditinstitutsantwort zum eigentlichen Auftrag ggf. erzeugte
HKCCS,              Antwortsegmente, sowie die Rückmeldungen zum Auftrag selbst
HITAN               und zur Sicherheitsfreigabe -Verifikation zum Kundenprodukt ge-
                    sendet. Die Nachricht enthält auch ein Segment HITAN mit der
                    Belegung gemäß TAN-Prozess=S als Beantwortung des HKTAN.
```

## [Seite 42](FinTS_3.0_Security_PINTAN.pdf#page=42)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           42         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

### B.4.2.2.3 Zeitversetzte, dialogübergreifende Eingabe von Mehrfach-

Sicherheitsfreigaben bei Prozessvariante 2

Bei Prozessvariante 2 wird zusätzlich zur synchronen Eingabe innerhalb eines Dialoges auch die asynchrone Eingabe von Mehrfach-Sicherheitsfreigaben unterstützt.

Der Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS muss hierfür mit „J“ belegt werden.

Dabei besteht aufgrund des komplexen Zeitverhaltens (vgl. Kapitel B.4.4.1 und B.4.4.2.1) die Möglichkeit, die Auftrags-Einreichung mit der Auslösung der ersten Sicherheitsfreigabe von der Eingabe weiterer Sicherheitsfreigaben zeitlich zu trennen. Mit dieser optionalen Möglichkeit kann ein Einreicher einen Auftrag zusammen mit seiner PIN und Sicherheitsfreigabe übermitteln – weitere Sicherheitsfreigaben anderer Berechtigter werden in separaten Prozessen in eigenen FinTS-Dialogen nachgereicht.

Bei Verwendung von Mehrfach-Sicherheitsfreigaben gemäß Prozessvariante 2 wird grundsätzlich eine starke Kundenauthentifizierung gefordert; SCA-Ausnahmen werden nicht unterstützt.

```text
Der entsprechend erweiterte Ablauf sieht folgendermaßen aus:
 Zeitversetzte,    dialogübergreifende      Eingabe                   von     Mehrfach-
 Sicherheitsfreigaben bei Prozessvariante 2
 Ausgangszustand:
 • Der Parameter „Mehrfach-TAN erlaubt“ in HITANS ist mit „J“ belegt.
 • Der Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“ in HITANS ist
   mit „J“ belegt.
          • Der Kunde hat die Schritte 1a und 1b wie bei                        Einfach-
            Sicherheitsfreigabe mit Prozessvariante 2 durchgeführt
 Schritt 2a   🡪 Statusabfrage einreichen zur 1 Sicherheitsfreigabe
 HKTAN             wie bei Einfach-Sicherheitsfreigabe mit Prozessvariante 2
                   Über die Belegung Weitere TAN folgt = „J“ wird signali-
                   siert, dass dies nicht die letzte Sicherheitsfreigabe zu dem ein-
                   gereichten Auftrag war und noch mindestens eine weitere Si-
                   cherheitsfreigabe nachgereicht wird.
                   (Auf mögliche mehrfache Abfolgen von Statusabfragen analog
                   der Schritte 2a – 2b bei Einfach-Sicherheitsfreigaben wird zur
                   Vereinfachung der Darstellung der Abläufe verzichtet)
 Schritt 2c   🡨 Rückmeldungen zur 1. Sicherheitsfreigabe senden
 HITAN             Zusammen mit dem Segment HITAN mit der Belegung gemäß
                   TAN-Prozess=S werden in der Kreditinstitutsantwort die Rück-
                   meldungen zur Sicherheitsfreigaben-Verifikation, nicht aber zum
                   Auftrag selbst zum Kundenprodukt gesendet.
 Neuer Dialog mit weiterem Benutzer, zeitversetzt und ggf. anderem konkreten
 Zwei-Schritt-Verfahren („Sicherheitsfunktion, kodiert“) aber gleicher Prozessvari-
 ante (vgl. auch Kapitel B.4.2.1.3)
```

## [Seite 43](FinTS_3.0_Security_PINTAN.pdf#page=43)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                             Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                        10.07.2020            43
```

```text
Schritt 3a     🡪 Sicherheitsfreigabe durch weiteren Benutzer einleiten
HKTAN               Mit dem Geschäftsvorfall HKTAN mit Belegung gemäß TAN-
                    Prozess=3 wird signalisiert, dass das Kundenprodukt eine wei-
                    tere TAN zu einem bereits eingereichten Auftrag übermitteln
                    möchte. Dabei enthält der Signaturkopf die Benutzerkennung
                    und der Signaturabschluss die PIN des weiteren Benutzers.
                    Über die mitgeschickte Auftragsreferenz erfolgt die Zuordnung
                    zu einem im Institut zuvor gespeicherten Auftrag.
Schritt 3b     🡨 Aufforderung für weitere Sicherheitsfreigabe senden
HITAN               Nach Überprüfung der PIN des neuen Benutzers und Identifizie-
                    ren des zwischengespeicherten Auftrags auf Institutsseite wird
                    eine verfahrensspezifische Challenge ermittelt und an eine Au-
                    thentifizierungsanwendung auf einem anderen Gerät dieses
                    Benutzers über einen getrennten Kanal gesendet.
                    In HITAN erfolgt die Belegung ebenfalls gemäß TAN-
                    Prozess=3. Durch RM-Code 3955 zusammen mit der Auf-
                    tragsreferenz aus HITAN erhält das Kundenprodukt in der
                    Kreditinstitutsantwort die Information, dass der Kunde nun eine
                    Sicherheitsfreigabe über anderen Kanal erteilen muss. Anwei-
                    sungen für den Kunden was zu tun ist werden im Feld Chal-
                    lenge transportiert.
                    Zusätzlich bei Nutzung einer aktiven Push-Infrastuktur:
                    Durch den zusätzlichen RM-Code 3957 wird dem Kundenpro-
                    dukt signalisiert, dass es auf eine Push-Nachricht warten soll.
                    Schritt 4a darf somit bei einem RM-Code 3957 erst ausgeführt
                    werden, wenn eine Push-Nachricht eingegangen ist, dass die
                    Freigabe durch den Kunden über den anderen Kanal erfolgt ist.
Schritt 4a     🡪 Statusabfrage einreichen
HKTAN               Der Geschäftsvorfall HKTAN mit der Belegung gemäß TAN-
                    Prozess=S und der Auftragsreferenz wird
                        •   manuell durch den Kunden im Kundenprodukt ausge-
                            löst, sobald er die Sicherheitsfreigabe auf dem separa-
                            ten Kanal erteilt hat, und/oder
                        •   durch das Kundenprodukt automatisiert regelmäßig ab-
                            gefragt, ob der Kunde zwischenzeitlich die Sicherheits-
                            freigabe erteilt hat.
                    Mischformen sind möglich. Eventuelle Parameter über Warte-
                    zeiten zwischen zwei Abfragen, die maximale Anzahl von Ab-
                    fragen etc. finden sich in den BPD.
                    Über die Belegung Weitere TAN folgt = „N“ wird signali-
                    siert, dass dies die letzte TAN zu dem eingereichten Auftrag
                    war. Anderenfalls werden zu einem späteren Zeitpunkt von ei-
                    nem weiteren Benutzer die Schritte 3 und 4 in gleicher Weise
                    nochmals durchgeführt.
                    (Auf mögliche mehrfache Abfolgen von Statusabfragen 4a - 4b
                    analog der Schritte 2a – 2b bei Einfach-Sicherheitsfreigaben
```

## [Seite 44](FinTS_3.0_Security_PINTAN.pdf#page=44)

```text
Kapitel:      Version:              Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020    Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:                Kapitel:     Verfahrensbeschreibung
           44         10.07.2020    Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
                  wird zur Vereinfachung der Darstellung der Abläufe verzichtet)
Schritt 4c   🡨 Rückmeldungen senden
z. B.             Falls keine weitere Sicherheitsfreigabe mehr folgt, werden mit
HIRMS zu          der Kreditinstitutsantwort zum eigentlichen Auftrag ggf. erzeugte
HKCCS,            Antwortsegmente, sowie die Rückmeldungen zum Auftrag
HITAN             selbst und zur Sicherheitsfreigabe -Verifikation zum Kunden-
                  produkt gesendet. Die Nachricht enthält auch ein Segment
                  HITAN mit der Belegung gemäß TAN-Prozess=S als Beantwor-
                  tung des HKTAN.
```

### B.4.3 Abläufe bei der Initialisierung mit starker Kundenauthentifizierung

Durch [MaSI] und [PSD2] besteht die Forderung nach einer starken Kundenauthentifizierung u. a. beim Zugriff auf Kontendaten, also auch zum Zeitpunkt der FinTS-Dialoginitialisierung. Hierfür wurden Abläufe geschaffen, die eine Umsetzung der starken Kundenauthentifizierung bei TAN-Verfahren ermöglichen.

Hierzu wird in die Segmentfolge der Dialoginitialisierung durch das Kundenprodukt unmittelbar nach dem Segment Verarbeitungsvorbereitung (HKVVB)ein HKTAN-Segment mindestens der Segmentversion #6 eingestellt.

Damit ergibt sich für die Dialoginitialisierung bei starker Authentifizierung folgende Segmentfolge:

```text
                                  Nachrichtenkopf / -abschluss
HNHBK                                                                                   HNHBS
```

```text
                   Signaturkopf / -abschluss
HNSHK                                                        HNSHA
                                                                   PIN
                                   HKTAN
         HKIDN         HKVVB
                                    TP=4
```

## [Seite 45](FinTS_3.0_Security_PINTAN.pdf#page=45)

```text
Financial Transaction Services (FinTS)                            Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                   3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                              Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                         10.07.2020            45
```

### B.4.3.1 Rahmenbedingungen für den Einsatz der starken Kundenauthentifizierung

```text
•   Voraussetzung für die Verwendung der starken Kundenauthentifizierung ist,
    dass ein Kundenprodukt bereits vor der Dialoginitialisierung die Sicherheits-
    verfahren und Parameter kennt. Daher muss ein Kreditinstitut das Abholen
    der BPD über einen anonymen Dialog zulassen, wenn es starke Authentifi-
    zierung verwenden möchte.
•   Sind dem Kundenprodukt die konkreten, für den Benutzer zugelassenen Si-
    cherheitsverfahren nicht bekannt, so können diese über eine Dialoginitialisie-
    rung mit Sicherheitsfunktion=999 angefordert werden. Die konkreten
    Verfahren werden dann über den Rückmeldungscode=3920 zurückgemel-
    det. Im Rahmen dieses Prozesses darf keine UPD zurückgeliefert werden
    und die Durchführung anderer Geschäftsvorfälle ist in einem solchen Dialog
    nicht erlaubt.
•   Bei Einsatz der Prozessvariante 1 wird auf die Verwendung des Elements
    Auftrags-Hashwert verzichtet, da die relevanten Daten sich bereits in der
    Dialoginitialisierungsnachricht befinden. Da der Auftrags-Hashwert bei Pro-
    zessvariante 1 belegt werden muss, wird ein FinTS-Füllwert verwendet, der
    von der Gegenseite nicht geprüft wird. Dies gilt auch bei Verwendung von
    PIN/TAN-Management-Geschäftsvorfällen.
•   Basis für eine starke Authentifizierung ist die Verwendung des HKTAN ab der
    Segmentversion #6. Ab dieser Segmentversion ist es möglich, ein HKTAN-
    Segment in die Segmentfolge der Dialoginitialisierung zu integrieren.
•   Bei Verwendung von chipTAN ist bei HHD V1.3.2 die Schablone der Chal-
    lenge-Klasse 02 (Anmelde-TAN) zu verwenden. Bei HHD V1.4 gilt die
    Schablone 01 bzw. 02 (Legitimation Kunde mit einem Authentifizie-
    rungsmerkmal). Die Auswahl der Schablone 01 bzw. 02 wird durch das
    Kreditinstitut getroffen und ist Inhalt des Start-Codes im Schritt 2a in den Ab-
    läufen. Das Authentifizierungsmerkmal wird durch das Kreditinstitut
    festgelegt und mit dem Benutzer vereinbart. Bei Prozessvariante 1 ist das
    Element Challenge-Klasse des HKTAN mit dem festen FinTS-Füllwert 99
    zu belegen, der im Kreditinstitut ignoriert wird. Das Element Challenge-
    Parameter bleibt leer.
•   Nach Bestätigung der eingereichten TAN mit HITAN ab #6 findet ein stan-
    dardmäßiger FinTS-Dialog statt, in dem TAN-pflichtige und nicht-TAN-
    pflichtige Aufträge ausgeführt werden können. Der Dialog muss durch das
    Kundenprodukt mit einer Dialogendenachricht (HKEND) geschlossen werden.
•   Migration: Durch die Unterstützung des HKTAN ab Segmentversion #6 in den
    BPD signalisiert das Kreditinstitut die Fähigkeit zur Durchführung einer star-
    ken Kundenauthentifizierung. Enthält die Segmentfolge der Dialoginitialisie-
    rung kein HKTAN-Segment, so handelt es sich um eine schwache Authenti-
    fizierung. Diese kann – solange zulässig – parallel zur starken Kun-
    denauthentifizierung unterstützt werden. Durch Verwendung des Rückmel-
    dungscode 3075 „Starke Authentifizierung ab dem … erfor-
    derlich“ kann ein Benutzer auf den Wegfall der schwachen Authentifizie-
    rung hingewiesen werden. Nach Ablauf dieser Frist kann eine Dialoginitiali-
    sierung ohne starke Kundenauthentifizierung durch den Rückmeldungscode
    9075 „Starke Authentifizierung erforderlich“ abgewiesen
    werden.
```

## [Seite 46](FinTS_3.0_Security_PINTAN.pdf#page=46)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Verfahrensbeschreibung
            46         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
•    Auch im Rahmen einer Eröffnung eines anonymen Dialogs muss ein Kun-
     denprodukt, das die starke Kundenauthentifizierung unterstützt, in die Dialo-
     ginitialisierungsnachricht ein Segment HKTAN ab Segmentversion #6 einstel-
     len. Auf diese Weise ist eine Signalisierung der SCA-Fähigkeit möglich und
     dem Kundensystem können in der Antwort bei Bedarf geeignete BPD über-
     mittelt werden, wenn das Kreditinstitut dies unterstützt.
```

```text
🖳           Unterstützt ein Kreditinstitut die starke Kundenauthentifizierung
            mithilfe von HKTAN ab #6, so sollte ein Kundenprodukt in die
```

⮹

Segmentfolge der Dialoginitialisierung grundlegend ein HKTAN-Segment ab #6 einstellen, um ggf. einen Rückmeldungscode 3075 bzw. 9075 zu vermeiden.

Das Kreditinstitut muss anhand der in den PSD2 Regularien beschriebenen Ausnahmen festlegen, ob eine starke Kundenauthentifizierung nötig ist (nur dann erfolgt der nächste Schritt des Zwei-Schritt-Verfahrens) oder ob die Dialoginitialisierung in der Antwortnachricht unmittelbar beantwortet werden kann.

Das Kundenprodukt steuert also nicht, ob es sich um eine starke oder schwache Authentifizierung handelt.

```text
Im Rahmen der PIN/TAN-Management-Geschäftsvorfälle (vgl. Kapitel C.3) ist in be-
stimmten Situationen eine Einreichung ohne starke Kundenauthentifizierung erfor-
derlich (Authentifizierungsklasse 4, vgl. Kapitel B.3). Daher wird in einem solchen
Fall das Element Segmentkennung in HKTAN ab #6 mit der Segmentkennung des
jeweiligen Geschäftsvorfalls belegt, der dann isoliert in diesem Dialog eingereicht
wird.
Bezeichnung                                                         Segmentkennung
PIN-Änderung                                                        HKPAE
PIN-Sperre aufheben                                                 HKPSA
PIN Sperren                                                         HKPSP
Anzeige der verfügbaren TAN-Medien                                  HKTAB
TAN-Generator an- bzw. ummelden                                     HKTAU
TAN-Generator Synchronisierung                                      HKTSY
Mobilfunkverbindung registrieren                                    HKMTR / HKMTS
Mobilfunkverbindung freischalten                                    HKMTF
Mobilfunkverbindung ändern                                          HKMTA
Deaktivieren / Löschen von TAN-Medien                               HKTML
```

In den nächsten Abschnitten sind die Rahmenbedingungen für repräsentative Prozesse solcher PIN/TAN-Management Geschäftsvorfälle beschrieben.

### B.4.3.1.1 Rahmenbedingungen bei Erst-PIN-Änderung (HKPAE)

Die folgenden Schritte gelten für die Einreichung einer Erst-PIN-Änderung, die ohne starke Kundenauthentifizierung erfolgt. Ggf. wurde ein zuvor durchgeführter Anmeldeversuch durch einen Rückmeldungscode 3916 (z. B. „PIN muss wegen erstmaliger Anmeldung zwangsweise geändert werden“) beantwortet.

## [Seite 47](FinTS_3.0_Security_PINTAN.pdf#page=47)

```text
Financial Transaction Services (FinTS)                                   Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                          3.0-FV Rel. 2020              B
Kapitel:      Verfahrensbeschreibung                                     Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                                10.07.2020             47
```

```text
•    Erster Dialog – Ermitteln TAN-Verfahren
        o   Zunächst wird ein Dialog mit der Signaturfunktion=999 (Ein-
            Schritt-Verfahren) ohne integriertes HKTAN-Segment eröffnet.
        o   Die Dialoginitialisierungsantwort enthält über den Rückmeldungscode
            3920 die für den Benutzer zugelassenen TAN-Verfahren. Die Ant-
            wort darf keine UPD enthalten, da noch keine starke Kundenauthenti-
            fizierung vorliegt.
        o   Anschließend hat das Kundensystem den Dialog durch Senden einer
            Dialogendenachricht (HKEND) zu beenden.
•    Zweiter Dialog – PIN-Einreichung und Authentifizierung durch eine TAN2
        o   Anschließend wird in Prozessvariante 1 bzw. 2 (vgl. hierzu die Abläu-
            fe in Kapitel B.4.3.2 bzw. B.4.3.3) unter Verwendung eines zugelas-
            senen TAN-Verfahrens (diese wurden im ersten Dialog mit Rückmel-
            dungscode 3920 zurück gemeldet) ein zweiter Dialog mit integrier-
            tem HKTAN-Segment eröffnet, um die PIN-Änderung durchzuführen.
            Das Datenelement Segmentkennung in HKTAN wird mit dem Wert
            HKPAE belegt, um zu signalisieren, dass es sich um eine PIN-
            Änderung handelt.
        o   Hinweis: Ist die zur Durchführung des TAN-Prozesses benötigte Be-
            zeichnung des TAN-Mediums noch nicht bekannt, so muss zuvor
            der hierfür vorgesehene Ablauf (vgl. Abschnitt B.4.3.1.3) in einem
            separaten Dialog durchgeführt werden. Erst dann kann der Dialog mit
            der PIN-Änderung erfolgen.
        o   Nach erfolgter Dialoginitialisierungsantwort wird in einem nächsten
            Schritt durch das Kundensystem der Geschäftsvorfall PIN Ändern
            (HKPAE) eingereicht.
        o   Das Institut muss in der Antwort durch den Rückmeldungscode 0030
            eine TAN zur Authentifizierung anfordern. Nach Eingabe der TAN
            durch den Benutzer wird diese durch das Kundensystem eingereicht.
        o   Unmittelbar nach Bestätigung der eingereichten TAN muss der Dia-
            log durch das Kundensystem mit einer Dialogendenachricht (HKEND)
            geschlossen werden. Um Auftragsnachrichten zu schicken, kann das
            Kundenprodukt anschließend eine neue Dialoginitialisierung mit inte-
            griertem HKTAN-Segment für diesen Benutzer senden.
```

### B.4.3.1.2 Rahmenbedingungen bei Zwangs-PIN-Änderung (HKPAE)

```text
Die folgenden Schritte gelten für die Einreichung einer Zwangs-PIN-Änderung.
•    Erster Dialog – Auslöser: Dialog mit fehlerhafter PIN
        o   Auslöser ist ein Dialog mit wiederholt eingegebener fehlerhafter PIN.
            Das verwendete Sicherheitsverfahren ist dafür unerheblich.
```

```text
2   Das Senden einer TAN mit dem Geschäftsvorfall HKPAE ist mit Einführung der starken Kun-
     denauthentifizierung obligatorisch, da durch die PSD2 für das Ändern des Wissenselementes eine
     starke Kundenauthentifizierung erforderlich ist.
```

## [Seite 48](FinTS_3.0_Security_PINTAN.pdf#page=48)

```text
Kapitel:          Version:             Financial Transaction Services (FinTS)
               B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:            Stand:               Kapitel:     Verfahrensbeschreibung
               48         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
        o   Das Institut antwortet in diesem Fall mit einem Rückmeldungscode
            3916 (z. B. „PIN muss wegen zu vieler Fehlversuche zwangsweise
            geändert werden“). Es wird davon ausgegangen, dass dem Kunden-
            system die für den Benutzer zugelassenen TAN-Verfahren bekannt
            sind bzw. diese der Kreditinstitutsantwort (Rückmeldungscode 3920)
            entnommen werden. Die Antwort darf keine UPD enthalten, da durch
            Fehlen des Wissenselementes keine starke Kundenauthentifizierung
            vorliegt.
        o   Anschließend hat das Kundensystem den Dialog durch Senden einer
            Dialogendenachricht (HKEND) zu beenden.
•    Zweiter Dialog – PIN-Änderung und Authentifizierung durch eine TAN3
        o   Anschließend wird in Prozessvariante 1 bzw. 2 (vgl. hierzu die Abläu-
            fe in Kapitel B.4.3.2 bzw. B.4.3.3) unter Verwendung eines zugelas-
            senen TAN-Verfahrens ein zweiter Dialog mit integriertem HKTAN-
            Segment eröffnet, um die PIN-Änderung durchzuführen. Das Daten-
            element Segmentkennung in HKTAN wird mit dem Wert HKPAE be-
            legt, um zu signalisieren, dass es sich um eine PIN-Änderung han-
            delt.
        o   Hinweis: Ist die zur Durchführung des TAN-Prozesses benötigte Be-
            zeichnung des TAN-Mediums noch nicht bekannt, so muss zuvor
            der hierfür vorgesehene Ablauf (vgl. Abschnitt B.4.3.1.3) in einem
            separaten Dialog durchgeführt werden. Erst dann kann der Dialog mit
            der PIN-Änderung durchgeführt werden.
        o   Nach erfolgter Dialoginitialisierungsantwort wird in einem nächsten
            Schritt durch das Kundensystem der Geschäftsvorfall PIN Ändern
            (HKPAE) eingereicht.
        o   Das Institut muss in der Antwort durch den Rückmeldungscode 0030
            eine TAN zur Authentifizierung anfordern. Nach Eingabe der TAN
            durch den Benutzer wird diese durch das Kundensystem eingereicht.
        o   Unmittelbar nach Bestätigung der eingereichten TAN muss der Dia-
            log durch das Kundensystem mit einer Dialogendenachricht (HKEND)
            geschlossen werden. Um Auftragsnachrichten zu schicken, kann das
            Kundenprodukt anschließend eine neue Dialoginitialisierung mit inte-
            griertem HKTAN-Segment für diesen Benutzer senden.
```

### B.4.3.1.3 Rahmenbedingungen zur Ermittlung möglicher TAN-Medien-Kennungen

```text
(HKTAB)
                   Beim Erstzugang mit einem neuen TAN-Verfahren liegt einem Kundenprodukt
                   ggf. noch keine TAN-Medien-Bezeichnung für dieses Verfahren vor. In diesem
                   Fall muss der Geschäftsvorfall Anzeige der verfügbaren TAN-Medien
                   (HKTAB) ohne starke Kundenauthentifizierung durchführbar sein. Dies ist bei
                   der Prüfung der Kriterien im Kreditinstitut zu berücksichtigen.
                   •    Erster Dialog – Ermitteln der TAN-Medien-Bezeichnung
```

```text
3   Das Senden einer TAN mit dem Geschäftsvorfall HKPAE ist mit Einführung der starken Kun-
     denauthentifizierung obligatorisch, da durch die PSD2 für das Ändern des Wissenselementes eine
     starke Kundenauthentifizierung erforderlich ist.
```

## [Seite 49](FinTS_3.0_Security_PINTAN.pdf#page=49)

```text
Financial Transaction Services (FinTS)                            Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                   3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                              Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                         10.07.2020            49
```

```text
        o   Es wird eine Dialoginitialisierung in Prozessvariante 1 bzw. 2 durch-
            geführt (vgl. hierzu die Abläufe in Kapitel B.4.3.2 bzw. B.4.3.3). In das
            DE Segmentkennung in HKTAN wird der Wert HKTAB eingestellt.
            Der vom Kundenprodukt hier als Füllwert gelieferte Inhalt des
            Elementes Bezeichnung des TAN-Mediums in HKTAN ist vom
            Kreditinstitut in dieser Situation zu ignorieren.
        o   Das Kreditinstitut liefert nach erfolgreicher PIN-Prüfung in HITAB die
            für den Benutzer eingereichten TAN-Medien und mit dem Rückmel-
            dungscode 3920 die zugelassenen TAN-Verfahren für den Benutzer
            zurück (falls diese dem Kundensystem noch nicht bekannt waren)
        o   Anschließend hat das Kundensystem den Dialog durch Senden einer
            Dialogendenachricht (HKEND) zu beenden.
•   Zweiter Dialog – Starke Kundenauthentifizierung
        o   Nun wird unter Verwendung eines zugelassenen TAN-Verfahrens
            und TAN-Mediums ein zweiter Dialog zum Durchführen einer starken
            Kundenauthentifizierung eröffnet. Die SCA ist obligatorisch, da es
            sich um die erste Nutzung dieses TAN-Verfahrens inkl. des gewähl-
            ten TAN-Mediums handelt.
        o   Im Rahmen dieses Dialoges können nach erfolgreicher Durchführung
            der starken Kundenauthentifizierung beliebige Geschäftsvorfälle
            durchgeführt werden.
```

### B.4.3.1.4 Rahmenbedingungen zur Synchronisation von TAN-Generatoren

```text
(HKTSY)
             Bei mehrfacher Eingabe einer falschen TAN wird bei chipTAN zunächst davon
             ausgegangen, dass der TAN-Generator nicht synchronisiert ist, bevor eine TAN-
             Sperre gesetzt wird. In diesem Fall muss für den Benutzer der nicht-TAN-
             pflichtige Geschäftsvorfall TAN-Generator synchronisieren (HKTSY)
             ohne starke Kundenauthentifizierung durchführbar sein, um eine TAN mit dem
             zugehörigen aktuellen ATC einzureichen. Dies ist bei der Prüfung der Kriterien
             im Kreditinstitut zu berücksichtigen.
             •   Es wird eine Dialoginitialisierung in Prozessvariante 1 bzw. 2 durchgeführt
                 (vgl. hierzu die Abläufe in Kapitel B.4.3.2 bzw. B.4.3.3). Als Segmentken-
                 nung in HKTAN wird der Wert HKTSY eingestellt.
             •   Das Kreditinstitut fordert nach erfolgreicher PIN-Prüfung den Benutzer mit
                 dem Rückmeldungscode 3931 auf, den Geschäftsvorfall HKTSY für eine ex-
                 plizite Synchronisation des TAN-Generators auszuführen.
             •   Unmittelbar nach erfolgreicher Verifizierung von TAN und ATC muss der
                 Dialog durch das Kundenprodukt durch eine Dialogendenachricht (HKEND)
                 geschlossen werden.
```

### B.4.3.2 Initialisierung bei Prozessvariante 1

Der vollständige Ablauf sieht bei einer Initialisierung nach Prozessvariante 1 folgendermaßen aus:

## [Seite 50](FinTS_3.0_Security_PINTAN.pdf#page=50)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
           B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           50         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
Initialisierung bei Prozessvariante 1
Ausgangszustand:
• Vor dem allerersten Dialog mit dem Kreditinstitut bzw. falls die Informationen
  nicht vorliegen: Das Kundenprodukt hat über einen anonymen Dialog die aktu-
  ellen BPD abgeholt und ist somit in Kenntnis aller vom Kreditinstitut unterstütz-
  ten Sicherheitsverfahren und Parameter.
• Vor dem allerersten Dialog mit dem Kreditinstitut bzw. falls die Informationen
  nicht vorliegen: Mit der Durchführung eines personalisierten Dialogs mit der
  Sicherheitsfunktion 999 erhält das Kundenprodukt mit dem Rückmeldungs-
  code 3920 alle für den Benutzer zugelassenen Ein- und Zwei-Schritt-
  Verfahren mitgeteilt. Eine UPD liegt zu diesem Zeitpunkt noch nicht vor. Dieser
  Dialog wird durch das Kundensystem mit einer Dialogendenachricht (HKEND)
  beendet.
• Der Benutzer wählt durch entsprechende Belegung des DE Sicherheits-
  funktion, kodiert ein konkretes Zwei-Schritt-Verfahren für den gesamten
  zweiten Dialog.
• Der Benutzer hat das Auftrags-Hashwertverfahren=1 (RIPEMD-160)
  gewählt. Dies gilt für nachfolgende TAN-pflichtige Auftragsnachrichten, nicht
  für die Dialoginitialisierung.
Schritt 1a    🡪 Initialisierung starten
HKIDN,             Es wird die Segmentfolge der Dialoginitialisierung eingereicht.
HKVVB,             Es wird der Geschäftsvorfall ab HKTAN#6 unmittelbar nach
HKTAN              HKVVB mit der Belegung gemäß TAN-Prozess=1eingestellt.
                   Das Element Auftrags-Hashwert ist mit dem FinTS-Füllwert
                   binär ‘00000000‘ zu belegen. Das Datenelement Segmentken-
                   nung des HKTAN enthält den Wert HKIDN zur Kennzeichnung,
                   dass es sich um eine starke Authentifizierung handelt. Ggf.
                   kann das DE Segmentkennung des HKTAN auch die Segment-
                   kennung eines PIN/TAN-Management-Geschäftsvorfalls enthal-
                   ten. Über die Belegung Weitere TAN folgt = N wird signa-
                   lisiert, dass dies die einzige TAN ist.
                   Durch eine Prüfung der eingereichten Daten, im Speziellen der
                   Benutzerkennung und der PIN, gegen die PSD2 Ausnahmen
                   legt das Kreditinstitut fest, wie weiter vorgegangen werden soll:
                         •   starke Kundenauthentifizierung erforderlich, angezeigt
                             durch den Rückmeldungscode 0030 Auftrag emp-
                             fangen - Sicherheitsfreigabe erforderlich
                             (🡪weiter mit Schritt 1b)
                         •   der Faktor Wissen ist ausreichend, angezeigt durch den
                             Rückmeldungscode 3076 Keine starke Authen-
                             tifizierung erforderlich (🡪weiter mit Schritt 2b,
                             Fall (A)).
Schritt 1b    🡨 Challenge senden
HITAN              Es wird eine verfahrensspezifische Challenge ermittelt und dem
                   Kundenprodukt in HITAN mitgeteilt. Durch den RM-Code 0030
                   zusammen mit den Elementen Auftrags-Hashwert (fester
```

## [Seite 51](FinTS_3.0_Security_PINTAN.pdf#page=51)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                             Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                        10.07.2020            51
```

```text
                    FinTS-Füllwert = binär ‘00000000‘) und Challenge aus HITAN
                    erhält das Kundenprodukt in der Kreditinstitutsantwort die In-
                    formation, dass der Kunde nun auf Basis der Challenge in ver-
                    einbarter Form eine Anmelde-TAN ermitteln muss.
Schritt 2a     🡪 Anmelde-TAN einreichen
HKTAN               Zusammen mit dem eigentlichen Geschäftsvorfall, in diesem
                    Fall HKTAN mit Belegung gemäß TAN-Prozess=1, wird die er-
                    mittelte TAN (im Signaturabschluss) zum Kreditinstitut übertra-
                    gen. Nach erfolgreicher TAN-Verifikation kann die erfolgreiche
                    Prüfung auf starke Kundenauthentifizierung bestätigt werden.
Schritt 2b     🡨 BPD, UPD und Rückmeldungen senden
HITAN,              (A) Ohne starke Kundenauthentifizierung:
ggf.
                    Mit der Kreditinstitutsantwort werden ggf. erzeugte BPD und
HIBPD,
                    UPD, sowie die Rückmeldungen zum Kundenprodukt gesendet.
HIUPD,
                    Die Nachricht enthält auch ein Segment HITAN mit TAN-
HIRMS
                    Prozess=1 als Beantwortung des HKTAN.
                    (B) Bei starker Kundenauthentifizierung
                    Mit der Kreditinstitutsantwort werden ggf. erzeugte BPD und
                    UPD, sowie die Rückmeldungen zur PIN-Prüfung und zur TAN-
                    Verifikation zum Kundenprodukt gesendet. Die Nachricht enthält
                    auch ein Segment HITAN mit TAN-Prozess=1 als Beantwortung
                    des HKTAN.
```

### B.4.3.3 Initialisierung bei Prozessvariante 2

```text
Der vollständige Ablauf sieht bei einer Initialisierung nach Prozessvariante 2 folgen-
dermaßen aus:
 Initialisierung bei Prozessvariante 2
 Ausgangszustand:
  • Vor dem allerersten Dialog mit dem Kreditinstitut bzw. falls die Informationen
    nicht vorliegen: Das Kundenprodukt hat über einen anonymen Dialog die aktu-
    ellen BPD abgeholt und ist somit in Kenntnis aller vom Kreditinstitut unterstütz-
    ten Sicherheitsverfahren und Parameter.
  • Vor dem allerersten Dialog mit dem Kreditinstitut bzw. falls die Informationen
    nicht vorliegen: Mit der Durchführung eines personalisierten Dialogs mit der
    Sicherheitsfunktion 999 erhält das Kundenprodukt mit dem Rückmeldungs-
    code 3920 alle für den Benutzer zugelassenen Ein- und Zwei-Schritt-
    Verfahren mitgeteilt. Eine UPD liegt zu diesem Zeitpunkt noch nicht vor. Dieser
    Dialog wird durch das Kundensystem mit einer Dialogendenachricht (HKEND)
    beendet.
  • Der Benutzer wählt durch entsprechende Belegung des DE Sicherheits-
    funktion, kodiert ein konkretes Zwei-Schritt-Verfahren für den gesamten
    zweiten Dialog und legt die Prozessvariante 2 für den gesamten Ablauf fest.
 Schritt 1a     🡪 Initialisierung starten
 HKIDN,              Es wird die Segmentfolge der Dialoginitialisierung eingereicht.
 HKVVB,              Die Nachricht enthält unmittelbar nach HKVVB zusätzlich das
```

## [Seite 52](FinTS_3.0_Security_PINTAN.pdf#page=52)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
           B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           52         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
HKTAN              Segment ab HKTAN#6 mit der Belegung gemäß TAN-
                   Prozess=4. Das Datenelement Segmentkennung in HKTAN
                   enthält den Wert HKIDN zur Kennzeichnung, dass es sich um
                   eine starke Kundenauthentifizierung handelt. Ggf. kann das DE
                   Segmentkennung des HKTAN auch die Segmentkennung eines
                   PIN/TAN-Management-Geschäftsvorfalls enthalten. Der Signa-
                   turabschluss enthält die PIN des Benutzers aber keine TAN.
                   Durch eine Prüfung der eingereichten Daten, im Speziellen der
                   Benutzerkennung und der PIN, gegen die PSD2 Ausnahmen
                   legt das Kreditinstitut fest, wie weiter vorgegangen werden soll:
                         •   starke Kundenauthentifizierung erforderlich, angezeigt
                             durch den Rückmeldungscode 0030 Auftrag emp-
                             fangen - Sicherheitsfreigabe erforderlich
                             (🡪weiter mit Schritt 1b)
                         •   der Faktor Wissen ist ausreichend, angezeigt durch den
                             Rückmeldungscode 3076 Keine starke Authen-
                             tifizierung erforderlich (🡪weiter mit Schritt 2b,
                             Fall (A)).
Schritt 1b    🡨 Challenge senden
HITAN              Es wird eine verfahrensspezifische Challenge für eine Anmelde-
                   TAN ermittelt und dem Kundenprodukt im Segment HITAN mit-
                   geteilt. In HITAN erfolgt die Belegung ebenfalls gemäß TAN-
                   Prozess=4. Durch den RM-Code 0030 zusammen mit den In-
                   formationen Auftragsreferenz und Challenge aus HITAN
                   erhält das Kundenprodukt in der Kreditinstitutsantwort die In-
                   formation, dass der Kunde nun auf Basis der Challenge in ver-
                   einbarter Form einer Anmelde-TAN ermitteln muss.
Schritt 2a    🡪 TAN einreichen
HKTAN              Mit dem Geschäftsvorfall HKTAN mit der Belegung gemäß TAN-
                   Prozess=2 wird die ermittelte TAN zusammen mit der Auf-
                   tragsreferenz zum Kreditinstitut übermittelt. Wie beim Ein-
                   Schritt-Verfahren enthält der Signaturkopf die Benutzerkennung
                   und der Signaturabschluss PIN und TAN des aktiven Benutzers
                   für diese Anmeldung. Als Rolle des Sicherheitsliefe-
                   ranten, kodiert wird „1“ für Herausgeber (ISS) verwendet.
                   Über die Belegung Weitere TAN folgt = N wird signali-
                   siert, dass dies die einzige TAN zu dem eingereichten Auftrag
                   ist. Nach erfolgreicher TAN-Verifikation kann die erfolgreiche
                   Prüfung auf starke Kundenauthentifizierung bestätigt werden.
Schritt 2b    🡨 BPD, UPD und Rückmeldungen senden
z. B.              (A) Ohne starke Kundenauthentifizierung:
HIRMS,
                   Mit der Kreditinstitutsantwort werden ggf. erzeugte BPD und
HIBPD,
                   UPD, sowie die Rückmeldungen zur Dialoginitialisierung zum
HIUPD
                   Kundenprodukt gesendet. Die Nachricht enthält auch ein Seg-
HITAN
                   ment HITAN mit TAN-Prozess=4 als Beantwortung des HKTAN
                   aus Schritt 1a.
                   Für die Elemente Auftragsreferenz und Challenge sind
```

## [Seite 53](FinTS_3.0_Security_PINTAN.pdf#page=53)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                             Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                        10.07.2020            53
```

vom Kreditinstitut die festen FinTS-Füllwerte „noref“ und „nochallenge“ einzustellen. Diese sind vom Kundenprodukt zu ignorieren.

(B) Bei starker Kundenauthentifizierung:

Mit der Kreditinstitutsantwort werden ggf. erzeugte BPD und UPD, sowie die Rückmeldungen zur TAN-Verifikation und zur Dialoginitialisierung selbst zum Kundenprodukt gesendet. Die Nachricht enthält auch ein Segment HITAN mit TAN-Prozess=2 als Beantwortung des HKTAN aus Schritt 2a.

### B.4.3.4 Initialisierung bei Prozessvariante 2 im Decoupled-Verfahren

```text
Der vollständige Ablauf sieht bei einer Initialisierung nach Prozessvariante 2 folgen-
dermaßen aus:
 Initialisierung bei Prozessvariante 2 im Decoupled-Verfahren
 Ausgangszustand:
 Vor dem allerersten Dialog mit dem Kreditinstitut bzw. falls die Informationen nicht
 vorliegen:
         ⮚ Das Kundenprodukt holt über einen anonymen Dialog die aktuellen
           BPD ab und ist somit in Kenntnis aller vom Kreditinstitut unterstützten
           Sicherheitsverfahren und Parameter.
         ⮚ Mit der Durchführung eines personalisierten Dialogs mit der Sicher-
           heitsfunktion 999 erhält das Kundenprodukt mit dem Rückmeldungs-
           code 3920 alle für den Benutzer zugelassenen Ein- und Zwei-Schritt-
           Verfahren mitgeteilt. Eine UPD liegt zu diesem Zeitpunkt noch nicht
           vor. Dieser Dialog wird durch das Kundensystem mit einer Dialogen-
           denachricht (HKEND) beendet.
                  ⮚ Der Benutzer wählt durch entsprechende Belegung des DE
                    Sicherheitsfunktion, kodiert ein konkretes Decoup-
                    led-Verfahren für den gesamten zweiten Dialog und legt die
                    Prozessvariante 2 für den gesamten Ablauf fest.
 Schritt 1a     🡪 Initialisierung starten
 HKIDN,              Es wird die Segmentfolge der Dialoginitialisierung eingereicht.
 HKVVB,              Die Nachricht enthält unmittelbar nach HKVVB zusätzlich das
 HKTAN               Segment ab HKTAN#7 mit der Belegung gemäß TAN-
                     Prozess=4. Das Datenelement Segmentkennung in HKTAN
                     enthält den Wert HKIDN zur Kennzeichnung, dass es sich um
                     eine starke Kundenauthentifizierung handelt. Ggf. kann das DE
                     Segmentkennung des HKTAN auch die Segmentkennung eines
                     PIN/TAN-Management-Geschäftsvorfalls enthalten. Der Signa-
                     turabschluss enthält die PIN des Benutzers aber keine TAN.
                     Durch eine Prüfung der eingereichten Daten, im Speziellen der
                     Benutzerkennung und der PIN, gegen die PSD2 Ausnahmen
                     legt das Kreditinstitut fest, wie weiter vorgegangen werden soll:
                         •   starke Kundenauthentifizierung erforderlich, angezeigt
                             durch den Rückmeldungscode 0030 Auftrag emp-
```

## [Seite 54](FinTS_3.0_Security_PINTAN.pdf#page=54)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
           B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           54         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

```text
                             fangen - Sicherheitsfreigabe erforderlich
                             (🡪weiter mit Schritt 1b)
                         •   der Faktor Wissen ist ausreichend, angezeigt durch den
                             Rückmeldungscode 3076 Keine starke Authen-
                             tifizierung erforderlich (🡪weiter mit Schritt 2c,
                             Fall (A)).
Schritt 1b    🡨 Aufforderung zur Sicherheitsfreigabe senden
HITAN              Es wird eine verfahrensspezifische Challenge für eine Anmel-
                   dung ermittelt und an eine Authentifizierungsanwendung auf ei-
                   nem anderen Gerät des Benutzers über einen getrennten Kanal
                   gesendet.
                   In HITAN erfolgt die Belegung ebenfalls gemäß TAN-
                   Prozess=4. Durch den RM-Code 3955 zusammen mit der
                   Auftragsreferenz aus HITAN erhält das Kundenprodukt in
                   der Kreditinstitutsantwort die Information, dass der Kunde nun
                   eine Sicherheitsfreigabe über einen anderen Kanal erteilen
                   muss. Anweisungen für den Kunden was zu tun ist werden im
                   Feld Challenge transportiert.
                   Zusätzlich bei Nutzung einer aktiven Push-Infrastuktur:
                   Durch den zusätzlichen RM-Code 3957 wird dem Kundenpro-
                   dukt signalisiert, dass es auf eine Push-Nachricht warten soll.
                   Schritt 2a darf somit bei einem RM-Code 3957 erst ausgeführt
                   werden, wenn eine Push-Nachricht eingegangen ist, dass die
                   Freigabe durch den Kunden über den anderen Kanal erfolgt ist.
Schritt 2a    🡪 Statusabfrage einreichen
HKTAN              Der Geschäftsvorfall HKTAN mit der Belegung gemäß TAN-
                   Prozess=S und der Auftragsreferenz wird
                         •   manuell durch den Kunden im Kundenprodukt ausge-
                             löst, sobald er die Sicherheitsfreigabe auf dem separa-
                             ten Kanal erteilt hat, und/oder
                         •   durch das Kundenprodukt automatisiert regelmäßig ab-
                             gefragt, ob der Kunde zwischenzeitlich die Sicherheits-
                             freigabe erteilt hat.
                   Mischformen sind möglich. Eventuelle Parameter über Warte-
                   zeiten zwischen zwei Abfragen, die maximale Anzahl von Ab-
                   fragen etc. finden sich in den BPD.
                   Wie beim Ein-Schritt-Verfahren enthält der Signaturkopf die Be-
                   nutzerkennung und der Signaturabschluss PIN des aktiven Be-
                   nutzers aber keine TAN für diese Anmeldung. Als Rolle des
                   Sicherheitslieferanten, kodiert wird „1“ für Heraus-
                   geber (ISS) verwendet. Über die Belegung Weitere TAN
                   folgt = „N“ wird signalisiert, dass dies die letzte und einzige
                   Sicherheitsfreigabe zu dem eingereichten Auftrag ist.
                   Abhängig vom tatsächlichen Status der Sicherheitsfreigabe er-
                   geben sich zwei Möglichkeiten:
                   Die Sicherheitsfreigabe ist mittlerweile auf dem separaten Kanal
```

## [Seite 55](FinTS_3.0_Security_PINTAN.pdf#page=55)

```text
Financial Transaction Services (FinTS)                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                     3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                                Stand:             Seite:
Abschnitt:    Abläufe beim Zwei-Schritt-Verfahren                           10.07.2020            55
```

```text
                    erfolgt (🡪weiter mit Schritt 2c, Fall (B)).
                    Die Sicherheitsfreigabe auf dem separaten Kanal ist noch nicht
                    erfolgt (🡪weiter mit Schritt 2b).
Schritt 2b     🡨 In HITAN erfolgt die Belegung ebenfalls gemäß TAN-
HITAN               Prozess=S. Durch RM-Code 3956 zusammen mit der Auf-
                    tragsreferenz aus HITAN erhält das Kundenprodukt in der
                    Kreditinstitutsantwort die Information, dass eine Sicherheitsfrei-
                    gabe durch den Kunden über den anderen Kanal noch aussteht
                    und weiterhin erteilt werden muss. Anweisungen für den Kun-
                    den, was zu tun ist, können im Feld Challenge transportiert
                    (🡪weiter mit Schritt 2a) werden. Enthält das Feld Challenge
                    den FinTS-Füllwert „nochallenge“ ist dieser vom Kundenprodukt
                    zu ignorieren.
Schritt 2c     🡨 BPD, UPD und Rückmeldungen senden
z. B.               (A) Ohne starke Kundenauthentifizierung:
HIRMS,
                    Mit der Kreditinstitutsantwort werden ggf. erzeugte BPD und
HIBPD,
                    UPD, sowie die Rückmeldungen zur Dialoginitialisierung zum
HIUPD
                    Kundenprodukt gesendet. Die Nachricht enthält auch ein Seg-
HITAN
                    ment HITAN mit TAN-Prozess=4 als Beantwortung des HKTAN
                    aus Schritt 1a.
                    Für die Elemente Auftragsreferenz und Challenge sind
                    vom Kreditinstitut die festen FinTS-Füllwerte „noref“ und
                    „nochallenge“ einzustellen. Diese sind vom Kundenprodukt zu
                    ignorieren.
                    (B) Bei starker Kundenauthentifizierung:
                    Mit der Kreditinstitutsantwort werden ggf. erzeugte BPD und
                    UPD, sowie die Rückmeldungen zur Sicherheitsfreigaben-
                    Verifikation und zur Dialoginitialisierung selbst zum Kundenpro-
                    dukt gesendet. Die Nachricht enthält auch ein Segment HITAN
                    mit TAN-Prozess=S als Beantwortung des HKTAN aus Schritt
                    2a.
```

### B.4.4 Allgemeine Festlegungen zum Zeitverhalten beim Zwei-Schritt-Verfahren

Bei Verwendung des Zwei-Schritt-Verfahrens wird auf Institutsseite das Zeitfenster zwischen den beiden Prozess-Schritten überwacht, um nicht freigegebene Aufträge nach Ablauf der Gültigkeit entsprechend kennzeichnen und die zugehörige TAN entwerten zu können. Das Zeitfenster selbst hängt von der Implementierung auf Institutsseite ab. Auch bei der Verarbeitung von synchronen bzw. zeitversetzten Mehrfach-TANs ergibt sich unterschiedliches Zeitverhalten, wie in den folgenden Abschnitten beschrieben.

```text
⮹        Das Zeitfenster für die Eingabe einer TAN im Zwei-Schritt-Verfahren
         wird institutsindividuell geregelt, muss dem Kunden aber genügend
         Zeit für die Eingabe der TAN lassen und sollte daher einen Wert von
         8 Minuten nicht unterschreiten.
         Ein oberes Limit wird nur durch die Aufbewahrungsdauer offener
```

## [Seite 56](FinTS_3.0_Security_PINTAN.pdf#page=56)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Verfahrensbeschreibung
            56         10.07.2020   Abschnitt: Abläufe beim Zwei-Schritt-Verfahren
```

Aufträge im Institut festgelegt.

Um dem Kundenprodukt eine übersichtliche Benutzerführung zu ermöglichen kann die DEG „Gültigkeitsdatum und –uhrzeit für Challenge“ belegt werden (vgl. Kapitel B.5)

### B.4.4.1 Verteilung von Aufträgen auf FinTS-Nachrichten

Es können TAN-pflichtige und nicht-TAN-pflichtige Aufträge gemischt werden, wobei über den BPD-Parameter „Mehr als ein TAN-pflichtiger Auftrag pro Nachricht erlaubt“ die Anzahl der TAN-pflichtigen Aufträge geregelt wird.

```text
🖳        Durch das Zeitverhalten bei TAN-pflichtigen Aufträgen im Zwei-
         Schritt-Verfahren kann es zu Problemen in Kombination mit PIN-
         pflichtigen Aufträgen kommen, die eine lange Verarbeitungszeit er-
         fordern wie z. B. Umsatzabfragen. Dadurch kann es möglich sein,
         dass die Antwortzeit der Umsatzabfrage das Zeitfenster für die Be-
         reitstellung der TAN durch den Kunden so stark einschränkt, dass
         ein Timeout auftritt.
         Diese Situation kann vermieden werden, wenn in solchen Fällen
         die Aufträge in separaten Nachrichten vorab übertragen werden
         und auf die Mischung mit den TAN-pflichtigen Aufträgen verzichtet
         wird.
```

### B.4.4.2 Zeitüberwachung beim Zwei-Schritt-Verfahren bei Einfach-TANs

Die Eingabe einer TAN im Zwei-Schritt-Verfahren wird auf Institutsseite durch Timer überwacht, d. h. nach Übermittlung der Challenge bleibt dem Kunden nur ein bestimmtes Zeitfenster, um die TAN einzureichen. Ein Ausbleiben der TAN wird als fehlerhafter Versuch gewertet und die TAN wird als ungültig markiert. Dies wird bei der Auftragsantwort im jeweiligen TAN-Prozess-Schritt über den Rückmeldecode 9951 – „Zeitüberschreitung im Zwei-Schritt-Verfahren – TAN ungültig“ signalisiert.

Diese Zeitüberwachung gilt bei jeder Einreichung einer TAN im Zwei-Schritt-Verfahren, also auch, wenn – ggf. über HKTAN eingeleitet – nachträglich zusätzlich benötigte TANs eingereicht werden.

### B.4.4.2.1 Zeitüberwachung beim Zwei-Schritt-Verfahren bei Mehrfach-TANs

Bei der Verwendung von Mehrfach-TANs gelten für synchrone und zeitversetzte Einreichung unterschiedliche Festlegungen für die Zeitüberwachung.

### B.4.4.2.2 Zeitüberwachung bei synchroner Eingabe von Mehrfach-TANs

Die Überwachung bei synchroner Eingabe von Mehrfach-TANs entspricht der Behandlung von Einfach-TANs, wobei die Zeitüberwachung auf Institutsseite so gestaltet sein muss, dass den Benutzern ein genügend großes Zeitfenster für die Einreichung der TANs bleibt.

## [Seite 57](FinTS_3.0_Security_PINTAN.pdf#page=57)

```text
Financial Transaction Services (FinTS)                                  Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                         3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                                    Stand:             Seite:
Abschnitt:    Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung           10.07.2020            57
```

### B.4.4.2.3 Zeitüberwachung bei zeitversetzter Eingabe von Mehrfach-TANs

Die maximale Dauer, die ein eingereichter Auftrag für die Übermittlung weiterer TANs aufbewahrt wird, unterliegt bei zeitversetzter Einreichung einer separaten Zeitüberwachung für jeden Benutzer. Wird dieses Zeitfenster überschritten und der Auftrag wurde inzwischen auf Institutsseite gelöscht, so wird dies in der Auftragsantwort HITAN über die Rückmeldecodes 9210 „Auftrag abgelehnt – Kein eingereichter Auftrag gefunden“ bzw. 9210 – „Auftragsreferenz ist unbekannt“ signalisiert (vgl.

Kapitel B.6.1).

```text
⮹        Die Aufbewahrungsdauer von Aufträgen mit Mehrfach-TANs bei
         zeitversetzter Eingabe entspricht den Regelungen bei FinTS Sta-
         tusprotokollen (vgl. [Formals] Kapitel C.7), kann institutsindividuell
         jedoch auch bis zu einem Jahr betragen.
```

### B.5 Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung

Dieser Geschäftsvorfall dient im Zwei-Schritt-Verfahren dazu, eine Challenge zur TAN-Bildung anzufordern und eine TAN zu einem Auftrag zu übermitteln. Hierfür existieren zwei Prozessvarianten, deren Funktion im Kapitel B.4 genau beschrieben ist.

```text
🖳         Der Geschäftsvorfall HKTAN nimmt in FinTS eine Sonderrolle ein:
          HKTAN muss in BPD, UPD und HIPINS (Parameter „TAN erfor-
          derlich“ = „n“) wie ein Geschäftsvorfall aufgeführt werden und be-
```

```text
⮹         sitzt mit HITANS auch Geschäftsvorfallparameter. Als Sonderbe-
          dingung wird HKTAN jedoch wie ein administratives Segment bei
          der Zählung im DE „Maximale Anzahl Aufträge“ pro Nachricht (vgl.
          [Formals], Kapitel D.6) nicht berücksichtigt.
```

Durch Existenz dieses Geschäftsvorfalls HKTAN in der BPD und UPD wird grundsätzlich festgelegt, ob das Kreditinstitut Zwei-Schritt-Verfahren unterstützt bzw. ob dies für den Kunden zugelassen ist. Mit Einführung der starken Kundenauthentifizierung [PSD2] ist dies obligatorisch. Der Geschäftsvorfall HKTAN wird in mehreren Segmentversionen angeboten. Ein Institut, das Zwei-Schritt-Verfahren anbieten will muss mindestens eine dieser Segmentversionen unterstützen. Für die Unterstützung der starken Kundenauthentifizierung gemäß PSD2 wird mindestens die Segmentversion #6 benötigt.

Zusammen mit der Kreditinstitutsrückmeldung können abhängig vom verwendeten fachlichen Geschäftsvorfall auch Antwortsegmente zu diesem Auftrag übertragen werden.

### B.5.1 Geschäftsvorfall HKTAN in Segmentversion #6

Ab der Segmentversion #6 dieses Geschäftsvorfalls wird die starke Kundenauthentifizierung bei der Dialoginitialisierung durch Eingabe einer TAN unterstützt.

## [Seite 58](FinTS_3.0_Security_PINTAN.pdf#page=58)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           58         10.07.2020   Abschnitt: Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung
```

Mit dieser Version können aber auch andere PIN/TAN Zwei-Schritt-Verfahren - außer TAN-Listenverfahren – unterstützt werden; wahlweise können Kreditinstitute zusätzlich auch die älteren Segmentversionen von HKTAN anbieten.

🖳

In der BPD können sich mehrere Segmentversionen von HITANS-Segmenten befinden, wobei den einzelnen HITANS-Segmenten über das Element „Sicherheitsfunktion, kodiert“ unterschiedliche Verfahren zugeordnet sein können. Ein Kundenprodukt sollte – beginnend mit der höchsten Segmentversion – alle in der BPD enthaltenen HITANS-Segmente analysieren, um so dem Kunden alle vom Kreditinstitut unterstützten Sicherheitsverfahren anbieten zu können.

Beispiel: Die BPD enthält Definitionen für HITANS#6 und HITANS#5. In HITANS#6 gilt für starke Kundenauthentifizierung analog PSD2, mit HKTAN#5 ist übergangsweise auch noch eine Dialoginitialisierung ohne starke Authentifizierung möglich.

Realisierung Bank: verpflichtend in mindestens einer Segmentversion, falls Geschäftsvorfälle mit PIN/TAN-Absicherung im Zwei-Schritt-Verfahren angeboten werden. Zur Unterstützung der starken Kundenauthentifizierung gemäß PSD2 wird mindestens Segmentversion #6 benötigt.

Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                   Zwei-Schritt-TAN-Einreichung
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HKTAN
Bezugssegment:          -
Segmentversion:         6
Sender:                 Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge     tus zahl
 1 Segmentkopf              1 DEG              M   1
 2 TAN-Prozess              1  DE code 1       M   1 1, 2, 3, 4
 3 Segmentkennung           1  DE   an    ..6  C   1 M: bei TAN-Prozess=1
                                                       M: bei TAN-Prozess=4 und
                                                       starker Authentifizierung
                                                       (siehe Belegungsrichtlinie)
                                                       O: sonst
 4 Kontoverbindung          1 DEG kti      #   C   1 M: bei TAN-Prozess=1 und
   international Auf-                                  „Auftraggeberkonto erfor-
   traggeber                                           derlich“=2 und Kontover-
                                                       bindung im Auftrag enthal-
                                                       ten
                                                       N: sonst
 5 Auftrags-Hashwert        1  DE   bin ..256 C    1 M: bei Auftrags-
                                                       Hashwertverfahren<>0 und
                                                       TAN-Prozess=1
```

## [Seite 59](FinTS_3.0_Security_PINTAN.pdf#page=59)

```text
Financial Transaction Services (FinTS)                                  Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                         3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                                    Stand:             Seite:
Abschnitt:    Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung           10.07.2020            59
```

```text
Nr. Name              Ver- Typ For- Län- Sta- An- Restriktionen
                      sion     mat ge    tus zahl
                                                  N: sonst
 6 Auftragsreferenz     1  DE   an ..35   C    1 M: bei TAN-Prozess=2, 3
                                                  O: TAN-Prozess=1, 4
 7 Weitere TAN folgt    1  DE   jn   1    C    1 M: bei TAN-Prozess=1, 2
                                                  N: bei TAN-Prozess=3, 4
 8 Auftrag stornieren   1  DE   jn   1    C    1 O: bei TAN-Prozess=2 und
                                                  „Auftragsstorno erlaubt“=J
                                                  N: sonst
 9 SMS-                 1 DEG kti    #    C    1 M: bei TAN-Prozess=1, 3, 4
   Abbuchungskonto                                und „SMS-
                                                  Abbuchungskonto erforder-
                                                  lich“=2
                                                  O: sonst
10 Challenge-Klasse     1  DE num ..2     C    1 M: bei TAN-Prozess=1 und
                                                  „Challenge-Klasse erforder-
                                                  lich“=J
                                                  N: sonst
11 Parameter Challen-   1 DEG             C    1 O: bei TAN-Prozess=1 und
   ge-Klasse                                      „Challenge-Klasse erforder-
                                                  lich“=J
                                                  N: sonst
12 Bezeichnung des      1  DE   an ..32   C    1 M: bei TAN-Prozess=1, 3, 4
   TAN-Mediums                                    und „Anzahl unterstützter
                                                  aktiver TAN-Medien“ > 1
                                                  und „Bezeichnung des
                                                  TAN-Mediums erforder-
                                                  lich“=2
                                                  O: sonst
13 Antwort HHD_UC       1 DEG             C    1 M: bei TAN-Prozess=2 und
                                                  „Antwort HHD_UC erfor-
                                                  derlich“=“J“
                                                  O: sonst
```

## [Seite 60](FinTS_3.0_Security_PINTAN.pdf#page=60)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           60         10.07.2020   Abschnitt: Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung
```

### ◆ Belegungsrichtlinien

Segmentkennung

Es ist die Kennung des Segmentes einzustellen, auf das sich die Challenge bzw. dann die resultierende TAN bezieht. Dabei sind folgende Fälle zu unterscheiden:

```text
Bezeichnung                                                         Segment-
                                                                    kennung
Identifikation                                                      HKIDN
```

```text
TAN-Management-Geschäftsvorfälle (siehe Abschnitt C.3):
PIN-Änderung                                                        HKPAE
PIN-Sperre aufheben                                                 HKPSA
PIN Sperren                                                         HKPSP
Anzeige der verfügbaren TAN-Medien                                  HKTAB
TAN-Generator an- bzw. ummelden                                     HKTAU
TAN-Generator Synchronisierung                                      HKTSY
Mobilfunkverbindung registrieren                                    HKMTR / HKMTS
Mobilfunkverbindung freischalten                                    HKMTF
Mobilfunkverbindung ändern                                          HKMTA
Deaktivieren / Löschen von TAN-Medien                               HKTML
```

Auftragsreferenz

Als Auftragsreferenz ist derjenige Wert einzustellen, der bei der Auftragseinreichung im Rahmen der Kreditinstitutsrückmeldung mitgeteilt wurde.

Parameter Challenge-Klasse

Die Parameter zur Challenge-Klasse dienen zur Übermittlung von Daten, die bei Prozessvariante 1 im ersten Verfahrensschritt für die weitere Steuerung benötigt werden. Die konkrete Belegung der Parameter sind den Belegungsrichtlinien des jeweiligen Verfahrens zu entnehmen. Für die DK-Verfahren chipTAN und mobileTAN gelten die Festlegungen in [HHD Belegung].

```text
Bezeichnung des TAN-Mediums
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Medien“ ein Wert > 1
      angegeben und ist der BPD-Wert für „Bezeichnung des TAN-Mediums erfor-
      derlich“ = 2, so muss der Kunde z. B. im Falle des mobileTAN-Verfahrens
      hier die Bezeichnung seines für diesen Auftrag zu verwendenden TAN-
      Mediums angeben.
```

SMS-Abbuchungskonto

Ist in der BPD das Element „SMS-Abbuchungskonto erforderlich“ mit „2“ belegt, so muss der Kunde z. B. im Falle des mobileTAN-Verfahrens hier das für diesen Auftrag zu belastende SMS-Abbuchungskonto einstellen. Dieses kann unabhängig von der Kontoverbindung des Dialogführers gewählt werden.

## [Seite 61](FinTS_3.0_Security_PINTAN.pdf#page=61)

```text
Financial Transaction Services (FinTS)                                  Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                         3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                                    Stand:             Seite:
Abschnitt:    Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung           10.07.2020            61
```

Antwort HHD_UC

Bei Verwendung von chipTAN-Verfahren mit bidirektionaler Kopplung werden auf dem Rückkanal relevante Informationen aus dem TAN-Generierungsprozess an das Zugangsgerät übertragen. Diese können bei Prozessvariante 2 – abhängig vom Zustand des BPD-Parameters „Antwort HHD_UC erforderlich“ – bei der TAN-Einreichung im zweiten Schritt mit TAN-Prozess=2 zum Kreditinstitut übertragen werden. Bei Verwendung von Prozessvariante 1 ist die Übertragung der HHD_UC-Parameter aus dem Rückkanal nicht möglich, da dort im 2. Schritt kein HKTAN übermittelt wird.

### b) Kreditinstitutsrückmeldung

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAN
Bezugssegment:           HKTAN
Segmentversion:          6
Anzahl:                  1
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge     tus zahl
1 Segmentkopf                1 DEG              M   1
2 TAN-Prozess                1  DE code 1       M   1 1, 2, 3, 4
3 Auftrags-Hashwert          1  DE   bin ..256 C    1 M: bei Auftrags-
                                                        Hashwertverfahren<>0 und
                                                        TAN-Prozess=1,
                                                        N: sonst
4 Auftragsreferenz           1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3, 4
                                                        O: bei TAN-Prozess=1
5 Challenge                  3  DE   an ..204 C     1 M: bei TAN-Prozess=1, 3, 4
                                           8            O: bei TAN-Prozess=2
6 Challenge                  1  DE   bin   ..   O   1
  HHD_UC
7 Gültigkeitsdatum          1    DEG                   O     1
  und –uhrzeit für
  Challenge
8 Bezeichnung des           1     DE     an    ..32    C     1   M: bei TAN-Prozess=1, 3, 4
  TAN-Mediums                                                    und „Anzahl unterstützter
                                                                 aktiver TAN-Medien“ nicht
                                                                 vorhanden
                                                                 O: sonst
```

## [Seite 62](FinTS_3.0_Security_PINTAN.pdf#page=62)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           62         10.07.2020   Abschnitt: Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwert

Es ist der in der Kundennachricht in HKTAN übermittelte Auftrags-Hashwert unverändert einzustellen.

Auftragsreferenz

Bei TAN-Prozess=2, 3 und 4 muss die Auftragsreferenz vom Institut immer eingestellt werden. Bei TAN-Prozess=1 muss die Auftragsreferenz eingestellt werden, wenn sie zuvor im Segment HKTAN vom Kunden gesendet wurde. Wird im Rahmen der starken Kundenauthentifizierung keine TAN benötigt und ein „Dummy-HITANS“ geschickt, enthält die Auftragsreferenz den fest definierten FinTS-Füllwert „noref“.

Challenge

Obwohl die Challenge bei Prozessvariante 2 im zweiten Schritt nicht zwingend benötigt wird, sollte sie aus Integritätsgründen trotzdem übertragen werden. Wird im Rahmen der starken Kundenauthentifizierung keine TAN benötigt und ein „Dummy-HITANS“ geschickt, enthält die Challenge einen FinTS-Füllwert, z. B. „nochallenge“.

```text
🖳        Das Kundenprodukt muss den Inhalt der empfangenen Challenge
         dem Kunden unverändert anzeigen. Ist der BPD-Parameter „Chal-
         lenge strukturiert“ mit „J“ belegt, so können im DE Challenge For-
         matsteuerzeichen enthalten sein, die dann entsprechend zu inter-
         pretieren sind (Näheres hierzu im Data Dictionary unter dem DE
         „Challenge“).
         Erläuterung: Die Challenge kann institutsindividuell aufgebaut wer-
         den (z. B. 1 oder 2 Eingabefelder für den chipTAN-Leser).
```

Challenge HHD_UC

Das Datenelement enthält eine Datenstruktur, die entsprechend den Vorgaben aus [HHD-Erweiterung] aufgebaut sein muss. Die einzelnen Elemente dieser Datenstruktur sind für FinTS transparent und werden nicht durch Trennzeichen getrennt.

Bezeichnung des TAN-Mediums

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Medien“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welches TAN-Medium er z. B. beim mobileTAN-Verfahren verwenden soll.

## [Seite 63](FinTS_3.0_Security_PINTAN.pdf#page=63)

```text
Financial Transaction Services (FinTS)                                  Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                         3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                                    Stand:             Seite:
Abschnitt:    Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung           10.07.2020            63
```

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0010 Auftrag entgegengenommen
3075 Starke Authentifizierung ab dem … erforderlich
9075 Dialog abgebrochen - starke Authentifizierung erforderlich
9210 Auftrag abgelehnt – Auftragsdaten inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Zwei-Schritt-TAN inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Kein eingereichter Auftrag gefunden
9210 Auftrag abgelehnt – Auftragsreferenz ist unbekannt
9330 chipTAN-Leser gesperrt. Führen Sie ggf. eine chipTAN-Synchronisation durch
9380 Gewähltes Zwei-Schritt-TAN-Verfahren nicht zulässig
9931 Sperrung des Kontos nach x Fehlversuchen
9941 TAN ungültig
9951 Zeitüberschreitung im Zwei-Schritt-Verfahren – TAN ungültig
9953 Nur ein TAN-pflichtiger Auftrag pro Nachricht erlaubt
9954 Mehrfach-TANs nicht erlaubt
9955 Ein-Schritt-TAN-Verfahren nicht zugelassen
9956 Zeitversetzte Eingabe von Mehrfach-TANs nicht erlaubt
9991 TAN bereits verbraucht
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung, Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfallparameter
Kennung:                 HITANS
Bezugssegment:           HKVVB
Segmentversion:          6
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
1 Segmentkopf                1 DEG             M    1
2 Maximale Anzahl            1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1     DE    num      1     M     1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1     DE code        1     M     1   0, 1, 2, 3, 4
5 Parameter Zwei-           6    DEG                   M     1
  Schritt-TAN-
  Einreichung
```

## [Seite 64](FinTS_3.0_Security_PINTAN.pdf#page=64)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           64         10.07.2020   Abschnitt: Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwertverfahren (Parameter Zwei-Schritt-TAN-Einreichung) Bei Verwendung von TAN-Prozess=1.

### B.5.2 Geschäftsvorfall HKTAN in Segmentversion #7

```text
Ab der Segmentversion #7 dieses Geschäftsvorfalls wird das Decoupled-Verfahren
mit Freigabe des Auftrags auf einem separaten Gerät unterstützt. Das Decoupled-
Verfahren kommt ohne TAN-Erzeugung und Eingabe aus und ist somit kein TAN-
Verfahren mehr, es bedient sich aber der Mechanismen und Felder bisheriger TAN-
Verfahren im HKTAN. Im Kontext des Decoupled-verfahrens ist bei der Verwendung
des Begriffs TAN im übertragenen Sinne die Freigabe/Bestätigung einer Transaktion
gemeint: z.B „Bezeichnung des TAN-Mediums“ -> „Bezeichnung des Freigabe-
Mediums“. Die Begrifflichkeiten in Rahmen dieses Geschäftsvorfalls orientieren sich
trotzdem weiterhin an den klassischen TAN-Verfahren. Eine Umbenennung der Fel-
der erfolgt nicht.
```

Mit dieser Version können aber auch andere PIN/TAN Zwei-Schritt-Verfahren - außer TAN-Listenverfahren – unterstützt werden; wahlweise können Kreditinstitute zusätzlich auch die älteren Segmentversionen von HKTAN anbieten.

🖳

In der BPD können sich mehrere Segmentversionen von HITANS-Segmenten befinden, wobei den einzelnen HITANS-Segmenten über das Element „Sicherheitsfunktion, kodiert“ unterschiedliche Verfahren zugeordnet sein können. Ein Kundenprodukt sollte – beginnend mit der höchsten Segmentversion – alle in der BPD enthaltenen HITANS-Segmente analysieren, um so dem Kunden alle vom Kreditinstitut unterstützten Sicherheitsverfahren anbieten zu können.

Beispiel: Die BPD enthält Definitionen für HITANS#7 und HITANS#6. Mit HITANS#7 gelten alle Möglichkeiten des HITANS#6 (starke Kundenauthentifizierung analog PSD2) und darüber hinaus die Nutzung des Decoupled-Verfahrens.

Realisierung Bank: verpflichtend in mindestens einer Segmentversion, falls Geschäftsvorfälle mit PIN/TAN-Absicherung im Zwei-Schritt-Verfahren angeboten werden. Zur Unterstützung der starken Kundenauthentifizierung gemäß PSD2 wird mindestens Segmentversion #6 benötigt.

Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                   Zwei-Schritt-TAN-Einreichung
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HKTAN
Bezugssegment:          -
```

## [Seite 65](FinTS_3.0_Security_PINTAN.pdf#page=65)

```text
Financial Transaction Services (FinTS)                                  Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                         3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                                    Stand:             Seite:
Abschnitt:    Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung           10.07.2020            65
```

```text
Segmentversion:          7
Sender:                  Kunde
```

```text
Nr. Name              Ver- Typ For- Län- Sta- An- Restriktionen
                      sion     mat ge     tus zahl
 1 Segmentkopf          1 DEG              M   1
 2 TAN-Prozess          2  DE code 1       M   1 1, 2, 3, 4, S
 3 Segmentkennung       1  DE   an    ..6  C   1 M: bei TAN-Prozess=1
                                                   M: bei TAN-Prozess=4 und
                                                   starker Authentifizierung
                                                   (siehe Belegungsrichtlinie)
                                                   O: sonst
 4 Kontoverbindung      1 DEG kti      #   C   1 M: bei TAN-Prozess=1 und
   international Auf-                              „Auftraggeberkonto erfor-
   traggeber                                       derlich“=2 und Kontover-
                                                   bindung im Auftrag enthal-
                                                   ten
                                                   N: sonst
 5 Auftrags-Hashwert    1  DE   bin ..256 C    1 M: bei Auftrags-
                                                   Hashwertverfahren<>0 und
                                                   TAN-Prozess=1
                                                   N: sonst
 6 Auftragsreferenz     1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3, S
                                                   O: TAN-Prozess=1, 4
 7 Weitere TAN folgt    1  DE   jn     1   C   1 M: bei TAN-Prozess=1, 2, S
                                                   N: bei TAN-Prozess=3, 4
 8 Auftrag stornieren   1  DE   jn     1   C   1 O: bei TAN-Prozess=2 und
                                                   „Auftragsstorno erlaubt“=J
                                                   N: sonst
 9 SMS-                 1 DEG kti      #   C   1 M: bei TAN-Prozess=1, 3, 4
   Abbuchungskonto                                 und „SMS-
                                                   Abbuchungskonto erforder-
                                                   lich“=2
                                                   O: sonst
10 Challenge-Klasse     1  DE num ..2      C   1 M: bei TAN-Prozess=1 und
                                                   „Challenge-Klasse erforder-
                                                   lich“=J
                                                   N: sonst
11 Parameter Challen-   1 DEG              C   1 O: bei TAN-Prozess=1 und
   ge-Klasse                                       „Challenge-Klasse erforder-
                                                   lich“=J
                                                   N: sonst
12 Bezeichnung des      1  DE   an ..32    C   1 M: bei TAN-Prozess=1, 3, 4
   TAN-Mediums                                     und „Anzahl unterstützter
                                                   aktiver TAN-Medien“ > 1
                                                   und „Bezeichnung des
                                                   TAN-Mediums erforder-
                                                   lich“=2
                                                   O: sonst
13 Antwort HHD_UC       1 DEG              C   1 M: bei TAN-Prozess=2 und
                                                   „Antwort HHD_UC erfor-
                                                   derlich“=“J“
                                                   O: sonst
```

## [Seite 66](FinTS_3.0_Security_PINTAN.pdf#page=66)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           66         10.07.2020   Abschnitt: Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung
```

### ◆ Belegungsrichtlinien

```text
Segmentkennung
     Es ist während der Dialoginitialisierung die Kennung des Segmentes einzu-
     stellen, auf das sich die Challenge bzw. dann die resultierende TAN bezieht.
     Dabei sind folgende Fälle zu unterscheiden:
           •   HKIDN (default)
           •   In bestimmten Situationen Segmentkennungen von                       PIN/TAN-
               Management-Geschäftsvorfällen (vgl. Kapitel B.4.3.1):
```

```text
Bezeichnung                                                         Segment-
                                                                    kennung
Identifikation                                                      HKIDN
```

```text
PIN/TAN-Management-Geschäftsvorfälle (siehe Abschnitt C.3):
PIN-Änderung                                             HKPAE
PIN-Sperre aufheben                                      HKPSA
PIN Sperren                                              HKPSP
Anzeige der verfügbaren TAN-Medien                       HKTAB
TAN-Generator an- bzw. ummelden                          HKTAU
TAN-Generator Synchronisierung                           HKTSY
Mobilfunkverbindung registrieren                         HKMTR / HKMTS
Mobilfunkverbindung freischalten                         HKMTF
Mobilfunkverbindung ändern                               HKMTA
Deaktivieren / Löschen von TAN-Medien                    HKTML
```

Auftragsreferenz

Als Auftragsreferenz ist derjenige Wert einzustellen, der bei der Auftragseinreichung im Rahmen der Kreditinstitutsrückmeldung mitgeteilt wurde.

Parameter Challenge-Klasse

Die Parameter zur Challenge-Klasse dienen zur Übermittlung von Daten, die bei Prozessvariante 1 im ersten Verfahrensschritt für die weitere Steuerung benötigt werden. Die konkrete Belegung der Parameter sind den Belegungsrichtlinien des jeweiligen Verfahrens zu entnehmen. Für die DK-Verfahren chipTAN und mobileTAN gelten die Festlegungen in [HHD Belegung].

```text
Bezeichnung des TAN-Mediums
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Medien“ ein Wert > 1
      angegeben und ist der BPD-Wert für „Bezeichnung des TAN-Mediums erfor-
      derlich“ = 2, so muss der Kunde z. B. im Falle des mobileTAN-Verfahrens
      hier die Bezeichnung seines für diesen Auftrag zu verwendenden TAN-
      Mediums angeben.
```

SMS-Abbuchungskonto

Ist in der BPD das Element „SMS-Abbuchungskonto erforderlich“ mit „2“ belegt, so muss der Kunde z. B. im Falle des mobileTAN-Verfahrens hier das

## [Seite 67](FinTS_3.0_Security_PINTAN.pdf#page=67)

```text
Financial Transaction Services (FinTS)                                  Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                         3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                                    Stand:             Seite:
Abschnitt:    Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung           10.07.2020            67
```

für diesen Auftrag zu belastende SMS-Abbuchungskonto einstellen. Dieses kann unabhängig von der Kontoverbindung des Dialogführers gewählt werden.

Antwort HHD_UC

Bei Verwendung von chipTAN-Verfahren mit bidirektionaler Kopplung werden auf dem Rückkanal relevante Informationen aus dem TAN-Generierungsprozess an das Zugangsgerät übertragen. Diese können bei Prozessvariante 2 – abhängig vom Zustand des BPD-Parameters „Antwort HHD_UC erforderlich“ – bei der TAN-Einreichung im zweiten Schritt mit TAN-Prozess=2 zum Kreditinstitut übertragen werden. Bei Verwendung von Prozessvariante 1 ist die Übertragung der HHD_UC-Parameter aus dem Rückkanal nicht möglich, da dort im 2. Schritt kein HKTAN übermittelt wird.

### b) Kreditinstitutsrückmeldung

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAN
Bezugssegment:           HKTAN
Segmentversion:          7
Anzahl:                  1
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge     tus zahl
1 Segmentkopf                1 DEG              M   1
2 TAN-Prozess                2  DE code 1       M   1 1, 2, 3, 4, S
3 Auftrags-Hashwert          1  DE   bin ..256 C    1 M: bei Auftrags-
                                                        Hashwertverfahren<>0 und
                                                        TAN-Prozess=1,
                                                        N: sonst
4 Auftragsreferenz           1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3,
                                                        4, S
                                                        O: bei TAN-Prozess=1
5 Challenge                  3  DE   an ..204 C     1 M: bei TAN-Prozess=1, 3, 4
                                           8            O: bei TAN-Prozess=2, S
6 Challenge                  1  DE   bin   ..   O   1
  HHD_UC
7 Gültigkeitsdatum          1    DEG                   O     1
  und –uhrzeit für
  Challenge
8 Bezeichnung des           1     DE     an    ..32    C     1   M: bei TAN-Prozess=1, 3, 4
  TAN-Mediums                                                    und „Anzahl unterstützter
                                                                 aktiver TAN-Medien“ nicht
                                                                 vorhanden
                                                                 O: sonst
```

## [Seite 68](FinTS_3.0_Security_PINTAN.pdf#page=68)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           68         10.07.2020   Abschnitt: Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwert

Es ist der in der Kundennachricht in HKTAN übermittelte Auftrags-Hashwert unverändert einzustellen.

Auftragsreferenz

Bei TAN-Prozess=2, 3, 4 und S muss die Auftragsreferenz vom Institut immer eingestellt werden. Bei TAN-Prozess=1 muss die Auftragsreferenz eingestellt werden, wenn sie zuvor im Segment HKTAN vom Kunden gesendet wurde. Wird im Rahmen der starken Kundenauthentifizierung keine TAN benötigt und ein „Dummy-HITAN“ geschickt, enthält die Auftragsreferenz den fest definierten FinTS-Füllwert „noref“.

Challenge

Obwohl die Challenge bei Prozessvariante 2 im zweiten Schritt nicht zwingend benötigt wird, sollte sie aus Integritätsgründen trotzdem übertragen werden. Wird im Rahmen der starken Kundenauthentifizierung keine TAN benötigt und ein „Dummy-HITAN“ geschickt, enthält die Challenge einen FinTS-Füllwert, z. B. „nochallenge“.

Im Rahmen des Decoupled-Verfahrens können hier Anweisungen für den Kunden eingestellt werden.

```text
🖳        Das Kundenprodukt muss den Inhalt der empfangenen Challenge
         dem Kunden unverändert anzeigen. Ist der BPD-Parameter „Chal-
         lenge strukturiert“ mit „J“ belegt, so können im DE Challenge For-
         matsteuerzeichen enthalten sein, die dann entsprechend zu inter-
         pretieren sind (Näheres hierzu im Data Dictionary unter dem DE
         „Challenge“).
         Erläuterung: Die Challenge kann institutsindividuell aufgebaut wer-
         den (z. B. 1 oder 2 Eingabefelder für den chipTAN-Leser).
```

Challenge HHD_UC

Das Datenelement enthält eine Datenstruktur, die entsprechend den Vorgaben aus [HHD-Erweiterung] aufgebaut sein muss. Die einzelnen Elemente dieser Datenstruktur sind für FinTS transparent und werden nicht durch Trennzeichen getrennt.

Bezeichnung des TAN-Mediums

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Medien“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welches TAN-Medium er z. B. beim mobileTAN-Verfahren verwenden soll.

## [Seite 69](FinTS_3.0_Security_PINTAN.pdf#page=69)

```text
Financial Transaction Services (FinTS)                                  Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                         3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                                    Stand:             Seite:
Abschnitt:    Geschäftsvorfall HKTAN für Zwei-Schritt-TAN-Einreichung           10.07.2020            69
```

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0010 Auftrag entgegengenommen
3075 Starke Authentifizierung ab dem … erforderlich
9075 Dialog abgebrochen - starke Authentifizierung erforderlich
9210 Auftrag abgelehnt – Auftragsdaten inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Zwei-Schritt-TAN inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Kein eingereichter Auftrag gefunden
9210 Auftrag abgelehnt – Auftragsreferenz ist unbekannt
9330 chipTAN-Leser gesperrt. Führen Sie ggf. eine chipTAN-Synchronisation durch
9380 Gewähltes Zwei-Schritt-TAN-Verfahren nicht zulässig
9931 Sperrung des Kontos nach x Fehlversuchen
9941 TAN ungültig
9951 Zeitüberschreitung im Zwei-Schritt-Verfahren – TAN ungültig
9953 Nur ein TAN-pflichtiger Auftrag pro Nachricht erlaubt
9954 Mehrfach-TANs nicht erlaubt
9955 Ein-Schritt-TAN-Verfahren nicht zugelassen
9956 Zeitversetzte Eingabe von Mehrfach-TANs nicht erlaubt
9991 TAN bereits verbraucht
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung, Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfallparameter
Kennung:                 HITANS
Bezugssegment:           HKVVB
Segmentversion:          7
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
1 Segmentkopf                1 DEG             M    1
2 Maximale Anzahl            1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1     DE    num      1     M     1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1     DE code        1     M     1   0, 1, 2, 3, 4
5 Parameter Zwei-           7    DEG                   M     1
  Schritt-TAN-
  Einreichung
```

## [Seite 70](FinTS_3.0_Security_PINTAN.pdf#page=70)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Verfahrensbeschreibung
            70         10.07.2020   Abschnitt: Erweiterung der Rückmeldungscodes
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwertverfahren (Parameter Zwei-Schritt-TAN-Einreichung) Bei Verwendung von TAN-Prozess=1.

### B.6 Erweiterung der Rückmeldungscodes

```text
  Bei Verwendung des PIN/TAN-Verfahrens können spezielle Rückmeldecodes vom
  Kreditinstitut zurückgemeldet werden, die rein PIN/TAN-spezifisch sind und u. U.
  nicht direkt mit dem zugehörigen Geschäftsvorfall in Verbindung stehen. Es handelt
  sich hierbei um die folgenden Codes:
Erfolgsmeldungen
  Code Beispiel für Rückmeldungstext
  0010 Auftrag entgegengenommen
  0020 PIN-Sperre erfolgreich
  0020 PIN-Sperre aufgehoben
  0020 PIN geändert
  0030 Auftrag empfangen – Sicherheitsfreigabe erforderlich
  0030 Auftrag empfangen – Sicherheitsfreigabe erforderlich und Auftragsstorno möglich
  0031 Auftragsstorno durchgeführt
  0900 TAN gültig
  0900 Sicherheitsfreigabe gültig
  0901 PIN gültig
```

```text
Warnungen und Hinweise
  Code Beispiel für Rückmeldungstext
  3075 Starke Authentifizierung ab dem … erforderlich
  3076 Keine starke Authentifizierung erforderlich
  3910 TAN wurde nicht verbraucht
  3913 TAN wurde verbraucht
  3916 PIN muss wegen erstmaliger Anmeldung zwangsweise geändert werden
  3918 Kompetenz nicht ausreichend – weitere TAN erforderlich
  3920 Zugelassene Ein- und Zwei-Schritt-Verfahren für den Benutzer
       (+ Rückmeldungsparameter)
  3931 PIN gesperrt. Entsperren mit GV „PIN-Sperre aufheben“ möglich
  3931 chipTAN-Leser gesperrt. Führen Sie ggf. eine chipTAN-Synchronisation durch
  3932 Bitte führen Sie zunächst eine PIN-Änderung durch
  3933 chipTAN-Leser gesperrt, Synchronisierung erforderlich Kartennummer ##########
  3934 Bitte eine Karte für die Verwendung mit chipTAN zulassen
  3935 Bitte eine Karte für die Verwendung mit chipTAN zulassen
  3939 mobileTAN-Freischaltung erforderlich. SMS-Freischaltcode wurde versendet
  3940 Zur PIN-Änderung stehen folgende TAN-Medien zur Verfügung: ##########
  3941 Zur PIN-Änderung stehen folgende Rufnummern zur Verfügung: ##########
  3950 Die Selbstumstellung auf ein anderes Sicherheitsverfahren ist möglich
  3951 Die Selbstumstellung auf ein anderes Sicherheitsverfahren ist erforderlich
```

## [Seite 71](FinTS_3.0_Security_PINTAN.pdf#page=71)

```text
Financial Transaction Services (FinTS)                             Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                    3.0-FV Rel. 2020             B
Kapitel:      Verfahrensbeschreibung                               Stand:             Seite:
Abschnitt:    Erweiterung der Rückmeldungscodes                            10.07.2020             71
```

```text
Code Beispiel für Rückmeldungstext
3952 <Rückmeldung des erfolgten Prozessschrittes der Selbstumstellung>
3955 Sicherheitsfreigabe erfolgt über anderen Kanal
3956 Starke Kundenauthentifizierung noch ausstehend
3957 Auf Push Nachricht warten
3958 Freigabe-Anwendung unterstützt das gewählte Verfahren nicht
3960 Individuell
  -
3999
```

```text
Fehlermeldungen
   Code Beispiel für Rückmeldungstext
   9075 Dialog abgebrochen - starke Authentifizierung erforderlich
   9210 Auftrag abgelehnt – Auftragsdaten inkonsistent. Eingereichter Auftrag gelöscht
   9210 Auftrag abgelehnt – Zwei-Schritt-TAN inkonsistent. Eingereichter Auftrag gelöscht
   9210 Auftrag abgelehnt – Kein eingereichter Auftrag gefunden
   9210 Auftrag abgelehnt – Auftragsreferenz ist unbekannt
   9210 Auftrag abgelehnt – Kompetenz nicht ausreichend
   9330 ChipTAN-Leser gesperrt. Führen Sie ggf. eine TAN-Gen.-Synchronisation durch
   9931 Teilnehmersperre durchgeführt
   9939 Freischalten der Mobilfunknummer für mobileTAN nicht möglich
   9941 TAN ungültig
   9942 PIN ungültig
   9942 neue PIN ungültig
   9951 Zeitüberschreitung im Zwei-Schritt-Verfahren – TAN ungültig
   9953 Nur ein TAN-pflichtiger Auftrag pro Nachricht erlaubt
   9954 Mehrfach-TANs nicht erlaubt
   9955 Ein-Schritt-TAN-Verfahren nicht zugelassen
   9956 Zeitversetzte Eingabe von Mehrfach-TANs nicht erlaubt
   9957 Wechsel des TAN-Prozesses bei Mehrfach-TANs nicht erlaubt
   9991 TAN bereits verbraucht
```

### B.6.1 Beschreibung spezieller Rückmeldungen im Zwei-Schritt-Verfahren

Rückmeldungscode 0030: Auftrag empfangen – Sicherheitsfreigabe erforderlich

Mit dem Rückmeldungscode 0030 als Antwort auf HKTAN bei Prozessvariante 1 bzw. die Einreichung einer Auftragsnachricht bei Prozessvariante 2 wird ein Zwei-Schritt-Verfahren eingeleitet. Als Folge auf diesen Rückmeldecode darf je nach TAN-Prozess ausschließlich ein Geschäftsvorfall mit der zugehörigen TAN übermittelt und kein neuer TAN-Prozess eingeleitet werden. Unabhängig davon können PIN-pflichtige Geschäftsvorfälle, die keine TAN erfordern zwischen den beiden Prozess-Schritten bearbeitet werden.

Rückmeldungscode 3075 / 9075:

- Starke Authentifizierung ab dem … erforderlich bzw.

- Dialog abgebrochen - starke Authentifizierung erforderlich Diese Rückmeldungen werden verwendet, wenn ein Institut durch Vorhandensein von HKTAN#6 in den BPD eine starke Kundenauthentifizierung fordert, das Kundenprodukt diese jedoch nicht durchführt. Diese Möglichkeit einer schwachen Authentifizierung kann – solange zulässig – parallel zur starken Authentifizierung unterstützt

## [Seite 72](FinTS_3.0_Security_PINTAN.pdf#page=72)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
             B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Verfahrensbeschreibung
            72         10.07.2020   Abschnitt: Erweiterung der Rückmeldungscodes
```

werden. Durch Verwendung des Rückmeldungscode 3075 „Starke Authentifizierung ab dem … erforderlich“ kann der Benutzer auf den Wegfall der schwachen Authentifizierung hingewiesen werden. Nach Ablauf dieser Frist kann eine Dialoginitialisierung mit schwacher Authentifizierung durch den Rückmeldungscode 9075 „Dialog abgebrochen - starke Authentifizerung erforderlich“ abgewiesen werden. Der Rückmeldungscode 9075 muss in Kombination mit Code 9800 auftreten.

Rückmeldungscode 3076: Keine starke Authentifizierung erforderlich

Der Rückmeldungscode 3076 wird verwendet, wenn ein Institut durch Vorhandensein von HKTAN#6 in den BPD eine starke Kundenauthentifizierung unterstützt. Im Rahmen des Zwei-Schritt-Verfahrens bei Initialisierung und Auftragseinreichung dient dieser RM-Code dazu, das Kundenprodukt nach der Einreichung in Schritt 1a zu informieren, dass die Eingabe der PIN als Wissensfaktor ausreichend ist und aufgrund einer in PSD2 definierten Ausnahme keine starke Kundenauthentifizierung erforderlich ist. Die Verarbeitung wird mit Schritt 2b (Bestätigung der Auftragseinreichung) fortgesetzt. Somit wird der RM-Code 3076 situationsbezogen alternativ zu RM-Code 0030 verwendet.

Rückmeldungscode 3920: Zugelassene Ein- und Zwei-Schritt-Verfahren für den

Benutzer (+ Rückmeldungsparameter) Der Rückmeldungscode 3920 dient dazu, dem Kundenprodukt im Rahmen der Dialoginitialisierungsantwort die für den Benutzer zugelassenen Ein- und Zwei-Schritt-Verfahren mitzuteilen. Hierzu werden in den Rückmeldungsparametern P1 bis P10 entsprechend den zugelassenen Verfahren („900“ bis „997“) aus HITANS maximal zehn mögliche Zwei-Schritt-Verfahren bzw. neun Zwei-Schritt-Verfahren + das Ein-Schritt-Verfahren („999“) transportiert.

```text
🖳        Das Kundenprodukt muss – unabhängig vom gewählten Verfahren
         in „Sicherheitsfunktion, kodiert“ – bei jeder Dialoginitialisierung die
         vom Institut mit dem Rückmeldungscode 3920 übermittelten Werte
         P1, ... , P10 prüfen, gegen gespeicherte Informationen vergleichen
         und diese ggf. aktualisieren.
         Sollte das Kundenprodukt in der Dialoginitialisierungsnachricht ein
         Verfahren wählen, das für den Benutzer nicht bzw. nicht mehr zu-
         gelassen ist, so beendet das Kreditinstitut den Dialog mit Rück-
         meldungscode 9800 in Kombination mit Code 3920 und meldet die
         aktuell zugelassenen Verfahren in den Parametern P1 bis P10.
```

Rückmeldungscode 3934 bzw. 3935: Bitte eine Karte zur Verwendung mit chip-

TAN zulassen (+ Rückmeldungsparameter) Die Rückmeldungscodes 3934 und 3935 veranlassen das Kundenprodukt, auf Basis des Geschäftsvorfalls „TAN-Medium an bzw. ummelden (HKTAU)“ eine gültige Karte für das chipTAN-Verfahren im laufenden Dialog anzumelden. Die Rückmeldungsparameter P1 und P2 enthalten pro Rückmeldung verpflichtend eine „Kartennummer“ (Format „id“) und die zugehörige „Bezeichnung des TAN-Mediums“ (..32).

Bei Verwendung des Rückmeldungscode 3934 ist das Anstoßen des Geschäftsvorfalls HKTAU verpflichtend.

## [Seite 73](FinTS_3.0_Security_PINTAN.pdf#page=73)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                           Stand:             Seite:
Abschnitt:    Bankfachliche Anforderungen                              10.07.2020            73
```

Beim Rückmeldungscode 3935 ist das Initiieren der Kombination „Anzeigen der verfügbaren TAN-Medien (HKTAB)“ und HKTAU optional.

Rückmeldungscode 9210:

- Auftragsreferenz ist unbekannt bzw.

- Auftrag abgelehnt – kein eingereichter Auftrag gefunden Diese Rückmeldung kann folgende Ursachen haben:

• Die eingereichte Auftragsreferenz bzw. der Auftrags-Hashwert wird im Auftragsbestand nicht gefunden, da das Element auf dem Weg vom Kreditinstitut zum Kunden und wieder zurück verfälscht wurde.

• Ein zugehöriger Auftrag, der mehrere TANs erfordert, hat den maximalen Aufbewahrungszeitraum überschritten und wurde vom Institut gelöscht.

• Ein zugehöriger Auftrag, der mehrere TANs erfordert, wurde über einen anderen Vertriebsweg (außerhalb FinTS) autorisiert und ist inzwischen verarbeitet.

```text
⮹        Das Kreditinstitut sollte den wirklichen Grund für diese Rückmel-
         dung in das Statusprotokoll einstellen, damit der Kunde sich später
         dort informieren und den Auftrag kundenseitig entsprechend weiter
         bearbeiten kann.
```

### B.7 Bankfachliche Anforderungen

Es gelten die in [HBCI] aufgeführten Regelungen. Abweichend hierzu gilt:

Zu signierende Nachrichten

Wie auch beim Sicherheitsverfahren HBCI ist die Signatur von Kreditinstitutsnachrichten optional. Da der Kunde in seiner Auftragsnachricht das anzuwendende Signaturverfahren vorgibt, darf das Kreditinstitut jedoch nicht mit einem Sicherheitsverfahren aus HBCI (RAH, RDH bzw. DDV) antworten. Somit sendet das Kreditinstitut entweder keinen Sicherheitskopf und –abschluss oder alternativ sendet es Signaturkopf und –abschluss, bei denen allerdings PIN und TAN nicht belegt werden.

Doppeleinreichungskontrolle über Signatur-ID und Kundensystem-ID

Im PIN/TAN-Verfahren werden keine Signatur-IDs benötigt, da hier die TAN deren Aufgabe übernimmt und durch sie eine Doppeleinreichung verhindert wird. Eine Kundensystem-ID ist jedoch auch hier notwendig, da der gleiche Benutzer zeitgleich mehrere Dialoge von verschiedenen Kundensystemen aus führen kann. Soll eine neue Kundensystem-ID durch das Segment HKSYN angefordert werden, so ist unter „Sicherheitsfunktion, kodiert“ ein für den Kunden gültiges Ein- oder Zwei-Schritt-Verfahren zurückzugeben.

### B.8 Erweiterung der Bank- und Userparameterdaten (BPD / UPD)

Für die Verwendung des PIN/TAN-Verfahrens müssen dem Kundenprodukt weitere Daten im Rahmen der BPD- bzw. UPD-Segmentfolge übermittelt werden. So ist beispielsweise anzugeben, welche Geschäftsvorfälle über PIN/TAN abgesichert werden dürfen und für welche davon eine TAN erforderlich ist. Weiterhin muss auch kommuniziert werden können, ob ein oder mehrere Zwei-Schritt-Verfahren unter-

## [Seite 74](FinTS_3.0_Security_PINTAN.pdf#page=74)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           74         10.07.2020   Abschnitt: Erweiterung der Bank- und Userparameterdaten (BPD / UPD)
```

```text
stützt sind. Hierfür existieren zusätzliche Geschäftsvorfälle, welche die folgende In-
formation transportieren:
 HIPINS     PIN/TAN-Verfahren ist unterstützt
            nur Parametersegment; enthält die Segmentkennungen aller Ge-
            schäftsvorfälle, die über PIN/TAN abgewickelt werden können und die
            Information, welche Geschäftsvorfälle davon TAN-pflichtig sind.
 HITANS     Mindestens ein Zwei-Schritt-Verfahren ist unterstützt (vgl. Kapitel B.5)
```

### B.8.1 PIN/TAN-spezifische Informationen (HIPINS)

Die für die Kennzeichnung des PIN/TAN-Verfahrens notwendige BPD-/UPD-Ergänzung wird in Form eines speziellen Parametersegmentes realisiert, welches sich auf keinen echten Geschäftsvorfall bezieht, sondern Daten zu allen unterstützten Geschäftsvorfällen aufnehmen kann.

Das Spezialsegment HIPINS wird verwendet, um in die BPD-Segmentfolge PIN/TAN-spezifische Daten einzufügen. Aufgrund seines Aufbaus analog zu einem Segmentparametersegment wird es von Kundenprodukten, die das PIN/TAN-Verfahren nicht unterstützen, ignoriert, da es sich auf einen ihnen unbekannten Geschäftsvorfall zu beziehen scheint.

Die in HIPINS aufgeführten Geschäftsvorfälle dürfen vom Kunden in über PIN/TAN abgesicherte Nachrichten eingestellt werden, sofern sie in den BPD und UPD als generell erlaubt hinterlegt sind. Alle übrigen Geschäftsvorfälle können mit dem PIN/TAN-Verfahren nicht verwendet werden.

Einzelheiten zur Verwendung von HIPINS in Kombination mit der starken Kundenauthentifizierung gemäß [PSD2] befinden sich in Kapitel B.3.

```text
🖳        Um die Kompatibilität zwischen den Sicherheitsverfahren PIN/TAN
         und HBCI sicherzustellen, konnte der mögliche Wertebereich in-
         nerhalb von HISHV-Segmenten nicht um einen weiteren Wert für
         PIN/TAN erweitert werden. Clients können diesem Segment somit
         nicht entnehmen, ob das PIN/TAN-Verfahren unterstützt wird oder
         nicht. Dies muss am Vorkommen des HIPINS-Segments festge-
         macht werden. Ist ein solches Segment vorhanden, wird das
         PIN/TAN- Verfahren unterstützt, andernfalls nicht.
```

## [Seite 75](FinTS_3.0_Security_PINTAN.pdf#page=75)

```text
Financial Transaction Services (FinTS)                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                     3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                                Stand:             Seite:
Abschnitt:    Erweiterung der Bank- und Userparameterdaten (BPD /           10.07.2020            75
UPD)
         Realisierung Bank:  verpflichtend, falls  Geschäftsvorfälle               mit    PIN/TAN-
                             Absicherung angeboten werden
         Realisierung Kunde: optional
```

### ◆ Format

```text
Name:                    PIN/TAN-spezifische Informationen
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIPINS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
Format:                  Geschäftsvorfall mit Parametern
```

### ◆ Erläuterungen

```text
Name:                    Parameter PIN/TAN-spezifische Informationen
Typ:                     Datenelementgruppe
Status:                  M
```

## [Seite 76](FinTS_3.0_Security_PINTAN.pdf#page=76)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
             B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Verfahrensbeschreibung
            76         10.07.2020   Abschnitt: Erweiterung der Bank- und Userparameterdaten (BPD / UPD)
```

```text
Nr. Name                         Typ For- Län- Sta- An- Restriktionen
                                     mat ge    tus zahl
 • Minimale
    1        PIN-Länge           DE num ..2     O    1
 • 1
   Maximale PIN-Länge            DE    num     ..2   O      1
 • 1
   Maximale TAN-Länge            DE    num     ..2   O      1
 • 1
   Text zur Belegung der         DE     an    ..30   O      1
   Benutzerkennung
 • 1
   Text zur Belegung der         DE     an    ..30   O      1
   Kunden-ID
 • 1
   Geschäftsvorfallspezifi-     DEG                  O     999
   sche PIN/TAN-
   Informationen
```

```text
Beispiel
  HIPINS:4:1:5+1+1+0+5:6:6:Kunden-Nr aus dem TAN-B
  rief::HKCCS:J:HKKAN:N:HKSAL:J:HKPAE:J:HKTLA:J:HK
  TLF:J'
```

### B.8.2 Spezielle Festlegungen für die Dialoginitialisierung beim Zwei-Schritt-

Verfahren

Im Rahmen der Dialoginitialisierung werden folgende Informationen ausgetauscht:

Zugelassene Ein- und Zwei-Schritt-Verfahren für den Benutzer

In der Dialoginitialisierungsantwort wird dem Kunden im Rahmen der Rückmeldungen zu Segmenten (HIRMS) über den Rückmeldungscode 3920 und entsprechende Rückmeldungsparameter mitgeteilt, welche konkreten Zwei-Schritt-Verfahren für ihn zugelassen sind. Dabei wird pro Rückmeldeparameter (P1 bis P10) ein Verfahrenskennzeichen (maximal 10 bzw. 9 + ggf. Ein-Schritt-Verfahren) übermittelt. Die Kodierung erfolgt analog der Belegung des DE „Sicherheitsfunktion, kodiert“ im Parametersegment HITANS, also im Wertebereich „900“ bis „997“ bzw. „999“ für Ein-Schritt-Verfahren.

## [Seite 77](FinTS_3.0_Security_PINTAN.pdf#page=77)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                            Stand:             Seite:
Abschnitt:    Besondere Belegungsrichtlinien                            10.07.2020            77
```

```text
⮹        Das Kreditinstitut muss organisatorisch sicherstellen, dass der Kun-
         de über eine geeignete Version eines Kundenproduktes verfügt, das
         die Rückmeldeparameter entsprechend interpretieren kann. In je-
         dem Falle sollte der Kunde durch einen verständlichen Rückmelde-
         text darauf hingewiesen werden, dass er ggf. ein aktualisiertes Kun-
         denprodukt benötigt.
```

Sollte der Kunde vertraglich an die Nutzung des Zwei-Schritt-Verfahrens gebunden sein und verwendet er ein Kundenprodukt, welches das Zwei-Schritt-Verfahren nicht unterstützt, so ist der Dialog zu beenden. Über den Rückmeldungscode 9955 „Ein-Schritt-TAN-Verfahren nicht zugelassen“ und einen geeigneten Rückmeldungstext muss der Kunde eindeutig über die Ursache dieser Dialogbeendigung informiert werden. Der Rückmeldungstext muss auch berücksichtigen, dass die Anfrage des Kundenproduktes mit DE „Sicherheitsfunktion, kodiert“ = „999“ in diesem Fall nur erfolgt, um die unterstützten konkreten Zwei-Schritt-Verfahren für den Benutzer zu ermitteln. Diese müssen über den Rückmeldungscode 3920 „Zugelassene Ein- und Zwei-Schritt-Verfahren für den Benutzer“ (oder den entsprechenden Rückmeldungscode 3920 in Kombination mit Code 9800 im Fehlerfall) mitgeteilt werden.

```text
🖳        Sollte das Kundenprodukt Zwei-Schritt-Verfahren unterstützen und
         noch keine Verfahrensparameter mit Angabe der für den aktuellen
         Benutzer unterstützten Verfahren verfügen, so muss es einen Dia-
         log eröffnen, um über die Rückmeldeparameter in Kenntnis der er-
         laubten Verfahren zu gelangen. Hierbei ist für das DE „Sicherheits-
         funktion, kodiert“ der Wert „999“ für Ein-Schritt-Verfahren zu ver-
         wenden.
```

Gewähltes Zwei-Schritt-Verfahren des Kunden

Ein Kunde kann aus den für Ihn zugelassenen konkreten Zwei-Schritt-Verfahren eines für den aktiven Dialog auswählen. Das entsprechende Verfahrenskennzeichen wird in das DE „Sicherheitsfunktion, kodiert“ im Signaturkopf der Dialoginitialisierungsnachricht eingestellt. Die Kodierung erfolgt analog der Belegung des DE „Sicherheitsfunktion, kodiert“ im Parametersegment HITANS, also im Wertebereich „900“ bis „997“. Das gewählte konkrete Zwei-Schritt-Verfahren muss für den Benutzer erlaubt sein (BPD, Rückmeldung 3920 bei Dialoginitialisierung). Auch wenn im Dialog keine TAN-pflichtigen Geschäftsvorfälle eingereicht werden, muss ein Verfahren ausgewählt werden.

### B.9 Besondere Belegungsrichtlinien

Datenelemente mit Status „O“, sollten grundsätzlich leer gelassen werden.

Für einige Datenelemente gelten bei PIN/TAN besondere Belegungsrichtlinien, die von den allgemeinen in [HBCI] aufgeführten Richtlinien abweichen. Diese sind nachfolgend aufgeführt.

## [Seite 78](FinTS_3.0_Security_PINTAN.pdf#page=78)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     Verfahrensbeschreibung
           78         10.07.2020   Abschnitt: Besondere Belegungsrichtlinien
```

### B.9.1 DEG „Sicherheitsprofil“

Sicherheitsverfahren, Code

„PIN“ : bei allen Nachrichten

```text
Version des Sicherheitsverfahrens
      „1“ : bei allen Nachrichten, wenn Dialog im Einschritt-Verfahren
       „2“   : bei allen Nachrichten, wenn Dialog im Zwei-Schritt-Verfahren
```

### B.9.2 DEG „Schlüsselname“

Schlüsselnummer

FinTS-Füllwert, z. B. „0“

Schlüsselversion

FinTS-Füllwert, z. B. „0“

### B.9.3 DEG „Sicherheitsidentifikation, Details“

CID

Dieses Feld darf nicht belegt werden.

Identifizierung der Partei

Dieses Feld muss eine gültige, zuvor vom Banksystem angeforderte Kundensystem-ID enthalten (analog zu RAH-/RDH-Verfahren). Dies gilt auch für Zweit- und Drittsignaturen.

### B.9.4 Segment „Signaturkopf“

Sicherheitsfunktion, kodiert

Beim Ein-Schritt-Verfahren ist der Wert „999“ einzustellen, beim Zwei-Schritt-Verfahren der entsprechende in der BPD mitgeteilte Wert für das konkrete Verfahren „900“ bis „997“ (vgl. Kapitel B.8.2).

Zertifikat

Dieses Feld darf nicht belegt werden.

### B.9.5 DEG „Hashalgorithmus“

Wert des Hashalgorithmusparameters

Dieses Feld darf nicht belegt werden.

### B.9.6 DEG „Signaturalgorithmus“

Signaturalgorithmus, kodiert

FinTS-Füllwert, z. B. „10“

Operationsmodus, kodiert

FinTS-Füllwert, z. B. „16“

## [Seite 79](FinTS_3.0_Security_PINTAN.pdf#page=79)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020            B
Kapitel:      Verfahrensbeschreibung                           Stand:             Seite:
Abschnitt:    Besondere Belegungsrichtlinien                           10.07.2020            79
```

### B.9.7 Segment „Signaturabschluss“

Es ist der Signaturabschluss gemäß [HBCI] ab Segmentversion 2 zu verwenden.

Validierungsresultat

Dieses Feld darf nicht belegt werden.

Benutzerdefinierte Signatur

Hier werden bei Verwendung des PIN/TAN-Verfahrens PIN und TAN eingestellt. Bei Verwendung des Zwei-Schritt-Verfahrens mit Prozessvariante 2 darf eine TAN ausschließlich über den Geschäftsvorfall HKTAN eingereicht werden, wobei pro HKTAN nur die Verarbeitung einer einzelnen TAN zulässig ist. Ansonsten darf die DE „TAN“ im Signaturabschluss nicht belegt werden; ihr Inhalt wird in diesem Fall ignoriert und die TAN vom Institut entwertet. Gleiches gilt bei der nicht zulässigen Übermittlung von mehreren TANs mit HKTAN. Bei der Verwendung im Rahmen des Sicherheitsverfahrens HBCI darf die DEG nicht belegt werden. Ihr Inhalt wird in diesem Fall ignoriert.

### B.9.8 Segment „Verschlüsselungskopf“

Sicherheitsfunktion, kodiert

Es wird der Wert „998“ (Klartext) verwendet.

Zertifikat

Dieses Feld darf nicht belegt werden.

### B.9.9 DEG „Verschlüsselungsalgorithmus“

Wert des Algorithmusparameters, Schlüssel

FinTS-Füllwert, z.B. X’00 00 00 00 00 00 00 00’

Bezeichner für Algorithmusparameter, Schlüssel

FinTS-Füllwert, z.B. „5“

Wert des Algorithmusparameters, IV

Belegung nicht zulässig.

### B.9.10 Segment „Verschlüsselte Daten“

Daten, verschlüsselt

Enthält die unverschlüsselten Daten (die Verschlüsselung erfolgt via Transportverschlüsselung des verwendeten Transportprotokolls HTTPS).

### B.9.11 Parametersegmente zu Geschäftsvorfällen

Sicherheitsklasse

Sicherheitsklassen werden nur in Verbindung mit dem Sicherheitsverfahren HBCI benutzt. Unterstützt ein Kreditinstitut ausschließlich das PIN/TAN-Verfahren, so ist in das DE ‚Sicherheitsklasse’ des jeweiligen Geschäftsvorfallparametersegmentes als Füllwert ‚0’ einzustellen. Die Sicherheitsklasse hat bei PIN/TAN für die Verarbeitung keine Bedeutung und darf vom Kundenprodukt für PIN/TAN nicht ausgewertet werden.

## [Seite 80](FinTS_3.0_Security_PINTAN.pdf#page=80)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           80         10.07.2020   Abschnitt: Besondere Belegungsrichtlinien
```

Stattdessen sind die Informationen aus HIPINS für die Festlegung benötigter Sicherheitsmerkmale zu verwenden.

### C. PIN/TAN-MANAGEMENT

Alle Geschäftsvorfälle zum PIN/TAN-Management werden innerhalb eines personalisierten Dialoges gesendet, also nach Eingabe der PIN. Falls zusätzlich eine TAN erforderlich ist, ist dies in der Beschreibung des Geschäftsvorfalls vermerkt. PIN und TAN werden in die entsprechenden Felder des Signaturabschlusses eingestellt (vgl.

Kapitel B.9.7) und sind in der Regel im Geschäftsvorfall selbst nicht vorhanden (Ausnahmen sind z. B. die PIN-Änderung oder die TAN-Generator-Synchronisierung).

```text
🖳         Die Geschäftsvorfälle zum PIN/TAN-Management sollten vom
          Kundenprodukt immer in einem geschlossenen Kontext, d. h. in
          separaten Nachrichten in einem separaten Dialog geschickt wer-
```

```text
⮹         den, da ansonsten eine gezielte Verarbeitung nicht gewährleistet
          werden kann und somit ein exaktes Wissen, ab wann z.B. eine
          PIN-Änderung gültig ist, nicht besteht.
          Desweiteren ist vom Kundenprodukt sicherzustellen, dass eine
          Nachricht entweder nur einen einzelnen Geschäftsvorfall enthält,
          für den eine TAN erforderlich ist, oder nur solche Geschäftsvorfäl-
          le, für die keine TAN erforderlich ist. Andernfalls ist die eindeutige
          Zuordnung der übergebenen TAN zu den Geschäftsvorfällen nicht
          sichergestellt.
```

Eine Mischung von Geschäftsvorfällen, die eine TAN erfordern, mit solchen, die keine erfordern, ist generell nicht zulässig.

Grundsätzlich werden alle vom Kunden übermittelten TANs, wenn möglich, aus Sicherheitsgründen entwertet („verbrannt“).

```text
⮹        Damit der Kunde Informationen darüber erhält, dass eine von ihm
         verwendete TAN aufgrund des Abbruchs der Verarbeitung eines
         Geschäftsvorfalles nicht verbraucht wurde, ist vom Kreditinstitut ei-
         ne entsprechende Rückmeldung zu diesem Geschäftsvorfall zu er-
         zeugen. Ist diese Rückmeldung eingestellt worden, kann vom Kun-
         den die gleiche TAN noch einmal verwendet werden.
```

```text
🖳       Wird vom Kreditinstitut nicht gemeldet, dass die übermittelte TAN
        weiterhin gültig ist, muss die Kundenseite davon ausgehen, dass
        die TAN verbraucht wurde. Dies gilt auch dann, wenn der zugehöri-
        ge Geschäftsvorfall aufgrund von Fehlern nicht ausgeführt wurde.
```

Beim Einsatz des Zwei-Schritt-Verfahrens erfolgt die Verarbeitung wie in den Festlegungen in Kapitel B.2 beschrieben.

## [Seite 81](FinTS_3.0_Security_PINTAN.pdf#page=81)

```text
Financial Transaction Services (FinTS)                        Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN               3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                              Stand:             Seite:
Abschnitt:    Verwalten der Online-Banking-PIN                        10.07.2020            81
```

Wird also für die Ausführung eines PIN/TAN-Management-Geschäftsvorfalls eine TAN benötigt, so wird diese analog Prozessvariante 1 oder 2 ermittelt.

PIN/TAN-Management-Geschäftsvorfälle zur Verwaltung von TAN-Listen wurden aus der vorliegenden Spezifikation entfernt und können bei Bedarf in einem älteren Release im Archiv unter https://www.fints.org gefunden werden.

### C.1 Verwalten der Online-Banking-PIN

### C.1.1 PIN-Änderung

Dieser Geschäftsvorfall bewirkt die Änderung der PIN. Zur Änderung der PIN ist im Signaturabschluss die alte PIN; der Geschäftsvorfall selbst enthält die neue PIN.

Folgende Ereignisse können Auslöser zur Änderung der PIN sein:

• Erstzugang zum Online Banking – hier ist die vom Institut vergebene PIN durch eine persönliche PIN zu ersetzen.

Dazu wird in der Dialoginitialisierung vom Kreditinstitut der Code 3916 („PIN muss wegen erstmaliger Anmeldung zwangsweise geändert werden“) zurück gemeldet. Der Kunde muss in der folgenden Nachricht zwingend eine PIN-Änderungsnachricht senden.

• Auf Wunsch des Kunden

• Zwangsänderung bei Verdacht auf Kompromittierung Die Abläufe zur Durchführung einer PIN-Änderung im Kontext der starken Kundenauthentifizierung befinden sich in den Abschnitten B.4.3.1.1(Erstzugang) und B.4.3.1.2 (Zwangsänderung).

Hinweis: mit Einführung der starken Kundenauthentifizierung muss eine PIN-Änderung obligatorisch mit einer TAN authentifiziert werden. Hierzu muss der Geschäftsvorfall „PIN-Änderung“ im Parametersegment HIPINS als TAN-pflichtig deklariert sein.

## [Seite 82](FinTS_3.0_Security_PINTAN.pdf#page=82)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           82         10.07.2020   Abschnitt: Verwalten der Online-Banking-PIN
```

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                   PIN ändern
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HKPAE
Bezugssegment:          -
Segmentversion:         1
Sender:                 Kunde
```

```text
Nr. Name                         Ver- Typ For- Län- Sta- An- Restriktionen
                                 sion     mat ge    tus zahl
 1 Segmentkopf                     1 DEG             M    1
 2 PIN                             1  DE   an ..99   O    1
```

### ◆ Belegungsrichtlinien

PIN

Es ist die neue PIN anzugeben.

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 PIN geändert
9942 neue PIN ungültig
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                   PIN ändern Parameter
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HIPAES
Bezugssegment:          HKVVB
Segmentversion:         1
Sender:                 Kreditinstitut
```

## [Seite 83](FinTS_3.0_Security_PINTAN.pdf#page=83)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                               Stand:             Seite:
Abschnitt:    Sperren der Online-Banking-PIN                           10.07.2020            83
```

```text
Nr. Name                      Ver- Typ For- Län- Sta- An- Restriktionen
                              sion     mat ge    tus zahl
 1   Segmentkopf                1 DEG             M    1
 2   Maximale Anzahl Aufträge 1    DE num ..3     M    1
 3   Anzahl Signaturen minde-   1  DE num    1    M    1 0, 1, 2, 3
     stens
 4   Sicherheitsklasse          1  DE code 1      M    1 0, 1, 2, 3, 4
```

### C.2 Sperren der Online-Banking-PIN

Es ist zu unterscheiden zwischen Sperren, die vom Kreditinstitut automatisch durch eine mehrfach falsche Benutzereingabe veranlasst werden, und Sperren, die bewusst vom Benutzer initiiert werden.

### C.2.1 Sperre bei mehrmaliger Falscheingabe

```text
   Bei jedem Erhalt einer falsch signierten Nachricht für einen noch nicht gesperrten
   Benutzer (z. B. falsche PIN oder ungültige TAN) wird der jeweilige Fehlbedienungs-
   zähler (PIN oder TAN) erhöht. Nach Überschreiten des vom Kreditinstitut vorgege-
   benen Wertes wird eine Sperre vorgenommen. Eine erfolgte Sperre wird dem Be-
   nutzer mittels eines Rückmeldungscodes (9931: Sperre durchgeführt) mitgeteilt.
   Sofern das Kreditinstitut dies zulässt, ist eine Entsperrung mit Hilfe des Geschäfts-
   vorfalls „PIN-Sperre aufheben“ (Kap. C.2.3) möglich. Andernfalls kann die Sperre
   nur vom Kreditinstitut aufgehoben werden.
   Der Umfang der Sperre ist institutsabhängig und kann dem Kunden im Rahmen der
   Rückmeldung detaillierter mitgeteilt werden.
Ausgewählte Beispiele für Rückmeldungscodes
   Code Beispiel für Rückmeldungstext
   9931 PIN gesperrt
   9931 Online-Zugang gesperrt
   9931 SB-Zugang gesperrt
   9931 Konto gesperrt
```

## [Seite 84](FinTS_3.0_Security_PINTAN.pdf#page=84)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           84         10.07.2020   Abschnitt: Sperren der Online-Banking-PIN
```

### C.2.2 PIN-Sperre

Dieser Geschäftsvorfall bewirkt eine Sperre durch den Kunden. Der Umfang der Sperre ist institutsabhängig und kann dem Kunden im Rahmen der Rückmeldung detaillierter mitgeteilt werden.

Das Sperren des Online-Banking-Zugangs durch den Benutzer erfordert analog zu den HBCI-Signaturverfahren DDV und RAH die Eingabe einer gültigen PIN, selbst wenn diese kompromittiert sein sollte.

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                   PIN sperren
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HKPSP
Bezugssegment:          -
Segmentversion:         1
Sender:                 Kunde
```

```text
Nr. Name                         Ver- Typ For- Län- Sta- An- Restriktionen
                                 sion     mat ge    tus zahl
 1 Segmentkopf                     1 DEG             M    1
```

### ◆ Belegungsrichtlinien

Der Signaturabschluss muss eine gültige PIN enthalten.

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 PIN-Sperre erfolgreich
0020 Konto-Sperre erfolgreich
0020 Sperre erfolgreich. Zur Entsperrung wenden Sie sich bitte an Ihr Kreditinstitut
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

## [Seite 85](FinTS_3.0_Security_PINTAN.pdf#page=85)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                               Stand:             Seite:
Abschnitt:    Sperren der Online-Banking-PIN                           10.07.2020            85
```

### ◆ Format

```text
Name:                   PIN sperren Parameter
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HIPSPS
Bezugssegment:          HKVVB
Segmentversion:         1
Sender:                 Kreditinstitut
```

```text
Nr. Name                      Ver- Typ For- Län- Sta- An- Restriktionen
                              sion     mat ge    tus zahl
 1   Segmentkopf                1 DEG             M    1
 2   Maximale Anzahl Aufträge 1    DE num ..3     M    1
 3   Anzahl Signaturen minde-   1  DE num    1    M    1 0, 1, 2, 3
     stens
 4   Sicherheitsklasse          1  DE code 1      M    1 0, 1, 2, 3, 4
```

### C.2.3 PIN-Sperre aufheben

Dieses Segment bewirkt das Aufheben einer PIN-Sperre. Wurde eine Online-Sperre auf ein Konto gelegt (i.d.R. durch mehrmalige Eingabe einer falschen PIN), kann das Konto durch die Eingabe der richtigen PIN und einer gültigen TAN wieder entsperrt werden (PIN und TAN befinden sich im Signaturabschluss).

```text
⮹        Da bei gesperrter PIN im Regelfall kein weiterer Dialog möglich ist,
         da bereits die Dialoginitialisierung abgelehnt wird, kann dieser Ge-
         schäftsvorfall nur angeboten werden, wenn das Kreditinstitut nach
         einer PIN-Sperre einen weiteren Dialog mit der gesperrten PIN zu-
         lässt, sofern in diesem nur der Geschäftsvorfall „PIN-Sperre aufhe-
         ben“ gesendet wird.
```

```text
🖳        In der Regel wird kreditinstitutsseitig nur ein einziger Versuch zur
         Aufhebung der PIN-Sperre zugelassen. Schlägt dieser fehl, kann
         nur das Kreditinstitut entsperren.
```

Realisierung Bank: optional Realisierung Kunde: optional

## [Seite 86](FinTS_3.0_Security_PINTAN.pdf#page=86)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           86         10.07.2020   Abschnitt: Sperren der Online-Banking-PIN
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                   PIN-Sperre aufheben
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HKPSA
Bezugssegment:          -
Segmentversion:         1
Sender:                 Kunde
```

```text
Nr. Name                         Ver- Typ For- Län- Sta- An- Restriktionen
                                 sion     mat ge    tus zahl
 1 Segmentkopf                     1 DEG             M    1
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 PIN-Sperre aufgehoben
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                   PIN-Sperre aufheben Parameter
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HIPSAS
Bezugssegment:          HKVVB
Segmentversion:         1
Sender:                 Kreditinstitut
```

```text
Nr. Name                      Ver- Typ For- Län- Sta- An- Restriktionen
                              sion     mat ge    tus zahl
 1   Segmentkopf                1 DEG             M    1
 2   Maximale Anzahl Aufträge 1    DE num ..3     M    1
 3   Anzahl Signaturen minde-   1  DE num    1    M    1 0, 1, 2, 3
     stens
 4   Sicherheitsklasse          1  DE code 1      M    1 0, 1, 2, 3, 4
```

## [Seite 87](FinTS_3.0_Security_PINTAN.pdf#page=87)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            87
```

### C.3 Management chipTAN, mobileTAN und bilaterale Verfahren

### C.3.1 Anzeige der verfügbaren TAN-Medien

```text
Mit Hilfe dieses Geschäftsvorfalls wird dem Kunden eine Übersicht über seine ver-
fügbaren TAN-Medien (TAN-Generator) gegeben.
Der Kunde muss auch im Hinblick auf das TAN-Zwei-Schritt-Verfahren wissen, wel-
ches Medium er verwenden darf. Hierzu werden ihm seine verfügbaren Medien
(Kartennummern) mit ihrem aktuellen Status angezeigt. Es wird dahingehend unter-
schieden, ob das Medium „Verfügbar“ oder „Aktiv“ ist. Folgekarten werden separat
mit eigenen Kennzeichen versehen, da mit der „Aktivierung“ der Folgekarte die ak-
tuelle Karte für die TAN-Generierung gesperrt wird.
 Status                     Erläuterungen
 Verfügbar             Das Medium kann genutzt werden, muss aber zuvor mit
                       „TAN-Generator an- bzw. ummelden (HKTAU)“ aktiv ge-
                       meldet werden.
 Aktiv                 Die Bank zeigt an, dass es eine TAN-Verifikation gegen
                       dieses Medium vornimmt.
 Verfügbare Folgekarte Das Medium kann mit dem Geschäftsvorfall „TAN-Medium
                       an- bzw. ummelden (HKTAU)“ aktiv gemeldet werden. Die
                       aktuelle Karte kann dann nicht mehr genutzt werden.
 Aktiv Folgekarte      Mit der ersten Nutzung der Folgekarte wird die zur Zeit ak-
                       tive Karte gesperrt.
```

Anmerkung: Wenn eine Bank mehrere Medien in dem Status „Aktiv“ verwalten kann, dann muss beim Zwei-Schritt-Verfahren dem Institut zuvor mit dem Geschäftsvorfall „TAN-Medium an- bzw. ummelden“ (HKTAU) mitgeteilt werden, welches Medium für die Signatur des Geschäftsvorfalles verwendet werden soll.

### C.3.1.1 Anzeigen der verfügbaren TAN-Medien, Segmentversion #5

Bei Segmentversion #5 wird gegenüber der Vorgängerversion in der Kundennachricht durch das Datenelement „TAN-Medium-Klasse #4“ die Unterstützung von bilateral vereinbarten Verfahren möglich.

Realisierung Bank: optional Realisierung Kunde: optional

## [Seite 88](FinTS_3.0_Security_PINTAN.pdf#page=88)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           88         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                   TAN-Generator/Liste anzeigen Bestand
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HKTAB
Bezugssegment:          -
Segmentversion:         5
Sender:                 Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 TAN-Medium-Art           2  DE code 1      M    1 0, 1, 2
 3 TAN-Medium-              4  DE code 1      M    1 A, L, G, M, S, B
   Klasse
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es wird ein Datensegment zurückgemeldet.

### ◆ Format

```text
Name:                   TAN-Generator/Liste anzeigen Bestand Rückmeldung
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HITAB
Bezugssegment:          HKTAB
Segmentversion:         5
Sender:                 Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf
    1                       1 DEG             M     1
 2 TAN-Einsatzoption
    2                       1  DE code 1      M     1 0, 1, 2
 3 TAN-Medium-Liste
    3                       5 DEG             O   ..99
```

### ◆ Belegungsrichtlinien

TAN-Medium-Liste

Darf nur belegt werden, wenn für den Kunden ein TAN-Medium verfügbar / nutzbar ist.

Beim mobileTAN-Verfahren (TAN-Medium-Klasse=“M“) muss entweder das Datenelement „Mobiltelefonnummer“ oder „Mobiltelefonnummer verschleiert“ angegeben werden.

Bei bilateral vereinbarten Verfahren (TAN-Medium-Klasse=“B“) muss das Datenelement „Sicherheitsfunktion, kodiert“ angegeben werden. Die „Sicherheitsfunktion, kodiert“ beinhaltet den Wert für das bilateral vereinbarte Verfahren in der DEG „Verfahrensparameter Zwei-Schritt-Verfahren“.

## [Seite 89](FinTS_3.0_Security_PINTAN.pdf#page=89)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            89
```

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITABS
Bezugssegment:           HKVVB
Segmentversion:          5
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 Maximale Anzahl          1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen        1     DE    num     1     M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse        1     DE   code     1     M      1   0, 1, 2, 3, 4
```

## [Seite 90](FinTS_3.0_Security_PINTAN.pdf#page=90)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           90         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### C.3.1.2 Übermitteln / Anzeigen von TAN-Generator (HHD)- und Secoder-Informationen

Dieser Geschäftsvorfall dient dazu, Informationen über die Eigenschaften eines TAN-Generators (HHD) oder Secoders vom Kundenprodukt an das Kreditinstitut zu senden. Das Kreditinstitut kann mit diesen Daten zum Einen seine eigene Bestandsverwaltung pflegen, aber auch entsprechende Informationen, die sich aus den übertragenen Daten ergeben, zurück melden.

So kann z. B. ein Kunde die eindeutige Reader-ID seines TAN-Generators ermitteln (per HotKey oder durch die Challenge-Klasse 09 seines HHD – vgl. [HHD]) und diese an das Kreditinstitut übermitteln. Durch Interpretation der Reader-ID kann das Institut z. B. Hersteller, Gerätetyp und Version der Firmware ermitteln und in der Kreditinstitutsantwort an den Kunden übertragen.

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                   HHD/Secoder-Informationen übermitteln
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HKHSI
Bezugssegment:          -
Segmentversion:         1
Sender:                 Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 TAN-Medium-              2  DE code 1      M    1 G, S
   Klasse
 3 Reader-ID                1    DE     id     #     C      1   M: bei DE „TAN-Medium-
                                                                Klasse“ = „G“ und DE
                                                                „Reader-ID erforderlich“ =
                                                                „J“
                                                                O: bei DE „TAN-Medium-
                                                                Klasse“ = „G“ und DE
                                                                „Reader-ID erforderlich“ =
                                                                „N“
                                                                N: sonst
 4 Verfahrensbestäti-       1    DE     jn     #     C      1   M: bei DE „Verfahrensbe-
   gung                                                         stätigung erforderlich“ = „J“
                                                                (BPD)
                                                                O: sonst
```

## [Seite 91](FinTS_3.0_Security_PINTAN.pdf#page=91)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            91
```

### ◆ Belegungsrichtlinien

TAN-Medium-Klasse

Als TAN-Medium-Klasse kann entweder „G“ für TAN-Generator bzw. HHD oder „S“ für Secoder angegeben werden.

Reader-ID

Bei der TAN-Medium-Klasse „G“ für HHD kann die Reader-ID belegt werden, wenn diese institutsseitig nicht bekannt ist und abgeglichen bzw. erfasst werden soll. Durch den BPD-Parameter „Reader-ID erforderlich“ kann gesteuert werden, ob die Angabe der Reader-ID zwingend für die Ausführung des Geschäftsvorfalls erforderlich ist.

Bei der TAN-Medium-Klasse „S“ für Secoder darf die Reader-ID nicht übertragen werden, da diese als Teil des Sicherheitskonzeptes im Rahmen der „Visualisation Authentication“ des Secoders als gemeinsames Geheimnis zwischen Secoder und Institutsseite verwendet wird.

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es wird ein Datensegment zurückgemeldet.

### ◆ Format

```text
Name:                    HHD/Secoder Informationen rückmelden
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIHSI
Bezugssegment:           HKHSI
Segmentversion:          1
Sender:                  Kreditinstitut
```

```text
Nr. Name             Ver- Typ For- Län- Sta- An- Restriktionen
                     sion     mat ge    tus zahl
 1 Segmentkopf
    1                  1 DEG             M    1
 2 Reader-ID           1  DE   id   #    C    1 O: bei DE „TAN-Medium-
                                                 Klasse“ = „G“
                                                 N: sonst
 3 Gerätehersteller
    2                  1  DE   an ..64   O    1
 4 Geräteklasse        1  DE   an ..64   O    1
 5 Gerätebezeichnung
    3                  1  DE   an ..64   O    1
 6 Geräteversion       1  DE   an ..64   O    1
```

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
```

## [Seite 92](FinTS_3.0_Security_PINTAN.pdf#page=92)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           92         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                   HHD/Secoder Informationen Parameter
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HIHSIS
Bezugssegment:          HKVVB
Segmentversion:         1
Sender:                 Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 Maximale Anzahl          1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen        1    DE    num     1     M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse        1    DE code       1     M      1   0, 1, 2, 3, 4
 5 Parameter                1   DEG                  M      1
   HHD/Secoder In-
   formationen
```

## [Seite 93](FinTS_3.0_Security_PINTAN.pdf#page=93)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            93
```

### C.3.2 TAN-Medium an- bzw. ummelden in Segmentversion #3

Mit Hilfe dieses Geschäftsvorfalls kann der Kunde seinem Institut mitteilen, welches Medium (Chipkarte, TAN-Generator oder bilateral vereinbart) er für die Autorisierung der Aufträge per TAN verwenden wird.

Welches Medium gerade aktiv ist, kann mit Hilfe des Geschäftsvorfalls „TAN-Medium anzeigen Bestand (HKTAB)“ bzw. für Detailinformationen zur Karte auch „Kartenanzeige anfordern (HKAZK)“ durch den Kunden erfragt werden.

Der Kunde entscheidet selbst, welches seiner verfügbaren TAN-Medien er verwenden möchte.

chipTAN-Verfahren:

Steht beim chipTAN-Verfahren ein Kartenwechsel an, so kann der Kunde mit diesem Geschäftsvorfall seine Karte bzw. Folgekarte aktivieren. Kann der Kunde mehrere Karten verwenden, dann kann mit diesem GV die Ummeldung auf eine andere Karte erfolgen. Das Kreditinstitut entscheidet selbst, ob dieser GV TAN-pflichtig ist oder nicht.

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Medium an- bzw. ummelden
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAU
Bezugssegment:           -
Segmentversion:          3
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 TAN-Medium-              4  DE code 1      M    1 A, L, G, M, S, B
   Klasse
 3 Kartennummer             1     DE     id     #     C      1   M: DE „TAN-Medium-
                                                                 Klasse“=“G“
                                                                 N: sonst
 4 Kartenfolgenummer        1     DE     id     #     C      1   M: DE „TAN-Medium-
                                                                 Klasse“=“G“ und DE „Ein-
                                                                 gabe Kartenfolgenummer
                                                                 J/N“ (BPD)=“J“
                                                                 N: sonst
 5 Kartenart                1     DE    num    ..2    C      1   O: DE „TAN-Medium-
                                                                 Klasse“=“G“ und DE „Ein-
                                                                 gabe Kartenart zulässig“
                                                                 (BPD) = „J“
                                                                 N: sonst
 6 Kontoverbindung          1     DE     kti    #     C      1   M: DE „TAN-Medium-
   international Auf-                                            Klasse“=“G“ und DE „Kon-
   traggeber                                                     toverbindung erforderlich“
                                                                 (BPD)=“J“
```

## [Seite 94](FinTS_3.0_Security_PINTAN.pdf#page=94)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
           B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           94         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

```text
                                                                O: sonst
7 gültig ab                 1    DE     dat    #     C      1   O: DE „TAN-Medium-
                                                                Klasse“=“G“
                                                                N: sonst
8 gültig bis                1    DE     dat    #     C      1   O: DE „TAN-Medium-
                                                                Klasse“=“G“
                                                                N: sonst
9 ICCSN                     1    DE    num    ..19   C      1   O: DE „TAN-Medium-
                                                                Klasse“=“G“
                                                                N: sonst
10 TAN-Listennummer         1    DE     an    ..20   C      1   M: DE „TAN-Medium-
                                                                Klasse“=“L“ und DE „Ein-
                                                                gabe TAN-Listennummer
                                                                J/N“ (BPD)=“J“
                                                                O: DE „TAN-Medium-
                                                                Klasse“=“L“ und DE „Ein-
                                                                gabe TAN-Listennummer
                                                                J/N“ (BPD)=“N“
                                                                N: sonst
11 ATC                      1    DE    num    ..5    C      1   M: DE „TAN-Medium-
                                                                Klasse“=“G“ und DE „Ein-
                                                                gabe von ATC und TAN er-
                                                                forderlich“ (BPD)=“J“
                                                                N: sonst
12 TAN                      1    DE     an    ..99   C      1   M: DE „TAN-Medium-
                                                                Klasse“=“G“ und DE „Ein-
                                                                gabe von ATC und TAN er-
                                                                forderlich“ (BPD)=“J“
                                                                N: sonst
```

## [Seite 95](FinTS_3.0_Security_PINTAN.pdf#page=95)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            95
```

### ◆ Belegungsrichtlinien

TAN-Listennummer

Wird keine TAN-Listennummer angegeben, so wird die aktuelle / freigeschaltete Liste verwendet.

Gültig ab, Gültig bis

Die übliche Angabe im Format JJMM muss in diesem Fall auf ein existierendes Datumsformat umgesetzt werden (z. B. Gültig bis „9912“ wird umgesetzt in „19991231“).

Kartenart

Die Eingabe der Kartenart wird über den BPD-Parameter „Eingabe Kartenart zulässig“ gesteuert. Ist dieser Parameter auf „J“ gesetzt, enthält das BPD-Segment HITAUS auch die zulässigen Kartenarten.

### b) Kreditinstitutsrückmeldung

### ◆ Format

```text
   Allgemeine Kreditinstitutsnachricht ohne Datensegmente
Ausgewählte Beispiele für Rückmeldungscodes
    Code Beispiel für Rückmeldungstext
    0020 An- bzw. Ummeldung erfolgreich
    9935 An- bzw. Ummeldung fehlgeschlagen
    9935 Kartennummer unbekannt
    9935 Karte als TAN-Generator nicht zugelassen – bitte wenden Sie sich an Ihr Institut
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    TAN-Medium an- bzw. ummelden Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAUS
Bezugssegment:           HKVVB
Segmentversion:          2
Sender:                  Kreditinstitut
 Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
  1 Segmentkopf              1 DEG             M    1
  2 Maximale Anzahl          1  DE num ..3     M    1
    Aufträge
  3 Anzahl Signaturen        1     DE    num     1     M      1   0, 1, 2, 3
    mindestens
  4 Sicherheitsklasse        1     DE code       1     M      1   0, 1, 2, 3, 4
  5 Parameter TAN-           3    DEG                  M      1
    Generator An- bzw.
    Ummelden
```

## [Seite 96](FinTS_3.0_Security_PINTAN.pdf#page=96)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
            B   3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           96         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### C.3.3 TAN-Generator Synchronisierung

Mit Hilfe dieses Geschäftsvorfalls ist eine explizite Synchronisierung eines TAN-Generators nach dem chipTAN-Verfahren möglich. Als „TAN-Generator“ wird die entsprechende TAN-Applikation (Debit oder Credit) auf der SECCOS-Chipkarte bezeichnet. Im Regelfall erfolgt die Synchronisierung implizit, d. h. das Kreditinstitutssystem führt aufgrund eines Vergleichs des in der TAN übermittelten Zählers (ATC) und des im Institut geführten Zählers eine automatische Synchronisierung durch.

Falls aufgrund eines zu starken Divergierens dieser beiden Zähler eine implizite Synchronisierung nicht mehr möglich ist, muss der Kunde durch diesen Geschäftsvorfall eine explizite Synchronisierung veranlassen.

Um die Synchronisierung durchführen zu können, muss der Kunde den aktuellen ATC im chipTAN-Lesegerät zur Anzeige bringen und zusammen mit der zugehörigen TAN an das Kreditinstitut übermitteln. Diese TAN wird zusammen mit der PIN im Sicherheitskopf übertragen.

```text
🖳        Da bei der vierten Falscheingabe der TAN-Generator kreditinsti-
         tutsseitig gesperrt wird, sollte das Kundenprodukt den Kunden spä-
         testens nach der dritten Ablehnung einer TAN zu einer expliziten
         Synchronisierung auffordern, da in diesem Fall zu vermuten ist,
         dass der Fehler nicht auf einer Falscheingabe des Kunden, sondern
         auf einem Synchronisierungsproblem beruht.
```

Realisierung Bank: verpflichtend, wenn das chipTAN-Verfahren unterstützt wird Realisierung Kunde: optional

## [Seite 97](FinTS_3.0_Security_PINTAN.pdf#page=97)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            97
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Generator Synchronisierung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTSY
Bezugssegment:           -
Segmentversion:          1
Sender:                  Kunde
```

```text
Nr. Name               Ver- Typ For- Län- Sta- An- Restriktionen
                      sion      mat ge    tus zahl
 1   Segmentkopf        1 DEG              M    1
 2   ATC                1   DE num ..5     M    1
 3   TAN                1   DE   an ..99   M    1
 4   Kartennummer       1   DE   id   #    C    1 M: DE „Eingabe der Kar-
                                                   tennummer J/N“ (BPD)=“J“
                                                   N: sonst
 5   Kartenfolgenummer 1    DE   id   #    C    1 M: DE „Eingabe der Karten-
                                                   folgenummer J/N“
                                                   (BPD)=“J“
                                                   N: sonst
```

### b) Kreditinstitutsrückmeldung

### ◆ Format

Allgemeine Kreditinstitutsnachricht ohne Datensegmente

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Synchronisierung erfolgreich
3931 TAN-Generator gesperrt, Synchronisierung erforderlich
3933 TAN-Generator gesperrt, Synchronisierung erforderlich Kartennummer ##########
9931 TAN-Generator gesperrt
9931 Online-Zugang gesperrt
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    TAN-Generator Synchronisierung Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITSYS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
```

## [Seite 98](FinTS_3.0_Security_PINTAN.pdf#page=98)

```text
Kapitel:      Version:             Financial Transaction Services (FinTS)
           B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:        Stand:               Kapitel:     PIN/TAN-Management
           98         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Maximale Anzahl           1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1    DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1    DE code       1     M      1   0, 1, 2, 3, 4
5 Parameter TAN-            1   DEG                  M      1
  Generator Syn-
  chronisierung
```

## [Seite 99](FinTS_3.0_Security_PINTAN.pdf#page=99)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020            B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            99
```

### C.3.4 Verwalten von Mobilfunkverbindungen

### C.3.4.1 Mobilfunkverbindung registrieren

### C.3.4.1.1 Mobilfunkverbindung registrieren in Segmentversion #3

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde sein Mobilfunkverbindung registrieren.

```text
🖳       Dieser Geschäftsvorfall kann auch mit der Segmentkennung
        HKMTS verwendet werden. Damit ist es möglich, den Geschäftsvor-
        fall mit unterschiedlicher Belegung des Parameters „Abbuchungs-
```

```text
⮹       konto erforderlich“ in der BPD zur Verfügung zu stellen und damit
        über die UPD eine kundenspezifische Abrechnung der SMS-Kosten
        zu erreichen.
```

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                       Mobilfunkverbindung registrieren
Typ:                        Segment
Segmentart:                 Geschäftsvorfall
Kennung:                    HKMTR
Bezugssegment:              -
Segmentversion:             3
Sender:                     Kunde
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
1 Segmentkopf                1 DEG             M    1
2 TAN-Medium-                4  DE code 1      M    1 M, B
  Klasse
3 Mobiltelefonnum-          1    DE    an    ..35   M       1   M: DE „TAN-Medium-
  mer                                                           Klasse=“M“
                                                                O: sonst
4 Bezeichnung des           1    DE    an    ..32   M       1
  TAN-Mediums
5 SMS-                      1   DEG    kti    #     C       1   M: DE „SMS-
  Abbuchungskonto                                               Abbuchungskonto erforder-
                                                                lich J/N“ (BPD)=“J“
                                                                O: sonst
6 Kontaktaufnahme           1    DE    jn     #     C       1   M: DE „Zustimmung zur
  durch Kreditinstitut                                          Kontaktaufnahme unter-
  erlaubt                                                       stützt“ (BPD)=“J“
                                                                O: sonst
```

## [Seite 100](FinTS_3.0_Security_PINTAN.pdf#page=100)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     PIN/TAN-Management
           100         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### ◆ Belegungsrichtlinien

Mobiltelefonnummer

Es muss die Mobiltelefonnummer verwendet werden, die mit dem Institut für die Nutzung von mobileTAN vereinbart ist. Es sind nur Ziffern inklusive führender Nullen erlaubt und es gilt die nationale Schreibweise für Telefonnummern, z. B. 0170/1234567 oder (0170) 1234567.

```text
🖳        Das Kundensystem sollte den Kunden bei der Eingabe eines
         korrekten Telefonnummern-Formates unterstützen.
```

```text
⮹        Falls der Prozess vorsieht, dass die Registrierung der Mobilte-
         lefonnummer zuvor auf alternativem Weg erfolgen muss, kön-
         nen nur im Vorfeld vereinbarte Rufnummern verwendet wer-
         den. Das Institut muss in diesem Fall die Existenz einer ent-
         sprechenden Vereinbarung prüfen.
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
9939 MobileTAN-Mobilrufnummer nicht zur Registrierung zugelassen
9939 Format der mobileTAN-Mobilrufnummer nicht korrekt
9939 MobileTAN-Mobilrufnummer bereits registriert
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Mobilfunkverbindung registrieren Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIMTRS
Bezugssegment:           HKVVB
Segmentversion:          3
Sender:                  Kreditinstitut
```

## [Seite 101](FinTS_3.0_Security_PINTAN.pdf#page=101)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            101
```

```text
Nr. Name                 Ver- Typ For- Län- Sta- An- Restriktionen
                         sion     mat ge    tus zahl
1 Segmentkopf              1 DEG             M    1
2 Maximale Anzahl          1  DE Num ..3     M    1
  Aufträge
3 Anzahl Signaturen       1     DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse       1     DE code       1     M      1   0, 1, 2, 3, 4
5 Parameter Mobil-        2    DEG                  M      1
  funkverbindung re-
  gistrieren
```

### C.3.4.2 Mobilfunkverbindung freischalten

### C.3.4.2.1 Mobilfunkverbindung freischalten in Segmentversion #3

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde seine zuvor registrierte Mobilfunkverbindung freischalten.

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                     Mobilfunkverbindung freischalten
Typ:                      Segment
Segmentart:               Geschäftsvorfall
Kennung:                  HKMTF
Bezugssegment:            -
Segmentversion:           3
Sender:                   Kunde
```

```text
Nr. Name                 Ver- Typ For- Län- Sta- An- Restriktionen
                         sion     mat ge    tus zahl
1 Segmentkopf              1 DEG             M    1
2 TAN-Medium-              4  DE code 1      M    1 M, B
  Klasse
3 Bezeichnung des         1     DE     an    ..32   M      1
  TAN-Mediums
4 Freischaltcode          2     DE     an    ..64   M      1
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code   Beispiel für Rückmeldungstext
0020   Mobiltelefon für mobileTAN freigeschaltet
9939   mobileTAN-Mobilrufnummer kann nicht freigeschaltet werden
```

## [Seite 102](FinTS_3.0_Security_PINTAN.pdf#page=102)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     PIN/TAN-Management
           102         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

```text
Code   Beispiel für Rückmeldungstext
3939   mobileTAN-Freischaltung erforderlich. SMS-Freischaltcode wurde versendet
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    Mobilfunkverbindung freischalten Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIMTFS
Bezugssegment:           HKVVB
Segmentversion:          3
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Maximale Anzahl           1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1    DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1    DE    code    1     M      1   0, 1, 2, 3, 4
```

### C.3.4.3 Mobilfunkverbindung ändern

### C.3.4.3.1 Mobilfunkverbindung ändern in Segmentversion #3

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde seine Mobilfunkverbindung bzw.

die damit verbundenen Informationen ändern.

```text
🖳        Dieser Geschäftsvorfall kann auch mit der Segmentkennung
         HKMTB verwendet werden. Damit ist es möglich, den Geschäftsvor-
         fall mit unterschiedlicher Belegung des Parameters „Abbuchungs-
```

```text
⮹        konto erforderlich“ in der BPD zur Verfügung zu stellen und damit
         über die UPD eine kundenspezifische Abrechnung der SMS-Kosten
         zu erreichen.
```

Realisierung Bank: optional Realisierung Kunde: optional

## [Seite 103](FinTS_3.0_Security_PINTAN.pdf#page=103)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            103
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                      Mobilfunkverbindung ändern
Typ:                       Segment
Segmentart:                Geschäftsvorfall
Kennung:                   HKMTA
Bezugssegment:             -
Segmentversion:            3
Sender:                    Kunde
```

```text
Nr. Name                    Ver- Typ For- Län- Sta- An- Restriktionen
                            sion     mat ge    tus zahl
 1 Segmentkopf                1 DEG             M    1
 2 TAN-Medium-                4  DE code 1      M    1 M, B
   Klasse
 3 Mobiltelefonnum-          1    DE     an    ..35   M      1   M: DE „TAN-Medium-
   mer                                                           Klasse=“M“
                                                                 O: sonst
 4 Bezeichnung des           1    DE     an    ..32   M      1
   TAN-Mediums alt
 5 Bezeichnung des           1    DE     an    ..32   M      1
   TAN-Mediums neu
 6 SMS-                      1   DEG     kti    #     O      1   M: DE „SMS-
   Abbuchungskonto                                               Abbuchungskonto erforder-
                                                                 lich J/N“ (BPD)=“J“
                                                                 O: sonst
 7 Kontaktaufnahme           1    DE     jn     #     C      1   M: DE „Zustimmung zur
   durch Kreditinstitut                                          Kontaktaufnahme unter-
   erlaubt                                                       stützt“ (BPD)=“J“
                                                                 O: sonst
```

### ◆ Belegungsrichtlinien

Bezeichnung des TAN-Mediums alt

Es muss die vereinbarte Bezeichnung einer bestehenden und frei geschalteten Mobiltelefonnummer verwendet werden.

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
9939 MobileTAN-Mobilrufnummer nicht zur Registrierung zugelassen
9939 Format der mobileTAN-Mobilrufnummer nicht korrekt
9939 MobileTAN-Mobilrufnummer bereits registriert
9939 alte mobileTAN-Mobilfunknummer existiert nicht oder ist nicht freigeschaltet
```

## [Seite 104](FinTS_3.0_Security_PINTAN.pdf#page=104)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     PIN/TAN-Management
           104         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Mobilfunkverbindung registrieren Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIMTAS
Bezugssegment:           HKVVB
Segmentversion:          3
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Maximale Anzahl           1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1    DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1    DE code       1     M      1   0, 1, 2, 3, 4
5 Parameter Mobil-          2   DEG                  M      1
  funkverbindung än-
  dern
```

### C.3.4.4 Deaktivieren / Löschen von TAN-Medien

### C.3.4.4.1 Deaktivieren / Löschen von TAN-Medien, Segmentversion #2

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde ein aktives bzw. verfügbares TAN-Medium deaktivieren oder löschen.

Deaktivieren, bewirkt eine Statusänderung von „aktiv“ nach „verfügbar“ für das gewählte TAN-Medium.

Beim Löschvorgang wird das entsprechende TAN-Medium gänzlich von der Liste der TAN-Medien genommen. Dieser Vorgang kann nicht mehr rückgängig gemacht werden.

Realisierung Bank: optional Realisierung Kunde: optional

## [Seite 105](FinTS_3.0_Security_PINTAN.pdf#page=105)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             B
Kapitel:      PIN/TAN-Management                                       Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            105
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Medium deaktivieren oder löschen
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTML
Bezugssegment:           -
Segmentversion:          2
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 TAN-Medium-              4  DE code 1      M    1 A, L, G, M, S, B
   Klasse
 3 TAN-Listennummer         1     DE     an    ..20   C      1   M: DE „TAN-Medium-
                                                                 Klasse“=“L“
                                                                 N: sonst
 4 Bezeichnung des          1     DE     an    ..32   C      1   M: DE „TAN-Medium-
   TAN-Mediums                                                   Klasse“=“M“ oder „TAN-
                                                                 Medium-Klasse“=“B“
                                                                 N: sonst
 5 Deaktivie-               1     DE   code     1     M      1
   ren/Löschen
```

### ◆ Belegungsrichtlinien

TAN-Medium-Klasse

Es muss die zu deaktivierende / zu löschende TAN-Medium-Klasse angegeben werden. Bei Angabe von TAN-Medium-Klasse“G“ wird die als aktiv definierte Kombination aus TAN-Generator und Karte gelöscht bzw. deaktiviert.

Bei TAN-Medium-Klasse=“L“ oder „M“ / „B“ muss die Angabe der TAN-Listennummer bzw. der Bezeichnung des TAN-Mediums erfolgen.

```text
🖳         Das Kundensystem sollte den Kunden darauf hinweisen,
          wenn er versuchen will, das letzte im Bestand des Kunden-
          systems bekannte TAN-Medium zu deaktivieren oder zu lö-
          schen.
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

## [Seite 106](FinTS_3.0_Security_PINTAN.pdf#page=106)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     PIN/TAN-Management
           106         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
9958 Deaktivieren / Löschen für TAN-Medium nicht möglich
9958 TAN-Medium nicht bekannt
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    TAN-Medium deaktivieren oder löschen Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITMLS
Bezugssegment:           HKVVB
Segmentversion:          2
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Maximale Anzahl           1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1    DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1    DE    code    1     M      1   0, 1, 2, 3, 4
```

## [Seite 107](FinTS_3.0_Security_PINTAN.pdf#page=107)

```text
Financial Transaction Services (FinTS)                        Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN               3.0-FV Rel. 2020             B
Kapitel:      PIN/TAN-Management                              Stand:             Seite:
Abschnitt:    Sonstige                                                10.07.2020            107
```

### C.4 Sonstige

### C.4.1 TAN-Verbrauchsinformationen anzeigen

Dieses Segment bewirkt die Anzeige der verbrauchten TANs des Kunden.

### C.4.1.1 TAN-Verbrauchsinformationen anzeigen, Segmentversion #2

Dieses Segment bewirkt die Anzeige der verbrauchten TANs des Kunden. In Segmentversion #2 wurden in der DEG „TAN-Information“ die Datenelementgruppen „Entgelte-Abbuchungskonto“ und „Transaktionskonto“ ergänzt, um beim z. B. mobileTAN-Verfahren eine PSD-konforme Information für den Kunden zu ermöglichen, auf welche Kontoverbindung die ggf. entstandenen SMS-Entgelte belastet wurden und für welches Konto die Transaktion durchgeführt wurde. Das Transaktionskonto kann insbesondere für eine Aufteilung der entstandenen Entgelte dienen, wenn generell nur ein Entgelte-Abbuchungskonto für alle Konten gemeinsam verwendet wird. Weiterhin wird in Segmentversion #2 die Möglichkeit geboten, durch die Angabe der Elemente „Von Datum“ und „Bis Datum“ in der Kundennachricht TAN-Verbrauchsinformationen ein dadurch definiertes Zeitfenster auszugeben.

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Beschreibung

Das Auftragssegment enthält neben dem Segmentkopf die Angaben „Von Datum“ und „Bis Datum“. Wenn diese beiden Felder in der Kundennachricht mitgeliefert werden, enthält die Kreditinstitutsantwort TAN-Verbrauchsinformationen, die innerhalb dieser Datumsgrenzen liegen.

### ◆ Format

```text
Name:                   TAN-Verbrauchsinformationen anfordern
Typ:                    Segment
Segmentart:             Geschäftsvorfall
Kennung:                HKTAZ
Bezugssegment:          -
Segmentversion:         2
Sender:                 Kunde
```

```text
Nr. Name                 Ver- Typ For- Län- Sta- An- Restriktionen
                         sion     mat ge    tus zahl
 1 Segmentkopf             1 DEG             M    1
 2 Von Datum               1  DE dat    #    O    1
 3 Bis Datum               1  DE dat    #    O    1
```

## [Seite 108](FinTS_3.0_Security_PINTAN.pdf#page=108)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     PIN/TAN-Management
           108         10.07.2020   Abschnitt: Sonstige
```

### b) Kreditinstitutsrückmeldung

### ◆ Beschreibung

Je zurück zu meldender TAN-Liste ist ein Segment in die Antwortnachricht einzustellen.

### ◆ Format

```text
Name:                    TAN-Verbrauchsinformationen rückmelden
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAZ
Bezugssegment:           HKTAZ
Segmentversion:          2
Sender:                  Kreditinstitut
```

```text
Nr. Name             Ver- Typ For- Län- Sta- An- Restriktionen
                     sion     mat ge    tus zahl
1 Segmentkopf
   1                   1 DEG             M    1
2 TAN-Listenstatus
   2                   1  DE code 1      O    1 A, N, S, V
3 TAN-Listennummer
   3                   1  DE   an ..20   O    1
4 Erstellungsdatum
   4                   1  DE dat    #    O    1
5 Anzahl TANs pro
   4                   1  DE num ..4     O    1
  Liste
6 Anzahl verbrauch-    1  DE num ..4     O    1
  ter TANs pro Liste
7 TAN-Information
   5                   2 DEG             O   999
```

### ◆ Belegungsrichtlinien

TAN-Listennummer

Kennung der TAN-Liste, die zurückgemeldet wird.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag ausgeführt
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    TAN-Verbrauchsinformationen Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAZS
Bezugssegment:           HKVVB
Segmentversion:          2
Sender:                  Kreditinstitut
```

## [Seite 109](FinTS_3.0_Security_PINTAN.pdf#page=109)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020             B
Kapitel:      PIN/TAN-Management                                Stand:             Seite:
Abschnitt:    Sonstige                                                  10.07.2020            109
```

```text
Nr. Name                 Ver- Typ For- Län- Sta- An- Restriktionen
                         sion     mat ge    tus zahl
 1 Segmentkopf             1 DEG             M    1
 2 Maximale Anzahl         1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen       1     DE   num    1   M    1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse       1     DE   code   1   M    1   0, 1, 2, 3, 4
```

### C.4.2 TAN prüfen und „verbrennen“

Um eine TAN prüfen und verbrennen zu lassen, wird dem Benutzer beim Ein-Schritt-TAN-Verfahren kein spezieller Geschäftsvorfall bereitgestellt. Vielmehr hat er dort die Möglichkeit, in der Initialisierungsnachricht neben der PIN zusätzlich auch eine TAN mitzuschicken.

Diese wird an die Bankanwendung übermittelt und kann dann von dieser geprüft und entwertet werden. Die Ergebnisse der Prüfung und des Verbrennens werden von der Bankanwendung als zusätzliche Returncodes innerhalb der Initialisierungsantwort zurückgemeldet.

Zwei-Schritt-Verfahren, Prozessvariante 1 Bei Einsatz eines Zwei-Schritt-Verfahrens bei Prozessvariante 1 wird das Prüfen und „Verbrennen“ von TANs nicht unterstützt.

Zwei-Schritt-Verfahren, Prozessvariante 2 Bei Einsatz eines Zwei-Schritt-Verfahrens darf die TAN bei Prozessvariante 2 nicht in die Initialisierungsnachricht eingestellt werden. Die TAN-Eingabe muss über den Geschäftsvorfall „Zwei-Schritt-TAN-Einreichung“ (HKTAN, TAN-Prozess=4) eingeleitet und über HKTAN, TAN-Prozess=2 abgewickelt werden.

```text
🖳        Der Geschäftsvorfall „TAN prüfen und verbrennen“ unterscheidet
         sich von einem Standardablauf dadurch, dass im ersten Schritt au-
         ßer HKTAN kein Geschäftsvorfall übertragen wird.
```

### ◆ Beispiele für mögliche Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0900 TAN gültig
9941 TAN ungültig
3913 TAN wurde verbraucht
```

### C.4.3 PIN prüfen

Um eine PIN prüfen zu lassen, wird dem Benutzer kein spezieller Geschäftsvorfall bereitgestellt. Vielmehr ist diese PIN-Prüfung innerhalb der Dialoginitialisierung implizit von der Bankanwendung durchzuführen. Die PIN wird an die Bankanwendung übermittelt und kann dort geprüft werden. Die Ergebnisse der Prüfung werden von der Bankanwendung als zusätzliche Returncodes innerhalb der Initialisierungsantwort zurückgemeldet.

## [Seite 110](FinTS_3.0_Security_PINTAN.pdf#page=110)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            B    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     PIN/TAN-Management
           110         10.07.2020   Abschnitt: Sonstige
```

### ◆ mögliche Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0901 PIN gültig
9942 PIN ungültig
```

## [Seite 111](FinTS_3.0_Security_PINTAN.pdf#page=111)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                          Stand:             Seite:
Abschnitt:    Sonstige                                                         10.07.2020            111
```

### D. DATA-DICTIONARY

A

Antwort HHD_UC

Enthält im Falle eines bidirektionalen chipTAN-Verfahrens unter Secoder 3 die Antwortdaten des Secoder-Kommandos „SECODER TRANSMIT HHDUC“.

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 1 ATC                    1  DE   an   ..5  M    1
 2 Application Cryp-      1  DE bin ..256 M      1
   togram AC
 3 EF_ID Data              1      DE   bin   ..256   M     1
 4 CVR                     1      DE   bin   ..256   M     1
 5 Versionsinfo der        1      DE   bin   ..256   M     1
   chipTAN-
   Applikation
```

```text
Typ:                    DEG
Format:
Länge:
Version:                1
```

Antwort HHD_UC erforderlich

Nur bei bidirektionalen chipTAN-Verfahren: über diesen BPD-Parameter wird festgelegt, ob die Inhalte der Datenelementgruppe „Antwort HHD_UC“ zwingend an das Kreditinstitut übertragen werden müssen oder ob dies optional ist.

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

Maximale Anzahl Statusabfragen Decoupled

Gibt die maximale Anzahl der Statusabfragen mit TAN-Prozess=S beim Decoupled-Verfahren an. Wird häufiger abgefragt, so kann dies vom Kreditinstitut analog einer TAN-Fehleingabe gewertet werden.

Ist das Feld mit 0 belegt, können unendlich viele Abfragen getätigt werden

## [Seite 112](FinTS_3.0_Security_PINTAN.pdf#page=112)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           112         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DE
Format:                   num
Länge:                    ..3
Version:                  1
```

Anzahl Signaturen mindestens

Mindestanzahl der Signaturen, die für einen Geschäftsvorfall als erforderlich definiert ist.

Vom Kreditinstitut wird immer die Minimalanforderung an einen Geschäftsvorfall mitgeteilt, d. h. '0', wenn der Geschäftsvorfall auch über den anonymen Zugang angeboten wird, ansonsten mindestens '1', da Aufträge von Kunden immer signiert werden müssen.

Die für Kunden jeweils genaue Angabe der Signaturanzahl ergibt sich in den UPD aus dem DE „Anzahl benötigter Signaturen“. Dabei muss die in den UPD angegebene Signaturanzahl größer oder gleich der in den BPD angegebenen Anzahl sein. Für Institute, die keine UPD unterstützen, bedeutet dies, dass der Eintrag '0' in den BPD nur für Nichtkunden gilt und für Kunden als 'mindestens 1' zu interpretieren ist.

Der Wert gilt für alle Signaturverfahren.

```text
Typ:                      DE
Format:                   num
Länge:                    1
Version:                  1
```

Anzahl freie TANs

Anzahl der noch verfügbaren TANs einer TAN-Liste.

```text
Typ:                      DE
Format:                   num
Länge:                    ..3
Version:                  1
```

Anzahl TANs pro Liste

Anzahl der TANs pro TAN-Liste. Sofern dies das Kreditinstitut anbietet, kann der Kunde die Anzahl TANs pro Liste bei der Anforderung einer neuen TAN-Liste wählen.

```text
Typ:                      DE
Format:                   num
Länge:                    ..4
Version:                  1
```

Anzahl unterstützter aktiver TAN-Listen

Dieser Parameter wird z. B. bei Verwendung eines indizierten TAN-Verfahrens eingesetzt. Unterstützt das Institut mehrere aktive TAN-Listen, kann über diesen Parameter angegeben werden, dass die Eingabe der TAN-Listennummer erforderlich ist.

Nicht gesetzt werden muss der Parameter, wenn das Institut mehrere Listen unterstützt, jedoch der Kunde in der Rückantwort HITAN zusätzlich von der

## [Seite 113](FinTS_3.0_Security_PINTAN.pdf#page=113)

```text
Financial Transaction Services (FinTS)                        Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN               3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                 Stand:             Seite:
Abschnitt:    Sonstige                                                10.07.2020            113
```

Bank mitgeteilt bekommt, welche TAN auf welcher Liste zur Freischaltung angegeben werden muss.

```text
Typ:                    DE
Format:                 num
Länge:                  1
Version:                1
```

Anzahl unterstützter aktiver TAN-Medien

Dieser Parameter wird z. B. bei Verwendung des mobileTAN-Verfahrens oder des dynamischen ZKA TAN-Generators eingesetzt. Unterstützt das Institut mehrere aktive TAN-Medien, kann über diesen Parameter angegeben werden, dass die Eingabe der Bezeichnung des entsprechenden TAN-Mediums erforderlich ist. Nicht gesetzt werden muss der Parameter, wenn das Institut mehrere TAN-Medien unterstützt, jedoch der Kunde in der Rückantwort HITAN zusätzlich vom Institut mitgeteilt bekommt, mit welchem TAN-Medium er die jeweilige TAN erzeugen muss.

```text
Typ:                    DE
Format:                 num
Länge:                  1
Version:                1
```

Anzahl verbrauchter TANs pro Liste

Anzahl der verbrauchten TANs pro TAN-Liste.

```text
Typ:                    DE
Format:                 num
Länge:                  ..4
Version:                1
```

Application Cryptogram AC

Nur bei bidirektionalen chipTAN-Verfahren mit Secoder 3: Bestandteil der Antwort auf das Secoder-Kommando „SECODER TRANSMIT HHDUC“.

```text
Typ:                    DE
Format:                 bin
Länge:                  ..256
Version:                1
```

ATC

Der ATC (Application Transaction Counter) ist ein zentraler Bestandteil des DK-TAN-Generators auf Basis der SECCOS-Chipkarte. Der ATC wird auf der Chipkarte bei jedem TAN-Generierungsvorgang erhöht. Kreditinstitutsseitig wird der aktuelle ATC jeweils gespeichert und geht auch in die zentrale TAN-Berechnung mit ein. Sind die ATCs auf Kunden- und Institutsseite nicht mehr deckungsgleich (bzw. überschreitet die Differenz einen maximal zulässigen Wert) müssen Synchronisationsverfahren durchgeführt werden, z. B. eine explizite Synchronisierung über den Geschäftsvorfall „TAN-Generator synchronisieren“ (HKTSY).

## [Seite 114](FinTS_3.0_Security_PINTAN.pdf#page=114)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           114         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DE
Format:                   num
Länge:                    ..5
Version:                  1
```

Auftraggeberkonto erforderlich

Parameter, der angibt, ob eine Zahlungsverkehrskontoverbindung explizit angegeben werden muss, wenn diese im Geschäftsvorfall enthalten ist.

Diese Funktion ermöglicht das Sicherstellen einer gültigen Kontoverbindung z. B. für die Abrechnung von SMS-Kosten bereits vor Erzeugen und Versenden einer (ggf. kostenpflichtigen!) TAN.

Codierung:

0: Auftraggeberkonto darf nicht angegeben werden 2: Auftraggeberkonto muss angegeben werden,

wenn im Geschäftsvorfall enthalten

```text
Typ:                      DE
Format:                   code
Länge:                    1
Version:                  1
```

Auftrags-Hashwert

Er enthält im Falle des Zwei-Schritt-TAN-Verfahrens bei TAN-Prozess=1 den Hashwert über die Daten eines Kundenauftrags (z. B. „HKCCS“). Dieser wird z. B. im Rahmen des Geschäftsvorfalls HKTAN vom Kunden übermittelt und vom Kreditinstitut in der Antwortnachricht HITAN gespiegelt.

Das vom Institut verwendete Auftrags-Hashwertverfahren wird in der BPD übermittelt. In der vorliegenden Version wird RIPEMD-160 verwendet.

In die Berechnung des Auftrags-Hashwerts geht der Bereich vom ersten bit des Segmentkopfes bis zum letzten bit des Trennzeichens ein.

RIPEMD-160 Der Hash-Algorithmus RIPEMD-160 bildet Eingabe-Bitfolgen beliebiger Länge auf einen als Bytefolge dargestellten Hash-Wert von 20 Byte (160 Bit) Länge ab. Teil des Hash-Algorithmus ist das Padding von Eingabe-Bitfolgen auf ein Vielfaches von 64 Byte. Das Padding erfolgt auch dann, wenn die Eingabe-Bitfolge bereits eine Länge hat, die ein Vielfaches von 64 Byte ist.

RIPEMD-160 verarbeitet die Eingabe-Bitfolgen in Blöcken von 64 Byte Länge.

Als Initialisierungsvektor dient die binäre Zeichenfolge X’01 23 45 67 89 AB CD EF FE DC BA 98 76 54 32 10 F0 E1 D2 C3’.

## [Seite 115](FinTS_3.0_Security_PINTAN.pdf#page=115)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                    Stand:             Seite:
Abschnitt:    Sonstige                                                   10.07.2020            115
```

```text
Typ:                    DE
Format:                 bin
Länge:                  ..256
Version:                1
```

```text
Auftrags-Hashwertverfahren
      Information, welches Verfahren für die Hashwertbildung über den Kunden-
      auftrag verwendet werden soll. Es sind nur die in [HBCI] beschriebenen Ver-
      fahren und deren Parametrisierung (Initialisierungsvektor, etc.) zulässig.
        Codierung:
        0:    Auftrags-Hashwert nicht unterstützt
        1:    RIPEMD-160
        2:    SHA-1
```

```text
Typ:                    DE
Format:                 code
Länge:                  1
Version:                1
```

Auftragsreferenz

Enthält im Falle des Zwei-Schritt-TAN-Verfahrens die Referenz auf einen eingereichten Auftrag. Die Auftragsreferenz wird bei der späteren Einreichung der zugehörigen TANs (mittels HKTAN bei TAN-Prozess=2 bzw. 3) zur Referenzierung des Auftrags verwendet.

```text
🖳         Da die Auftragsreferenz immer eindeutig ist, sollten Kun-
          denprodukte diese als zentrale Referenzierung verwenden
          und dem Kunden auch zusammen mit den Auftragsdaten
          präsentieren bzw. für die Problemverfolgung leicht zugäng-
          lich machen.
```

```text
Typ:                    DE
Format:                 an
Länge:                  ..35
Version:                1
```

```text
Auftrag stornieren
      Falls ein Kreditinstitut die Auftragseinreichung mit einer oder mehreren War-
      nungen beantwortet, aber trotzdem in HITAN eine Challenge übermittelt,
      kann das Kundenprodukt unter Verwendung der zugehörigen TAN den Auf-
      trag stornieren. Für die Auftragsstornierung gelten folgende Rahmenbedin-
      gungen:
         1.        Ein Auftragsstorno kann ausschließlich bei Prozessvariante 2 in
                   TAN-Prozess=2 erfolgen.
         2.        Der BPD-Parameter „Auftragsstorno erlaubt“ ist mit „J“ belegt.
```

## [Seite 116](FinTS_3.0_Security_PINTAN.pdf#page=116)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           116         10.07.2020   Abschnitt: Sonstige
```

```text
3.       Die Kreditinstitutsrückmeldung im ersten Schritt (Antwort auf Ein-
         reichung von Auftrag und HITAN mit Belegung gemäß TAN-
         Prozess=4) enthält:
```

```text
•   eine oder mehrere Rückmeldungen mit Bezug zum Auf-
    tragssegment mit mindestens einer Warnung zu diesem
    Auftrag (Rückmeldungscode=3xxx).
```

```text
                •   ein Segment HITAN mit Belegung gemäß TAN-Prozess=4
                    und einer Challenge zum Auftrag.
4.       Bei Mehrfach-TANs kann ein Storno nur in Verbindung mit der
         Auftragseinreichung erfolgen, nicht bei der nachträglichen Über-
         mittlung von zusätzlichen TANs.
```

```text
⮹         Bietet ein Kreditinstitut die Möglichkeit eines Auftragsstorno
          nicht an (BPD-Parameter „Auftragsstorno erlaubt“=N) und
          übermittelt im Zusammenhang mit Warnungen als Antwort
          auf die Auftragseinreichung trotzdem ein Segment HITAN in-
          klusive einer Challenge, so bleibt dem Kunden nur die Mög-
          lichkeit, die Challenge nicht zu beantworten und damit einen
          TAN-Fehlversuch zu erzeugen, wenn er den Auftrag auf-
          grund der Warnung stornieren möchte.
```

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Auftragsstorno erlaubt

Über diesen Parameter wird bestimmt, ob ein Kreditinstitut unter exakt definierten Rahmenbedingungen eine Stornierung von Aufträgen zulässt oder nicht.

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Automatisierte Statusabfragen erlaubt

Hiermit wird festgelegt, ob das Kundenprodukt automatisierten Statusabfragen im Decoupled-Verfahren ermöglicht oder, ob der Kunde die Freigabe des Auftrags auf seinem anderen Gerät manuell im Kundenprodukt bestätigen soll.

## [Seite 117](FinTS_3.0_Security_PINTAN.pdf#page=117)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                  Stand:             Seite:
Abschnitt:    Sonstige                                                 10.07.2020            117
```

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

B

BEN

Optional in der Antwort auf die TAN gesendete Bestätigungsnummer, die der Kunde in diesem Fall mit der auf seiner TAN-Liste abgedruckten BEN vergleichen muss.

```text
Typ:                    DE
Format:                 an
Länge:                  ..99
Version:                1
```

Benutzerdefinierte Signatur

Enthält im Falle des PIN/TAN-Verfahrens die PIN und evtl. eine TAN. Die PIN ist in jeder Nachricht zu senden. Ob eine TAN erforderlich ist, hängt von den im HIPINS-Segment festgelegten Anforderungen der Geschäftsvorfälle ab.

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 6 PIN                    1  DE   an ..99   M    1
 7 TAN                    1  DE   an ..99   O    1
```

```text
Typ:                    DEG
Format:
Länge:
Version:                1
```

Bezeichnung des TAN-Mediums

Symbolischer Name für ein TAN-Medium wie z. B. TAN-Generator oder Mobiltelefon. Diese Bezeichnung kann in Verwaltungs-Geschäftsvorfällen benutzt werden, wenn z. B. die Angabe der echten Handynummer aus Datenschutzgründen nicht möglich ist oder auch um die Benutzerfreundlichkeit zu erhöhen.

```text
Typ:                    DE
Format:                 an
Länge:                  ..32
Version:                1
```

Bezeichnung des TAN-Mediums alt

Symbolischer Name für ein TAN-Medium wie z. B. TAN-Generator oder Mobiltelefon. Diese Bezeichnung kann in Verwaltungs-Geschäftsvorfällen benutzt werden, wenn z. B. die Angabe der echten Handynummer aus Datenschutzgründen nicht möglich ist oder auch um die Benutzerfreundlichkeit zu erhöhen. In der Ausprägung mit Suffix „alt“ wird dieses Element zur Änderung der

## [Seite 118](FinTS_3.0_Security_PINTAN.pdf#page=118)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           118         10.07.2020   Abschnitt: Sonstige
```

Bezeichnung verwendet. Es muss die vereinbarte Bezeichnung einer bestehenden und frei geschalteten Mobiltelefonnummer verwendet werden.

```text
Typ:                      DE
Format:                   an
Länge:                    ..32
Version:                  1
```

Bezeichnung des TAN-Mediums neu

Symbolischer Name für ein TAN-Medium wie z. B. TAN-Generator oder Mobiltelefon. Diese Bezeichnung kann in Verwaltungs-Geschäftsvorfällen benutzt werden, wenn z. B. die Angabe der echten Handynummer aus Datenschutzgründen nicht möglich ist oder auch um die Benutzerfreundlichkeit zu erhöhen. In der Ausprägung mit Suffix „neu“ wird dieses Element zur Änderung der Bezeichnung verwendet.

```text
Typ:                      DE
Format:                   an
Länge:                    ..32
Version:                  1
```

Bezeichnung des TAN-Mediums erforderlich

Abhängig vom Kreditinstitut und der Anzahl unterstützter TAN-Medien ist die Angabe der Bezeichnung des TAN-Mediums erforderlich, damit der Kunde dem Institut mitteilen kann, welches der TAN-Medien er verwenden möchte.

Codierung:

0: Bezeichnung des TAN-Mediums darf nicht angegeben werden 1: Bezeichnung des TAN-Mediums kann angegeben werden 2: Bezeichnung des TAN-Mediums muss angegeben werden

```text
Typ:                      DE
Format:                   code
Länge:                    1
Version:                  1
```

Bezugssegment

Sofern sich ein Kreditinstitutssegment auf ein bestimmtes Kundensegment bezieht (z. B. Antwortrückmeldung auf einen Kundenauftrag) hat das Kreditinstitut die Segmentnummer des Segments der Kundennachricht einzustellen, auf das sich das aktuelle Segment bezieht (s. DE „Segmentnummer“). In Zusammenhang mit den Angaben zur Bezugsnachricht aus dem Nachrichtenkopf ist hierdurch eine eindeutige Referenz auf das Segment einer Kundennachricht möglich.

Falls die Angabe eines Bezugssegments erforderlich ist, ist dieses bei der Formatbeschreibung eines Kreditinstitutssegments angegeben.

```text
Typ:                      DE
Format:                   num
Länge:                    ..3
Version:                  1
```

## [Seite 119](FinTS_3.0_Security_PINTAN.pdf#page=119)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                   Stand:             Seite:
Abschnitt:    Sonstige                                                  10.07.2020            119
```

Bis Datum

Endedatum eines Zeitraums (s. [Formals], Kap. B.6.3 „Abholauftrag“).

Durch die Eingabe von Von- und Bis-Datum kann ein Zeitraum eingegrenzt werden, für den Informationseinträge vom Kreditinstitut rückzumelden sind.

```text
Typ:                    DE
Format:                 dat
Länge:                  #
Version:                1
```

C

Challenge #1

Dieses Datenelement enthält im Falle des Zwei-Schritt-TAN-Verfahrens die Challenge zu einem eingereichten Auftrag. Aus der Challenge wird vom Kunden die eigentliche TAN ermittelt. Die Challenge wird unabhängig von Prozessvariante 1 oder 2 in der Kreditinstitutsantwort im Segment HITAN übermittelt.

```text
🖳        Bei der Challenge kann es sich, abhängig vom konkreten
         Zwei-Schritt-Verfahren, um eine „Auftragsquersumme“, ei-
         nen Hashwert, einen Index auf eine bestimmte TAN in ei-
         ner Liste o. ä. handeln. Bei chipTAN-Lesern ist es auch
         möglich, dass die Challenge eine textuelle Anweisung ent-
         hält, beispielsweise in der Form „Tippen Sie bitte die ersten
         sechs Stellen der Empfänger-IBAN und die letzten beiden
         Stellen des Betrags in den chipTAN-Leser ein“. Das Kun-
         denprodukt braucht i. d. R. die Bildungsregel für die Chal-
         lenge bzw. die Ableitung der TAN aus der Challenge nicht
         zu kennen – dies ist nur zwischen Kunde und Kreditinstitut
         vereinbart und Inhalt der Verfahrensanweisung des jeweili-
         gen Instituts.
```

```text
Typ:                    DE
Format:                 an
Länge:                  ..256
Version:                1
```

## [Seite 120](FinTS_3.0_Security_PINTAN.pdf#page=120)

```text
Kapitel:       Version:              Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020    Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:                Kapitel:     Data-Dictionary
           120         10.07.2020    Abschnitt: Sonstige
```

Challenge #2

Dieses Datenelement enthält im Falle des Zwei-Schritt-TAN-Verfahrens die Challenge zu einem eingereichten Auftrag. Aus der Challenge wird vom Kunden die eigentliche TAN ermittelt. Die Challenge wird unabhängig von Prozessvariante 1 oder 2 in der Kreditinstitutsantwort im Segment HITAN übermittelt.

```text
Typ:                       DE
Format:                    an
Länge:                     ..999
Version:                   2
```

Challenge #3

Dieses Datenelement enthält im Falle des Zwei-Schritt-TAN-Verfahrens die Challenge zu einem eingereichten Auftrag. Aus der Challenge wird vom Kunden die eigentliche TAN ermittelt. Die Challenge wird unabhängig vom Prozessvariante 1 oder 2 in der Kreditinstitutsantwort im Segment HITAN übermittelt.

```text
Ist der BPD-Parameter „Challenge strukturiert“ mit „J“ belegt, so können im
Text folgende Formatsteuerzeichen enthalten sein, die kundenseitig entspre-
chend zu interpretieren sind. Eine Kaskadierung von Steuerzeichen ist nicht
erlaubt.
<br>                      Zeilenumbruch
<p>                       Neuer Absatz
<b> …             </b>    Fettdruck
<i> …             </i>    Kursivdruck
<u> …             </u>    Unterstreichen
<ul> …            </ul>   Beginn / Ende Aufzählung
<ol> …            </ol>   Beginn / Ende Nummerierte Liste
<li> …            </li>   Listenelement einer Aufzählung / Nummerierten Liste
```

```text
Typ:                       DE
Format:                    an
Länge:                     ..2048
Version:                   3
```

## [Seite 121](FinTS_3.0_Security_PINTAN.pdf#page=121)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                  Stand:             Seite:
Abschnitt:    Sonstige                                                 10.07.2020            121
```

Challenge-Betrag erforderlich

Über diesen BPD-Parameter erhält die Kundenseite die Information, ob im Rahmen der „Parameter Challenge-Klasse“ auch der Betrag übermittelt werden soll oder ob dies nicht zugelassen ist.

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

Challenge-Betragswert

Monetärer Wert eines Auftrags ohne das zugehörige Währungskennzeichen.

Das Format des Challenge-Betragswerts entspricht dem abgeleiteten Format „wrt“ (vgl. [Formals], Kapitel B.4.2). Die genaue Belegung wird durch das konkrete Zwei-Schritt-Verfahren vorgegeben und ist der dortigen Spezifikation zu entnehmen.

```text
Typ:                    DE
Format:                 an
Länge:                  ..999
Version:                1
```

Challenge-Betragswährung

Information über die Auftragswährung, die in Verbindung mit dem Challenge-Betragswert zu verwenden ist. Das Format der Challenge-Betragswährung entspricht dem abgeleiteten Format „cur“ (vgl. [Formals], Kapitel B.4.2). Die genaue Belegung wird durch das konkrete Zwei-Schritt-Verfahren vorgegeben und ist der dortigen Spezifikation zu entnehmen.

```text
Typ: DE
Format:                 an
Länge:                  ..999
Version:                1
```

Challenge HHD_UC

Bei Verwendung von Zwei-Schritt-Verfahren mit unidirektionaler Kopplung (vgl. hierzu [HHD_UC]) müssen zusätzlich zum Datenelement „Challenge“ die Daten für die Übertragung z. B. über eine optische Schnittstelle bereitgestellt werden. Die einzelnen Datenelemente der „Challenge HHD_UC“ sind in [HHD_UC] beschrieben und werden hier im FinTS Data Dictionary nicht näher erläutert. Da HHD_UC einen anderen Basiszeichensatz verwendet (ISO 646) wird die HHD_UC-Struktur als binär definiert. Als maximale Länge kann ein Wert von 128 angenommen werden.

```text
Typ:                    DE
Format:                 bin
Länge:                  ..
Version:                1
```

## [Seite 122](FinTS_3.0_Security_PINTAN.pdf#page=122)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           122         10.07.2020   Abschnitt: Sonstige
```

Challenge-Klasse

Mit der Challenge-Klasse wird dem Kreditinstitut die Art des Geschäftsvorfalls mitgeteilt, was bei Prozessvariante 1 und der Verwendung von kontextabhängigen konkreten Zwei-Schritt-Verfahren essentiell für die weitere Verarbeitung ist. Auf Basis der durch die Challenge-Klasse festgelegten Information kann das Kreditinstitut dem Kunden eine dazu passende Challenge übermitteln. Welche Geschäftsvorfälle welchen Challenge-Klassen zugeordnet werden, ist der Beschreibung des jeweiligen konkreten Zwei-Schritt-Verfahrens zu entnehmen.

```text
Typ:                      DE
Format:                   num
Länge:                    ..2
Version:                  1
```

Challenge-Klasse erforderlich

Dieses DE kennzeichnet Zwei-Schritt-Verfahren (wie z. B. chipTAN-Leser), bei denen für die Challenge-Ermittlung die Belegung des Elements „Challenge-Klasse“ in HKTAN erforderlich ist.

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Challenge-Klasse Parameter

Zur jeweiligen Challenge-Klasse gehöriger Einzelparameter.

```text
Typ:                      DE
Format:                   an
Länge:                    ..999
Version:                  1
```

Challenge strukturiert

Über diesen BPD-Parameter erhält die Kundenseite die Information, dass im Datenelement „Challenge“ Formatsteuerzeichen enthalten sein können. Näheres hierzu siehe unter DE „Challenge“.

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

CVR

Nur bei bidirektionalen chipTAN-Verfahren mit Secoder 3: Das „Card Validation Result (CVR)“ ist Bestandteil der Antwort auf das Secoder-Kommando „SECODER TRANSMIT HHDUC“.

```text
Typ:                      DE
Format:                   bin
Länge:                    ..256
Version:                  1
```

## [Seite 123](FinTS_3.0_Security_PINTAN.pdf#page=123)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                    Stand:             Seite:
Abschnitt:    Sonstige                                                   10.07.2020            123
```

D

```text
Deaktivieren/Löschen
      Mit diesem Element wird kodiert ob ein Element deaktiviert oder gelöscht
      werden soll.
       Codierung:
       D:     Deaktivieren
       L:     Löschen
```

```text
Typ:                    DE
Format:                 1
Länge:                  1
Version:                1
```

```text
DK TAN-Verfahren
     Es existieren FinTS Zwei-Schritt-Verfahren, die entweder in der DK (vormals
     ZKA) standardisiert sind oder deren Rahmenbedingungen für den Einsatz
     festgelegt sind.
       Folgende Verfahrensbezeichnungen sind gültig:
       HHD                    [HHD], [HHD-Belegung]
       HHDUC                  [HHD], [HHD-Belegung]
       HHDOPT1                [HHD], [HHD-Belegung], [HHD-Erweiterung]
       mobileTAN              [mobileTAN]
```

```text
Darüber hinaus werden folgende Verfahrensbezeichnungen festgelegt:
App                    App-basierte TAN-Verfahren
Decoupled              Decoupled-Verfahren
DecoupledPush          Decoupled-Verfahren mit Push-Infrastruktur
```

```text
Typ:                    DE
Format:                 an
Länge:                  ..32
Version:                1
```

Dialog-ID

Die Dialog-ID dient der eindeutigen Zuordnung einer Nachricht zu einem HBCI-Dialog. Die erste Kundennachricht (Dialoginitialisierung) enthält als Dialog-ID den Wert 0. In der ersten Antwortnachricht wird vom Kreditinstitut eine Dialog-ID vorgegeben, die für alle nachfolgenden Nachrichten dieses Dialogs einzustellen ist. Es ist Aufgabe des Kreditinstituts, dafür zu sorgen, dass diese Dialog-ID dialogübergreifend und systemweit eindeutig ist.

## [Seite 124](FinTS_3.0_Security_PINTAN.pdf#page=124)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
              D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:           Stand:               Kapitel:     Data-Dictionary
             124         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DE
Format:                   id
Länge:                    #
Version:                  1
```

E

EF_ID Data

Nur bei bidirektionalen chipTAN-Verfahren mit Secoder 3: Bestandteil der Antwort auf das Secoder-Kommando „SECODER TRANSMIT HHDUC“.

```text
Typ:                      DE
Format:                   bin
Länge:                    ..256
Version:                  1
```

Eingabe Kartenart zulässig

Durch diesen Parameter wird festgelegt, ob bei Geschäftsvorfällen zum Management eines TAN-Generators (z. B. an-, ummelden) die Eingabe der Kartenart erlaubt ist. Ist dies der Fall, so werden im zugehörigen BPD-Segment (z. B. HITAUS) dem Kunden auch die zulässigen Kartenarten mitgeteilt.

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Eingabe Kartennummer J/N

Durch diesen Parameter wird festgelegt, ob bei Geschäftsvorfällen zum Management eines TAN-Generators (z. B. an-, ummelden, synchronisieren) die Kartennummer mit angegeben werden muss.

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Eingabe Kartenfolgenummer J/N

Durch diesen Parameter wird festgelegt, ob bei Geschäftsvorfällen zum Management eines TAN-Generators (z. B. an-, ummelden, synchronisieren) die Kartenfolgenummer mit angegeben werden muss.

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Eingabe TAN-Listennummer J/N

Durch diesen Parameter wird festgelegt, ob bei Anmeldung einer TAN-Liste die TAN-Listennummer mit angegeben werden muss.

## [Seite 125](FinTS_3.0_Security_PINTAN.pdf#page=125)

```text
Financial Transaction Services (FinTS)                             Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                    3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                      Stand:             Seite:
Abschnitt:    Sonstige                                                     10.07.2020            125
```

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

Eingabe von ATC und TAN erforderlich

Durch diesen Parameter wird festgelegt, ob bei Anmeldung eines TAN-Generators zusätzlich zum ATC auch eine generierte TAN der neuen Karte mit angegeben werden muss.

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

Ein-Schritt-Verfahren erlaubt

Angabe, ob Ein-Schritt-Verfahren erlaubt ist oder nicht. Darüber wird das Kundenprodukt informiert, ob die Einreichung von Aufträgen im Ein-Schritt-Verfahren zusätzlich zu den definierten Zwei-Schritt-Verfahren zugelassen ist.

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

```text
⮹           Wird das Ein-Schritt-TAN-Verfahren von einem Institut nicht
            mehr unterstützt und reicht ein Kunde trotzdem einen Auf-
            trag in diesem Verfahren ein, so sollte das Institut dies mit
            einer verständlichen Rückmeldung ablehnen, damit der
            Kunde entsprechend reagieren kann. Der passende Rück-
            meldecode lautet 9955 – „Ein-Schritt-TAN-Verfahren nicht
            zugelassen“
```

Entgelte-Abbuchungskonto

Zahlungsverkehrskontoverbindung, die für die Abbuchung von Transaktionsentgelten wie z. B. SMS-Kosten oder transaktionsabhängige Schutzgebühren für chipTAN-Lesegeräte herangezogen werden soll bzw. herangezogen wurde. Inhaltlich ist SMS-Abbuchungskonto als Teilmenge gleichbedeutend mit dem Entgelte-Abbuchungskonto.

```text
Typ:                    DEG
Format:                 kti
Länge:                  #
Version:                1
```

Erlaubtes Format im Zwei-Schritt-Verfahren

Angabe des erwarteten Formates der TAN im konkreten Zwei-Schritt-Verfahren.

Codierung:

## [Seite 126](FinTS_3.0_Security_PINTAN.pdf#page=126)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
              D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:           Stand:               Kapitel:     Data-Dictionary
             126         10.07.2020   Abschnitt: Sonstige
```

```text
1:   numerisch
2:   alfanumerisch
```

```text
🖳         Kundenprodukte sollten die Eingabe der TAN auf dieses
          Format beschränken.
```

```text
Typ:                      DE
Format:                   code
Länge:                    1
Version:                  1
```

Erstellungsdatum

Datum der Erstellung (z. B. einer TAN-Liste)

```text
Typ:                      DE
Format:                   dat
Länge:                    #
Version:                  1
```

F

Freigeschaltet am

Datum, zu dem ein TAN-Medium freigeschaltet wurde.

```text
Typ:                      DE
Format:                   dat
Länge:                    #
Version:                  1
```

Freischaltcode #1

Ordnungsbegriff der zur Freischaltung eines TAN-Mediums verwendet wird.

Dieser Ordnungsbegriff wird vom Institut vorgegeben und ggf. auf alternativem Weg (z. B. als SMS) an den Kunden übermittelt.

```text
Typ:                      DE
Format:                   an
Länge:                    ..8
Version:                  1
```

Freischaltcode #2

Ordnungsbegriff der zur Freischaltung eines TAN-Mediums verwendet wird.

Dieser Ordnungsbegriff wird vom Institut vorgegeben und ggf. auf alternativem Weg (z. B. als SMS oder per Briefpost) an den Kunden übermittelt.

## [Seite 127](FinTS_3.0_Security_PINTAN.pdf#page=127)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                  Stand:             Seite:
Abschnitt:    Sonstige                                                 10.07.2020            127
```

```text
Typ:                    DE
Format:                 an
Länge:                  ..64
Version:                2
```

G

Geräteklasse

Klasse, der ein HHD oder Secoder zugeordnet werden kann. Die Klasse ist kein Bestandteil der Reader-ID und muss aus der Gerätebezeichnung abgeleitet werden. Es handelt sich hierbei um Freitext, z. B. „HHD manuell“ bzw.

„HHD, optisch gekoppelt“ oder „Secoder I“.

```text
Typ:                    DE
Format:                 an
Länge:                  ..64
Version:                1
```

Gerätehersteller

Herstellerbezeichnung für ein HHD oder einen Secoder, wie sie sich z. B.

aus der Reader-ID oder institutsseitigen Beständen ergibt.

```text
Typ:                    DE
Format:                 an
Länge:                  ..64
Version:                1
```

Gerätebezeichnung

Bezeichnung des HHD oder eines Secoders, wie sie sich z. B. aus der Reader-ID oder institutsseitigen Beständen ergibt. Die Bezeichnung sollte eindeutig sein und möglichst viele Aufschlüsse über die exakte Art des Gerätes geben.

```text
Typ:                    DE
Format:                 an
Länge:                  ..64
Version:                1
```

Geräteversion

Hierbei handelt es sich um die Firmware-Version des Gerätes und nicht um die Version der HHD- oder Secoder-Spezifikation. Die Geräteversion ergibt sich z. B. aus der Reader-ID oder institutsseitigen Beständen.

```text
Typ:                    DE
Format:                 an
Länge:                  ..64
Version:                1
```

Geschäftsvorfallspezifische PIN/TAN-Informationen

Eine DEG dieses Typs enthält für genau einen Geschäftsvorfall PIN/TAN-relevante Informationen. Ist für einen Geschäftsvorfall eine zugehörige DEG

## [Seite 128](FinTS_3.0_Security_PINTAN.pdf#page=128)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           128         10.07.2020   Abschnitt: Sonstige
```

hinterlegt, kann das Kundenprodukt diesen Geschäftsvorfall über das PIN/TAN-Verfahren absichern, andernfalls ist dies nicht erlaubt.

Hierdurch wird nicht festgelegt, ob und wie oft ein Geschäftsvorfall zu signieren ist. Dies wird weiterhin über die BPD und UPD angegeben.

Werden mehr Signaturen eingestellt als in BPD und UPD gefordert, so sind diese alle gemäß der Einstellungen im HIPINS-Segment zu bilden.

Werden in BPD und UPD keine Signaturen gefordert, können diese selbst dann weggelassen werden, wenn für den betreffenden Geschäftsvorfall eine TAN erforderlich ist.

Im Feld „Segmentkennung“ ist die Kennung des Auftragssegments des Geschäftsvorfalls anzugeben, auf den sich die PIN/TAN-Informationen beziehen.

```text
Nr. Name                         Ver- Typ For- Län- Sta- An- Restriktionen
                                 sion     mat ge    tus zahl
 1 Segmentkennung                  1  DE   an   ..6  M    1
 2 TAN erforderlich                1  DE   jn    #   M    1
```

Gültig ab

Datum, ab dem eine Vereinbarung oder Vertrag gilt (z.B. Gültigkeitsbeginn einer an den Kunden ausgegebenen Karte).

```text
Typ:                      DE
Format:                   dat
Länge:                    #
Version:                  1
```

## [Seite 129](FinTS_3.0_Security_PINTAN.pdf#page=129)

```text
Financial Transaction Services (FinTS)                            Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                   3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                     Stand:             Seite:
Abschnitt:    Sonstige                                                    10.07.2020            129
```

Gültig bis

Datum, bis zu dem eine Vereinbarung oder Vertrag gilt (z. B. Verfalldatum einer an den Kunden ausgegebenen Karte).

```text
Typ:                   DE
Format:                dat
Länge:                 #
Version:               1
```

Gültigkeitsdatum und –uhrzeit für Challenge

Datum und Uhrzeit, bis zu welchem Zeitpunkt eine TAN auf Basis der gesendeten Challenge gültig ist. Nach Ablauf der Gültigkeitsdauer wird die entsprechende TAN entwertet.

```text
Nr. Name                     Typ For- Län- Sta- An- Restriktionen
                                 mat ge    tus zahl
 1 Datum                     DE dat    #    M    1
 2 Uhrzeit                   DE   tim  #    M    1
```

```text
Typ:                   DEG
Format:
Länge:
Version:               1
```

I

ICCSN

= Integrated Circuit Card Serial Number. International eindeutige ID eines Chip (z. B. eines Chip auf einer Banken-Chipkarte oder eines SIM). Die ICCSN ist maximal 18 Stellen lang und verfügt optional an Stelle 19 über eine Prüfziffer.

```text
Typ:                   DE
Format:                num
Länge:                 ..19
Version:               1
```

Initialisierungsmodus

Bezeichnet das Verfahren, welches bei Verwendung von PIN/TAN während der Dialoginitialisierung verwendet wird und bezieht sich dabei auf die in der Spezifikation des HandHeldDevice [HHD] bzw. den Belegungsrichtlinien [HHD-Belegung] definierten Schablonen 01 und 02.

Die Schablonen werden in [HHD] zwar begrifflich auch als „Challengeklassen“ bezeichnet, sind jedoch Bestandteil des dort definierten „Start-Code“, der in Ausgaberichtung im FinTS Datenelement „Challenge“ übertragen wird und daher nicht zu verwechseln mit der „Challengeklasse“ im Sinne einer Geschäftsvorfallsklasse bei HKTAN in der Prozessvariante 1.

Codierung:

00: Initialisierungsverfahren mit Klartext-PIN ohne TAN 01: Verwendung analog der in [HHD] beschriebenen Schablone 01 – ver-

schlüsselte PIN und ohne TAN

## [Seite 130](FinTS_3.0_Security_PINTAN.pdf#page=130)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
              D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:           Stand:               Kapitel:     Data-Dictionary
             130         10.07.2020   Abschnitt: Sonstige
```

02: Verwendung analog der in [HHD] beschriebenen Schablone 02 – reser-

viert, bei FinTS derzeit nicht verwendet

```text
Typ:                      DE
Format:                   code
Länge:                    2
Version:                  1
```

K

Kartenart

Angabe zur Kartenart der Karte, auf die der Kundenauftrag oder die Kreditinstituts-Rückmeldung bezieht.

Die je Kreditinstitut angebotenen Kartenarten sind in den BPD eingestellt.

```text
Typ:                      DE
Format:                   num
Länge:                    ..2
Version:                  1
```

Kartennummer

Kartennummer der SECCOS-Karte, die beim DK-TAN-Generator verwendet wird.

```text
Typ:                      DE
Format:                   id
Länge:                    #
Version:                  1
```

Kartenfolgenummer

Kartenfolgenummer der SECCOS-Karte, die beim DK-TAN-Generator verwendet wird.

```text
Typ:                      DE
Format:                   id
Länge:                    #
Version:                  1
```

Kontaktaufnahme durch Kreditinstitut erlaubt

Über dieses Datenelement wird festgelegt, ob der Kunde einer Kontaktaufnahme des Kreditinstituts über das registrierte TAN-Medium zustimmt. oder nicht. Wird das Datenelement weggelassen, gilt entsprechend den FinTS-Konventionen die Belegung „N“.

## [Seite 131](FinTS_3.0_Security_PINTAN.pdf#page=131)

```text
Financial Transaction Services (FinTS)                       Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN              3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                Stand:             Seite:
Abschnitt:    Sonstige                                               10.07.2020            131
```

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

Kontoverbindung Auftraggeber #3

Kontoverbindung des Auftraggebers, auf die sich der aktuelle Auftrag bezieht.

```text
Typ:                    DEG
Format:                 ktv
Länge:                  #
Version:                3
```

Kontoverbindung erforderlich

Über dieses Datenelement wird festgelegt, ob die Angabe der Kontoverbindung erfolgen muss oder optional ist.

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

Kontoverbindung international Auftraggeber

Kontoverbindung des Auftraggebers (Konto / BLZ bzw. IBAN), auf die sich der aktuelle Auftrag bezieht.

```text
Typ:                    DEG
Format:                 kti
Länge:                  #
Version:                1
```

L

Letzte Benutzung

Datum, an dem das TAN-Medium das letzte Mal benutzt wurde

```text
Typ:                    DE
Format:                 dat
Länge:                  #
Version:                1
```

M

Manuelle Bestätigung möglich

Hiermit wird mitgeteilt, ob der Kunde in Verbindung mit zeitgesteuerten automatisierten Abfragen durch das Kundenprodukt während der Wartezeit im Kundenprodukt auch manuell bestätigen kann, dass er kurz zuvor eine Sicherheitsfreigabe auf einem anderen Gerät erteilt hat.

## [Seite 132](FinTS_3.0_Security_PINTAN.pdf#page=132)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           132         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Maximale Anzahl Aufträge

Höchstens zulässige Anzahl an Segmenten der jeweiligen Auftragsart je Kundennachricht. Übersteigt die Anzahl der vom Kunden übermittelten Segmente pro Auftragsart die zugelassene Maximalanzahl, so wird die gesamte Nachricht abgelehnt.

```text
Typ:                      DE
Format:                   num
Länge:                    ..3
Version:                  1
```

Maximale Anzahl Statusabfragen Decoupled

Gibt die maximale Anzahl der Statusabfragen mit TAN-Prozess=S beim Decoupled-Verfahren an. Wird häufiger abgefragt, so kann dies vom Kreditinstitut analog einer TAN-Fehleingabe gewertet werden.

Ist das Feld mit 0 belegt, können unendlich viele Abfragen getätigt werden

```text
Typ:                      DE
Format:                   num
Länge:                    ..3
Version:                  1
```

Maximale Länge des Rückgabewertes im Zwei-Schritt-Verfahren #1

Angabe der Länge der vom Institut übermittelten maximalen Länge des Rückgabewertes (maximal 256 Stellen) im konkreten Zwei-Schritt-Verfahren.

```text
🖳         Kundenprodukte sollten für die Anzeige des Rückgabewer-
          tes ein geeignetes Anzeigefenster, ggf. mit Scrollbar vorse-
          hen.
```

```text
Typ:                      DE
Format:                   num
Länge:                    ..3
Version:                  1
```

Maximale Länge des Rückgabewertes im Zwei-Schritt-Verfahren #2

Angabe der Länge der vom Institut übermittelten maximalen Länge des Rückgabewertes (maximal 999 Stellen) im konkreten Zwei-Schritt-Verfahren.

```text
🖳         Kundenprodukte sollten für die Anzeige des Rückgabewer-
          tes ein geeignetes Anzeigefenster, ggf. mit Scrollbar vorse-
          hen.
```

## [Seite 133](FinTS_3.0_Security_PINTAN.pdf#page=133)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                   Stand:             Seite:
Abschnitt:    Sonstige                                                  10.07.2020            133
```

```text
Typ:                    DE
Format:                 num
Länge:                  ..3
Version:                2
```

Maximale Länge des Rückgabewertes im Zwei-Schritt-Verfahren #3

Angabe der Länge der vom Institut übermittelten maximalen Länge des Rückgabewertes (maximal 2048 Stellen) im konkreten Zwei-Schritt-Verfahren.

```text
🖳        Kundenprodukte sollten für die Anzeige des Rückgabewer-
         tes ein geeignetes Anzeigefenster, ggf. mit Scrollbar vorse-
         hen.
```

```text
Typ:                    DE
Format:                 num
Länge:                  ..4
Version:                3
```

Maximale Länge des TAN-Eingabewertes im Zwei-Schritt-Verfahren

Angabe der erwarteten maximalen Länge der TAN im konkreten Zwei-Schritt-Verfahren.

```text
🖳        Kundenprodukte sollten die Eingabe der TAN auf diesen
         Wert (maximal 99 Stellen) beschränken.
```

```text
Typ:                    DE
Format:                 num
Länge:                  ..2
Version:                1
```

Maximale PIN-Länge

Maximale Länge der PIN. Wenn das Kreditinstitut eine feste PIN-Länge erwartet, sind minimale und maximale PIN-Länge auf denselben Wert zu setzen.

```text
Typ:                    DE
Format:                 num
Länge:                  ..2
Version:                1
```

Maximale TAN-Länge

Maximale Länge einer TAN.

## [Seite 134](FinTS_3.0_Security_PINTAN.pdf#page=134)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           134         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DE
Format:                   num
Länge:                    ..2
Version:                  1
```

Mehr als ein TAN-pflichtiger Auftrag pro Nachricht erlaubt

Angabe, ob in einer FinTS-Nachricht mehr als ein TAN-pflichtiger Auftrag gesendet werden darf. Bei Angabe von „N“ darf in einer FinTS-Nachricht nur ein TAN-pflichtiger Auftrag enthalten sein. Bei Angabe von „J“ wird die maximale Anzahl der TAN-pflichtigen Aufträge analog dem Geschäftsvorfallparameter „Maximale Anzahl Aufträge“ in der BPD bestimmt (vgl. [Formals], Kapitel D.6). Die Option bezieht sich auf die Anzahl der in der Nachricht enthaltenen Aufträge, nicht auf die Anzahl der TANs, d. h. es ist pro Signaturabschluss nur eine TAN erlaubt, die bei Angabe von „J“ aber ggf. für mehrere Aufträge gilt. Dieser Parameter gilt sowohl für das Einschritt- als auch das Zwei-Schritt-Verfahren.

```text
🖳         Mit Einführung der Zahlungsdienstrichtlinie PSD2 (verglei-
          che [PSD2]) ist die Angabe von „J“ nicht mehr erlaubt, da
          das dort geforderte dynamic linking sowie die Transparenz
          bzgl. Empfänger-IBAN und Betrag gegenüber dem Kunden
          auftragsbezogen gilt.
          Um die Anzahl der FinTS-Nachrichten zu minimieren wird
          empfohlen, die Option „Alle Konten“ = „J“ bei allen Ge-
          schäftsvorfällen zu benutzen, die diese Option anbieten
          und bei denen dies fachlich verarbeitbar ist.
```

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

## [Seite 135](FinTS_3.0_Security_PINTAN.pdf#page=135)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                  Stand:             Seite:
Abschnitt:    Sonstige                                                 10.07.2020            135
```

Mehrfach-TAN erlaubt

Angabe, ob beim Zwei-Schritt-Verfahren die Verwendung von Mehrfach-TANs erlaubt ist.

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

Minimale PIN-Länge

Minimale Länge der PIN. Wenn das Kreditinstitut eine feste PIN-Länge erwartet, sind minimale und maximale PIN-Länge auf denselben Wert zu setzen.

```text
Typ: DE
Format:                 num
Länge:                  ..2
Version:                1
```

Mobiltelefonnummer

Reale Nummer des Mobiltelefons. Es sind nur Ziffern inklusive führender Nullen erlaubt und es gilt die nationale Schreibweise für Telefonnummern, z. B. 0170/1234567 oder (0170) 1234567.

```text
Typ:                    DE
Format:                 an
Länge:                  ..35
Version:                1
```

Mobiltelefonnummer verschleiert

Darstellung der Mobiltelefonnummer in der Form „*****nnnn“, wobei die letzten vier Stellen denen der realen Mobiltelefonnummer entsprechen. Die Anzahl des Platzhalters „*“ kann entweder fix sein oder der Anzahl der Zeichen der realen Mobiltelefonnummer (mit oder ohne Sonderzeichen) entsprechen.

Ein anderes Zeichen als „*“ als Platzhalter ist nicht zugelassen.

```text
Typ:                    DE
Format:                 an
Länge:                  ..35
Version:                1
```

N

Name des Zwei-Schritt-Verfahrens

Textliche Bezeichnung des konkreten Zwei-Schritt-Verfahrens, z. B. „chip-TAN“ oder „mobileTAN“. Der Name soll vom Kundenprodukt zur Anzeige verwendet werden.

```text
🖳        Kundenprodukte sollten diesen Text als Beschreibung des
         konkreten Zwei-Schritt-Verfahrens verwenden. Dies gilt für
         die Anzeige bei der Eingabe zur TAN-Aufforderung. Bei
         Verwaltungsfunktionen soll die „Technische Identifikation
```

## [Seite 136](FinTS_3.0_Security_PINTAN.pdf#page=136)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
              D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:           Stand:               Kapitel:     Data-Dictionary
             136         10.07.2020   Abschnitt: Sonstige
```

TAN-Verfahren“ verwendet werden.

```text
Typ:                      DE
Format:                   an
Länge:                    ..30
Version:                  1
```

Name Karteninhaber #2

Name des Inhabers einer vom Kreditinstitut ausgestellten Karte. Dabei muss der Karteninhaber nicht notwendigerweise der Kontoinhaber sein. Auch die Schreibweise des Namens muss nicht notwendigerweise mit dem auf der Karte aufzudruckenden Namen übereinstimmen.

Der Name des Karteninhabers und das Verfalldatum der Karte können bei Kundenaufträgen als zusätzliche Identifizierungskriterien herangezogen werden, wenn bspw. die Kartenfolgenummer nicht bekannt ist.

```text
Typ:                      DE
Format:                   an
Länge:                    ..35
Version:                  2
```

P

Parameter Challenge-Klasse

Auftragsspezifische Daten, die entsprechend der Challenge-Klasse für die Verarbeitung im Institut benötigt werden.

```text
Nr. Name                  Typ For- Län- Sta- An- Restriktionen
                              mat ge    tus zahl
 1 Challenge-Klasse       DE   an ..999 O     9
   Parameter
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  1
```

Parameter HHD-/Secoder-Informationen

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „HHD- /Secoder-Informationen übermitteln“.

```text
Nr. Name                  Typ For- Län- Sta- An- Restriktionen
                              mat ge    tus zahl
 1 Reader-ID erfor-       DE   jn   #    M    1
   derlich
 2 Verfahrensbestä-          DE   jn     #     M      1
   tigung erforderlich
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  1
```

## [Seite 137](FinTS_3.0_Security_PINTAN.pdf#page=137)

```text
Financial Transaction Services (FinTS)                            Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                   3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                     Stand:             Seite:
Abschnitt:    Sonstige                                                    10.07.2020            137
```

Parameter Mobilfunkverbindung ändern

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Mobilfunkverbindung ändern“.

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 1 SMS-                   1  DE   jn   #    M    1
   Abbuchungskonto
   erforderlich
```

```text
Typ:                    DEG
Format:
Länge:
Version:                1
```

Parameter Mobilfunkverbindung ändern #2

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Mobilfunkverbindung ändern“.

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 1 SMS-                   1  DE   jn   #    M    1
   Abbuchungskonto
   erforderlich
 2 Zustimmung zur          1      DE   jn   #   M     1
   Kontaktaufnahme
   unterstützt
```

```text
Typ:                    DEG
Format:
Länge:
Version:                2
```

Parameter Mobilfunkverbindung registrieren

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Mobilfunkverbindung registrieren“.

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 1 SMS-                   1  DE   jn   #    M    1
   Abbuchungskonto
   erforderlich
```

```text
Typ:                    DEG
Format:
Länge:
Version:                1
```

## [Seite 138](FinTS_3.0_Security_PINTAN.pdf#page=138)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           138         10.07.2020   Abschnitt: Sonstige
```

Parameter Mobilfunkverbindung registrieren #2

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Mobilfunkverbindung registrieren“.

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 SMS-                     1  DE   jn   #    M    1
   Abbuchungskonto
   erforderlich
 2 Zustimmung zur            1   DE     jn     #     M      1
   Kontaktaufnahme
   unterstützt
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  2
```

```text
Parameter TAN-Generator an- bzw. ummelden #1
     Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „TAN-
     Generator an- bzw. ummelden“.
        Nr Name              Ver- Typ For- Län- Sta- An- Restriktionen
         .                   sion     mat ge    tus zahl
        1 Eingabe TAN-         1  DE   jn   1    M    1
           Listennummer J/N
        2 Eingabe Kartenfol-   1  DE   jn   1    M    1
           genummer J/N
        3 Eingabe von ATC      1  DE   jn   1    M    1
           und TAN erforder-
           lich
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  1
```

Parameter TAN-Generator an- bzw. ummelden #2

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „TAN-Generator an- bzw. ummelden“.

## [Seite 139](FinTS_3.0_Security_PINTAN.pdf#page=139)

```text
Financial Transaction Services (FinTS)                               Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                      3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                        Stand:             Seite:
Abschnitt:    Sonstige                                                       10.07.2020            139
```

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 1 Eingabe TAN-           1  DE   jn   1    M    1
   Listennummer J/N
 2 Eingabe Karten-         1      DE   jn    1     M     1
   folgenummer J/N
 3 Eingabe von ATC         1      DE   jn    1     M     1
   und TAN erforder-
   lich
 4 Eingabe Kartenart       1      DE   jn    1     M     1
   zulässig
 5 Zulässige Karten-       1      DE   num   ..2   C   0..99 M: wenn „Eingabe
   art                                                       Kartenart zulässig =
                                                             J“
                                                             N: sonst
```

```text
Typ:                    DEG
Format:
Länge:
Version:                2
```

Parameter TAN-Generator an- bzw. ummelden #3

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „TAN-Generator an- bzw. ummelden“.

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 1 Eingabe TAN-           1  DE   jn   1    M    1
   Listennummer J/N
 2 Eingabe Karten-         1      DE   jn    1     M     1
   folgenummer J/N
 3 Eingabe von ATC         1      DE   jn    1     M     1
   und TAN erforder-
   lich
 4 Eingabe Kartenart       1      DE   jn    1     M     1
   zulässig
 5 Kontoverbindung         1      DE   jn    1     M     1
   erforderlich
 6 Zulässige Karten-       1      DE   num   ..2   C   0..99 M: wenn „Eingabe
   art                                                       Kartenart zulässig =
                                                             J“
                                                             N: sonst
```

```text
Typ:                    DEG
Format:
Länge:
Version:                3
```

Parameter TAN-Generator Synchronisierung

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „TAN-Generator Synchronisierung“.

## [Seite 140](FinTS_3.0_Security_PINTAN.pdf#page=140)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           140         10.07.2020   Abschnitt: Sonstige
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Eingabe Karten-          1  DE   jn   1    M    1
   nummer J/N
 2 Eingabe Karten-           1   DE     jn     1     M      1
   folgenummer J/N
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  1
```

Parameter Zwei-Schritt-TAN-Einreichung, Elementversion #1

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Zwei-Schritt-TAN-Einreichung“.

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Einschritt-              1  DE   jn   #    M    1
   Verfahren erlaubt
 2 Mehr als ein TAN-         1   DE     jn     #     M      1
   pflichtiger Auftrag
   pro Nachricht er-
   laubt
 3 Auftrags-                 1   DE    code    1     M      1
   Hashwertverfah-
   ren
 4 Sicherheitsprofil         1   DE    code    1     M      1
   Banken-Signatur
   bei HITAN
 5 Verfahrenspara-           1   DEG                 M    1..98
   meter Zwei-
   Schritt-Verfahren
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  1
```

Parameter Zwei-Schritt-TAN-Einreichung, Elementversion #2

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Zwei-Schritt-TAN-Einreichung“.

## [Seite 141](FinTS_3.0_Security_PINTAN.pdf#page=141)

```text
Financial Transaction Services (FinTS)                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                     3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                       Stand:             Seite:
Abschnitt:    Sonstige                                                      10.07.2020            141
```

```text
Nr. Name                 Ver- Typ For- Län- Sta- An- Restriktionen
                         sion     mat ge    tus zahl
 1 Einschritt-             1  DE   jn   #    M    1
   Verfahren erlaubt
 2 Mehr als ein TAN-         1    DE    jn    #   M     1
   pflichtiger Auftrag
   pro Nachricht er-
   laubt
 3 Auftrags-                 1    DE   code   1   M     1
   Hashwertverfah-
   ren
 4 Verfahrenspara-           2   DEG              M   1..98
   meter Zwei-
   Schritt-Verfahren
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  2
```

Parameter Zwei-Schritt-TAN-Einreichung, Elementversion #3

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Zwei-Schritt-TAN-Einreichung“.

```text
Nr. Name                 Ver- Typ For- Län- Sta- An- Restriktionen
                         sion     mat ge    tus zahl
 1 Einschritt-             1  DE   jn   #    M    1
   Verfahren erlaubt
 2 Mehr als ein TAN-         1    DE    jn    #   M     1
   pflichtiger Auftrag
   pro Nachricht er-
   laubt
 3 Auftrags-                 1    DE   code   1   M     1
   Hashwertverfah-
   ren
 4 Verfahrenspara-           3   DEG              M   1..98
   meter Zwei-
   Schritt-Verfahren
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  3
```

Parameter Zwei-Schritt-TAN-Einreichung, Elementversion #4

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Zwei-Schritt-TAN-Einreichung“.

## [Seite 142](FinTS_3.0_Security_PINTAN.pdf#page=142)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           142         10.07.2020   Abschnitt: Sonstige
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Einschritt-              1  DE   jn   #    M    1
   Verfahren erlaubt
 2 Mehr als ein TAN-         1   DE     jn     #     M      1
   pflichtiger Auftrag
   pro Nachricht er-
   laubt
 3 Auftrags-                 1   DE    code    1     M      1
   Hashwertverfah-
   ren
 4 Verfahrenspara-           4   DEG                 M    1..98
   meter Zwei-
   Schritt-Verfahren
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  4
```

Parameter Zwei-Schritt-TAN-Einreichung, Elementversion #5

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Zwei-Schritt-TAN-Einreichung“.

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Einschritt-              1  DE   jn   #    M    1
   Verfahren erlaubt
 2 Mehr als ein TAN-         1   DE     jn     #     M      1
   pflichtiger Auftrag
   pro Nachricht er-
   laubt
 3 Auftrags-                 1   DE    code    1     M      1
   Hashwertverfah-
   ren
 4 Verfahrenspara-           5   DEG                 M    1..98
   meter Zwei-
   Schritt-Verfahren
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  5
```

Parameter Zwei-Schritt-TAN-Einreichung, Elementversion #6

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Zwei-Schritt-TAN-Einreichung“.

## [Seite 143](FinTS_3.0_Security_PINTAN.pdf#page=143)

```text
Financial Transaction Services (FinTS)                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                     3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                       Stand:             Seite:
Abschnitt:    Sonstige                                                      10.07.2020            143
```

```text
Nr. Name                 Ver- Typ For- Län- Sta- An- Restriktionen
                         sion     mat ge    tus zahl
 1 Einschritt-             1  DE   jn   #    M    1
   Verfahren erlaubt
 2 Mehr als ein TAN-         1    DE    jn    #   M     1
   pflichtiger Auftrag
   pro Nachricht er-
   laubt
 3 Auftrags-                 1    DE   code   1   M     1
   Hashwertverfah-
   ren
 4 Verfahrenspara-           6   DEG              M   1..98
   meter Zwei-
   Schritt-Verfahren
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  6
```

Parameter Zwei-Schritt-TAN-Einreichung, Elementversion #7

Auftragsspezifische Bankparameterdaten für den Geschäftsvorfall „Zwei-Schritt-TAN-Einreichung“.

```text
Nr. Name                 Ver- Typ For- Län- Sta- An- Restriktionen
                         sion     mat ge    tus zahl
 1 Einschritt-             1  DE   jn   #    M    1
   Verfahren erlaubt
 2 Mehr als ein TAN-         1    DE    jn    #   M     1
   pflichtiger Auftrag
   pro Nachricht er-
   laubt
 3 Auftrags-                 1    DE   code   1   M     1
   Hashwertverfah-
   ren
 4 Verfahrenspara-           7   DEG              M   1..98
   meter Zwei-
   Schritt-Verfahren
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  7
```

PIN

(Private Identifikationsnummer) Authentisierungsmerkmal des Kunden beim PIN/TAN-Verfahren. Das Format einer PIN ist kreditinstitutsindividuell. Die minimale und maximale Länge der PIN kann das Kreditinstitut im Segment HIPINS angeben.

## [Seite 144](FinTS_3.0_Security_PINTAN.pdf#page=144)

```text
Kapitel:         Version:             Financial Transaction Services (FinTS)
              D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:           Stand:               Kapitel:     Data-Dictionary
             144         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DE
Format:                   an
Länge:                    ..99
Version:                  1
```

R

Reader-ID

Eindeutige Identifikationsnummer eines chipTAN-Lesers bzw. eines Secoders.

```text
Typ:                      DE
Format:                   id
Länge:                    #
Version:                  1
```

Reader-ID erforderlich

Über diesen Parameter wird festgelegt, ob die Übertragung der Reader-ID zwingend erforderlich ist oder optional erfolgen kann. So kann ein Kreditinstitut die Übertragung der Reader-ID verlangen, wenn keine zentralen Bestände zur Verfügung stehen oder die Reader-ID für eine zentrale Verwaltung erfasst werden soll.

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

S

Segmentkennung

Segmentspezifische Kennung, die jedem Segment bzw. Auftrag zugeordnet ist (z.B. "HKCCS" für "SEPA-Einzelüberweisung"). Die Angabe hat in Großschreibung zu erfolgen.

```text
Typ:                      DE
Format:                   an
Länge:                    ..6
Version:                  1
```

## [Seite 145](FinTS_3.0_Security_PINTAN.pdf#page=145)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                   Stand:             Seite:
Abschnitt:    Sonstige                                                  10.07.2020            145
```

Segmentkopf

Informationen, die jedem Segment als Kopfteil vorangestellt sind. Im Unterschied zu Nachrichten enthalten Segmente jedoch keinen Abschlussteil, da das Segmentende durch das Segmentende-Zeichen markiert ist.

Im Segmentkopf stehen die Segmentkennung und Segmentversion unabhängig von der HBCI-Version (s. DE HBCI-Version) immer an derselben Stelle, damit ein Segment auch in späteren HBCI-Versionen immer eindeutig als solches identifiziert werden kann.

```text
Nr. Name                   Typ For- Län- Sta- An- Restriktionen
                               mat ge    tus zahl
 1   Segmentkennung        DE   an   ..6  M    1
 2   Segmentnummer         DE num ..3     M    1 >=1
 3   Segmentversion        DE num ..3     M    1
 4   Bezugssegment         DE num ..3     C    1 >=1
                                                  O: Verwendung in Kre-
                                                  ditinstitutsnachricht
                                                  N: Verwendung in Kun-
                                                  dennachricht
```

```text
Typ:                    DEG
Format:
Länge:
Version:                1
```

Segmentnummer

Information zur eindeutigen Identifizierung eines Segments innerhalb einer Nachricht. Die Segmente einer Nachricht werden in Einerschritten streng monoton aufsteigend nummeriert. Die Nummerierung beginnt mit 1 im ersten Segment der Nachricht (Nachrichtenkopf).

```text
Typ:                    DE
Format:                 num
Länge:                  ..3
Version:                1
```

Segmentversion

Versionsnummer zur Dokumentation von Änderungen eines Segmentformats.

Die Segmentversion von administrativen Segmenten (die Segmentart ‘Administration’ bzw. ‘Geschäftsvorfall’ ist bei jeder Segmentbeschreibung angegeben) wird bei jeder Änderung des Segmentformats inkrementiert.

Bei Geschäftsvorfallssegmenten wird die Segmentversion auf logischer Ebene verwaltet, d. h. sie ist für das Auftrags-, das Antwort- und das Parametersegment des Geschäftsvorfalls stets identisch und wird inkrementiert, wenn sich das Format von mindestens einem der drei Segmente ändert.

Dieses Verfahren gilt bei Standardsegmenten einheitlich für alle Kreditinstitute. Bei verbandsindividuellen Segmenten obliegt die Versionssteuerung dem jeweiligen Verband. Der Zeitpunkt der Unterstützung einer neuen Segmentversion kann jedoch zwischen den Verbänden variieren.

## [Seite 146](FinTS_3.0_Security_PINTAN.pdf#page=146)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           146         10.07.2020   Abschnitt: Sonstige
```

Die für die jeweilige FinTS-Version gültige Segmentversion ist bei der jeweiligen Segmentbeschreibung vermerkt.

Falls der Kunde ein Segment mit einer veralteten Versionsnummer einreicht, sollte ihm in einer entsprechenden Warnung rück gemeldet werden, dass sein Kundenprodukt aktualisiert werden sollte.

```text
Typ: DE
Format:                  num
Länge:                   ..3
Version:                 1
```

Sicherheitsfunktion, kodiert #2

Kodierte Information über die Sicherheitsfunktion, die auf die Nachricht angewendet wird. Dieses Element wird gemeinsam in den Sicherheitsverfahren HBCI, PIN/TAN und den AZS-Verfahren benutzt.

FinTS V3.0 – Sicherheitsverfahren HBCI:

Die Sicherheitsfunktion hat ab FinTS 3.0 lediglich informatorischen Wert, da die eigentliche Steuerung über die Sicherheitsprofile und –klassen erfolgt.

FinTS V3.0 – Sicherheitsverfahren PIN/TAN:

Codierung der verwendeten Sicherheits- und Verschlüsselungsfunktionen

```text
FinTS V3.0 – Alternative ZKA Sicherheitsverfahren:
Dient der Kennzeichnung des jeweiligen Verfahrens in Verbindung mit dem Ge-
schäftsvorfall HKAZS
Codierung:
 Code        Segment                                            Bedeutung
 1           Sicherheitsverfahren HBCI:                         Non-Repudiation of
             - Signaturkopf                                     Origin, für RAH (NRO)
 2           Sicherheitsverfahren HBCI:                         Message Origin Authen-
             - Signaturkopf                                     tication, für RAH und
                                                                DDV (AUT)
 4           Sicherheitsverfahren HBCI:                         Encryption, Verschlüsse-
             - Verschlüsselungskopf                             lung und evtl. Komprimie-
                                                                rung (ENC)
 811         Alternative ZKA Sicherheitsverfahren:              Fortgeschrittene Elektro-
             - Signaturkopf bei HKAZS,                          nische Signatur („AUT-
             - HIAZSS Verfahrensparameter                       Signatur“) mit Secoder
                                                                ohne Institutssignatur
 900         Sicherheitsverfahren PIN/TAN:                      1. konkretes Zwei-Schritt-
             - Signaturkopf bei HKTAN,                          TAN-Verfahren
             - HITANS Verfahrensparameter
               Zwei-Schritt-Verfahren
 901         Sicherheitsverfahren PIN/TAN:                      2. konkretes Zwei-Schritt-
             - Signaturkopf bei HKTAN,                          Verfahren
             - HITANS Verfahrensparameter
```

## [Seite 147](FinTS_3.0_Security_PINTAN.pdf#page=147)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                   Stand:             Seite:
Abschnitt:    Sonstige                                                  10.07.2020            147
```

```text
             Zwei-Schritt-Verfahren
...
996         Sicherheitsverfahren PIN/TAN:                97. konkretes Zwei-
            - Signaturkopf bei HKTAN,                    Schritt-Verfahren
            - HITANS Verfahrensparameter
              Zwei-Schritt-Verfahren
997         Sicherheitsverfahren PIN/TAN:                98. konkretes Zwei-
            - Signaturkopf bei HKTAN,                    Schritt-Verfahren
            - HITANS Verfahrensparameter
              Zwei-Schritt-Verfahren
998         Sicherheitsverfahren PIN/TAN:                Daten im Klartext (nur in
            - Verschlüsselungskopf                       Verbindung mit TLS er-
                                                         laubt)
999         Signaturkopf                                 Klassisches Ein-Schritt-
                                                         Verfahren
```

Die Werte 900 bis 997 und 999 werden auch im Rahmen der Rückmeldung mit Code 3920 „Zugelassene Ein- und Zwei-Schritt-Verfahren für Benutzer“ als Rückmeldungsparameter P1 bis P10 verwendet.

```text
Typ:                    DE
Format:                 code
Länge:                  ..3
Version:                2
```

```text
Sicherheitsprofil Banken-Signatur bei HITAN
      Information, ob das Kreditinstitut beim Zwei-Schritt-Verfahren die Absiche-
      rung der Kreditinstitutsantwort HITAN mittels Banken-Signatur zulässt und
      wenn ja, welches Sicherheitsprofil zugelassen ist. Dieser Parameter wird aus
      Kompatibilitätsgründen ausschließlich bei HITAN in Segmentversion=1 ver-
      wendet und entfällt ab Segmentversion=2 ersatzlos, da die Unterstützung
      der Banken-Signatur durch ein Institut außerhalb des FinTS-Protokolls gere-
      gelt wird.
        Codierung:
        0:   Banken-Signatur von HITAN nicht erlaubt
        1:   RDH-1 (wird in FinTS V3.0 nicht verwendet)
        2:   RDH-2 (in FinTS V3.0)
```

```text
Typ:                    DE
Format:                 code
Länge:                  1
Version:                1
```

SMS-Abbuchungskonto

Zahlungsverkehrskontoverbindung, die für die Abbuchung von SMS-Kosten herangezogen werden soll.

## [Seite 148](FinTS_3.0_Security_PINTAN.pdf#page=148)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           148         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                    DEG
Format:                 kti
Länge:                  #
Version:                1
```

SMS-Abbuchungskonto erforderlich

Parameter, der angibt, ob eine Zahlungsverkehrskontoverbindung für die Abbuchung von SMS-Kosten angegeben werden muss. Die Belastung von SMS-Kosten durch das Institut wird unabhängig von dem Vorhandensein einer Kontoverbindung z. B. kundenindividuell geregelt.

Das Element wird in Basisfunktionen verwendet, die nur eine J/N Entscheidung benötigen.

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version                 1
```

SMS-Abbuchungskonto erforderlich

Parameter, der angibt, ob eine Zahlungsverkehrskontoverbindung für die Abbuchung von SMS-Kosten angegeben werden kann oder muss. Die Belastung von SMS-Kosten durch das Institut wird unabhängig von dem Vorhandensein einer Kontoverbindung z. B. kundenindividuell geregelt.

Das Element in der Version #2 ermöglicht eine detailliertere Steuerung der Belegung. Es wird z. B. in HKTAN ab Segmentversion #5 eingesetzt.

Codierung:

0: SMS-Abbuchungskonto darf nicht angegeben werden 1: SMS-Abbuchungskonto kann angegeben werden 2: SMS-Abbuchungskonto muss angegeben werden

```text
Typ:                    DE
Format:                 code
Länge:                  1
Version:                2
```

Status

Gibt an, in welchem Status sich ein TAN-Medium befindet.

Codierung:

1: Aktiv 2: Verfügbar 3: Aktiv Folgekarte 4: Verfügbar Folgekarte

## [Seite 149](FinTS_3.0_Security_PINTAN.pdf#page=149)

```text
Financial Transaction Services (FinTS)                          Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                 3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                   Stand:             Seite:
Abschnitt:    Sonstige                                                  10.07.2020            149
```

```text
Typ:                    DE
Format:                 code
Länge:                  1
Version:                1
```

T

TAN

(Transaktionsnummer) One-Time-Passwort zur Freigabe von Transaktionen beim PIN/TAN-Verfahren. Das Format einer TAN ist kreditinstitutsindividuell.

Die maximale Länge der TAN kann das Kreditinstitut im Segment HIPINS angeben. Das DE TAN darf beim Zwei-Schritt-Verfahren bei TAN-Prozess=2 ausschließlich in Verbindung mit dem Geschäftsvorfall HKTAN belegt werden. Ansonsten wird der Inhalt ignoriert und die TAN vom Institut entwertet.

```text
Typ:                    DE
Format:                 an
Länge:                  ..99
Version:                1
```

TAN erforderlich

Es wird angegeben, ob beim Einreichen des Geschäftsvorfalles je vorhandener Signatur eine TAN angegeben werden muss oder nicht.

```text
Typ:                    DE
Format:                 jn
Länge:                  #
Version:                1
```

```text
TAN-Einsatzoption
      Es werden die Möglichkeiten festgelegt, die ein Kunde hat, wenn er für
      PIN/TAN parallel mehrere TAN-Medien zur Verfügung hat.
       Codierung:
       0:     Kunde kann alle „aktiven“ Medien parallel nutzen
       1:     Kunde kann genau ein Medium (z. B. ein Mobiltelefon oder einen
              TAN-Generator) zu einer Zeit nutzen
       2:     Kunde kann ein Mobiltelefon und einen TAN-Generator parallel nutzen
```

```text
Typ:                    DE
Format:                 code
Länge:                  1
Version:                1
```

TAN-Information, Segmentversion #1

Informationen zu einer TAN der TAN-Liste.

## [Seite 150](FinTS_3.0_Security_PINTAN.pdf#page=150)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           150         10.07.2020   Abschnitt: Sonstige
```

```text
Nr. Name                     Ver- Typ For- Län- Sta- An- Restriktionen
                             sion     mat ge    tus zahl
 1 TAN-Verbrauchs-             1  DE code ..2    M    1
   kennzeichen
 2 TAN-Verbrauchs-             1    DE     an    ..99    C      1    O: TAN-
   erläuterung                                                       Verbrauchskenn-
                                                                     zeichen = 99
                                                                     N: sonst
 3 TAN                         1    DE     an    ..99    C      1    O: TAN wurde
                                                                     verbraucht
                                                                     N: sonst
 4 TAN-                        1    DE     dat    #      C      1    O: TAN wurde
   Verbrauchsdatum                                                   verbraucht
                                                                     N: sonst
 5 TAN-                        1    DE     tim    #      C      1    O: TAN wurde
   Verbrauchsuhrzeit                                                 verbraucht und
                                                                     Verbrauchsdatum
                                                                     angegeben
                                                                     N: sonst
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  1
```

TAN-Information, Segmentversion #2

Informationen zu einer TAN.

```text
Nr. Name                     Ver- Typ For- Län- Sta- An- Restriktionen
                             sion     mat ge    tus zahl
 1 TAN-Verbrauchs-             1  DE code ..2    M    1
   kennzeichen
 2 TAN-Verbrauchs-             1    DE     an    ..99    C      1    O: TAN-
   erläuterung                                                       Verbrauchskenn-
                                                                     zeichen = 99
                                                                     N: sonst
 3 TAN                         1    DE     an    ..99    O      1
```

```text
4 TAN-                        1    DE     dat    #      O      1
  Verbrauchsdatum
```

```text
5 TAN-                        1    DE     tim    #      C      1    O: Verbrauchs-
  Verbrauchsuhrzeit                                                 datum angegeben
                                                                    N: sonst
```

```text
6 Entgelte-                   1   DEG     kti    #      O      1
  Abbuchungskonto
7 Transaktionskonto           1   DEG     kti    #      O      1
```

## [Seite 151](FinTS_3.0_Security_PINTAN.pdf#page=151)

```text
Financial Transaction Services (FinTS)                      Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN             3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                               Stand:             Seite:
Abschnitt:    Sonstige                                              10.07.2020            151
```

```text
Typ:                    DEG
Format:
Länge:
Version:                2
```

```text
TAN-Medium-Art, Elementversion #1
     dient der Klassifizierung der gesamten dem Kunden zugeordneten TAN-
     Medien. Bei Geschäftsvorfällen zum Management des TAN-Generators kann
     aus diesen nach folgender Codierung selektiert werden.
        Codierung:
        0:   Alle
        2:   Aktiv
        3:   Verfügbar
```

```text
Typ:                    DE
Format:                 code
Länge:                  1
Version:                1
```

```text
TAN-Medium-Art, Elementversion #2
     dient der Klassifizierung der gesamten dem Kunden zugeordneten TAN-
     Medien. Bei Geschäftsvorfällen zum Management des TAN-Generators kann
     aus diesen nach folgender Codierung selektiert werden.
        Codierung:
        0:   Alle
        1:   Aktiv
        2:   Verfügbar
```

```text
Typ: DE
Format:                 code
Länge:                  1
Version:                2
```

```text
TAN-Medium-Klasse, Elementversion #1
     dient der Klassifizierung der möglichen TAN-Medien. Bei Geschäftsvorfällen
     zum Management der TAN-Medien kann aus diesen nach folgender Codie-
     rung selektiert werden.
        Codierung:
        L:   Liste
        G: TAN-Generator
        M: Mobiltelefon mit mobileTAN
```

## [Seite 152](FinTS_3.0_Security_PINTAN.pdf#page=152)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           152         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DE
Format:                   code
Länge:                    1
Version:                  1
```

```text
TAN-Medium-Klasse, Elementversion #2
     dient der Klassifizierung der möglichen TAN-Medien. Bei Geschäftsvorfällen
     zum Management der TAN-Medien kann aus diesen nach folgender Codie-
     rung selektiert werden.
       Codierung:
       L:   Liste
       G: TAN-Generator
       M: Mobiltelefon mit mobileTAN
       S: Secoder
```

```text
Typ:                      DE
Format:                   code
Länge:                    1
Version:                  2
```

```text
TAN-Medium-Klasse, Elementversion #3
     dient der Klassifizierung der möglichen TAN-Medien. Bei Geschäftsvorfällen
     zum Management der TAN-Medien kann aus diesen nach folgender Codie-
     rung selektiert werden.
       Codierung:
       A: Alle Medien
       L:   Liste
       G: TAN-Generator
       M: Mobiltelefon mit mobileTAN
       S: Secoder
```

```text
Typ: DE
Format:                   code
Länge:                    1
Version:                  3
```

```text
TAN-Medium-Klasse, Elementversion #4
     dient der Klassifizierung der möglichen TAN-Medien. Bei Geschäftsvorfällen
     zum Management der TAN-Medien kann aus diesen nach folgender Codie-
     rung selektiert werden.
       Codierung:
       A: Alle Medien
       L:   Liste
       G: TAN-Generator
       M: Mobiltelefon mit mobileTAN
```

## [Seite 153](FinTS_3.0_Security_PINTAN.pdf#page=153)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                          Stand:             Seite:
Abschnitt:    Sonstige                                                         10.07.2020            153
```

S: Secoder B: Bilateral vereinbart

```text
Typ: DE
Format:                 code
Länge:                  1
Version:                4
```

TAN-Medium-Liste, Elementversion #1

Informationen zu Art und Parametrisierung von TAN-Medien. Als TAN-Medien werden sowohl TAN-Listen als auch ZKA-TAN-Generatoren / Karten bezeichnet.

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 1 TAN-Generator /        1  DE   an   1    M    1 G, L
   Liste
 2 Status                  1      DE   code    1     M     1    1, 2, 3, 4
```

```text
3 Kartennummer            1      DE    Id     #     C     1    M: DE „TAN-
                                                               Generator / Lis-
                                                               te“=“G“
                                                               N: sonst
4 Kartenfolgenum-         1      DE    Id     #     C     1    M: DE „TAN-
  mer                                                          Generator / Lis-
                                                               te“=“G“
                                                               N: sonst
5 TAN-                    1      DE   an     ..20   C     1    M: DE „TAN-
  Listennummer                                                 Generator / Liste“=“L“
                                                               N: sonst
```

```text
6 Anzahl freie TANs       1      DE   num    ..3    O     1
7 Letzte Benutzung        1      DE    dat    8     O     1
8 Freigeschaltet am       1      DE    dat    8     O     1
```

```text
Typ:                    DEG
Format:
Länge:
Version:                1
```

TAN-Medium-Liste, Elementversion #2

Informationen zu Art und Parametrisierung von TAN-Medien. Als TAN-Medien werden sowohl TAN-Listen als auch ZKA-TAN-Generatoren / Karten oder Mobiltelefone bezeichnet.

## [Seite 154](FinTS_3.0_Security_PINTAN.pdf#page=154)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           154         10.07.2020   Abschnitt: Sonstige
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 TAN-Medium-              1  DE code 1      M    1 G, L, M
   Klasse
 2 Status                  1     DE    code    1     M      1    1, 2, 3, 4
```

```text
3 Kartennummer            1     DE     id     #      C     1    M: DE „TAN-Medium-
                                                                Klasse“=“G“
                                                                N: sonst
4 Kartenfolgenum-         1     DE     id     #      C     1    M: DE „TAN-Medium-
  mer                                                           Klasse“=“G“
                                                                N: sonst
5 Kartenart               1     DE    num     ..2    C     1    O: DE „TAN-
                                                                Generator/-Liste“=“G“
                                                                und DE „Eingabe
                                                                Kartenart zulässig“
                                                                (BPD) = „J“
                                                                N: sonst
6 Kontoverbindung         3    DEG     ktv    #      C     1    O: DE „TAN-
  Auftraggeber                                                  Generator/-Liste“=“G“
                                                                N: sonst
7 gültig ab               1     DE     dat    #      C     1    O: DE „TAN-
                                                                Generator/-Liste“=“G“
                                                                N: sonst
8 gültig bis              1     DE     dat    #      C     1    O: DE „TAN-
                                                                Generator/-Liste“=“G“
                                                                N: sonst
9 TAN-                    1     DE     an    ..20    C     1    M: DE „TAN-Medium-
  Listennummer                                                  Klasse“=“L“
                                                                N: sonst
```

```text
10 Bezeichnung des         1     DE     an    ..32    C     1    M: DE „TAN-Medium-
   TAN-Mediums                                                   Klasse“=“M“
                                                                 O: sonst
11 SMS-                    1    DEG     kti    #      C     1    O: DE „TAN-Medium-
   Abbuchungskonto                                               Klasse“=“M“
                                                                 N: sonst
12 Anzahl freie TANs       1     DE    num     ..3    O     1
13 Letzte Benutzung        1     DE     dat     8     O     1
14 Freigeschaltet am       1     DE     dat     8     O     1
```

## [Seite 155](FinTS_3.0_Security_PINTAN.pdf#page=155)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                          Stand:             Seite:
Abschnitt:    Sonstige                                                         10.07.2020            155
```

```text
Typ:                    DEG
Format:
Länge:
Version:                2
```

TAN-Medium-Liste, Elementversion #3

Informationen zu Art und Parametrisierung von TAN-Medien. Als TAN-Medien werden sowohl TAN-Listen als auch ZKA-TAN-Generatoren / Karten oder Mobiltelefone bezeichnet.

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 1 TAN-Medium-            2  DE code 1      M    1 G, L, M, S
   Klasse
 2 Status                  1      DE   code    1     M     1    1, 2, 3, 4
```

```text
3 Kartennummer            1      DE    Id     #     C     1    M: DE „TAN-Medium-
                                                               Klasse“=“G“
                                                               N: sonst
4 Kartenfolgenum-         1      DE    Id     #     C     1    M: DE „TAN-Medium-
  mer                                                          Klasse“=“G“
                                                               N: sonst
5 Kartenart               1      DE   num    ..2    C     1    O: DE „TAN-
                                                               Generator/-Liste“=“G“
                                                               und DE „Eingabe
                                                               Kartenart zulässig“
                                                               (BPD) = „J“
                                                               N: sonst
6 Kontoverbindung         3   DEG     ktv     #     C     1    O: DE „TAN-
  Auftraggeber                                                 Generator/-Liste“=“G“
                                                               N: sonst
7 gültig ab               1      DE   dat     #     C     1    O: DE „TAN-
                                                               Generator/-Liste“=“G“
                                                               N: sonst
8 gültig bis              1      DE   dat     #     C     1    O: DE „TAN-
                                                               Generator/-Liste“=“G“
                                                               N: sonst
9 TAN-                    1      DE   an     ..20   C     1    M: DE „TAN-Medium-
  Listennummer                                                 Klasse“=“L“
                                                               N: sonst
```

```text
10 Bezeichnung des         1      DE   an     ..32   C     1    M: DE „TAN-Medium-
   TAN-Mediums                                                  Klasse“=“M“
                                                                O: sonst
11 Mobiltelefonnum-        1      DE   an     ..35   C     1    M: DE „TAN-Medium-
   mer verschleiert                                             Klasse“=“M“
                                                                N: sonst
12 SMS-                    1   DEG      kti    #     C     1    O: DE „TAN-Medium-
   Abbuchungskonto                                              Klasse“=“M“
                                                                N: sonst
13 Anzahl freie TANs       1      DE   num    ..3    O     1
14 Letzte Benutzung        1      DE    dat    8     O     1
15 Freigeschaltet am       1      DE    dat    8     O     1
```

## [Seite 156](FinTS_3.0_Security_PINTAN.pdf#page=156)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           156         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  3
```

TAN-Medium-Liste, Elementversion #4

Informationen zu Art und Parametrisierung von TAN-Medien. Als TAN-Medien werden sowohl TAN-Listen als auch ZKA-TAN-Generatoren / Karten oder Mobiltelefone bezeichnet.

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 TAN-Medium-              3  DE code 1      M    1 A, G, L, M, S
   Klasse
 2 Status                    1   DE    code    1     M      1    1, 2, 3, 4
```

```text
3 Kartennummer              1   DE     Id     #      C     1    M: DE „TAN-Medium-
                                                                Klasse“=“G“
                                                                N: sonst
4 Kartenfolgenum-           1   DE     Id     #      C     1    M: DE „TAN-Medium-
  mer                                                           Klasse“=“G“
                                                                N: sonst
5 Kartenart                 1   DE    num     ..2    C     1    O: DE „TAN-
                                                                Generator/-Liste“=“G“
                                                                und DE „Eingabe
                                                                Kartenart zulässig“
                                                                (BPD) = „J“
                                                                N: sonst
6 Kontoverbindung           3   DEG    ktv    #      C     1    O: DE „TAN-
  Auftraggeber                                                  Generator/-Liste“=“G“
                                                                N: sonst
7 gültig ab                 1   DE     dat    #      C     1    O: DE „TAN-
                                                                Generator/-Liste“=“G“
                                                                N: sonst
8 gültig bis                1   DE     dat    #      C     1    O: DE „TAN-
                                                                Generator/-Liste“=“G“
                                                                N: sonst
9 TAN-                      1   DE     an    ..20    C     1    M: DE „TAN-Medium-
  Listennummer                                                  Klasse“=“L“
                                                                N: sonst
```

```text
10 Bezeichnung des           1   DE     an    ..32    C     1    M: DE „TAN-Medium-
   TAN-Mediums                                                   Klasse“=“M“
                                                                 O: sonst
11 Mobiltelefonnum-          1   DE     an    ..35    C     1    O: DE „TAN-Medium-
   mer verschleiert                                              Klasse“=“M“
                                                                 N: sonst
12 Mobiltelefonnum-          1   DE     an    ..35    C     1    O: DE „TAN-Medium-
   mer                                                           Klasse“=“M“
                                                                 N: sonst
13 SMS-                      1   DEG    kti    #      C     1    O: DE „TAN-Medium-
   Abbuchungskonto                                               Klasse“=“M“
```

## [Seite 157](FinTS_3.0_Security_PINTAN.pdf#page=157)

```text
Financial Transaction Services (FinTS)                                Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                       3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                         Stand:             Seite:
Abschnitt:    Sonstige                                                        10.07.2020            157
```

```text
                                                               N: sonst
14 Anzahl freie TANs        1     DE   num    ..3   O     1
15 Letzte Benutzung         1     DE    dat    8    O     1
16 Freigeschaltet am        1     DE    dat    8    O     1
```

```text
Typ:                     DEG
Format:
Länge:
Version:                 4
```

TAN-Medium-Liste, Elementversion #5

Informationen zu Art und Parametrisierung von TAN-Medien. Als TAN-Medien werden sowohl TAN-Listen als auch DK-TAN-Generatoren / Karten oder Mobiltelefone sowie bilateral vereinbarte Medien bezeichnet.

Wird das Datenelement „TAN-Medium-Klasse“ mit „B“ (bilateral vereinbart) belegt, so muss im Element „Sicherheitsfunktion, kodiert“ die entsprechende Sicherheitsfunktion in der DEG „Verfahrensparameter Zwei-Schritt-Verfahren“ referenziert werden.

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
 1 TAN-Medium-            4  DE code 1      M    1 A, G, L, M, S, B
   Klasse
 2 Status                   1     DE   code   1     M     1    1, 2, 3, 4
```

```text
3 Sicherheitsfunkti-       2     DE   num    3     C     1    M: DE „TAN-Medium-
  on, kodiert                                                 Klasse“=“B“
                                                              N: sonst
4 Kartennummer             1     DE    Id    #     C     1    M: DE „TAN-Medium-
                                                              Klasse“=“G“
                                                              N: sonst
5 Kartenfolgenum-          1     DE    Id    #     C     1    M: DE „TAN-Medium-
  mer                                                         Klasse“=“G“
                                                              N: sonst
6 Kartenart                1     DE   num    ..2   C     1    O: DE „TAN-
                                                              Generator/-Liste“=“G“
                                                              und DE „Eingabe
                                                              Kartenart zulässig“
                                                              (BPD) = „J“
                                                              N: sonst
7 Kontoverbindung          3   DEG    ktv    #     C     1    O: DE „TAN-
  Auftraggeber                                                Generator/-Liste“=“G“
                                                              N: sonst
8 gültig ab                1     DE   dat    #     C     1    O: DE „TAN-
                                                              Generator/-Liste“=“G“
                                                              N: sonst
```

## [Seite 158](FinTS_3.0_Security_PINTAN.pdf#page=158)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           158         10.07.2020   Abschnitt: Sonstige
```

```text
 9 gültig bis                1   DE     dat    #      C     1    O: DE „TAN-
                                                                 Generator/-Liste“=“G“
                                                                 N: sonst
10 TAN-                      1   DE     an    ..20    C     1    M: DE „TAN-Medium-
   Listennummer                                                  Klasse“=“L“
                                                                 N: sonst
```

```text
11 Bezeichnung des           1   DE     an    ..32    C     1    M: DE „TAN-Medium-
   TAN-Mediums                                                   Klasse“=“M“
                                                                 O: sonst
12 Mobiltelefonnum-          1   DE     an    ..35    C     1    O: DE „TAN-Medium-
   mer verschleiert                                              Klasse“=“M“
                                                                 N: sonst
13 Mobiltelefonnum-          1   DE     an    ..35    C     1    O: DE „TAN-Medium-
   mer                                                           Klasse“=“M“
                                                                 N: sonst
14 SMS-                      1   DEG    kti    #      C     1    O: DE „TAN-Medium-
   Abbuchungskonto                                               Klasse“=“M“
                                                                 N: sonst
15 Anzahl freie TANs         1   DE    num     ..3    O     1
16 Letzte Benutzung          1   DE     dat     8     O     1
17 Freigeschaltet am         1   DE     dat     8     O     1
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  5
```

TAN-Prozess

Beim Zwei-Schritt-Verfahren werden die notwendigen Prozess-Schritte mittels des Geschäftsvorfalls HKTAN durchgeführt. Dieser unterstützt flexibel vier unterschiedliche Ausprägungen für die beiden Prozessvarianten für Zwei-Schritt-Verfahren, wobei die TAN-Prozesse 3 und 4 nicht isoliert und nur in Verbindung mit TAN-Prozess=2 auftreten können. Der TAN-Prozess wird wie folgt kodiert:

Codierung:

Prozessvariante 1:

TAN-Prozess=1:

Im ersten Schritt wird der Auftrags-Hashwert über den Geschäftsvorfall HKTAN mitgeteilt, im zweiten Schritt erfolgt nach Ermittlung der TAN aus der zurückgemeldeten Challenge die Einreichung des eigentlichen Auftrags inklusive der TAN über das normale Auftragssegment.

Abfolge der Segmente am Beispiel HKCCS:

1. Schritt: HKTAN ⬄ HITAN 2. Schritt: HKCCS ⬄ HIRMS zu HKCCS

## [Seite 159](FinTS_3.0_Security_PINTAN.pdf#page=159)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                  Stand:             Seite:
Abschnitt:    Sonstige                                                 10.07.2020            159
```

Prozessvariante 2:

Im ersten Schritt wird der Auftrag komplett über das normale Auftragssegment eingereicht, jedoch ohne Übermittlung der TAN. Im zweiten Schritt erfolgt nach Ermittlung der TAN aus der zurückgemeldeten Challenge die Einreichung der TAN über den Geschäftsvorfall HKTAN.

Abfolge der Segmente am Beispiel HKCCS:

Schritt 1: HKCCS und HKTAN ⬄ HITAN Schritt 2: HKTAN ⬄ HITAN und HIRMS zu HICCS

TAN-Prozess=2:

kann nur im zweiten Schritt auftreten. Er dient zur Übermittlung der TAN mittels HKTAN, nachdem der Auftrag selbst zuvor bereits mit TAN-Prozess=3 oder 4 eingereicht wurde. Dieser Geschäftsvorfall wird mit HITAN, TAN-Prozess=2 beantwortet.

TAN-Prozess=3:

kann nur im ersten Schritt bei Mehrfach-TANs für die zweite und ggf.

dritte TAN auftreten. Hierdurch wird die Einreichung eingeleitet, wenn zeitversetzte Einreichung von Mehrfach-TANs erlaubt ist.

TAN-Prozess=4:

kann nur im ersten Schritt auftreten. Hiermit wird das Zwei-Schritt-Verfahren nach Prozessvariante 2 für die erste TAN eingeleitet. HKTAN wird zusammen mit dem Auftragssegment übertragen und durch HITAN mit TAN-Prozess=4 beantwortet. TAN-Prozess=4 wird auch beim Geschäftsvorfall „Prüfen / Verbrennen von TANs“ eingesetzt.

```text
Typ:                    DE
Format:                 code
Länge:                  1
Version:                1
```

TAN-Prozess

Beim Zwei-Schritt-Verfahren werden die notwendigen Prozess-Schritte mittels des Geschäftsvorfalls HKTAN durchgeführt. Dieser unterstützt flexibel vier unterschiedliche Ausprägungen für die beiden Prozessvarianten für Zwei-Schritt-Verfahren, wobei die TAN-Prozesse 3 und 4 nicht isoliert und nur in Verbindung mit TAN-Prozess=2 auftreten können. Der TAN-Prozess wird wie folgt kodiert:

Codierung:

Prozessvariante 1:

TAN-Prozess=1:

Im ersten Schritt wird der Auftrags-Hashwert über den Geschäftsvorfall HKTAN mitgeteilt, im zweiten Schritt erfolgt nach Ermittlung der TAN aus der zurückgemeldeten Challenge die Einreichung des eigentlichen Auftrags inklusive der TAN über das normale Auftragssegment.

Abfolge der Segmente am Beispiel HKCCS:

1. Schritt: HKTAN ⬄ HITAN 2. Schritt: HKCCS ⬄ HIRMS zu HKCCS

## [Seite 160](FinTS_3.0_Security_PINTAN.pdf#page=160)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           160         10.07.2020   Abschnitt: Sonstige
```

Prozessvariante 2:

Im ersten Schritt wird der Auftrag komplett über das normale Auftragssegment eingereicht, jedoch ohne Übermittlung der TAN. Im zweiten Schritt erfolgt nach Ermittlung der TAN aus der zurückgemeldeten Challenge die Einreichung der TAN über den Geschäftsvorfall HKTAN.

Im Decoupled-Verfahren werden nach dem ersten Schritt Statusabfragen der vom Kunden auf einem anderen Gerät zu tätigenden Sicherheitsfreigabe eingeschoben.

Abfolge der Segmente am Beispiel HKCCS:

Schritt 1: HKCCS und HKTAN ⬄ HITAN (Schritt Statusabfrage (n-fach): HKTAN ⬄ HITAN beim Decoupled-Verfahren) Schritt 2 (und letzte Statusabfrage beim Decoupled-Verfahren): HKTAN ⬄ HITAN und HIRMS zu HICCS

TAN-Prozess=2:

kann nur im zweiten Schritt auftreten. Er dient zur Übermittlung der TAN mittels HKTAN, nachdem der Auftrag selbst zuvor bereits mit TAN-Prozess=3 oder 4 eingereicht wurde. Dieser Geschäftsvorfall wird mit HITAN, TAN-Prozess=2 beantwortet.

TAN-Prozess=3:

kann nur im ersten Schritt bei Mehrfach-TANs für die zweite und ggf.

dritte TAN auftreten. Hierdurch wird die Einreichung eingeleitet, wenn zeitversetzte Einreichung von Mehrfach-TANs erlaubt ist.

TAN-Prozess=4:

kann nur im ersten Schritt auftreten. Hiermit wird das Zwei-Schritt-Verfahren nach Prozessvariante 2 für die erste TAN eingeleitet. HKTAN wird zusammen mit dem Auftragssegment übertragen und durch HITAN mit TAN-Prozess=4 beantwortet. TAN-Prozess=4 wird auch beim Geschäftsvorfall „Prüfen / Verbrennen von TANs“ eingesetzt.

TAN-Prozess=S:

kann nur nach dem ersten Schritt auftreten. Er dient im Decoupled-Verfahren der Statusabfrage der vom Kunden zu tätigenden Sicherheitsfreigabe auf einem anderen Gerät mittels HKTAN. Dieser Geschäftsvorfall wird mit HITAN, TAN-Prozess=S beantwortet.

```text
Typ:                      DE
Format:                   code
Länge:                    1
Version:                  2
```

TAN-Verbrauchsdatum

Datum, an dem die TAN verbraucht wurde.

## [Seite 161](FinTS_3.0_Security_PINTAN.pdf#page=161)

```text
Financial Transaction Services (FinTS)                      Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN             3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                               Stand:             Seite:
Abschnitt:    Sonstige                                              10.07.2020            161
```

```text
Typ:                    DE
Format:                 dat
Länge:                  #
Version:                1
```

TAN-Verbrauchserläuterung

Freitextliche Erläuterung zum Geschäftsvorfall, für den die TAN verbraucht wurde.

```text
Typ:                    DE
Format:                 an
Länge:                  ..99
Version:                1
```

## [Seite 162](FinTS_3.0_Security_PINTAN.pdf#page=162)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           162         10.07.2020   Abschnitt: Sonstige
```

```text
TAN-Verbrauchskennzeichen
     Kennzeichnet, für welchen Zweck eine TAN verbraucht wurde.
       Folgende Codes sind gültig:
       0        noch nicht verbraucht
       1        nicht belegt
       2        PIN-Änderung
       3        Kontosperre aufheben
       4        Aktivieren neuer TAN-Liste
       5        Entwertete TAN (maschinell, z. B. bei TAN-Verbrennen)
       6        Mitteilung mit TAN
       7        Überweisung
       8        Wertpapiertransaktion (Neuanlage/Änderung/Löschung)
       9        Dauerauftrag (Neuanlage/Änderung/Löschung)
       10       Entwertete TAN durch Überschreitung des Zeitlimits
                im Zwei-Schritt-Verfahren
       11       Entwertete TAN durch Überschreitung des Zeitlimits bei
                Mehrfachsignaturen im Zwei-Schritt-Verfahren
       12       Entwertete TAN (z. B. bei falsch beantworteter Challenge)
       20       Lastschriften
       21       Europa-Überweisung
       22       Auslandsüberweisung
       23       Terminüberweisung
       24       Umbuchung
       50 bis
       98       institutsindividuell
       99       Sonstige
```

```text
Typ:                      DE
Format:                   code
Länge:                    ..2
Version:                  1
```

## [Seite 163](FinTS_3.0_Security_PINTAN.pdf#page=163)

```text
Financial Transaction Services (FinTS)                           Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                  3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                    Stand:             Seite:
Abschnitt:    Sonstige                                                   10.07.2020            163
```

TAN-Verbrauchsuhrzeit

Transaktionsnummer in Klarschrift.

```text
Typ:                      DE
Format:                   tim
Länge:                    #
Version:                  1
```

TAN zeitversetzt / dialogübergreifend erlaubt

Angabe, ob beim Zwei-Schritt-Verfahren die zeitversetzte Einreichung von Mehrfach-TANs erlaubt ist. Dies bedeutet, dass ein Zweit-Signierer zu einem späteren Zeitpunkt eine TAN zu einem zuvor eingereichten Auftrag einreichen darf. Voraussetzung ist, dass grundsätzlich die Verwendung von Mehrfach-TANs beim Zwei-Schritt-Verfahren erlaubt ist (vgl. Parameter „Mehrfach-TAN erlaubt“). Der Parameter ist in der vorliegenden Version so zu interpretieren, dass ein Institut je nach Parametrisierung entweder zeitversetzte Eingabe erlaubt, oder nicht – jedoch nicht beide Varianten.

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

```text
TAN Zeit- und Dialogbezug
      Beschreibung der protokolltechnischen Möglichkeiten, die dem Kunden im
      Zusammenhang mit Mehrfach-TANs zur Verfügung stehen. Es wird festge-
      legt, ob die Eingabe der einzelnen TANs zu einem Auftrag durch die unter-
      schiedlichen Benutzer synchron in einem Dialog erfolgen muss oder zeitver-
      setzt in mehreren Dialogen erfolgen kann. Es wird auch festgelegt, ob ein
      Institut nur eines dieser Verfahren oder beide parallel anbietet. Vorausset-
      zung ist, dass grundsätzlich die Verwendung von Mehrfach-TANs beim Zwei-
      Schritt-Verfahren erlaubt ist (vgl. Parameter „Mehrfach-TAN erlaubt“). Bei
      Prozessvariante 1 ist der Parameter immer mit „nicht zutreffend“ zu belegen,
      da hier generell keine zeitversetzte Verarbeitung möglich ist. Dieser Parame-
      ter erweitert den Parameter „TAN zeitversetzt / dialogübergreifend erlaubt“.
        Folgende Codes sind gültig:
        1      TAN nicht zeitversetzt / dialogübergreifend erlaubt
        2      TAN zeitversetzt / dialogübergreifend erlaubt
        3      beide Verfahren unterstützt
        4      nicht zutreffend
```

```text
Typ:                      DE
Format:                   code
Länge:                    1
Version:                  1
```

## [Seite 164](FinTS_3.0_Security_PINTAN.pdf#page=164)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           164         10.07.2020   Abschnitt: Sonstige
```

TAN-Zusatzinformationen

Bei Einsatz des Zwei-Schritt-Verfahrens und Prozessvariante 1 kann ein Kunde bei Einreichung des Auftrags-Hashwerts mit HKTAN eine kundenspezifische Kennung einstellen, um einen Auftrag bei Anforderung der Challenge wieder erkennen zu können.

```text
Typ:                      DE
Format:                   an
Länge:                    ..99
Version:                  1
```

Technische Identifikation TAN-Verfahren

Da das Kundenprodukt die konkreten Zwei-Schritt-Verfahren i. d. R. nicht kennt, stellt die technische Identifikation einen vom Institut zur Verfügung gestellten Schlüsselbegriff dar, der vom Kundenprodukt zur internen Referenzierung des konkreten Zwei-Schritt-Verfahrens verwendet werden kann.

Diese Information dient somit nur der internen Verarbeitung des Kundenproduktes und wird dem Kunden nicht angezeigt.

```text
⮹          Institute sollten die technische Identifikation eines konkre-
           ten Zwei-Schritt-Verfahrens nicht wechseln, um dem Kun-
           denprodukt eine eindeutige Referenzierung zu ermögli-
           chen.
           Die technische Identifikation sollte keine Leerzeichen oder
           Umlaute enthalten. Als Trennzeichen ist nur „_“ (Unter-
           strich) zugelassen.
```

```text
Typ:                      DE
Format:                   id
Länge:                    #
Version:                  1
```

Text zur Belegung der Benutzerkennung

Da in heutigen PIN/TAN-Verfahren i. d. R. keine Benutzerkennungen verwendet werden, kann dem Kunden mit Hilfe dieses Textes mitgeteilt werden, welche Eingabe im Feld „Benutzerkennung“ des Kundenproduktes erwartet wird (z. B. die Kundennummer).

```text
🖳         Kundenprodukte sollten diesen Text z.B. als Vorbelegung
          im Feld „Benutzerkennung“ anzeigen.
```

```text
Typ:                      DE
Format:                   an
Länge:                    ..30
Version:                  1
```

## [Seite 165](FinTS_3.0_Security_PINTAN.pdf#page=165)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                  Stand:             Seite:
Abschnitt:    Sonstige                                                 10.07.2020            165
```

Text zur Belegung der Kunden-ID

Da in heutigen PIN/TAN-Verfahren i.d.R. keine Kunden-IDs verwendet werden, kann dem Kunden mit Hilfe dieses Textes mitgeteilt werden, welche Eingabe im Feld „Kunden-ID“ des Kundenproduktes erwartet wird (z. B. die Kundennummer).

```text
🖳        Kundenprodukte sollten diesen Text z.B. als Vorbelegung
         im Feld „Kunden-ID“ anzeigen.
```

```text
Typ:                    DE
Format:                 an
Länge:                  ..30
Version:                1
```

Text zur Belegung des Rückgabewertes im Zwei-Schritt-Verfahren

Es wird ein Textfeld übergeben, das die Art des geforderten Rückgabewertes beschreibt, z. B. „Challenge“ oder „Index“.

```text
🖳        Kundenprodukte sollten diesen Text als Beschreibung vor
         bzw. in dem Eingabefeld für den Rückgabewert anzeigen.
```

```text
Typ:                    DE
Format:                 an
Länge:                  ..30
Version:                1
```

Transaktionskonto

Zahlungsverkehrskontoverbindung, für die eine mit Entgelten belegte Transaktion durchgeführt wurde. Dies ist z. B. bei einer Überweisung die Auftraggeberkontoverbindung.

```text
Typ:                    DEG
Format:                 kti
Länge:                  #
Version:                1
```

V

Verfahrensbestätigung

Beim Wechsel zwischen unterschiedlichen Zwei-Schritt-Verfahren kann in bestimmten Situationen eine explizite Bestätigung des Kunden erforderlich sein, die als Willenserklärung auch an das Kreditinstitut übermittelt werden muss, um dort mit in die Dokumentation einfließen zu können.

## [Seite 166](FinTS_3.0_Security_PINTAN.pdf#page=166)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           166         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Verfahrensbestätigung erforderlich

Über diesen Parameter wird festgelegt, ob im Fall eines Wechsels zwischen Zwei-Schritt-Verfahren eine explizite Verfahrensbestätigung des Kunden erforderlich ist oder nicht.

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Verfahrensparameter Zwei-Schritt-Verfahren, Elementversion #1

Parametrisierung konkreter Zwei-Schritt-Verfahren.

```text
Nr. Name                      Ver- Typ For- Län- Sta- An- Restriktionen
                              sion     mat ge    tus zahl
 1 Sicherheitsfunktion,         1  DE code ..3    M    1 900, .. , 997
   kodiert
 2 TAN-Prozess                 1    DE    code    1      M      1    1, 2
 3 Technische Identifi-        1    DE     id     #      M      1
   kation TAN-
   Verfahren
 4 Name des Zwei-              1    DE     an    ..30    M      1
   Schritt-Verfahrens
 5 Maximale Länge des          1    DE    num     ..2    M      1
   TAN-Eingabewertes
   im Zwei-Schritt-
   Verfahren
 6 Erlaubtes Format im         1    DE    code    1      M      1
   Zwei-Schritt-
   Verfahren
 7 Text zur Belegung           1    DE     an    ..30    M      1
   des Rückgabewertes
   im Zwei-Schritt-
   Verfahren
 8 Maximale Länge des          1    DE    num     ..3    M      1    1..256
   Rückgabewertes im
   Zwei-Schritt-
   Verfahren
 9 Anzahl unterstützter        1    DE    num     1      O      1
   aktiver TAN-Listen
```

## [Seite 167](FinTS_3.0_Security_PINTAN.pdf#page=167)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                          Stand:             Seite:
Abschnitt:    Sonstige                                                         10.07.2020            167
```

```text
10 4
   Mehrfach-TAN er-          1    DE    jn     #        M      1
   laubt
11 5
   TAN zeitversetzt / di-    1    DE    jn     #        M      1
   alogübergreifend er-
   laubt
```

```text
Typ:                    DEG
Format:
Länge:
Version:                1
```

Verfahrensparameter Zwei-Schritt-Verfahren, Elementversion #2

Parametrisierung konkreter Zwei-Schritt-Verfahren.

```text
Nr. Name                    Ver- Typ For- Län- Sta- An- Restriktionen
                            sion     mat ge    tus zahl
 1 Sicherheitsfunktion,       1  DE code ..3    M    1 900, .. , 997
   kodiert
 2 TAN-Prozess               1    DE   code    1        M      1   1, 2
 3 Technische Identifi-      1    DE    id     #        M      1
   kation TAN-
   Verfahren
 4 Name des Zwei-            1    DE   an     ..30      M      1
   Schritt-Verfahrens
 5 Maximale Länge des        1    DE   num    ..2       M      1
   TAN-Eingabewertes
   im Zwei-Schritt-
   Verfahren
 6 Erlaubtes Format im       1    DE   code    1        M      1
   Zwei-Schritt-
   Verfahren
 7 Text zur Belegung         1    DE   an     ..30      M      1
   des Rückgabewertes
   im Zwei-Schritt-
   Verfahren
 8 Maximale Länge des        2    DE   num    ..3       M      1   1..256
   Rückgabewertes im
   Zwei-Schritt-
   Verfahren
 9 Anzahl unterstützter      1    DE   num     1        O      1
   aktiver TAN-Listen
10 4
   Mehrfach-TAN er-          1    DE    jn     #        M      1
   laubt
11 5
   TAN Zeit- und Dia-        1    DE   code    1        M      1
   logbezug
12 TAN-Listennummer          1    DE   code    1        M      1   0, 2
   erforderlich
13 Auftragsstorno er-        1    DE    jn     #        M      1
   laubt
14 Challenge-Klasse er-      1    DE    jn     #        M      1
   forderlich
15 Challenge-Betrag er-      1    DE    jn     #        M      1
   forderlich
```

## [Seite 168](FinTS_3.0_Security_PINTAN.pdf#page=168)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           168         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  2
```

Verfahrensparameter Zwei-Schritt-Verfahren, Elementversion #3

Parametrisierung konkreter Zwei-Schritt-Verfahren.

```text
Nr. Name                     Ver- Typ For- Län- Sta- An- Restriktionen
                             sion     mat ge    tus zahl
 1 Sicherheitsfunktion,        1  DE code ..3    M    1 900, .. , 997
   kodiert
 2 TAN-Prozess                 1    DE    code    1      M      1    1, 2
 3 Technische Identifi-        1    DE     id     #      M      1
   kation TAN-
   Verfahren
 4 Name des Zwei-              1    DE     an    ..30    M      1
   Schritt-Verfahrens
 5 Maximale Länge des          1    DE    num     ..2    M      1
   TAN-Eingabewertes
   im Zwei-Schritt-
   Verfahren
 6 Erlaubtes Format im         1    DE    code    1      M      1
   Zwei-Schritt-
   Verfahren
 7 Text zur Belegung           1    DE     an    ..30    M      1
   des Rückgabewertes
   im Zwei-Schritt-
   Verfahren
 8 Maximale Länge des          2    DE    num     ..3    M      1    1..256
   Rückgabewertes im
   Zwei-Schritt-
   Verfahren
 9 Anzahl unterstützter        1    DE    num     1      O      1
   aktiver TAN-Listen
10 4
   Mehrfach-TAN er-            1    DE      jn    #      M      1
   laubt
11 5
   TAN Zeit- und Dia-          1    DE    code    1      M      1
   logbezug
12 TAN-Listennummer            1    DE    code    1      M      1    0, 2
   erforderlich
13 Auftragsstorno er-          1    DE      jn    #      M      1
   laubt
14 Challenge-Klasse er-        1    DE      jn    #      M      1
   forderlich
15 Challenge-Betrag er-        1    DE      jn    #      M      1
   forderlich
16 Initialisierungsmodus       1    DE    code    #      M      1    00, 01, 02
17 Bezeichnung des             1    DE    code    1      M      1    0, 2
   TAN-Mediums erfor-
   derlich
18 Anzahl unterstützter        1    DE    num     1      O      1
   aktiver TAN-Medien
```

## [Seite 169](FinTS_3.0_Security_PINTAN.pdf#page=169)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                          Stand:             Seite:
Abschnitt:    Sonstige                                                         10.07.2020            169
```

```text
Typ:                    DEG
Format:
Länge:
Version:                3
```

Verfahrensparameter Zwei-Schritt-Verfahren, Elementversion #4

Parametrisierung konkreter Zwei-Schritt-Verfahren.

```text
Nr. Name                    Ver- Typ For- Län- Sta- An- Restriktionen
                            sion     mat ge    tus zahl
 1 Sicherheitsfunktion,       1  DE code ..3    M    1 900, .. , 997
   kodiert
 2 TAN-Prozess               1    DE   code    1        M      1   1, 2
 3 Technische Identifi-      1    DE    id     #        M      1
   kation TAN-
   Verfahren
 4 ZKA TAN-Verfahren         1    DE   an     ..32      O      1
 5 Version ZKA TAN-          1    DE   an     ..10      O      1
   Verfahren
 6 Name des Zwei-            1    DE   an     ..30      M      1
   Schritt-Verfahrens
 7 Maximale Länge des        1    DE   num    ..2       M      1
   TAN-Eingabewertes
   im Zwei-Schritt-
   Verfahren
 8 Erlaubtes Format im       1    DE   code    1        M      1
   Zwei-Schritt-
   Verfahren
 9 Text zur Belegung         1    DE   an     ..30      M      1
   des Rückgabewertes
   im Zwei-Schritt-
   Verfahren
10 Maximale Länge des        2    DE   num    ..3       M      1   1..256
   Rückgabewertes im
   Zwei-Schritt-
   Verfahren
11 Anzahl unterstützter      1    DE   num     1        O      1
   aktiver TAN-Listen
12 4
   Mehrfach-TAN er-          1    DE    jn     #        M      1
   laubt
13 5
   TAN Zeit- und Dia-        1    DE   code    1        M      1
   logbezug
14 TAN-Listennummer          1    DE   code    1        M      1   0, 2
   erforderlich
15 Auftragsstorno er-        1    DE    jn     #        M      1
   laubt
16 SMS-                      1    DE    jn     #        M      1
   Abbuchungskonto
   erforderlich
17 Challenge-Klasse er-      1    DE    jn     #        M      1
   forderlich
18 Challenge-Betrag er-      1    DE    jn     #        M      1
   forderlich
19 Challenge strukturiert    1    DE    jn     #        M      1
```

## [Seite 170](FinTS_3.0_Security_PINTAN.pdf#page=170)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           170         10.07.2020   Abschnitt: Sonstige
```

```text
20 Initialisierungsmodus       1    DE    code    #      M      1    00, 01, 02
21 Bezeichnung des             1    DE    code    1      M      1    0, 1, 2
   TAN-Mediums erfor-
   derlich
22 Anzahl unterstützter        1    DE    num     1      O      1
   aktiver TAN-Medien
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  4
```

Verfahrensparameter Zwei-Schritt-Verfahren, Elementversion #5

Parametrisierung konkreter Zwei-Schritt-Verfahren.

```text
Nr. Name                     Ver- Typ For- Län- Sta- An- Restriktionen
                             sion     mat ge    tus zahl
 1 Sicherheitsfunktion,        1  DE code ..3    M    1 900, .. , 997
   kodiert
 2 TAN-Prozess                 1    DE    code    1      M      1    1, 2
 3 Technische Identifi-        1    DE     id     #      M      1
   kation TAN-
   Verfahren
 4 ZKA TAN-Verfahren           1    DE     an    ..32    O      1
 5 Version ZKA TAN-            1    DE     an    ..10    O      1
   Verfahren
 6 Name des Zwei-              1    DE     an    ..30    M      1
   Schritt-Verfahrens
 7 Maximale Länge des          1    DE    num     ..2    M      1
   TAN-Eingabewertes
   im Zwei-Schritt-
   Verfahren
 8 Erlaubtes Format im         1    DE    code    1      M      1
   Zwei-Schritt-
   Verfahren
 9 Text zur Belegung           1    DE     an    ..30    M      1
   des Rückgabewertes
   im Zwei-Schritt-
   Verfahren
10 Maximale Länge des          3    DE    num     ..4    M      1    1..2048
   Rückgabewertes im
   Zwei-Schritt-
   Verfahren
11 Anzahl unterstützter        1    DE    num     1      O      1
   aktiver TAN-Listen
12 4
   Mehrfach-TAN er-            1    DE      jn    #      M      1
   laubt
13 5
   TAN Zeit- und Dia-          1    DE    code    1      M      1
   logbezug
14 TAN-Listennummer            1    DE    code    1      M      1    0, 2
   erforderlich
```

## [Seite 171](FinTS_3.0_Security_PINTAN.pdf#page=171)

```text
Financial Transaction Services (FinTS)                                     Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                            3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                              Stand:             Seite:
Abschnitt:    Sonstige                                                             10.07.2020            171
```

```text
15 Auftragsstorno er-        1    DE jn        #          M       1
   laubt
16 SMS-                      2    DE code 1               M       1       0, 1, 2
   Abbuchungskonto
   erforderlich
17 Auftraggeberkonto         1    DE code 1               M       1       0, 2
   erforderlich
18 Challenge-Klasse er-      1    DE jn        #          M       1
   forderlich
19 Challenge strukturiert    1    DE jn   #               M       1
20 Initialisierungsmodus     1    DE code #               M       1       00, 01, 02
21 Bezeichnung des           1    DE code 1               M       1       0, 1, 2
   TAN-Mediums erfor-
   derlich
22 Anzahl unterstützter      1    DE num 1                O       1
   aktiver TAN-Medien
```

```text
Typ:                    DEG
Format:
Länge:
Version:                5
```

Verfahrensparameter Zwei-Schritt-Verfahren, Elementversion #6

Parametrisierung konkreter Zwei-Schritt-Verfahren.

```text
Nr. Name                    Ver- Typ For- Län- Sta- An- Restriktionen
                            sion     mat ge    tus zahl
 1 Sicherheitsfunktion,       1  DE code ..3    M    1 900, .. , 997
   kodiert
 2 TAN-Prozess               1    DE   code        1          M       1   1, 2
 3 Technische Identifi-      1    DE    id         #          M       1
   kation TAN-
   Verfahren
 4 ZKA TAN-Verfahren         1    DE   an      ..32           O       1
 5 Version ZKA TAN-          1    DE   an      ..10           O       1
   Verfahren
 6 Name des Zwei-            1    DE   an      ..30           M       1
   Schritt-Verfahrens
 7 Maximale Länge des        1    DE   num         ..2        M       1
   TAN-Eingabewertes
   im Zwei-Schritt-
   Verfahren
 8 Erlaubtes Format im       1    DE   code        1          M       1
   Zwei-Schritt-
   Verfahren
 9 Text zur Belegung         1    DE   an      ..30           M       1
   des Rückgabewertes
   im Zwei-Schritt-
   Verfahren
10 Maximale Länge des        3    DE   num         ..4        M       1   1..2048
   Rückgabewertes im
   Zwei-Schritt-
   Verfahren
11 4
   Mehrfach-TAN er-          1    DE      jn       #          M       1
```

## [Seite 172](FinTS_3.0_Security_PINTAN.pdf#page=172)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Data-Dictionary
           172         10.07.2020   Abschnitt: Sonstige
```

```text
Nr. Name                      Ver- Typ For- Län- Sta- An- Restriktionen
                              sion     mat ge    tus zahl
     laubt
12   TAN Zeit- und Dia-
       5                       1    DE    code    1      M      1
     logbezug
13   Auftragsstorno er-        1     DE     jn    #      M      1
     laubt
14   SMS-                      2     DE code      1      M      1    0, 1, 2
     Abbuchungskonto
     erforderlich
15   Auftraggeberkonto         1     DE code      1      M      1    0, 2
     erforderlich
16   Challenge-Klasse er-      1     DE     jn    #      M      1
     forderlich
17   Challenge strukturiert    1     DE jn        #      M      1
18   Initialisierungsmodus     1     DE code      #      M      1    00, 01, 02
19   Bezeichnung des           1     DE code      1      M      1    0, 1, 2
     TAN-Mediums erfor-
     derlich
20   Antwort HHD_UC er-        1     DE     jn    #      M      1
     forderlich
21   Anzahl unterstützter      1     DE num       1      O      1
     aktiver TAN-Medien
```

```text
Typ:                      DEG
Format:
Länge:
Version:                  6
```

## [Seite 173](FinTS_3.0_Security_PINTAN.pdf#page=173)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                          Stand:             Seite:
Abschnitt:    Sonstige                                                         10.07.2020            173
```

Verfahrensparameter Zwei-Schritt-Verfahren, Elementversion #7

Parametrisierung konkreter Zwei-Schritt-Verfahren.

```text
Nr. Name                    Ver- Typ For- Län- Sta- An- Restriktionen
                            sion     mat ge    tus zahl
 1 Sicherheitsfunktion,       1  DE code ..3    M    1 900, .. , 997
   kodiert
 2 TAN-Prozess               1    DE   code    1        M      1   1, 2
 3 Technische Identifi-      1    DE    id     #        M      1
   kation TAN-
   Verfahren
 4 DK TAN-Verfahren          1    DE   an     ..32      O      1
 5 Version DK TAN-           1    DE   an     ..10      O      1
   Verfahren
 6 Name des Zwei-            1    DE   an     ..30      M      1
   Schritt-Verfahrens
 7 Maximale Länge des        1    DE   num    ..2       C      1   N: „DK-TAN-
   TAN-Eingabewertes                                               Verfahren“= De-
   im Zwei-Schritt-                                                coupled oder De-
   Verfahren                                                       coupled push
                                                                   M: sonst
 8 Erlaubtes Format im       1    DE   code    1        C      1   N: „DK-TAN-
   Zwei-Schritt-                                                   Verfahren“= De-
   Verfahren                                                       coupled oder De-
                                                                   coupled push
                                                                   M: sonst
 9 Text zur Belegung         1    DE   an     ..30      M      1
   des Rückgabewertes
   im Zwei-Schritt-
   Verfahren
10 Maximale Länge des        3    DE   num    ..4       M      1   1..2048
   Rückgabewertes im
   Zwei-Schritt-
   Verfahren
11 4
   Mehrfach-TAN er-          1    DE    jn     #        M      1
   laubt
12 5
   TAN Zeit- und Dia-        1    DE   code    1        M      1
   logbezug
13 Auftragsstorno er-        1    DE    jn     #        M      1
   laubt
14 SMS-                      2    DE code      1        M      1   0, 1, 2
   Abbuchungskonto
   erforderlich
15 Auftraggeberkonto         1    DE code      1        M      1   0, 2
   erforderlich
16 Challenge-Klasse er-      1    DE    jn     #        M      1
   forderlich
17 Challenge strukturiert    1    DE jn        #        M      1
18 Initialisierungsmodus     1    DE code      #        M      1   00, 01, 02
19 Bezeichnung des           1    DE code      1        M      1   0, 1, 2
   TAN-Mediums erfor-
   derlich
```

## [Seite 174](FinTS_3.0_Security_PINTAN.pdf#page=174)

```text
Kapitel:       Version:              Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020    Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:                Kapitel:     Data-Dictionary
           174         10.07.2020    Abschnitt: Sonstige
```

```text
Nr. Name                Ver- Typ              For- Län- Sta- An- Restriktionen
                        sion                  mat ge    tus zahl
20 Antwort HHD_UC er-     1   DE               jn   #    M    1
   forderlich
21 Anzahl unterstützter   1   DE              num   1     O      1
   aktiver TAN-Medien
22 Maximale Anzahl        1   DE              num   ..3   C      1    M: „DK-TAN-
   Statusabfragen De-                                                 Verfahren“= De-
   coupled                                                            coupled
                                                                      N: sonst
23 Wartezeit vor erster          1       DE num     ..3   C      1    M: „DK-TAN-
   Statusabfrage                                                      Verfahren“= De-
                                                                      coupled
                                                                      N: sonst
24 Wartezeit vor nächs-          1       DE num     ..3   C      1    M: „DK-TAN-
   ter Statusabfrage                                                  Verfahren“= De-
                                                                      coupled
                                                                      N: sonst
25 Manuelle Bestätigung          1       DE    jn   #     C      1    O: „DK-TAN-
   möglich                                                            Verfahren“= De-
                                                                      coupled
                                                                      N: sonst
26 Automatisierte Sta-           1       DE    jn   #     C      1    O: „DK-TAN-
   tusabfragen erlaubt                                                Verfahren“= De-
                                                                      coupled
                                                                      N: sonst
```

```text
Typ:                       DEG
Format:
Länge:
Version:                   7
```

```text
Version ZKA-TAN-Verfahren
      Bei Einsatz eines ZKA TAN Zwei-Schritt-Verfahrens ist hier optional die An-
      gabe einer Versionsbezeichnung möglich.
       Bei folgenden ZKA-Verfahren ist die Angabe der Version zwingend erforder-
       lich; die verbindlichen Werte sind den jeweiligen Spezifikationen bzw. Bele-
       gungsrichtlinien zu entnehmen:
       HHD:              z. B. 1.3.1         (vgl. [HHD-Belegung])
       HHDOPT1: z. B. 1.4                    (vgl. [HHD-Belegung])
```

```text
Typ:                       DE
Format:                    an
Länge:                     ..10
Version:                   1
```

Version DK-TAN-Verfahren

Bei Einsatz eines DK (vormals ZKA) TAN Zwei-Schritt-Verfahrens ist hier optional die Angabe einer Versionsbezeichnung möglich.

## [Seite 175](FinTS_3.0_Security_PINTAN.pdf#page=175)

```text
Financial Transaction Services (FinTS)                             Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                    3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                      Stand:             Seite:
Abschnitt:    Sonstige                                                     10.07.2020            175
```

```text
Bei folgenden DK-Verfahren ist die Angabe der Version zwingend erforder-
lich; die verbindlichen Werte sind den jeweiligen Spezifikationen bzw. Bele-
gungsrichtlinien zu entnehmen:
HHD:           z. B. 1.3.1      (vgl. [HHD-Belegung])
HHDOPT1: z. B. 1.4              (vgl. [HHD-Belegung])
```

```text
Typ:                    DE
Format:                 an
Länge:                  ..10
Version:                1
```

Versionsinfo der chipTAN-Applikation

Nur bei bidirektionalen chipTAN-Verfahren mit Secoder 3: Bestandteil der Antwort auf das Secoder-Kommando „SECODER TRANSMIT HHDUC“.

```text
Typ:                    DE
Format:                 bin
Länge:                  ..256
Version:                1
```

Von Datum

Anfangsdatum eines Zeitraums (s. [Formals], Kap. B.6.3 „Abholauftrag“).

Durch die Eingabe von Von- und Bis-Datum kann ein Zeitraum eingegrenzt werden, für den Informationseinträge vom Kreditinstitut rückzumelden sind.

```text
Typ:                    DE
Format:                 dat
Länge:                  #
Version:                1
```

W

Wartezeit vor erster Statusabfrage

Wartezeit in Sekunden vor der ersten Statusabfrage mittels TAN-Prozess S beim Decoupled-Verfahren.

```text
Typ:                    DE
Format:                 num
Länge:                  ..3
Version:                1
```

Wartezeit vor nächster Statusabfrage

Wartezeit in Sekunden bis zur nächsten Statusabfrage mittels TAN-Prozess S beim Decoupled-Verfahren.

## [Seite 176](FinTS_3.0_Security_PINTAN.pdf#page=176)

```text
Kapitel:          Version:             Financial Transaction Services (FinTS)
               D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:            Stand:               Kapitel:     Data-Dictionary
              176         10.07.2020   Abschnitt: Sonstige
```

```text
Typ:                      DE
Format:                   num
Länge:                    ..3
Version:                  1
```

Weitere TAN folgt

Das Kundenprodukt teilt mit, ob dies die letzte / einzige benötigte TAN für den bereits eingereichten Auftrag ist, oder ob noch mindestens eine weitere TAN eingereicht wird.

```text
🖳         Kundenprodukte können entweder aus der UPD („Anzahl
          benötigter Signaturen“) oder aufgrund eigener Administrati-
          onsfunktionen entscheiden, ob für einen Auftrag noch wei-
          tere TANs benötigt werden.
```

```text
Typ:                      DE
Format:                   jn
Länge:                    #
Version:                  1
```

Z

```text
ZKA TAN-Verfahren
     Es existieren FinTS Zwei-Schritt-Verfahren, die entweder im ZKA standardi-
     siert sind oder deren Rahmenbedingungen für den Einsatz festgelegt sind.
       Folgende Verfahrensbezeichnungen sind gültig:
       HHD               [HHD], [HHD-Belegung]
       HHDUC             [HHD], [HHD-Belegung]
       HHDOPT1           [HHD], [HHD-Belegung], [HHD-Erweiterung]
       mobileTAN         [mobileTAN]
```

```text
Typ:                      DE
Format:                   an
Länge:                    ..32
Version:                  1
```

Zulässige Kartenart

Informationen zu den zulässigen Kartenarten für das An- bzw. Ummelden von TAN-Generatoren (HKTAU).

## [Seite 177](FinTS_3.0_Security_PINTAN.pdf#page=177)

```text
Financial Transaction Services (FinTS)                       Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN              3.0-FV Rel. 2020             D
Kapitel:      Data-Dictionary                                Stand:             Seite:
Abschnitt:    Sonstige                                               10.07.2020            177
```

```text
Typ:                   DE
Format:                num
Länge:                 ..2
Version:               1
```

Zustimmung zur Kontaktaufnahme unterstützt

Über diesen Parameter wird festgelegt, ob das Kreditinstitut die Steuerung der Zustimmung des Kunden zur Kontaktaufnahme unterstützt oder nicht.

```text
Typ:                   DE
Format:                jn
Länge:                 #
Version:               1
```

## [Seite 178](FinTS_3.0_Security_PINTAN.pdf#page=178)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           178         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

### E. ARCHIV: ÄLTERE SEGMENTVERSIONEN

In diesem Abschnitt befinden sich ältere Segmentversionen von HKTAN bzw.

PIN/TAN-Managementgeschäftsvorfällen, die je nach Institut noch angeboten werden.

### E.1 HKTAN für Zwei-Schritt-TAN-Einreichung

### E.1.1 Geschäftsvorfall HKTAN in Segmentversion #1

```text
Die Segmentversion #1 dieses Geschäftsvorfalls wird von Kreditinstituten verwen-
det, die das Zwei-Schritt-Verfahren ohne die Erweiterungen zur Unterstützung der
Challenge-Klasse anbieten. Kreditinstitute können zusätzlich auch die Segmentver-
sion #2 oder höher anbieten.
Realisierung Bank:       verpflichtend in Segmentversion #1 oder höher, falls
                         Geschäftsvorfälle mit PIN/TAN-Absicherung im Zwei-Schritt-
                         Verfahren angeboten werden
Realisierung Kunde: optional
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAN
Bezugssegment:           -
Segmentversion:          1
Sender:                  Kunde
 Nr. Name             Ver- Typ For- Län- Sta- An- Restriktionen
                      sion     mat ge     tus zahl
  1 Segmentkopf         1 DEG              M   1
  2 TAN-Prozess         1  DE code 1       M   1 1, 2, 3, 4
  3 Auftrags-Hashwert   1  DE   bin ..256 C    1 M: bei Auftrags-
                                                   Hashwertverfahren<>0 und
                                                   TAN-Prozess=1
                                                   N: sonst
  4 Auftragsreferenz    1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3
                                                   N: TAN-Prozess=1, 4
  5 TAN-Listennummer    1  DE   an ..20    C   1 M: bei TAN-Prozess=1, 3, 4
                                                   und „Anzahl unterstützter
                                                   aktiver TAN-Listen“ > 1
                                                   O: sonst
  6 Weitere TAN folgt   1  DE   jn    1    C   1 M: bei TAN-Prozess=1, 2
                                                   N: bei TAN-Prozess=3, 4
  7 TAN-                1  DE   an ..99    C   1 O: bei TAN-Prozess=1
    Zusatzinformatio-                              N: bei TAN-Prozess=2, 3, 4
    nen
```

## [Seite 179](FinTS_3.0_Security_PINTAN.pdf#page=179)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                  Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                   10.07.2020            179
```

### ◆ Belegungsrichtlinien

Auftragsreferenz

Als Auftragsreferenz ist derjenige Wert einzustellen, der bei der Auftragseinreichung im Rahmen der Kreditinstitutsrückmeldung mitgeteilt wurde.

```text
TAN-Listennummer
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Listen“ ein Wert > 1 an-
      gegeben, so muss der Kunde z. B. im Falle eines indizierten TAN-Verfahrens
      hier seine für diesen Auftrag zu verwendende TAN-Liste angeben.
```

## [Seite 180](FinTS_3.0_Security_PINTAN.pdf#page=180)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           180         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

### b) Kreditinstitutsrückmeldung

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAN
Bezugssegment:           HKTAN
Segmentversion:          1
Anzahl:                  1
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge     tus zahl
1 Segmentkopf               1 DEG              M   1
2 TAN-Prozess               1  DE code 1       M   1 1, 2, 3, 4
3 Auftrags-Hashwert         1  DE   bin ..256 C    1 M: bei Auftrags-
                                                       Hashwertverfahren<>0 und
                                                       TAN-Prozess=1
                                                       N: sonst
4 Auftragsreferenz          1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3, 4
                                                       O: bei TAN-Prozess=1
5 Challenge                 1  DE   an ..256 C     1 M: bei TAN-Prozess=1, 3, 4
                                                       O: bei TAN-Prozess=2
6 Gültigkeitsdatum          1 DEG              O   1
  und –uhrzeit für
  Challenge
7 TAN-Listennummer          1    DE     an    ..20   C      1   M: bei TAN-Prozess=1, 3, 4
                                                                und „Anzahl unterstützter
                                                                aktiver TAN-Listen“ nicht
                                                                vorhanden
                                                                O: sonst
8 TAN-                      1    DE     an    ..99   C      1   O: bei TAN-Prozess=1
  Zusatzinformatio-                                             N: bei TAN-Prozess=2, 3, 4
  nen
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwert

Es ist der in der Kundennachricht in HKTAN übermittelte Auftrags-Hashwert unverändert einzustellen.

Challenge

Obwohl die Challenge bei Prozessvariante 2 im zweiten Schritt nicht zwingend benötigt wird, sollte sie aus Integritätsgründen trotzdem übertragen werden.

TAN-Listennummer

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Listen“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welche TAN-Liste er z. B. bei Einsatz eines indizierten TAN-Verfahrens verwenden soll.

## [Seite 181](FinTS_3.0_Security_PINTAN.pdf#page=181)

```text
Financial Transaction Services (FinTS)                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                     3.0-FV Rel. 2020              D
Kapitel:      Archiv: Ältere Segmentversionen                       Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                        10.07.2020             181
```

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0010 Auftrag entgegengenommen
9210 Auftrag abgelehnt – Auftragsdaten inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Zwei-Schritt-TAN inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Kein eingereichter Auftrag gefunden
9210 Auftrag abgelehnt – Auftragsreferenz ist unbekannt
9330 TAN-Generator gesperrt. Führen Sie ggf. eine TAN-Gen.-Synchronisation durch
9360 Sperrung der TAN-Liste nach weiteren x Fehlversuchen
9380 Gewähltes Zwei-Schritt-TAN-Verfahren nicht zulässig
9931 Sperrung des Kontos nach x Fehlversuchen
9941 TAN ungültig
9951 Zeitüberschreitung im Zwei-Schritt-Verfahren – TAN ungültig
9953 Nur ein TAN-pflichtiger Auftrag pro Nachricht erlaubt
9954 Mehrfach-TANs nicht erlaubt
9955 Ein-Schritt-TAN-Verfahren nicht zugelassen
9956 Zeitversetzte Eingabe von Mehrfach-TANs nicht erlaubt
9991 TAN bereits verbraucht
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung, Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfallparameter
Kennung:                 HITANS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
 1 Segmentkopf               1 DEG             M    1
 2 Maximale Anzahl           1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen         1    DE    num   1    M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse         1    DE code     1    M      1   0, 1, 2, 3, 4
 5 Parameter Zwei-           1   DEG               M      1
   Schritt-TAN-
   Einreichung
```

### E.1.2 Geschäftsvorfall HKTAN in Segmentversion #2

Die Segmentversion #2 dieses Geschäftsvorfalls wird von Kreditinstituten verwendet, die das Zwei-Schritt-Verfahren inklusive der Erweiterungen zur Unterstützung der Challenge-Klasse anbieten.

## [Seite 182](FinTS_3.0_Security_PINTAN.pdf#page=182)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           182         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

```text
Realisierung Bank:       verpflichtend in mindestens einer Segmentversion,
                         falls Geschäftsvorfälle mit PIN/TAN-Absicherung im
                         Zwei-Schritt-Verfahren angeboten werden
Realisierung Kunde: optional
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAN
Bezugssegment:           -
Segmentversion:          2
Sender:                  Kunde
 Nr. Name             Ver- Typ For- Län- Sta- An- Restriktionen
                      sion     mat ge     tus zahl
 1 Segmentkopf          1 DEG              M   1
 2 TAN-Prozess          1  DE code 1       M   1 1, 2, 3, 4
 3 Auftrags-Hashwert    1  DE   bin ..256 C    1 M: bei Auftrags-
                                                   Hashwertverfahren<>0 und
                                                   TAN-Prozess=1
                                                   N: sonst
 4 Auftragsreferenz     1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3
                                                   O: TAN-Prozess=1, 4
 5 TAN-Listennummer     1  DE   an ..20    C   1 M: bei TAN-Prozess=1, 3, 4
                                                   und „Anzahl unterstützter
                                                   aktiver TAN-Listen“ > 1 und
                                                   „TAN-Listennummer erfor-
                                                   derlich“=2
                                                   O: sonst
 6 Weitere TAN folgt    1  DE   jn    1    C   1 M: bei TAN-Prozess=1, 2
                                                   N: bei TAN-Prozess=3, 4
 7 Auftrag stornieren   1  DE   jn    1    C   1 O: bei TAN-Prozess=2 und
                                                   „Auftragsstorno erlaubt“=J
                                                   N: sonst
 8 Challenge-Klasse     1  DE num ..2      C   1 M: bei TAN-Prozess=1 und
                                                   „Challenge-Klasse erforder-
                                                   lich“=J
                                                   N: sonst
 9 Parameter Challen-   1 DEG              C   1 O: bei TAN-Prozess=1 und
   ge-Klasse                                       „Challenge-Klasse erforder-
                                                   lich“=J
                                                   N: sonst
```

### ◆ Belegungsrichtlinien

Auftragsreferenz

Als Auftragsreferenz ist derjenige Wert einzustellen, der bei der Auftragseinreichung im Rahmen der Kreditinstitutsrückmeldung mitgeteilt wurde.

## [Seite 183](FinTS_3.0_Security_PINTAN.pdf#page=183)

```text
Financial Transaction Services (FinTS)                                  Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                         3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                           Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                            10.07.2020            183
```

Parameter Challenge-Klasse

Die Parameter zur Challenge-Klasse dienen zur Übermittlung von Daten, die bei Prozessvariante 1 im ersten Verfahrensschritt für die weitere Steuerung benötigt werden. Ist das Datenelement „Challenge-Klasse“ belegt, so müssen die Parameter die zur jeweiligen Challenge-Klasse passenden Informationen, z. B. Empfänger-IBAN oder eine Wertpapierkennnummer enthalten.

Ist das Datenelement „Challenge-Betrag erforderlich“ in den BPD mit „J“ belegt, muss bei Vorhandensein einer Betragsinformation im Auftrag dieser Challenge-Betragswert direkt anschließend an die regulären Challenge-Klasse-Parameter als zusätzliche(r) Challenge-Klasse Parameter übermittelt werden. Je nach konkretem Zwei-Schritt-Verfahren muss ggf. auch eine zugehörige Challenge-Betragswährung als weiterer Parameter eingestellt werden.

Hierbei gilt folgende Belegungsvorschrift:

```text
Nr. Name                    Typ For- Län- Sta- An- Restriktionen
                                mat ge    tus zahl
 1 Challenge-               DE   an ..999 M     1
   Betragswert
 2 Challenge-                DE     an   ..999   M      1
   Betragswährung
```

Das alfanumerische DE "Challenge-Betragswert" muss analog der Belegung des abgeleiteten Formats „wrt“ (vgl. [Formals], Kapitel B.4.2) befüllt werden.

Das alfanumerische DE "Challenge-Betragswährung" muss analog der Belegung des abgeleiteten Formats „cur“ (vgl. [Formals], Kapitel B.4.2) befüllt werden. Falls in den Auftragsdaten keine oder keine eindeutige Währung existiert, ist es mit "000" zu befüllen. Weitere Belegungsrichtlinien für Challenge-Betragswert und Challenge-Betragswährung hängen vom verwendeten konkreten Zwei-Schritt-Verfahren ab und sind der dortigen Spezifikation zu entnehmen.

```text
TAN-Listennummer
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Listen“ ein Wert > 1 an-
      gegeben und ist der BPD-Wert für „TAN-Listennummer erforderlich“ = 2, so
      muss der Kunde z. B. im Falle eines indizierten TAN-Verfahrens hier seine
      für diesen Auftrag zu verwendende TAN-Liste angeben.
```

### b) Kreditinstitutsrückmeldung

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAN
Bezugssegment:           HKTAN
Segmentversion:          2
Anzahl:                  1
Sender:                  Kreditinstitut
```

## [Seite 184](FinTS_3.0_Security_PINTAN.pdf#page=184)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           184         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge     tus zahl
1 Segmentkopf               1 DEG              M   1
2 TAN-Prozess               1  DE code 1       M   1 1, 2, 3, 4
3 Auftrags-Hashwert         1  DE   bin ..256 C    1 M: bei Auftrags-
                                                       Hashwertverfahren<>0 und
                                                       TAN-Prozess=1,
                                                       N: sonst
4 Auftragsreferenz          1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3, 4
                                                       O: bei TAN-Prozess=1
5 Challenge                 2  DE   an ..999 C     1 M: bei TAN-Prozess=1, 3, 4
                                                       O: bei TAN-Prozess=2
6 Gültigkeitsdatum          1 DEG              O   1
  und –uhrzeit für
  Challenge
7 TAN-Listennummer          1    DE     an    ..20   C      1
                                                       M: bei TAN-Prozess=1, 3, 4
                                                       und „Anzahl unterstützter
                                                       aktiver TAN-Listen“ nicht
                                                       vorhanden
                                                       O: sonst
8 BEN                       1  DE   an ..99    C   1 O: bei TAN-Prozess=2
                                                       N: sonst
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge     tus zahl
1 Segmentkopf               1 DEG              M   1
2 TAN-Prozess               1  DE code 1       M   1 1, 2, 3, 4
3 Auftrags-Hashwert         1  DE   bin ..256 C    1 M: bei Auftrags-
                                                       Hashwertverfahren<>0 und
                                                       TAN-Prozess=1,
                                                       N: sonst
4 Auftragsreferenz          1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3, 4
                                                       O: bei TAN-Prozess=1
5 Challenge                 2  DE   an ..999 C     1 M: bei TAN-Prozess=1, 3, 4
                                                       O: bei TAN-Prozess=2
6 Gültigkeitsdatum          1 DEG              O   1
  und –uhrzeit für
  Challenge
7 TAN-Listennummer          1    DE     an    ..20   C      1   M: bei TAN-Prozess=1, 3, 4
                                                                und „Anzahl unterstützter
                                                                aktiver TAN-Listen“ nicht
                                                                vorhanden
                                                                O: sonst
8 BEN                       1    DE     an    ..99   C      1   O: bei TAN-Prozess=2
                                                                N: sonst
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwert

Es ist der in der Kundennachricht in HKTAN übermittelte Auftrags-Hashwert unverändert einzustellen.

## [Seite 185](FinTS_3.0_Security_PINTAN.pdf#page=185)

```text
Financial Transaction Services (FinTS)                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                     3.0-FV Rel. 2020              D
Kapitel:      Archiv: Ältere Segmentversionen                       Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                        10.07.2020             185
```

Auftragsreferenz

Bei TAN-Prozess=2, 3 und 4 muss die Auftragsreferenz vom Institut immer eingestellt werden. Bei TAN-Prozess=1 muss die Auftragsreferenz eingestellt werden, wenn sie zuvor im Segment HKTAN vom Kunden gesendet wurde.

Challenge

Obwohl die Challenge bei Prozessvariante 2 im zweiten Schritt nicht zwingend benötigt wird, sollte sie aus Integritätsgründen trotzdem übertragen werden.

🖳

Das Kundenprodukt muss den Inhalt der empfangenen Challenge dem Kunden unverändert anzeigen.

Erläuterung: Die Challenge kann institutsindividuell aufgebaut werden (z. B. 1 oder 2 Eingabefelder für den chipTAN-Leser).

TAN-Listennummer

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Listen“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welche TAN-Liste er z. B. bei Einsatz eines indizierten TAN-Verfahrens verwenden soll.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0010 Auftrag entgegengenommen
9210 Auftrag abgelehnt – Auftragsdaten inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Zwei-Schritt-TAN inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Kein eingereichter Auftrag gefunden
9210 Auftrag abgelehnt – Auftragsreferenz ist unbekannt
9330 chipTAN-Leser gesperrt. Führen Sie ggf. eine chipTAN-Synchronisation durch
9360 Sperrung der TAN-Liste nach weiteren x Fehlversuchen
9380 Gewähltes Zwei-Schritt-TAN-Verfahren nicht zulässig
9931 Sperrung des Kontos nach x Fehlversuchen
9941 TAN ungültig
9951 Zeitüberschreitung im Zwei-Schritt-Verfahren – TAN ungültig
9953 Nur ein TAN-pflichtiger Auftrag pro Nachricht erlaubt
9954 Mehrfach-TANs nicht erlaubt
9955 Ein-Schritt-TAN-Verfahren nicht zugelassen
9956 Zeitversetzte Eingabe von Mehrfach-TANs nicht erlaubt
9991 TAN bereits verbraucht
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung, Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfallparameter
Kennung:                 HITANS
Bezugssegment:           HKVVB
Segmentversion:          2
Sender:                  Kreditinstitut
```

## [Seite 186](FinTS_3.0_Security_PINTAN.pdf#page=186)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           186         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Maximale Anzahl           1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1    DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1    DE code       1     M      1   0, 1, 2, 3, 4
5 Parameter Zwei-           2   DEG                  M      1
  Schritt-TAN-
  Einreichung
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwertverfahren (Parameter Zwei-Schritt-TAN-Einreichung)

Bei Verwendung von TAN-Prozess=1.

### E.1.3 Geschäftsvorfall HKTAN in Segmentversion #3

```text
Die Segmentversion #3 dieses Geschäftsvorfalls wird von Kreditinstituten verwen-
det, die das Zwei-Schritt-Verfahren in Kombination mit HHD V1.3 und/oder mobi-
leTAN anbieten. Mit dieser Version können aber auch alle anderen PIN/TAN Zwei-
Schritt-Verfahren unterstützt werden; wahlweise können Kreditinstitute zusätzlich
auch andere Segmentversionen anbieten.
Realisierung Bank:       verpflichtend in mindestens einer Segmentversion, falls
                         Geschäftsvorfälle mit PIN/TAN-Absicherung im Zwei-
                         Schritt-Verfahren angeboten werden
Realisierung Kunde: optional
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAN
Bezugssegment:           -
Segmentversion:          3
Sender:                  Kunde
```

## [Seite 187](FinTS_3.0_Security_PINTAN.pdf#page=187)

```text
Financial Transaction Services (FinTS)                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                  Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                   10.07.2020            187
```

```text
Nr. Name               Ver- Typ For- Län- Sta- An- Restriktionen
                       sion     mat ge     tus zahl
  1 Segmentkopf          1 DEG              M   1
  2 TAN-Prozess          1  DE code 1       M   1 1, 2, 3, 4
  3 Auftrags-Hashwert    1  DE   bin ..256 C    1 M: bei Auftrags-
                                                    Hashwertverfahren<>0 und
                                                    TAN-Prozess=1
                                                    N: sonst
  4 Auftragsreferenz     1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3
                                                    O: TAN-Prozess=1, 4
  5 TAN-Listennummer     1  DE   an ..20    C   1 M: bei TAN-Prozess=1, 3, 4
                                                    und „Anzahl unterstützter
                                                    aktiver TAN-Listen“ > 1 und
                                                    „TAN-Listennummer erfor-
                                                    derlich“=2
                                                    O: sonst
  6 Weitere TAN folgt    1  DE   jn    1    C   1 M: bei TAN-Prozess=1, 2
                                                    N: bei TAN-Prozess=3, 4
  7 Auftrag stornieren   1  DE   jn    1    C   1 O: bei TAN-Prozess=2 und
                                                    „Auftragsstorno erlaubt“=J
                                                    N: sonst
  8 Challenge-Klasse     1  DE num ..2      C   1 M: bei TAN-Prozess=1 und
                                                    „Challenge-Klasse erforder-
                                                    lich“=J
                                                    N: sonst
  9 Parameter Challen-   1 DEG              C   1 O: bei TAN-Prozess=1 und
    ge-Klasse                                       „Challenge-Klasse erforder-
                                                    lich“=J
                                                    N: sonst
 10 Bezeichnung des      1  DE   an ..32    C   1 M: bei TAN-Prozess=1, 3, 4
    TAN-Mediums                                     und „Anzahl unterstützter
                                                    aktiver TAN-Medien“ > 1
                                                    und „Bezeichnung des
                                                    TAN-Mediums erforder-
                                                    lich“=2
                                                    O: sonst
```

### ◆ Belegungsrichtlinien

Auftragsreferenz

Als Auftragsreferenz ist derjenige Wert einzustellen, der bei der Auftragseinreichung im Rahmen der Kreditinstitutsrückmeldung mitgeteilt wurde.

Parameter Challenge-Klasse

Die Parameter zur Challenge-Klasse dienen zur Übermittlung von Daten, die bei Prozessvariante 1 im ersten Verfahrensschritt für die weitere Steuerung benötigt werden. Ist das Datenelement „Challenge-Klasse“ belegt, so muss im ersten Parameter P1 die Segmentkennung des jeweiligen Geschäftsvorfalls eingestellt werden. Die weiteren Parameter müssen die zur jeweiligen Challenge-Klasse passenden Informationen, z. B. Empfänger-IBAN oder eine Wertpapierkennnummer enthalten.

## [Seite 188](FinTS_3.0_Security_PINTAN.pdf#page=188)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           188         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

Ist das Datenelement „Challenge-Betrag erforderlich“ in den BPD mit „J“ belegt, muss bei Vorhandensein einer Betragsinformation im Auftrag dieser Challenge-Betragswert direkt anschließend an die regulären Challenge-Klasse-Parameter als zusätzliche(r) Challenge-Klasse Parameter übermittelt werden. Je nach konkretem Zwei-Schritt-Verfahren muss ggf. auch eine zugehörige Challenge-Betragswährung als weiterer Parameter eingestellt werden.

Hierbei gilt folgende Belegungsvorschrift:

```text
Nr. Name                     Typ For- Län- Sta- An- Restriktionen
                                 mat ge    tus zahl
 1 Challenge-                DE   an ..999 M     1
   Betragswert
 2 Challenge-                DE     an   ..999    M     1
   Betragswährung
```

Das alfanumerische DE "Challenge-Betragswert" muss analog der Belegung des abgeleiteten Formats „wrt“ (vgl. [Formals], Kapitel B.4.2) befüllt werden.

Das alfanumerische DE "Challenge-Betragswährung" muss analog der Belegung des abgeleiteten Formats „cur“ (vgl. [Formals], Kapitel B.4.2) befüllt werden. Falls in den Auftragsdaten keine oder keine eindeutige Währung existiert, ist es mit "000" zu befüllen.

Weitere Belegungsrichtlinien für Challenge-Betragswert und Challenge-Betragswährung hängen vom verwendeten konkreten Zwei-Schritt-Verfahren ab und sind der dortigen Spezifikation zu entnehmen.

```text
TAN-Listennummer
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Listen“ ein Wert > 1 an-
      gegeben und ist der BPD-Wert für „TAN-Listennummer erforderlich“ = 2, so
      muss der Kunde z. B. im Falle eines indizierten TAN-Verfahrens hier seine
      für diesen Auftrag zu verwendende TAN-Liste angeben.
```

```text
Bezeichnung des TAN-Mediums
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Medien“ ein Wert > 1
      angegeben und ist der BPD-Wert für „Bezeichnung des TAN-Mediums erfor-
      derlich“ = 2, so muss der Kunde z. B. im Falle des mobileTAN-Verfahrens
      hier die Bezeichnung seines für diesen Auftrag zu verwendenden TAN-
      Mediums angeben.
```

## [Seite 189](FinTS_3.0_Security_PINTAN.pdf#page=189)

```text
Financial Transaction Services (FinTS)                             Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                    3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                      Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                       10.07.2020            189
```

### b) Kreditinstitutsrückmeldung

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAN
Bezugssegment:           HKTAN
Segmentversion:          3
Anzahl:                  1
Sender:                  Kreditinstitut
```

```text
Nr. 1Name                  Ver- Typ For- Län- Sta- An- 1Restriktionen
                           sion     mat ge     tus zahl
 1 Segmentkopf               1 DEG              M   1
 2 TAN-Prozess               1  DE code 1       M   1 1, 2, 3, 4
 3 Auftrags-Hashwert         1  DE   bin ..256 C    1 M: bei Auftrags-
                                                        Hashwertverfahren<>0 und
                                                        TAN-Prozess=1,
                                                        N: sonst
 4 Auftragsreferenz          1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3, 4
                                                        O: bei TAN-Prozess=1
 5 Challenge                 2  DE   an ..999 C     1 M: bei TAN-Prozess=1, 3, 4
                                                        O: bei TAN-Prozess=2
 6 Gültigkeitsdatum          1 DEG              O   1
   und –uhrzeit für
   Challenge
 7 TAN-Listennummer          1    DE     an   ..20   C   1   M: bei TAN-Prozess=1, 3, 4
                                                             und „Anzahl unterstützter
                                                             aktiver TAN-Listen“ nicht
                                                             vorhanden
                                                             O: sonst
 8 BEN                       1    DE     an   ..99   C   1   O: bei TAN-Prozess=2
                                                             N: sonst
 9 Bezeichnung des           1    DE     an   ..32   C   1   M: bei TAN-Prozess=1, 3, 4
   TAN-Mediums                                               und „Anzahl unterstützter
                                                             aktiver TAN-Medien“ nicht
                                                             vorhanden
                                                             O: sonst
```

## [Seite 190](FinTS_3.0_Security_PINTAN.pdf#page=190)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           190         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwert

Es ist der in der Kundennachricht in HKTAN übermittelte Auftrags-Hashwert unverändert einzustellen.

Auftragsreferenz

Bei TAN-Prozess=2, 3 und 4 muss die Auftragsreferenz vom Institut immer eingestellt werden. Bei TAN-Prozess=1 muss die Auftragsreferenz eingestellt werden, wenn sie zuvor im Segment HKTAN vom Kunden gesendet wurde.

Challenge

Obwohl die Challenge bei Prozessvariante 2 im zweiten Schritt nicht zwingend benötigt wird, sollte sie aus Integritätsgründen trotzdem übertragen werden.

```text
🖳         Das Kundenprodukt muss den Inhalt der empfangenen Challenge
          dem Kunden unverändert anzeigen.
          Erläuterung: Die Challenge kann institutsindividuell aufgebaut wer-
          den (z. B. 1 oder 2 Eingabefelder für den chipTAN-Leser).
```

TAN-Listennummer

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Listen“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welche TAN-Liste er z. B. bei Einsatz eines indizierten TAN-Verfahrens verwenden soll.

Bezeichnung des TAN-Mediums

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Medien“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welches TAN-Medium er z. B. beim mobileTAN-Verfahren verwenden soll.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0010 Auftrag entgegengenommen
9210 Auftrag abgelehnt – Auftragsdaten inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Zwei-Schritt-TAN inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Kein eingereichter Auftrag gefunden
9210 Auftrag abgelehnt – Auftragsreferenz ist unbekannt
9330 chipTAN-Leser gesperrt. Führen Sie ggf. eine chipTAN-Synchronisation durch
9360 Sperrung der TAN-Liste nach weiteren x Fehlversuchen
9380 Gewähltes Zwei-Schritt-TAN-Verfahren nicht zulässig
9931 Sperrung des Kontos nach x Fehlversuchen
9941 TAN ungültig
9951 Zeitüberschreitung im Zwei-Schritt-Verfahren – TAN ungültig
9953 Nur ein TAN-pflichtiger Auftrag pro Nachricht erlaubt
9954 Mehrfach-TANs nicht erlaubt
9955 Ein-Schritt-TAN-Verfahren nicht zugelassen
```

## [Seite 191](FinTS_3.0_Security_PINTAN.pdf#page=191)

```text
Financial Transaction Services (FinTS)                            Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                   3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                     Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                      10.07.2020            191
```

```text
Code Beispiel für Rückmeldungstext
9956 Zeitversetzte Eingabe von Mehrfach-TANs nicht erlaubt
9991 TAN bereits verbraucht
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung, Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfallparameter
Kennung:                 HITANS
Bezugssegment:           HKVVB
Segmentversion:          3
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
 1 Segmentkopf               1 DEG             M    1
 2 Maximale Anzahl           1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen         1    DE    num   1   M     1    0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse         1    DE code     1   M     1    0, 1, 2, 3, 4
 5 Parameter Zwei-           3   DEG              M     1
   Schritt-TAN-
   Einreichung
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwertverfahren (Parameter Zwei-Schritt-TAN-Einreichung) Bei Verwendung von TAN-Prozess=1.

## [Seite 192](FinTS_3.0_Security_PINTAN.pdf#page=192)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           192         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

### E.1.4 Geschäftsvorfall HKTAN in Segmentversion #4

Ab der Segmentversion #4 dieses Geschäftsvorfalls ist das chipTAN-Verfahren mit unidirektionaler Kopplung unterstützt. Mit dieser Version können aber auch alle anderen PIN/TAN Zwei-Schritt-Verfahren unterstützt werden; wahlweise können Kreditinstitute zusätzlich auch andere Segmentversionen von HKTAN anbieten.

Realisierung Bank: verpflichtend in mindestens einer Segmentversion, falls Geschäftsvorfälle mit PIN/TAN-Absicherung im Zwei-Schritt-Verfahren angeboten werden.

Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAN
Bezugssegment:           -
Segmentversion:          4
Sender:                  Kunde
```

```text
Nr. Name             Ver- Typ For- Län- Sta- An- Restriktionen
                     sion     mat ge     tus zahl
1 Segmentkopf          1 DEG              M   1
2 TAN-Prozess          1  DE code 1       M   1 1, 2, 3, 4
3 Auftrags-Hashwert    1  DE   bin ..256 C    1 M: bei Auftrags-
                                                  Hashwertverfahren<>0 und
                                                  TAN-Prozess=1
                                                  N: sonst
4 Auftragsreferenz     1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3
                                                  O: TAN-Prozess=1, 4
5 TAN-Listennummer     1  DE   an ..20    C   1 M: bei TAN-Prozess=1, 3, 4
                                                  und „Anzahl unterstützter
                                                  aktiver TAN-Listen“ > 1 und
                                                  „TAN-Listennummer erfor-
                                                  derlich“=2
                                                  O: sonst
6 Weitere TAN folgt    1  DE   jn    1    C   1 M: bei TAN-Prozess=1, 2
                                                  N: bei TAN-Prozess=3, 4
7 Auftrag stornieren   1  DE   jn    1    C   1 O: bei TAN-Prozess=2 und
                                                  „Auftragsstorno erlaubt“=J
                                                  N: sonst
8 SMS-                 1 DEG kti     #    C   1 M: bei TAN-Prozess=1, 3, 4
  Abbuchungskonto                                 und „SMS-
                                                  Abbuchungskonto erforder-
                                                  lich“=“J“
                                                  N: sonst
9 Challenge-Klasse     1  DE num ..2      C   1 M: bei TAN-Prozess=1 und
                                                  „Challenge-Klasse erforder-
                                                  lich“=J
                                                  N: sonst
```

## [Seite 193](FinTS_3.0_Security_PINTAN.pdf#page=193)

```text
Financial Transaction Services (FinTS)                                         Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                                3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                                  Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                                   10.07.2020            193
```

```text
10 Parameter Challen-       1   DEG                         C       1   O: bei TAN-Prozess=1 und
   ge-Klasse                                                            „Challenge-Klasse erforder-
                                                                        lich“=J
                                                                        N: sonst
11 Bezeichnung des          1    DE        an        ..32   C       1   M: bei TAN-Prozess=1, 3, 4
   TAN-Mediums                                                          und „Anzahl unterstützter
                                                                        aktiver TAN-Medien“ > 1
                                                                        und „Bezeichnung des
                                                                        TAN-Mediums erforder-
                                                                        lich“=2
                                                                        O: sonst
```

### ◆ Belegungsrichtlinien

Auftragsreferenz

Als Auftragsreferenz ist derjenige Wert einzustellen, der bei der Auftragseinreichung im Rahmen der Kreditinstitutsrückmeldung mitgeteilt wurde.

Parameter Challenge-Klasse

Die Parameter zur Challenge-Klasse dienen zur Übermittlung von Daten, die bei Prozessvariante 1 im ersten Verfahrensschritt für die weitere Steuerung benötigt werden. Ist das Datenelement „Challenge-Klasse“ belegt, so muss im ersten Parameter P1 die Segmentkennung des jeweiligen Geschäftsvorfalls eingestellt werden. Die weiteren Parameter müssen die zur jeweiligen Challenge-Klasse passenden Informationen, z. B. Empfänger-IBAN oder eine Wertpapierkennnummer enthalten.

Ist das Datenelement „Challenge-Betrag erforderlich“ in den BPD mit „J“ belegt, muss bei Vorhandensein einer Betragsinformation im Auftrag dieser Challenge-Betragswert direkt anschließend an die regulären Challenge-Klasse-Parameter als zusätzliche(r) Challenge-Klasse Parameter übermittelt werden. Je nach konkretem Zwei-Schritt-Verfahren muss ggf. auch eine zugehörige Challenge-Betragswährung als weiterer Parameter eingestellt werden.

Hierbei gilt folgende Belegungsvorschrift:

```text
Nr. Name                    Typ For- Län- Sta- An- Restriktionen
                                mat ge    tus zahl
 1 Challenge-               DE   an ..999 M     1
   Betragswert
 2 Challenge-                 DE        an     ..999    M       1
   Betragswährung
```

Das alfanumerische DE "Challenge-Betragswert" muss analog der Belegung des abgeleiteten Formats „wrt“ (vgl. [Formals], Kapitel B.4.2) befüllt werden.

Das alfanumerische DE "Challenge-Betragswährung" muss analog der Belegung des abgeleiteten Formats „cur“ (vgl. [Formals], Kapitel B.4.2) befüllt werden. Falls in den Auftragsdaten keine oder keine eindeutige Währung existiert, ist es mit "000" zu befüllen.

Weitere Belegungsrichtlinien für Challenge-Betragswert und Challenge-Betragswährung hängen vom verwendeten konkreten Zwei-Schritt-Verfahren ab und sind der dortigen Spezifikation zu entnehmen.

## [Seite 194](FinTS_3.0_Security_PINTAN.pdf#page=194)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           194         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

```text
TAN-Listennummer
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Listen“ ein Wert > 1 an-
      gegeben und ist der BPD-Wert für „TAN-Listennummer erforderlich“ = 2, so
      muss der Kunde z. B. im Falle eines indizierten TAN-Verfahrens hier seine
      für diesen Auftrag zu verwendende TAN-Liste angeben.
```

```text
Bezeichnung des TAN-Mediums
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Medien“ ein Wert > 1
      angegeben und ist der BPD-Wert für „Bezeichnung des TAN-Mediums erfor-
      derlich“ = 2, so muss der Kunde z. B. im Falle des mobileTAN-Verfahrens
      hier die Bezeichnung seines für diesen Auftrag zu verwendenden TAN-
      Mediums angeben.
```

SMS-Abbuchungskonto

Ist in der BPD als „SMS-Abbuchungskonto erforderlich“ mit „J“ belegt, so muss der Kunde z. B. im Falle des mobileTAN-Verfahrens hier das für diesen Auftrag zu belastende SMS-Abbuchungskonto einstellen. Dieses kann unabhängig von der Kontoverbindung des Dialogführers gewählt werden.

## [Seite 195](FinTS_3.0_Security_PINTAN.pdf#page=195)

```text
Financial Transaction Services (FinTS)                             Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                    3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                      Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                       10.07.2020            195
```

### b) Kreditinstitutsrückmeldung

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAN
Bezugssegment:           HKTAN
Segmentversion:          4
Anzahl:                  1
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge     tus zahl
 1 Segmentkopf               1 DEG              M   1
 2 TAN-Prozess               1  DE code 1       M   1 1, 2, 3, 4
 3 Auftrags-Hashwert         1  DE   bin ..256 C    1 M: bei Auftrags-
                                                        Hashwertverfahren<>0 und
                                                        TAN-Prozess=1,
                                                        N: sonst
 4 Auftragsreferenz          1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3, 4
                                                        O: bei TAN-Prozess=1
 5 Challenge                 3  DE   an ..204 C     1 M: bei TAN-Prozess=1, 3, 4
                                           8            O: bei TAN-Prozess=2
 6 Challenge                 1  DE   bin   ..   O   1
   HHD_UC
 7 Gültigkeitsdatum          1   DEG                 O   1
   und –uhrzeit für
   Challenge
 8 TAN-Listennummer          1    DE     an   ..20   C   1   M: bei TAN-Prozess=1, 3, 4
                                                             und „Anzahl unterstützter
                                                             aktiver TAN-Listen“ nicht
                                                             vorhanden
                                                             O: sonst
 9 BEN                       1    DE     an   ..99   C   1   O: bei TAN-Prozess=2
                                                             N: sonst
 10 Bezeichnung des          1    DE     an   ..32   C   1   M: bei TAN-Prozess=1, 3, 4
    TAN-Mediums                                              und „Anzahl unterstützter
                                                             aktiver TAN-Medien“ nicht
                                                             vorhanden
                                                             O: sonst
```

## [Seite 196](FinTS_3.0_Security_PINTAN.pdf#page=196)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           196         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwert

Es ist der in der Kundennachricht in HKTAN übermittelte Auftrags-Hashwert unverändert einzustellen.

Auftragsreferenz

Bei TAN-Prozess=2, 3 und 4 muss die Auftragsreferenz vom Institut immer eingestellt werden. Bei TAN-Prozess=1 muss die Auftragsreferenz eingestellt werden, wenn sie zuvor im Segment HKTAN vom Kunden gesendet wurde.

Challenge

Obwohl die Challenge bei Prozessvariante 2 im zweiten Schritt nicht zwingend benötigt wird, sollte sie aus Integritätsgründen trotzdem übertragen werden.

```text
🖳         Das Kundenprodukt muss den Inhalt der empfangenen Challenge
          dem Kunden unverändert anzeigen. Ist der BPD-Parameter „Chal-
          lenge strukturiert“ mit „J“ belegt, so können im DE Challenge For-
          matsteuerzeichen enthalten sein, die dann entsprechend zu inter-
          pretieren sind (Näheres hierzu im Data Dictionary unter dem DE
          „Challenge“).
          Erläuterung: Die Challenge kann institutsindividuell aufgebaut wer-
          den (z. B. 1 oder 2 Eingabefelder für den chipTAN-Leser).
```

Challenge HHD_UC

Das Datenelement enthält eine Datenstruktur, die entsprechend den Vorgaben aus [HHD-Erweiterung] aufgebaut sein muss. Die einzelnen Elemente dieser Datenstruktur sind für FinTS transparent und werden nicht durch Trennzeichen getrennt.

TAN-Listennummer

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Listen“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welche TAN-Liste er z. B. bei Einsatz eines indizierten TAN-Verfahrens verwenden soll.

Bezeichnung des TAN-Mediums

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Medien“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welches TAN-Medium er z. B. beim mobileTAN-Verfahren verwenden soll.

## [Seite 197](FinTS_3.0_Security_PINTAN.pdf#page=197)

```text
Financial Transaction Services (FinTS)                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                     3.0-FV Rel. 2020              D
Kapitel:      Archiv: Ältere Segmentversionen                       Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                        10.07.2020             197
```

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0010 Auftrag entgegengenommen
9210 Auftrag abgelehnt – Auftragsdaten inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Zwei-Schritt-TAN inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Kein eingereichter Auftrag gefunden
9210 Auftrag abgelehnt – Auftragsreferenz ist unbekannt
9330 chipTAN-Leser gesperrt. Führen Sie ggf. eine chipTAN-Synchronisation durch
9360 Sperrung der TAN-Liste nach weiteren x Fehlversuchen
9380 Gewähltes Zwei-Schritt-TAN-Verfahren nicht zulässig
9931 Sperrung des Kontos nach x Fehlversuchen
9941 TAN ungültig
9951 Zeitüberschreitung im Zwei-Schritt-Verfahren – TAN ungültig
9953 Nur ein TAN-pflichtiger Auftrag pro Nachricht erlaubt
9954 Mehrfach-TANs nicht erlaubt
9955 Ein-Schritt-TAN-Verfahren nicht zugelassen
9956 Zeitversetzte Eingabe von Mehrfach-TANs nicht erlaubt
9991 TAN bereits verbraucht
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung, Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfallparameter
Kennung:                 HITANS
Bezugssegment:           HKVVB
Segmentversion:          4
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
 1 Segmentkopf               1 DEG             M    1
 2 Maximale Anzahl           1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen         1    DE    num   1    M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse         1    DE code     1    M      1   0, 1, 2, 3, 4
 5 Parameter Zwei-           4   DEG               M      1
   Schritt-TAN-
   Einreichung
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwertverfahren (Parameter Zwei-Schritt-TAN-Einreichung) Bei Verwendung von TAN-Prozess=1.

### E.1.5 Geschäftsvorfall HKTAN in Segmentversion #5

Ab der Segmentversion #5 dieses Geschäftsvorfalls ist das chipTAN-Verfahren mit unidirektionaler Kopplung bis zur Version 1.4 unterstützt. Mit dieser Version können

## [Seite 198](FinTS_3.0_Security_PINTAN.pdf#page=198)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           198         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

aber auch alle anderen PIN/TAN Zwei-Schritt-Verfahren unterstützt werden; wahlweise können Kreditinstitute zusätzlich auch andere Segmentversionen von HKTAN anbieten.

🖳

In der BPD können sich mehrere Segmentversionen von HITANS-Segmenten befinden, wobei den einzelnen HITANS-Segmenten über das Element „Sicherheitsfunktion, kodiert“ unterschiedliche Verfahren zugeordnet sein können. Ein Kundenprodukt sollte – beginnend mit der höchsten Segmentversion – alle in der BPD enthaltenen HITANS-Segmente analysieren, um so dem Kunden alle vom Kreditinstitut unterstützten Sicherheitsverfahren anbieten zu können.

Beispiel: Die BPD enthält Definitionen für HITANS#5 und HITANS#4. In HITANS#5 ist das Verfahren chipTAN nach HHD V1.4 parametrisiert. HITANS#4 enthält die Beschreibung für mobileTAN.

Realisierung Bank: verpflichtend in mindestens einer Segmentversion, falls Geschäftsvorfälle mit PIN/TAN-Absicherung im Zwei-Schritt-Verfahren angeboten werden.

Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAN
Bezugssegment:           -
Segmentversion:          5
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge     tus zahl
1 Segmentkopf               1 DEG              M   1
2 TAN-Prozess               1  DE code 1       M   1 1, 2, 3, 4
3 Segmentkennung            1  DE   an    ..6  C   1 M: bei TAN-Prozess=1
                                                       N: sonst
4 Kontoverbindung           1 DEG kti      #   C   1 M: bei TAN-Prozess=1 und
  international Auf-                                   „Auftraggeberkonto erfor-
  traggeber                                            derlich“=2 und Kontover-
                                                       bindung im Auftrag enthal-
                                                       ten
                                                       N: sonst
5 Auftrags-Hashwert         1  DE   bin ..256 C    1 M: bei Auftrags-
                                                       Hashwertverfahren<>0 und
                                                       TAN-Prozess=1
                                                       N: sonst
6 Auftragsreferenz          1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3
                                                       O: TAN-Prozess=1, 4
```

## [Seite 199](FinTS_3.0_Security_PINTAN.pdf#page=199)

```text
Financial Transaction Services (FinTS)                     Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN            3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen              Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung               10.07.2020            199
```

```text
Nr. Name              Ver- Typ For- Län- Sta- An- Restriktionen
                      sion     mat ge    tus zahl
 7 TAN-Listennummer     1  DE   an ..20   C    1 M: bei TAN-Prozess=1, 3, 4
                                                  und „Anzahl unterstützter
                                                  aktiver TAN-Listen“ > 1 und
                                                  „TAN-Listennummer erfor-
                                                  derlich“=2
                                                  O: sonst
 8 Weitere TAN folgt    1  DE   jn   1    C    1 M: bei TAN-Prozess=1, 2
                                                  N: bei TAN-Prozess=3, 4
 9 Auftrag stornieren   1  DE   jn   1    C    1 O: bei TAN-Prozess=2 und
                                                  „Auftragsstorno erlaubt“=J
                                                  N: sonst
10 SMS-                 1 DEG kti    #    C    1 M: b
   Abbuchungskonto                                ei TAN-Prozess=1, 3, 4 und
                                                  „SMS-Abbuchungskonto er-
                                                  forderlich“=2
                                                  O: sonst
11 Challenge-Klasse     1  DE num ..2     C    1 M: bei TAN-Prozess=1 und
                                                  „Challenge-Klasse erforder-
                                                  lich“=J
                                                  N: sonst
12 Parameter Challen-   1 DEG             C    1 O: bei TAN-Prozess=1 und
   ge-Klasse                                      „Challenge-Klasse erforder-
                                                  lich“=J
                                                  N: sonst
13 Bezeichnung des      1  DE   an ..32   C    1 M: bei TAN-Prozess=1, 3, 4
   TAN-Mediums                                    und „Anzahl unterstützter
                                                  aktiver TAN-Medien“ > 1
                                                  und „Bezeichnung des
                                                  TAN-Mediums erforder-
                                                  lich“=2
                                                  O: sonst
```

## [Seite 200](FinTS_3.0_Security_PINTAN.pdf#page=200)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           200         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

### ◆ Belegungsrichtlinien

Auftragsreferenz

Als Auftragsreferenz ist derjenige Wert einzustellen, der bei der Auftragseinreichung im Rahmen der Kreditinstitutsrückmeldung mitgeteilt wurde.

Parameter Challenge-Klasse

Die Parameter zur Challenge-Klasse dienen zur Übermittlung von Daten, die bei Prozessvariante 1 im ersten Verfahrensschritt für die weitere Steuerung benötigt werden. Die konkrete Belegung der Parameter sind den Belegungsrichtlinien des jeweiligen Verfahrens zu entnehmen. Für die DK-Verfahren chipTAN und mobileTAN gelten die Festlegungen in [HHD Belegung].

```text
TAN-Listennummer
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Listen“ ein Wert > 1 an-
      gegeben und ist der BPD-Wert für „TAN-Listennummer erforderlich“ = 2, so
      muss der Kunde z. B. im Falle eines indizierten TAN-Verfahrens hier seine
      für diesen Auftrag zu verwendende TAN-Liste angeben.
```

```text
Bezeichnung des TAN-Mediums
      Ist in der BPD als „Anzahl unterstützter aktiver TAN-Medien“ ein Wert > 1
      angegeben und ist der BPD-Wert für „Bezeichnung des TAN-Mediums erfor-
      derlich“ = 2, so muss der Kunde z. B. im Falle des mobileTAN-Verfahrens
      hier die Bezeichnung seines für diesen Auftrag zu verwendenden TAN-
      Mediums angeben.
```

SMS-Abbuchungskonto

Ist in der BPD als „SMS-Abbuchungskonto erforderlich“ mit „2“ belegt, so muss der Kunde z. B. im Falle des mobileTAN-Verfahrens hier das für diesen Auftrag zu belastende SMS-Abbuchungskonto einstellen. Dieses kann unabhängig von der Kontoverbindung des Dialogführers gewählt werden.

## [Seite 201](FinTS_3.0_Security_PINTAN.pdf#page=201)

```text
Financial Transaction Services (FinTS)                             Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                    3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                      Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                       10.07.2020            201
```

### b) Kreditinstitutsrückmeldung

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAN
Bezugssegment:           HKTAN
Segmentversion:          5
Anzahl:                  1
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge     tus zahl
 1 Segmentkopf               1 DEG              M   1
 2 TAN-Prozess               1  DE code 1       M   1 1, 2, 3, 4
 3 Auftrags-Hashwert         1  DE   bin ..256 C    1 M: bei Auftrags-
                                                        Hashwertverfahren<>0 und
                                                        TAN-Prozess=1,
                                                        N: sonst
 4 Auftragsreferenz          1  DE   an ..35    C   1 M: bei TAN-Prozess=2, 3, 4
                                                        O: bei TAN-Prozess=1
 5 Challenge                 3  DE   an ..204 C     1 M: bei TAN-Prozess=1, 3, 4
                                           8            O: bei TAN-Prozess=2
 6 Challenge                 1  DE   bin   ..   O   1
   HHD_UC
 7 Gültigkeitsdatum          1   DEG                 O   1
   und –uhrzeit für
   Challenge
 8 TAN-Listennummer          1    DE     an   ..20   C   1   M: bei TAN-Prozess=1, 3, 4
                                                             und „Anzahl unterstützter
                                                             aktiver TAN-Listen“ nicht
                                                             vorhanden
                                                             O: sonst
 9 BEN                       1    DE     an   ..99   C   1   O: bei TAN-Prozess=2
                                                             N: sonst
10 Bezeichnung des           1    DE     an   ..32   C   1   M: bei TAN-Prozess=1, 3, 4
   TAN-Mediums                                               und „Anzahl unterstützter
                                                             aktiver TAN-Medien“ nicht
                                                             vorhanden
                                                             O: sonst
```

## [Seite 202](FinTS_3.0_Security_PINTAN.pdf#page=202)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           202         10.07.2020   Abschnitt: HKTAN für Zwei-Schritt-TAN-Einreichung
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwert

Es ist der in der Kundennachricht in HKTAN übermittelte Auftrags-Hashwert unverändert einzustellen.

Auftragsreferenz

Bei TAN-Prozess=2, 3 und 4 muss die Auftragsreferenz vom Institut immer eingestellt werden. Bei TAN-Prozess=1 muss die Auftragsreferenz eingestellt werden, wenn sie zuvor im Segment HKTAN vom Kunden gesendet wurde.

Challenge

Obwohl die Challenge bei Prozessvariante 2 im zweiten Schritt nicht zwingend benötigt wird, sollte sie aus Integritätsgründen trotzdem übertragen werden.

```text
🖳         Das Kundenprodukt muss den Inhalt der empfangenen Challenge
          dem Kunden unverändert anzeigen. Ist der BPD-Parameter „Chal-
          lenge strukturiert“ mit „J“ belegt, so können im DE Challenge For-
          matsteuerzeichen enthalten sein, die dann entsprechend zu inter-
          pretieren sind (Näheres hierzu im Data Dictionary unter dem DE
          „Challenge“).
          Erläuterung: Die Challenge kann institutsindividuell aufgebaut wer-
          den (z. B. 1 oder 2 Eingabefelder für den chipTAN-Leser).
```

Challenge HHD_UC

Das Datenelement enthält eine Datenstruktur, die entsprechend den Vorgaben aus [HHD-Erweiterung] aufgebaut sein muss. Die einzelnen Elemente dieser Datenstruktur sind für FinTS transparent und werden nicht durch Trennzeichen getrennt.

TAN-Listennummer

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Listen“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welche TAN-Liste er z. B. bei Einsatz eines indizierten TAN-Verfahrens verwenden soll.

Bezeichnung des TAN-Mediums

Ist in der BPD der Parameter „Anzahl unterstützter aktiver TAN-Medien“ nicht vorhanden, so muss das Institut dem Kunden hier mitteilen, welches TAN-Medium er z. B. beim mobileTAN-Verfahren verwenden soll.

## [Seite 203](FinTS_3.0_Security_PINTAN.pdf#page=203)

```text
Financial Transaction Services (FinTS)                              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                     3.0-FV Rel. 2020              D
Kapitel:      Archiv: Ältere Segmentversionen                       Stand:             Seite:
Abschnitt:    HKTAN für Zwei-Schritt-TAN-Einreichung                        10.07.2020             203
```

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0010 Auftrag entgegengenommen
9210 Auftrag abgelehnt – Auftragsdaten inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Zwei-Schritt-TAN inkonsistent. Eingereichter Auftrag gelöscht
9210 Auftrag abgelehnt – Kein eingereichter Auftrag gefunden
9210 Auftrag abgelehnt – Auftragsreferenz ist unbekannt
9330 chipTAN-Leser gesperrt. Führen Sie ggf. eine chipTAN-Synchronisation durch
9360 Sperrung der TAN-Liste nach weiteren x Fehlversuchen
9380 Gewähltes Zwei-Schritt-TAN-Verfahren nicht zulässig
9931 Sperrung des Kontos nach x Fehlversuchen
9941 TAN ungültig
9951 Zeitüberschreitung im Zwei-Schritt-Verfahren – TAN ungültig
9953 Nur ein TAN-pflichtiger Auftrag pro Nachricht erlaubt
9954 Mehrfach-TANs nicht erlaubt
9955 Ein-Schritt-TAN-Verfahren nicht zugelassen
9956 Zeitversetzte Eingabe von Mehrfach-TANs nicht erlaubt
9991 TAN bereits verbraucht
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Zwei-Schritt-TAN-Einreichung, Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfallparameter
Kennung:                 HITANS
Bezugssegment:           HKVVB
Segmentversion:          5
Sender:                  Kreditinstitut
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
 1 Segmentkopf               1 DEG             M    1
 2 Maximale Anzahl           1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen         1    DE    num   1    M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse         1    DE code     1    M      1   0, 1, 2, 3, 4
 5 Parameter Zwei-           5   DEG               M      1
   Schritt-TAN-
   Einreichung
```

## [Seite 204](FinTS_3.0_Security_PINTAN.pdf#page=204)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           204         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### ◆ Belegungsrichtlinien

Auftrags-Hashwertverfahren (Parameter Zwei-Schritt-TAN-Einreichung) Bei Verwendung von TAN-Prozess=1.

### E.2 Management chipTAN, mobileTAN und bilaterale Verfahren

### E.2.1 Anzeige der verfügbaren TAN-Medien

### E.2.1.1 Anzeigen der verfügbaren TAN-Medien, Segmentversion #1

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAB
Bezugssegment:           -
Segmentversion:          1
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 TAN-Medium-Art            1  DE code 1      M    1 0, 2, 3
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es wird ein Datensegment zurückgemeldet.

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAB
Bezugssegment:           HKTAB
Segmentversion:          1
Sender:                  Kreditinstitut
```

## [Seite 205](FinTS_3.0_Security_PINTAN.pdf#page=205)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            205
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf
    1                       1 DEG             M     1
 2 TAN-Einsatzoption
    2                       1  DE code 1      M     1 0, 1, 2
 3 TAN-Medium-Liste
    3                       1 DEG             O   ..99
```

### ◆ Belegungsrichtlinien

TAN-Medium-Liste

Darf nur belegt werden, wenn für den Kunden ein TAN-Medium verfügbar / nutzbar ist.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITABS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 Maximale Anzahl          1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen        1     DE    num     1     M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse        1     DE   code     1     M      1   0, 1, 2, 3, 4
```

### E.2.1.2 Anzeigen der verfügbaren TAN-Medien, Segmentversion #2

Zusätzlich zur Segmentversion 1 des Geschäftsvorfalls wird nun auch das mobileTAN-Verfahren unterstützt.

Dem Kunden wird eine Übersicht über seine verfügbaren TAN-Medien (TAN-Generator, Mobiltelefon und TAN-Liste) angezeigt.

Der Kunde muss auch im Hinblick auf das TAN-Zwei-Schritt-Verfahren wissen, welches Medium er verwenden darf. Hierzu werden ihm seine verfügbaren Medien (Karten, Telefonbezeichnungen bzw. TAN-Listennummern) mit ihrem aktuellen Status angezeigt. Es wird dahingehend unterschieden, ob das Medium „Verfügbar“ oder „Aktiv“ ist. Folgekarten werden bei TAN-Generatoren separat mit eigenen Kenn-

## [Seite 206](FinTS_3.0_Security_PINTAN.pdf#page=206)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           206         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

zeichen versehen, da mit der „Aktivierung“ der Folgekarte die aktuelle Karte für die TAN-Generierung gesperrt wird.

```text
Status                      Erläuterungen
Verfügbar                   Das Medium kann genutzt werden, muss aber zuvor fol-
                            gendermaßen aktiv gemeldet werden:
```

### ◆ TAN-Generator: mit „TAN-Generator an- bzw. ummel-

den (HKTAU)“

### ◆ Mobiltelefon mit „Mobilfunkverbindung freischalten“

```text
Aktiv                   Das Institut zeigt an, dass es eine TAN-Verifikation gegen
                        dieses Medium vornimmt.
Verfügbare Folgekarte Das Medium kann mit dem Geschäftsvorfall „TAN-
                        Generator an- bzw. ummelden (HKTAU)“ aktiv gemeldet
                        werden. Die aktuelle Karte kann dann nicht mehr genutzt
                        werden.
Aktiv Folgekarte        Mit der ersten Nutzung der Folgekarte wird die zur Zeit ak-
                        tive Karte gesperrt.
Anmerkung: Wenn ein Institut mehrere Medien in dem Status „Aktiv“ verwalten
kann, dann muss beim Zwei-Schritt-Verfahren dem Institut zuvor mit dem Ge-
schäftsvorfall „TAN-Generator an- bzw. ummelden“ (HKTAU) mitgeteilt werden, wel-
ches Medium für die Signatur des Geschäftsvorfalles verwendet werden soll.
Realisierung Bank: optional
Realisierung Kunde: optional
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAB
Bezugssegment:           -
Segmentversion:          2
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 TAN-Medium-Art            1  DE code 1      M    1 0, 2, 3
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es wird ein Datensegment zurückgemeldet.

## [Seite 207](FinTS_3.0_Security_PINTAN.pdf#page=207)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            207
```

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAB
Bezugssegment:           HKTAB
Segmentversion:          2
Sender:                  Kreditinstitut
 Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
  1 Segmentkopf
     1                       1 DEG             M     1
  2 TAN-Einsatzoption
     2                       1  DE code 1      M     1 0, 1, 2
  3 TAN-Medium-Liste
     3                       2 DEG             O   ..99
```

### ◆ Belegungsrichtlinien

TAN-Medium-Liste

Darf nur belegt werden, wenn für den Kunden ein TAN-Medium verfügbar / nutzbar ist.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITABS
Bezugssegment:           HKVVB
Segmentversion:          2
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 Maximale Anzahl          1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen        1     DE    num     1     M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse        1     DE   code     1     M      1   0, 1, 2, 3, 4
```

### E.2.1.3 Anzeigen der verfügbaren TAN-Medien, Segmentversion #3

Bei Segmentversion 3 wurden gegenüber der Vorgängerversion die Elemente „TAN-Medium-Art“ und „TAN-Medium-Liste“ für das mobileTAN-Verfahren angepasst.

## [Seite 208](FinTS_3.0_Security_PINTAN.pdf#page=208)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           208         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAB
Bezugssegment:           -
Segmentversion:          3
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 TAN-Medium-Art            2  DE code 1      M    1 0, 1, 2
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es wird ein Datensegment zurückgemeldet.

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAB
Bezugssegment:           HKTAB
Segmentversion:          3
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf
   1                        1 DEG             M     1
2 TAN-Einsatzoption
   2                        1  DE code 1      M     1 0, 1, 2
3 TAN-Medium-Liste
   3                        3 DEG             O   ..99
```

### ◆ Belegungsrichtlinien

TAN-Medium-Liste

Darf nur belegt werden, wenn für den Kunden ein TAN-Medium verfügbar / nutzbar ist.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
```

## [Seite 209](FinTS_3.0_Security_PINTAN.pdf#page=209)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            209
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITABS
Bezugssegment:           HKVVB
Segmentversion:          3
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 Maximale Anzahl          1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen        1     DE    num     1     M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse        1     DE   code     1     M      1   0, 1, 2, 3, 4
```

### E.2.1.4 Anzeigen der verfügbaren TAN-Medien, Segmentversion #4

Bei Segmentversion #4 wird gegenüber der Vorgängerversion in der Kundennachricht durch das Datenelement „TAN-Medium-Klasse #3“ die Selektion nach Sicherheitsverfahren wie z. B. chipTAN bzw. mobileTAN ermöglicht.

Realisierung Bank: optional Realisierung Kunde: optional

## [Seite 210](FinTS_3.0_Security_PINTAN.pdf#page=210)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           210         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAB
Bezugssegment:           -
Segmentversion:          4
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 TAN-Medium-Art            2  DE code 1      M    1 0, 1, 2
3 TAN-Medium-               3  DE code 1      M    1 A, L, G, M, S
  Klasse
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es wird ein Datensegment zurückgemeldet.

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand Rückmeldung
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAB
Bezugssegment:           HKTAB
Segmentversion:          4
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf
   1                        1 DEG             M     1
2 TAN-Einsatzoption
   2                        1  DE code 1      M     1 0, 1, 2
3 TAN-Medium-Liste
   3                        4 DEG             O   ..99
```

### ◆ Belegungsrichtlinien

TAN-Medium-Liste

Darf nur belegt werden, wenn für den Kunden ein TAN-Medium verfügbar / nutzbar ist.

Beim mobileTAN-Verfahren (TAN-Medium-Klasse=“M“) muss entweder das Datenelement „Mobiltelefonnummer“ oder „Mobiltelefonnummer verschleiert“ angegeben werden.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
```

## [Seite 211](FinTS_3.0_Security_PINTAN.pdf#page=211)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            211
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    TAN-Generator/Liste anzeigen Bestand Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITABS
Bezugssegment:           HKVVB
Segmentversion:          4
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 Maximale Anzahl          1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen        1     DE    num     1     M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse        1     DE   code     1     M      1   0, 1, 2, 3, 4
```

## [Seite 212](FinTS_3.0_Security_PINTAN.pdf#page=212)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           212         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### E.2.2 TAN-Generator / TAN-Liste an- bzw. ummelden

### E.2.2.1 TAN-Generator / TAN-Liste an- bzw. ummelden in Segmentversion #1

Mit Hilfe dieses Geschäftsvorfalls kann der Kunde seinem Institut mitteilen, welches Medium (Chipkarte, TAN-Generator bzw. TAN-Liste) er für die Autorisierung der Aufträge per TAN verwenden wird.

Welches Medium gerade aktiv ist, kann mit Hilfe des Geschäftsvorfalls „TAN-Generator / -Liste anzeigen Bestand (HKTAB)“ durch den Kunden erfragt werden.

Der Kunde entscheidet selbst, ob er den TAN-Generator oder die aktuelle TAN-Liste verwenden möchte. Steht ein Kartenwechsel an, so kann der Kunde mit diesem Geschäftsvorfall seine Karte bzw. Folgekarte aktivieren. Kann der Kunde mehrere Karten verwenden, dann kann mit diesem GV die Ummeldung auf eine andere Karte erfolgen. Das Kreditinstitut entscheidet selbst, ob dieser GV TAN-pflichtig ist oder nicht.

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Generator an- bzw. ummelden
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAU
Bezugssegment:           -
Segmentversion:          1
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 TAN-Generator/-           1  DE   an   1    M    1 G, L
  Liste
3 Kartennummer              1    DE     id     #     C      1   M: DE „TAN-Generator/-
                                                                Liste“=“G“
                                                                N: sonst
4 Kartenfolgenummer         1    DE     id     #     C      1   M: DE „TAN-Generator/-
                                                                Liste“=“G“ und DE „Eingabe
                                                                Kartenfolgenummer J/N“
                                                                (BPD)=“J“
                                                                N: sonst
5 TAN-Listennummer          1    DE     an    ..20   C      1   M: DE „TAN-Generator/-
                                                                Liste“=“L“ und DE „Eingabe
                                                                TAN-Listennummer J/N“
                                                                (BPD)=“J“
                                                                O: DE „TAN-Generator/-
                                                                Liste“=“L“ und DE „Eingabe
                                                                TAN-Listennummer J/N“
                                                                (BPD)=“N“
                                                                N: sonst
```

## [Seite 213](FinTS_3.0_Security_PINTAN.pdf#page=213)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            213
```

```text
6 ATC                      1     DE    num    ..5    C      1   M: DE „TAN-Generator/-
                                                                Liste“=“G“ und DE „Eingabe
                                                                von ATC und TAN erforder-
                                                                lich“ (BPD)=“J“
                                                                N: sonst
7 TAN                      1     DE     an    ..99   C      1   M: DE „TAN-Generator/-
                                                                Liste“=“G“ und DE „Eingabe
                                                                von ATC und TAN erforder-
                                                                lich“ (BPD)=“J“
                                                                N: sonst
```

### ◆ Belegungsrichtlinien

TAN-Listennummer

Wird keine TAN-Listennummer angegeben, so wird die aktuelle / freigeschaltete Liste verwendet.

### b) Kreditinstitutsrückmeldung

### ◆ Format

Allgemeine Kreditinstitutsnachricht ohne Datensegmente

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 An- bzw. Ummeldung erfolgreich
9935 An- bzw. Ummeldung fehlgeschlagen
9935 Kartennummer unbekannt
9935 TAN-Listennummer unbekannt
9935 Karte als TAN-Generator nicht zugelassen – bitte wenden Sie sich an Ihr Institut
9935 Keine TAN-Liste freigeschaltet
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    TAN-Generator an- bzw. ummelden Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAUS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
```

## [Seite 214](FinTS_3.0_Security_PINTAN.pdf#page=214)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           214         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### E.2.2.2 TAN-Generator / TAN-Liste an- bzw. ummelden in Segmentversion #2

Mit Hilfe dieses Geschäftsvorfalls kann der Kunde seinem Institut mitteilen, welches Medium (Chipkarte, TAN-Generator bzw. TAN-Liste) er für die Autorisierung der Aufträge per TAN verwenden wird.

Welches Medium gerade aktiv ist, kann mit Hilfe des Geschäftsvorfalls „TAN-Generator / -Liste anzeigen Bestand (HKTAB)“ bzw. für Detailinformationen zur Karte auch „Kartenanzeige anfordern (HKAZK)“ durch den Kunden erfragt werden.

Der Kunde entscheidet selbst, ob er den TAN-Generator oder die aktuelle TAN-Liste verwenden möchte. Steht ein Kartenwechsel an, so kann der Kunde mit diesem Geschäftsvorfall seine Karte bzw. Folgekarte aktivieren. Kann der Kunde mehrere Karten verwenden, dann kann mit diesem GV die Ummeldung auf eine andere Karte erfolgen. Das Kreditinstitut entscheidet selbst, ob dieser GV TAN-pflichtig ist oder nicht.

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Generator an- bzw. ummelden
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAU
Bezugssegment:           -
Segmentversion:          2
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 TAN-Generator/-           1  DE   an   1    M    1 G, L
  Liste
3 Kartennummer              1    DE     id     #     C      1   M: DE „TAN-Generator/-
                                                                Liste“=“G“
                                                                N: sonst
4 Kartenfolgenummer         1    DE     id     #     C      1   M: DE „TAN-Generator/-
                                                                Liste“=“G“ und DE „Eingabe
                                                                Kartenfolgenummer J/N“
                                                                (BPD)=“J“
                                                                N: sonst
5 Kartenart                 1    DE    num    ..2    C      1   O: DE „TAN-Generator/-
                                                                Liste“=“G“ und DE „Eingabe
                                                                Kartenart zulässig“ (BPD) =
                                                                „J“
                                                                N: sonst
6 Kontoverbindung           3    DE     ktv    #     C      1   O: DE „TAN-Generator/-
  Auftraggeber                                                  Liste“=“G“
                                                                N: sonst
7 gültig ab                 1    DE     dat    #     C      1   O: DE „TAN-Generator/-
                                                                Liste“=“G“
                                                                N: sonst
8 gültig bis                1    DE     dat    #     C      1   O: DE „TAN-Generator/-
```

## [Seite 215](FinTS_3.0_Security_PINTAN.pdf#page=215)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            215
```

```text
                                                                 Liste“=“G“
                                                                 N: sonst
 9 TAN-Listennummer         1     DE     an    ..20   C      1   M: DE „TAN-Generator/-
                                                                 Liste“=“L“ und DE „Eingabe
                                                                 TAN-Listennummer J/N“
                                                                 (BPD)=“J“
                                                                 O: DE „TAN-Generator/-
                                                                 Liste“=“L“ und DE „Eingabe
                                                                 TAN-Listennummer J/N“
                                                                 (BPD)=“N“
                                                                 N: sonst
10 ATC                      1     DE    num    ..5    C      1   M: DE „TAN-Generator/-
                                                                 Liste“=“G“ und DE „Eingabe
                                                                 von ATC und TAN erforder-
                                                                 lich“ (BPD)=“J“
                                                                 N: sonst
11 TAN                      1     DE     an    ..99   C      1   M: DE „TAN-Generator/-
                                                                 Liste“=“G“ und DE „Eingabe
                                                                 von ATC und TAN erforder-
                                                                 lich“ (BPD)=“J“
                                                                 N: sonst
```

### ◆ Belegungsrichtlinien

TAN-Listennummer

Wird keine TAN-Listennummer angegeben, so wird die aktuelle / freigeschaltete Liste verwendet.

Gültig ab, Gültig bis

Die übliche Angabe im Format JJMM muss in diesem Fall auf ein existierendes Datumsformat umgesetzt werden (z. B. Gültig bis „9912“ wird umgesetzt in „19991231“).

Kartenart

Die Eingabe der Kartenart wird über den BPD-Parameter „Eingabe Kartenart zulässig“ gesteuert. Ist dieser Parameter auf „J“ gesetzt, enthält das BPD-Segment HITAUS auch die zulässigen Kartenarten.

### b) Kreditinstitutsrückmeldung

### ◆ Format

```text
   Allgemeine Kreditinstitutsnachricht ohne Datensegmente
Ausgewählte Beispiele für Rückmeldungscodes
    Code Beispiel für Rückmeldungstext
    0020 An- bzw. Ummeldung erfolgreich
    9935 An- bzw. Ummeldung fehlgeschlagen
    9935 Kartennummer unbekannt
    9935 TAN-Listennummer unbekannt
    9935 Karte als TAN-Generator nicht zugelassen – bitte wenden Sie sich an Ihr Institut
    9935 Keine TAN-Liste freigeschaltet
```

## [Seite 216](FinTS_3.0_Security_PINTAN.pdf#page=216)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           216         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    TAN-Generator an- bzw. ummelden Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAUS
Bezugssegment:           HKVVB
Segmentversion:          2
Sender:                  Kreditinstitut
 Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
 1 Segmentkopf               1 DEG             M    1
 2 Maximale Anzahl           1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen         1    DE    num     1     M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse         1    DE code       1     M      1   0, 1, 2, 3, 4
 5 Parameter TAN-            2   DEG                  M      1
   Generator An- bzw.
   Ummelden
```

### E.2.3 Verwalten von Mobilfunkverbindungen

### E.2.3.1 Mobilfunkverbindung registrieren

### E.2.3.1.1 Mobilfunkverbindung registrieren in Segmentversion #1

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde sein Mobilfunkverbindung registrieren.

```text
🖳        Dieser Geschäftsvorfall kann auch mit der Segmentkennung
         HKMTS verwendet werden. Damit ist es möglich, den Geschäftsvor-
         fall mit unterschiedlicher Belegung des Parameters „Abbuchungs-
```

```text
✇        konto erforderlich“ in der BPD zur Verfügung zu stellen und damit
         über die UPD eine kundenspezifische Abrechnung der SMS-Kosten
         zu erreichen.
```

Realisierung Bank: optional Realisierung Kunde: optional

## [Seite 217](FinTS_3.0_Security_PINTAN.pdf#page=217)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            217
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    Mobilfunkverbindung registrieren
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKMTR
Bezugssegment:           -
Segmentversion:          1
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 Mobiltelefonnum-         1  DE   an ..35   M    1
   mer
 3 Bezeichnung des          1     DE     an    ..32   M      1
   TAN-Mediums
 4 SMS-                     1    DEG     kti    #     C      1   M: DE „SMS-
   Abbuchungskonto                                               Abbuchungskonto erforder-
                                                                 lich J/N“ (BPD)=“J“
                                                                 O: sonst
```

### ◆ Belegungsrichtlinien

Mobiltelefonnummer

Es muss die Mobiltelefonnummer verwendet werden, die mit dem Institut für die Nutzung von mobileTAN vereinbart ist. Es sind nur Ziffern inklusive führender Nullen erlaubt und es gilt die nationale Schreibweise für Telefonnummern, z. B. 0170/1234567 oder (0170) 1234567.

```text
🖳         Das Kundensystem sollte den Kunden bei der Eingabe eines kor-
          rekten Telefonnummern-Formates unterstützen.
```

```text
✇         Falls der Prozess vorsieht, dass die Registrierung der Mobiltelefon-
          nummer zuvor auf alternativem Weg erfolgen muss, können nur im
          Vorfeld vereinbarte Rufnummern verwendet werden. Das Institut
          muss in diesem Fall die Existenz einer entsprechenden Vereinba-
          rung prüfen.
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
```

## [Seite 218](FinTS_3.0_Security_PINTAN.pdf#page=218)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           218         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

```text
Code Beispiel für Rückmeldungstext
9939 MobileTAN-Mobilrufnummer nicht zur Registrierung zugelassen
9939 Format der mobileTAN-Mobilrufnummer nicht korrekt
9939 MobileTAN-Mobilrufnummer bereits registriert
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Mobilfunkverbindung registrieren Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIMTRS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Maximale Anzahl           1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1    DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1    DE code       1     M      1   0, 1, 2, 3, 4
5 Parameter Mobil-          1   DEG                  M      1
  funkverbindung re-
  gistrieren
```

## [Seite 219](FinTS_3.0_Security_PINTAN.pdf#page=219)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            219
```

### E.2.3.1.2 Mobilfunkverbindung registrieren in Segmentversion #2

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde sein Mobilfunkverbindung registrieren.

```text
🖳       Dieser Geschäftsvorfall kann auch mit der Segmentkennung
        HKMTS verwendet werden. Damit ist es möglich, den Geschäftsvor-
        fall mit unterschiedlicher Belegung des Parameters „Abbuchungs-
```

```text
✇       konto erforderlich“ in der BPD zur Verfügung zu stellen und damit
        über die UPD eine kundenspezifische Abrechnung der SMS-Kosten
        zu erreichen.
```

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                       Mobilfunkverbindung registrieren
Typ:                        Segment
Segmentart:                 Geschäftsvorfall
Kennung:                    HKMTR
Bezugssegment:              -
Segmentversion:             2
Sender:                     Kunde
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
1 Segmentkopf                1 DEG             M    1
2 Mobiltelefonnum-           1  DE   an ..35   M    1
  mer
3 Bezeichnung des           1    DE    an    ..32   M       1
  TAN-Mediums
4 SMS-                      1   DEG    kti    #     C       1   M: DE „SMS-
  Abbuchungskonto                                               Abbuchungskonto erforder-
                                                                lich J/N“ (BPD)=“J“
                                                                O: sonst
5 Kontaktaufnahme           1    DE    jn     #     C       1   M: DE „Zustimmung zur
  durch Kreditinstitut                                          Kontaktaufnahme unter-
  erlaubt                                                       stützt“ (BPD)=“J“
                                                                O: sonst
```

### ◆ Belegungsrichtlinien

Mobiltelefonnummer

Es muss die Mobiltelefonnummer verwendet werden, die mit dem Institut für die Nutzung von mobileTAN vereinbart ist. Es sind nur Ziffern inklusive führender Nullen erlaubt und es gilt die nationale Schreibweise für Telefonnummern, z. B. 0170/1234567 oder (0170) 1234567.

## [Seite 220](FinTS_3.0_Security_PINTAN.pdf#page=220)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           220         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

```text
🖳        Das Kundensystem sollte den Kunden bei der Eingabe eines
         korrekten Telefonnummern-Formates unterstützen.
```

```text
✇        Falls der Prozess vorsieht, dass die Registrierung der Mobilte-
         lefonnummer zuvor auf alternativem Weg erfolgen muss, kön-
         nen nur im Vorfeld vereinbarte Rufnummern verwendet wer-
         den. Das Institut muss in diesem Fall die Existenz einer ent-
         sprechenden Vereinbarung prüfen.
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
9939 MobileTAN-Mobilrufnummer nicht zur Registrierung zugelassen
9939 Format der mobileTAN-Mobilrufnummer nicht korrekt
9939 MobileTAN-Mobilrufnummer bereits registriert
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Mobilfunkverbindung registrieren Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIMTRS
Bezugssegment:           HKVVB
Segmentversion:          2
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Maximale Anzahl           1  DE Num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1    DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1    DE code       1     M      1   0, 1, 2, 3, 4
5 Parameter Mobil-          2   DEG                  M      1
  funkverbindung re-
  gistrieren
```

## [Seite 221](FinTS_3.0_Security_PINTAN.pdf#page=221)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            221
```

### E.2.3.2 Mobilfunkverbindung freischalten

### E.2.3.2.1 Mobilfunkverbindung freischalten in Segmentversion #1

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde seine zuvor registrierte Mobilfunkverbindung freischalten.

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                    Mobilfunkverbindung freischalten
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKMTF
Bezugssegment:           -
Segmentversion:          1
Sender:                  Kunde
```

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
1 Segmentkopf             1 DEG             M    1
2 Bezeichnung des         1  DE   an ..32   M    1
  TAN-Mediums
3 Freischaltcode          1     DE     an    ..8    M      1
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code   Beispiel für Rückmeldungstext
0020   Mobiltelefon für mobileTAN freigeschaltet
9939   mobileTAN-Mobilrufnummer kann nicht freigeschaltet werden
3939   mobileTAN-Freischaltung erforderlich. SMS-Freischaltcode wurde versendet
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    Mobilfunkverbindung freischalten Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIMTFS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
```

## [Seite 222](FinTS_3.0_Security_PINTAN.pdf#page=222)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           222         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Maximale Anzahl           1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen         1    DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse         1    DE    code    1     M      1   0, 1, 2, 3, 4
```

### E.2.3.2.2 Mobilfunkverbindung freischalten in Segmentversion #2

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde seine zuvor registrierte Mobilfunkverbindung freischalten.

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Format

```text
Name:                    Mobilfunkverbindung freischalten
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKMTF
Bezugssegment:           -
Segmentversion:          2
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Bezeichnung des           1  DE   an ..32   M    1
  TAN-Mediums
3 Freischaltcode            2    DE     an    ..64   M      1
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code   Beispiel für Rückmeldungstext
0020   Mobiltelefon für mobileTAN freigeschaltet
9939   mobileTAN-Mobilrufnummer kann nicht freigeschaltet werden
3939   mobileTAN-Freischaltung erforderlich. SMS-Freischaltcode wurde versendet
```

## [Seite 223](FinTS_3.0_Security_PINTAN.pdf#page=223)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            223
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    Mobilfunkverbindung freischalten Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIMTFS
Bezugssegment:           HKVVB
Segmentversion:          2
Sender:                  Kreditinstitut
```

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
1 Segmentkopf             1 DEG             M    1
2 Maximale Anzahl         1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen       1     DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse       1     DE   code     1     M      1   0, 1, 2, 3, 4
```

### E.2.3.3 Mobilfunkverbindung ändern

### E.2.3.3.1 Mobilfunkverbindung ändern in Segmentversion #1

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde seine Mobilfunkverbindung bzw.

die damit verbundenen Informationen ändern.

```text
🖳       Dieser Geschäftsvorfall kann auch mit der Segmentkennung
        HKMTB verwendet werden. Damit ist es möglich, den Geschäftsvor-
        fall mit unterschiedlicher Belegung des Parameters „Abbuchungs-
```

```text
✇       konto erforderlich“ in der BPD zur Verfügung zu stellen und damit
        über die UPD eine kundenspezifische Abrechnung der SMS-Kosten
        zu erreichen.
```

Realisierung Bank: optional Realisierung Kunde: optional

## [Seite 224](FinTS_3.0_Security_PINTAN.pdf#page=224)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           224         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    Mobilfunkverbindung ändern
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKMTA
Bezugssegment:           -
Segmentversion:          1
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 Mobiltelefonnum-          1  DE   an ..35   O    1
  mer
3 Bezeichnung des           1    DE     an    ..32   M      1
  TAN-Mediums alt
4 Bezeichnung des           1    DE     an    ..32   M      1
  TAN-Mediums neu
5 SMS-                      1   DEG     kti    #     O      1   M: DE „SMS-
  Abbuchungskonto                                               Abbuchungskonto erforder-
                                                                lich J/N“ (BPD)=“J“
                                                                O: sonst
```

### ◆ Belegungsrichtlinien

Bezeichnung des TAN-Mediums alt

Es muss die vereinbarte Bezeichnung einer bestehenden und frei geschalteten Mobiltelefonnummer verwendet werden.

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
9939 MobileTAN-Mobilrufnummer nicht zur Registrierung zugelassen
9939 Format der mobileTAN-Mobilrufnummer nicht korrekt
9939 MobileTAN-Mobilrufnummer bereits registriert
9939 alte mobileTAN-Mobilfunknummer existiert nicht oder ist nicht freigeschaltet
```

## [Seite 225](FinTS_3.0_Security_PINTAN.pdf#page=225)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            225
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Mobilfunkverbindung registrieren Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIMTAS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
```

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
1 Segmentkopf             1 DEG             M    1
2 Maximale Anzahl         1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen       1     DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse       1     DE code       1     M      1   0, 1, 2, 3, 4
5 Parameter Mobil-        1    DEG                  M      1
  funkverbindung än-
  dern
```

### E.2.3.3.2 Mobilfunkverbindung ändern in Segmentversion #2

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde seine Mobilfunkverbindung bzw.

die damit verbundenen Informationen ändern.

```text
🖳       Dieser Geschäftsvorfall kann auch mit der Segmentkennung
        HKMTB verwendet werden. Damit ist es möglich, den Geschäftsvor-
        fall mit unterschiedlicher Belegung des Parameters „Abbuchungs-
```

```text
✇       konto erforderlich“ in der BPD zur Verfügung zu stellen und damit
        über die UPD eine kundenspezifische Abrechnung der SMS-Kosten
        zu erreichen.
```

Realisierung Bank: optional Realisierung Kunde: optional

## [Seite 226](FinTS_3.0_Security_PINTAN.pdf#page=226)

```text
Kapitel:       Version:              Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020    Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:                Kapitel:     Archiv: Ältere Segmentversionen
           226         10.07.2020    Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                     Mobilfunkverbindung ändern
Typ:                      Segment
Segmentart:               Geschäftsvorfall
Kennung:                  HKMTA
Bezugssegment:            -
Segmentversion:           2
Sender:                   Kunde
```

```text
Nr. Name                   Ver- Typ For- Län- Sta- An- Restriktionen
                           sion     mat ge    tus zahl
1 Segmentkopf                1 DEG             M    1
2 Mobiltelefonnum-           1  DE   an ..35   O    1
  mer
3 Bezeichnung des            1    DE     an    ..32   M      1
  TAN-Mediums alt
4 Bezeichnung des            1    DE     an    ..32   M      1
  TAN-Mediums neu
5 SMS-                       1   DEG     kti    #     O      1   M: DE „SMS-
  Abbuchungskonto                                                Abbuchungskonto erforder-
                                                                 lich J/N“ (BPD)=“J“
                                                                 O: sonst
6 Kontaktaufnahme            1    DE     jn     #     C      1   M: DE „Zustimmung zur
  durch Kreditinstitut                                           Kontaktaufnahme unter-
  erlaubt                                                        stützt“ (BPD)=“J“
                                                                 O: sonst
```

### ◆ Belegungsrichtlinien

Bezeichnung des TAN-Mediums alt

Es muss die vereinbarte Bezeichnung einer bestehenden und frei geschalteten Mobiltelefonnummer verwendet werden.

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
9939 MobileTAN-Mobilrufnummer nicht zur Registrierung zugelassen
9939 Format der mobileTAN-Mobilrufnummer nicht korrekt
9939 MobileTAN-Mobilrufnummer bereits registriert
9939 alte mobileTAN-Mobilfunknummer existiert nicht oder ist nicht freigeschaltet
```

## [Seite 227](FinTS_3.0_Security_PINTAN.pdf#page=227)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            227
```

### c) Bankparameterdaten

### ◆ Format

```text
Name:                    Mobilfunkverbindung registrieren Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HIMTAS
Bezugssegment:           HKVVB
Segmentversion:          2
Sender:                  Kreditinstitut
```

```text
Nr. Name                Ver- Typ For- Län- Sta- An- Restriktionen
                        sion     mat ge    tus zahl
1 Segmentkopf             1 DEG             M    1
2 Maximale Anzahl         1  DE num ..3     M    1
  Aufträge
3 Anzahl Signaturen       1     DE    num     1     M      1   0, 1, 2, 3
  mindestens
4 Sicherheitsklasse       1     DE code       1     M      1   0, 1, 2, 3, 4
5 Parameter Mobil-        2    DEG                  M      1
  funkverbindung än-
  dern
```

### E.2.3.4 Deaktivieren / Löschen von TAN-Medien

### E.2.3.4.1 Deaktivieren / Löschen von TAN-Medien, Segmentversion #1

Mit Hilfe dieses Geschäftsvorfalls kann ein Kunde ein aktives bzw. verfügbares TAN-Medium deaktivieren oder löschen.

Deaktivieren, bewirkt eine Statusänderung von „aktiv“ nach „verfügbar“ für das gewählte TAN-Medium.

Beim Löschvorgang wird das entsprechende TAN-Medium gänzlich von der Liste der TAN-Medien genommen. Dieser Vorgang kann nicht mehr rückgängig gemacht werden.

Realisierung Bank: optional Realisierung Kunde: optional

## [Seite 228](FinTS_3.0_Security_PINTAN.pdf#page=228)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           228         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### a) Kundenauftrag

### ◆ Format

```text
Name:                    TAN-Medium deaktivieren oder löschen
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTML
Bezugssegment:           -
Segmentversion:          1
Sender:                  Kunde
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
1 Segmentkopf               1 DEG             M    1
2 TAN-Medium-               1  DE code 1      M    1 L, G, M
  Klasse
3 TAN-Listennummer          1    DE     an    ..20   C      1   M: DE „TAN-Medium-
                                                                Klasse“=“L“
                                                                N: sonst
4 Bezeichnung des           1    DE     an    ..32   C      1   M: DE „TAN-Medium-
  TAN-Mediums                                                   Klasse“=“M“
                                                                N: sonst
5 Deaktivie-                1    DE    code    1     M      1
  ren/Löschen
```

### ◆ Belegungsrichtlinien

TAN-Medium-Klasse

Es muss die zu deaktivierende / zu löschende TAN-Medium-Klasse angegeben werden. Bei Angabe von TAN-Medium-Klasse“G“ wird die als aktiv definierte Kombination aus TAN-Generator und Karte gelöscht bzw. deaktiviert.

Bei TAN-Medium-Klasse=“L“ oder „M“ muss die Angabe der TAN-Listennummer bzw. der Bezeichnung des TAN-Mediums erfolgen.

```text
🖳        Das Kundensystem sollte den Kunden darauf hinweisen,
         wenn er versuchen will, das letzte im Bestand des Kunden-
         systems bekannte TAN-Medium zu deaktivieren oder zu lö-
         schen.
```

### b) Kreditinstitutsrückmeldung

### ◆ Erläuterungen

Es werden keine Datensegmente zurückgemeldet.

## [Seite 229](FinTS_3.0_Security_PINTAN.pdf#page=229)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            229
```

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag verarbeitet
9958 Deaktivieren / Löschen für TAN-Medium nicht möglich
9958 TAN-Medium nicht bekannt
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    TAN-Medium deaktivieren oder löschen Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITMLS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
```

```text
Nr. Name                  Ver- Typ For- Län- Sta- An- Restriktionen
                          sion     mat ge    tus zahl
 1 Segmentkopf              1 DEG             M    1
 2 Maximale Anzahl          1  DE num ..3     M    1
   Aufträge
 3 Anzahl Signaturen        1     DE    num     1     M      1   0, 1, 2, 3
   mindestens
 4 Sicherheitsklasse        1     DE   code     1     M      1   0, 1, 2, 3, 4
```

### E.2.4 TAN-Verbrauchsinformationen anzeigen

Dieses Segment bewirkt die Anzeige der verbrauchten TANs des Kunden.

### E.2.4.1 TAN-Verbrauchsinformationen anzeigen, Segmentversion #1

Realisierung Bank: optional Realisierung Kunde: optional

### a) Kundenauftrag

### ◆ Beschreibung

Das Auftragssegment enthält neben dem Segmentkopf keine weiteren Daten.

## [Seite 230](FinTS_3.0_Security_PINTAN.pdf#page=230)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Archiv: Ältere Segmentversionen
           230         10.07.2020   Abschnitt: Management chipTAN, mobileTAN und bilaterale Verfahren
```

### ◆ Format

```text
Name:                    TAN-Verbrauchsinformationen anfordern
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HKTAZ
Bezugssegment:           -
Segmentversion:          1
Sender:                  Kunde
```

```text
Nr. Name                        Ver- Typ For- Län- Sta- An- Restriktionen
                                sion     mat ge    tus zahl
1 Segmentkopf                     1 DEG             M    1
```

### b) Kreditinstitutsrückmeldung

### ◆ Beschreibung

Je zurück zu meldender TAN-Liste ist ein Segment in die Antwortnachricht einzustellen.

### ◆ Format

```text
Name:                    TAN-Verbrauchsinformationen rückmelden
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAZ
Bezugssegment:           HKTAZ
Segmentversion:          1
Sender:                  Kreditinstitut
```

## [Seite 231](FinTS_3.0_Security_PINTAN.pdf#page=231)

```text
Financial Transaction Services (FinTS)                                 Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                        3.0-FV Rel. 2020             D
Kapitel:      Archiv: Ältere Segmentversionen                          Stand:             Seite:
Abschnitt:    Management chipTAN, mobileTAN und bilaterale Verfahren           10.07.2020            231
```

```text
Nr. Name                     Ver- Typ For- Län- Sta- An- Restriktionen
                             sion     mat ge    tus zahl
 1   Segmentkopf
      1                        1 DEG             M    1
 2   TAN-Listenstatus
      2                        1  DE code 1      M    1 A, N, S, V
 3   TAN-Listennummer
      3                        1  DE   an ..20   M    1
 4   Erstellungsdatum
      4                        1  DE dat    #    O    1
 5   Anzahl TANs pro Liste
      4                        1  DE num ..4     O    1
 6   Anzahl verbrauchter TANs 1   DE num ..4     O    1
     pro Liste
 7   TAN-Information
      5                        1 DEG             O   999
```

### ◆ Belegungsrichtlinien

TAN-Listennummer

Kennung der TAN-Liste, die zurückgemeldet wird.

### ◆ Ausgewählte Beispiele für Rückmeldungscodes

```text
Code Beispiel für Rückmeldungstext
0020 Auftrag ausgeführt
```

### c) Bankparameterdaten

### ◆ Beschreibung

Geschäftsvorfallspezifische Parameter existieren nicht.

### ◆ Format

```text
Name:                    TAN-Verbrauchsinformationen Parameter
Typ:                     Segment
Segmentart:              Geschäftsvorfall
Kennung:                 HITAZS
Bezugssegment:           HKVVB
Segmentversion:          1
Sender:                  Kreditinstitut
```

```text
Nr. Name                      Ver- Typ For- Län- Sta- An- Restriktionen
                              sion     mat ge    tus zahl
 1   Segmentkopf                1 DEG             M    1
 2   Maximale Anzahl Aufträge 1    DE num ..3     M    1
 3   Anzahl Signaturen minde-   1  DE num    1    M    1 0, 1, 2, 3
     stens
 4   Sicherheitsklasse          1  DE code 1      M    1 0, 1, 2, 3, 4
```

## [Seite 232](FinTS_3.0_Security_PINTAN.pdf#page=232)

```text
Kapitel:       Version:                     Financial Transaction Services (FinTS)
               D 3.0-FV Rel. 2020           Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:                       Kapitel:     Anlagen
           232         10.07.2020           Abschnitt: Übersicht der Segmente
```

```text
F.         ANLAGEN
```

```text
F.1        Übersicht der Segmente
               Nr. Segmentname                                                       Kennung    Sen- Version
                                                                                                der1
                1      Anzeige der Verfügbaren TAN-Medien                            HKTAB       K      1
                2      Anzeige der Verfügbaren TAN-Medien                            HKTAB       K      2
                3      Anzeige der Verfügbaren TAN-Medien                            HKTAB       K      3
                4      Anzeige der Verfügbaren TAN-Medien                            HKTAB       K      4
                5      Anzeige der Verfügbaren TAN-Medien                            HKTAB       K      5
                6      Anzeige der Verfügbaren TAN-Medien Parameter                  HITABS       I     1
                7      Anzeige der Verfügbaren TAN-Medien Parameter                  HITABS       I     2
                8      Anzeige der Verfügbaren TAN-Medien Parameter                  HITABS       I     3
                9      Anzeige der Verfügbaren TAN-Medien Parameter                  HITABS       I     4
               10      Anzeige der Verfügbaren TAN-Medien Parameter                  HITABS       I     5
               11      Anzeige der Verfügbaren TAN-Medien rückmelden                 HITAB        I     1
               12      Anzeige der Verfügbaren TAN-Medien rückmelden                 HITAB        I     2
               13      Anzeige der Verfügbaren TAN-Medien rückmelden                 HITAB        I     3
               14      Anzeige der Verfügbaren TAN-Medien rückmelden                 HITAB        I     4
               15      Anzeige der Verfügbaren TAN-Medien rückmelden                 HITAB        I     5
               16      HHD- / Secoder-Informationen übermitteln                      HKHSI       K      1
               17      HHD- / Secoder-Informationen Parameter                        HIHSIS       I     1
               18      HHD- / Secoder-Informationen rückmelden                       HIHSI        I     1
               19      Mobilfunkverbindung ändern                                    HKMTA       K      1
               20      Mobilfunkverbindung ändern                                    HKMTA       K      2
               21      Mobilfunkverbindung ändern                                    HKMTA       K      3
               22      Mobilfunkverbindung ändern Parameter                          HIMTAS       I     1
               23      Mobilfunkverbindung ändern Parameter                          HIMTAS       I     2
               24      Mobilfunkverbindung ändern Parameter                          HIMTAS       I     3
               25      Mobilfunkverbindung freischalten                              HKMTF       K      1
               26      Mobilfunkverbindung freischalten                              HKMTF       K      2
               27      Mobilfunkverbindung freischalten                              HKMTF       K      3
               28      Mobilfunkverbindung freischalten Parameter                    HIMTFS       I     1
               29      Mobilfunkverbindung freischalten Parameter                    HIMTFS       I     2
               30      Mobilfunkverbindung freischalten Parameter                    HIMTFS       I     3
               31      Deaktivieren/Löschen von TAN-Medien                           HKTML       K      1
               32      Deaktivieren/Löschen von TAN-Medien                           HKTML       K      2
               33      Mobilfunkverbindung löschen Parameter                         HIMTLS       I     1
               34      Mobilfunkverbindung löschen Parameter                         HIMTLS       I     2
               35      Mobilfunkverbindung registrieren                              HKMTR       K      1
               36      Mobilfunkverbindung registrieren                              HKMTR       K      2
               37      Mobilfunkverbindung registrieren                              HKMTR       K      3
               38      Mobilfunkverbindung registrieren Parameter                    HIMTRS       I     1
               39      Mobilfunkverbindung registrieren Parameter                    HIMTRS       I     2
```

```text
1       K: Kunde, I: Kreditinstitut
```

## [Seite 233](FinTS_3.0_Security_PINTAN.pdf#page=233)

```text
Financial Transaction Services (FinTS)                       Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN              3.0-FV Rel. 2020             D
Kapitel:      Anlagen                                        Stand:             Seite:
Abschnitt:    Übersicht der Segmente                                 10.07.2020            233
```

```text
Nr. Segmentname                                       Kennung      Sen- Version
                                                                   der1
40   Mobilfunkverbindung registrieren Parameter       HIMTRS         I     3
41   PIN ändern                                       HKPAE         K      1
42   PIN ändern Parameter                             HIPAES         I     1
43   PIN sperren                                      HKPSP         K      1
44   PIN sperren Parameter                            HIPSPS         I     1
45   PIN-Sperre aufheben                              HKPSA         K      1
46   PIN-Sperre aufheben Parameter                    HIPSAS         I     1
47   PIN/TAN-spezifische Informationen                HIPINS         I     1
48   TAN-Generator an- bzw. ummelden                  HKTAU         K      1
49   TAN-Generator an- bzw. ummelden                  HKTAU         K      2
50   TAN-Medium an- bzw. ummelden                     HKTAU         K      3
51   TAN-Generator an- bzw. ummelden Parameter        HITAUS         I     1
52   TAN-Generator an- bzw. ummelden Parameter        HITAUS         I     2
53   TAN-Medium an- bzw. ummelden Parameter           HITAUS         I     3
54   TAN-Generator Synchronisierung                   HKTSY         K      1
55   TAN-Generator Synchronisierung Parameter         HITSYS         I     1
56   TAN-Verbrauchsinformationen anfordern            HKTAZ         K      1
57   TAN-Verbrauchsinformationen anfordern            HKTAZ         K      2
58   TAN-Verbrauchsinformationen Parameter            HITAZS         I     1
59   TAN-Verbrauchsinformationen Parameter            HITAZS         I     2
60   TAN-Verbrauchsinformationen rückmelden           HITAZ          I     1
61   TAN-Verbrauchsinformationen rückmelden           HITAZ          I     2
62   Zwei-Schritt-TAN Einreichung                     HKTAN         K      1
63   Zwei-Schritt-TAN Einreichung                     HKTAN         K      2
64   Zwei-Schritt-TAN Einreichung                     HKTAN         K      3
65   Zwei-Schritt-TAN Einreichung                     HKTAN         K      4
66   Zwei-Schritt-TAN Einreichung                     HKTAN         K      5
67   Zwei-Schritt-TAN Einreichung                     HKTAN         K      6
68   Zwei-Schritt-TAN Einreichung                     HKTAN         K      7
69   Zwei-Schritt-TAN Einreichung Parameter           HITANS         I     1
70   Zwei-Schritt-TAN Einreichung Parameter           HITANS         I     2
71   Zwei-Schritt-TAN Einreichung Parameter           HITANS         I     3
72   Zwei-Schritt-TAN Einreichung Parameter           HITANS         I     4
73   Zwei-Schritt-TAN Einreichung Parameter           HITANS         I     5
74   Zwei-Schritt-TAN Einreichung Parameter           HITANS         I     6
75   Zwei-Schritt-TAN Einreichung Parameter           HITANS         I     7
76   Zwei-Schritt-TAN Rückmeldung                     HITAN          I     1
77   Zwei-Schritt-TAN Rückmeldung                     HITAN          I     2
78   Zwei-Schritt-TAN Rückmeldung                     HITAN          I     3
79   Zwei-Schritt-TAN Rückmeldung                     HITAN          I     4
80   Zwei-Schritt-TAN Rückmeldung                     HITAN          I     5
81   Zwei-Schritt-TAN Rückmeldung                     HITAN          I     6
82   Zwei-Schritt-TAN Rückmeldung                     HITAN          I     7
```

## [Seite 234](FinTS_3.0_Security_PINTAN.pdf#page=234)

```text
Kapitel:       Version:                    Financial Transaction Services (FinTS)
               D 3.0-FV Rel. 2020          Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:                      Kapitel:     Anlagen
           234         10.07.2020          Abschnitt: Übersicht Nachrichtenaufbau
```

```text
F.2        Übersicht Nachrichtenaufbau
                                                                     Nachricht
               Segment              Dialoginitialisierung        Auftragsnachricht        Dialogbeendigung
                                    Kunde          Kredit-      Kunde       Kredit-       Kunde      Kredit-
                                      N6           institut
                                                     N2          N15        institut
                                                                              N14          N8        institut
                                                                                                       N14
               Nachricht               1              1           0-n         0-n           1           1
               HNHBK                   1              1            1            1              1           1
               HNVSK                   1              1            1            1              1           1
               HNVSD                   1              1            1            1              1           1
                      HNSHK            1            0-1           1-3         0-1              1          0-1
                      HIRMG            -             1             -           1               -           1
                      HIRMS            -            0-m            -          0-m              -          0-m
                      HKIDN            1              -            -            -              -           -
                      HKVVB            1              -            -            -              -           -
                      HKISA            -              -            -            -              -           -
                      HKSYN            -              -            -            -              -           -
                      HIBPA            -             0-1           -            -              -           -
                      HIKOM            -             0-1           -            -              -           -
                      HISHV            -             0-1           -            -              -           -
                      HIKPV            -             0-1           -            -              -           -
                      ...2             -             0-n           -            -              -           -
                      HIPINS           -              1            -            -              -           -
                      HITANS           -             0-1           -            -              -           -
                      HIUPA            -             0-1           -            -              -           -
                      HIUPD            -             0-n           -            -              -           -
                      HIISA            -              -            -            -              -           -
                      HISYN            -              -            -            -              -           -
                      HIKIM            -             0-n           -            -              -           -
                      HKSAL3          -               -           1             -              -           -
                      HISAL           -               -            -           0-n             -           -
                      ...             -               -            -            -              -           -
                      HKTAN          0-1              -          0-14           -              -           -
                      HITAN           -              0-1           -           0-1             -           -
                      HKPRO            -              -           0-1           -              -           -
                      HIPRO            -              -            -           0-n             -           -
                      HKEND            -              -            -            -              1           -
                      HNSHA            1             0-1          1-3          0-1             1          0-1
               HNHBS                   1              1            1            1              1           1
```

```text
2       Hier sind für die weiteren unterstützten Geschäftsvorfälle die entsprechenden Parameter-Segmente
        einzustellen.
3       Exemplarisch wird hier der Geschäftsvorfall „Saldenabfrage“ angenommen.
4       HKTAN kann mit anderen, nicht TAN-pflichtigen Aufträgen in einer Nachricht kombiniert werden.
```

## [Seite 235](FinTS_3.0_Security_PINTAN.pdf#page=235)

```text
Financial Transaction Services (FinTS)                                  Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN                         3.0-FV Rel. 2020              D
Kapitel:      Anlagen                                                   Stand:             Seite:
Abschnitt:    Übersicht Nachrichtenaufbau                                       10.07.2020            235
```

F.2.1 Beispieldialog im Ein-Schritt-Verfahren

Das Beispiel entspricht dem Beispiel in [Formals] mit dem Unterschied, dass der Kunde PIN/TAN im Ein-Schritt-Verfahren als Sicherheitsverfahren einsetzt. Abweichungen sind fettgedruckt.

```text
F.2.2    Nachricht „Dialoginitialisierung“
```

```text
a)    Kundennachricht5
      HNHBK:1:3+000000000323+300+0+1'
      HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2
      :2:13:@8@<X'00 00 00 00 00 00 00 00'>:5:1+280:10
      020030:12345:V:0:0+0'
      HNVSD:999:1+@348@<Daten>'6
      HNSHK:2:4+PIN:1+999+654321+1+1+1::2+3234+1:20020
      701:111144+1:999:1+6:10:16+280:10020030:12345:S:
      0:0'
      HKIDN:3:2+280:10020030+12345+2+1'
      HKVVB:4:2+2+3+1+Onlinebanking Plus+3.0'
      HNSHA:5:2+654321++83427'
      HNHBS:6:1+1'
b)    Kreditinstitutsnachricht
      Der Kunde erhält die aktuellen Bank- und Userparameterdaten, da die dem Kunden
      vorliegenden Daten nicht mehr aktuell sind. Das Kreditinstitut unterstützt über
      PIN/TAN die Geschäftsvorfälle „SEPA Einzelüberweisung“, „Neue Umsätze“ und
      „Saldenabfrage“ sowie zusätzlich „PIN ändern“, „TAN-Liste anfordern“ und „TAN-
      Liste freischalten“.
```

```text
HNHBK:1:3+000000000932+300+4711+1+4711:1'
HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2
:2:13:@8@<X'00 00 00 00 00 00 00 00'>:5:1+280:10
020030:12345:V:0:0+0'
HNVSD:999:1+@348@<Daten>'
HIRMG:2:2+0010::Nachricht entgegengenommen'
```

```text
5   Aus Gründen der Übersichtlichkeit beginnen Segmente in diesem Beispiel jeweils in einer neuen
    Zeile. Dies bedeutet jedoch nicht, dass Segmente syntaktisch mit einem Zeilenvorschub beendet
    werden.
6   <Daten> enthält hier und in allen weiteren Nachrichten jeweils alle nachfolgenden Segmente mit
    Ausnahme des Nachrichtenabschlusses.
```

## [Seite 236](FinTS_3.0_Security_PINTAN.pdf#page=236)

```text
Kapitel:       Version:                  Financial Transaction Services (FinTS)
               D 3.0-FV Rel. 2020        Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:                    Kapitel:     Anlagen
           236         10.07.2020        Abschnitt: Übersicht Nachrichtenaufbau
```

```text
HIBPA:3:2:4+3+280:10020030+Musterbank in Musters
tadt+1+1:2:3+1+100'
HIKOM:4:4:4+280:10020030+1+2:123.123.123.123::UU
E:1+3:https?://www.xyz.de?:7000/PinTanServlet::U
UE:1'7
HISHV:5:2:4+N+RAH:3:2:1'
HICCSS:6:1:4+1+2+7:51:53:54:67:69'
HICCSS:7:2:4+1+2+14:51:53:54:67:69'
HILASS:8:2:4+1+2+14:04:05'
HISUBS:9:2:4+1+2+999:14:51:53:54'
HISLAS:10:2:4+1+2+99:14:04:05'
HIKAZS:11:2:4+1+2+60:J'
HIKANS:12:2:4+1+2+60:J'
HISALS:13:3:4+1+2'
HIPINS:14:1:4+1+1+5:6:6:Kunden-Nr aus dem TAN-Br
ief::HKCCS:J:HKKAN:N:HKSAL:J:HKPAE:J:'
HIPAES:15:1:4+1+1’
HIUPA:18:2:4+12345+4+0'
HIUPD:19:4:4+1234567:280:10020030+12345+EUR+Erns
t Müller++Giro Spezial+T:2000,:EUR+HKPRO:1+HKSAK
:1+HKISA:1+HKSSP:1+HKCCS:1+HKLAS:1+HKKAN:1+HKKAZ
:1+HKSAL:1+HKPAE:1'
HIUPD:20:4:4+1234568:280:10020030+12345+EUR+Erns
t Müller++Sparkonto 2000++HKPRO:1+HKSAK:0+HKISA:
1+HKSSP:0+HKCCS:2:Z:1000,:EUR:7+HKKAN:1+HKKAZ:1+
HKSAL:2'
HIKIM:21:2+Bausparförderung+Informieren Sie sich
 über die neue Bausparförderung.'
HNHBS:22:1+1'
```

```text
7       Das „?“ wird zur Entwertung von Syntaxzeichen verwendet (s. [Formals], Kap. G.11)
```

## [Seite 237](FinTS_3.0_Security_PINTAN.pdf#page=237)

```text
Financial Transaction Services (FinTS)                     Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN            3.0-FV Rel. 2020             D
Kapitel:      Anlagen                                      Stand:             Seite:
Abschnitt:    Übersicht Nachrichtenaufbau                          10.07.2020            237
```

```text
F.2.3    Nachricht „SEPA Einzelüberweisung“
```

```text
a)    Kundennachricht
      Diese Nachricht wird sowohl von Benutzer ‘12345’ als auch von Benutzer ‘76543’
      signiert.
```

```text
      HNHBK:1:3+000000000523+300+4711+2'
      HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2
      :2:13:@8@<X'00 00 00 00 00 00 00 00'>:5:1+280:10
      020030:12345:V:0:0+0'
      HNVSD:999:1+@348@<Daten>'
      HNSHK:2:4+PIN:1+999+765432+1+1+1::2+3234+1:20020
      701:111146+1:999:1+6:10:16+280:10020030:76543:S:
      0:0'
      HNSHK:3:4+PIN:1+999+654321+1+1+1::2+3234+1:20020
      701:111147+1:999:1+6:10:16+280:10020030:12345:S:
      0:0'
      HKCCS:4:2+1234567::280:10020030+7654321::280:200
      30040+MEIER FRANZ++1000,:EUR+51+000+RE-NR.1234:K
      D-NR.9876'
      HNSHA:5:2+654321++83427:954378'
      HNSHA:6:2+765432++22714:528019'
      HNHBS:7:1+2'
b)    Kreditinstitutsnachricht
      HNHBK:1:3+000000000140+300+4711+2+4711:2'
      HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2
      :2:13:@8@<X'00 00 00 00 00 00 00 00'>:5:1+280:10
      020030:12345:V:0:0+0'
      HNVSD:999:1+@348@<Daten>'
      HIRMG:2:2+0010::Nachricht entgegengenommen'
      HIRMS:3:2:4+0010::Auftrag entgegengenommen'
      HNHBS:4:1+2'
```

## [Seite 238](FinTS_3.0_Security_PINTAN.pdf#page=238)

```text
Kapitel:       Version:             Financial Transaction Services (FinTS)
            D    3.0-FV Rel. 2020   Dokument: Security - Sicherheitsverfahren PIN/TAN
Seite:         Stand:               Kapitel:     Anlagen
           238         10.07.2020   Abschnitt: Übersicht Nachrichtenaufbau
```

F.2.4 Nachricht „Saldenabfrage“

```text
a)      Kundennachricht
        Die Kundennachricht wird nur von Benutzer ‘12345’ signiert.
```

```text
        HNHBK:1:3+000000000257+300+4711+3'
        HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2
        :2:13:@8@<X'00 00 00 00 00 00 00 00'>:5:1+280:10
        020030:12345:V:0:0+0'
        HNVSD:999:1+@348@<Daten>'
        HNSHK:2:4+PIN:1+999+654321+1+1+1::2+3234+1:20020
        701:111149+1:999:1+6:10:16+280:10020030:12345:S:
        0:0'
        HKSAL:3:3+1234567::280:10020030+N'
        HNSHA:4:2+654321++83427'
        HNHBS:5:1+3'
b)      Kreditinstitutsnachricht
        HNHBK:1:3+000000000213+300+4711+3+4711:3'
        HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2
        :2:13:@8@<X'00 00 00 00 00 00 00 00'>:5:1+280:10
        020030:12345:V:0:0+0'
        HNVSD:999:1+@348@<Daten>'
        HIRMG:2:2+0010::Nachricht entgegengenommen'
        HIRMS:3:2:3+0020::Auftrag ausgeführt'
        HISAL:4:3:3+1234567::280:10020030+Giro Spezial+E
        UR+C:1000,:EUR:20020701+D:500,:EUR:20020701+5000
        ,:EUR+7138,35:EUR+1476,98:EUR'
        HNHBS:5:1+3'
```

```text
F.2.5      Nachricht „Dialogbeendigung“
```

```text
a)      Kundennachricht
        HNHBK:1:3+0000000000475+300+4711+4'
        HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2
        :2:13:@8@<X'00 00 00 00 00 00 00 00'>:5:1+280:10
        020030:12345:V:0:0+0'
        HNVSD:999:1+@348@<Daten>'
```

## [Seite 239](FinTS_3.0_Security_PINTAN.pdf#page=239)

```text
Financial Transaction Services (FinTS)              Version:           Kapitel:
Dokument: Security - Sicherheitsverfahren PIN/TAN     3.0-FV Rel. 2020             D
Kapitel:      Anlagen                               Stand:             Seite:
Abschnitt:    Übersicht Nachrichtenaufbau                   10.07.2020            239
```

```text
      HNSHK:2:4+PIN:1+999+654321+1+1+1::2+3234+1:20020
      701:111151+1:999:1+6:10:16+280:10020030:12345:S:
      0:0'
      HKEND:3:1+4711'
      HNSHA:4:2+654321++83427'
      HNHBS:5:1+4'
b)    Kreditinstitutsnachricht
      HNHBK:1:3+000000000385+300+4711+4+4711:4'
      HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2
      :2:13:@8@<X'00 00 00 00 00 00 00 00'>:5:1+280:10
      020030:12345:V:0:0+0'
      HNVSD:999:1+@348@<Daten>'
      HIRMG:2:2+0100::Dialog beendet'
      HIRMS:3:2:3+0020::Auftrag ausgeführt'
      HNHBS:4:1+4'
```
